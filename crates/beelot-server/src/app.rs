//! The application state and the router.

use std::path::Path;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::Request;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use sqlx::MySqlPool;
use sqlx::mysql::MySqlPoolOptions;
use tower::{Layer, ServiceBuilder};
use tower_http::compression::CompressionLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;

use crate::auth::csrf;
use crate::auth::passkeys::Passkeys;
use crate::clock::Clock;
use crate::config::Config;
use crate::error::AppError;
use crate::etags;
use crate::limits::{self, RateLimits};
use crate::logs::ErrorLog;
use crate::privacy::events::SecurityEvents;
use crate::route_manifest::{self, NotFound};
use crate::routes;
use crate::tables::TableRegistry;
use crate::tables::TableSetup;
use crate::tables::finished::{MatchSink, NoopSink};

/// What every handler can reach. Cloning it is cheap.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub clock: Arc<dyn Clock>,
    pub rate_limits: Arc<RateLimits>,
    /// How many hints and analyses run at once (US-173).
    pub solvers: limits::SolverGate,
    pub registry: Arc<TableRegistry>,
    pub sink: Arc<dyn MatchSink>,
    /// Lazy until a request needs it: guests' requests never do.
    pub pool: MySqlPool,
    pub passkeys: Arc<Passkeys>,
    /// The one-time codes of the installed apps' browser sign-in (ADR-013).
    pub handoffs: Arc<crate::auth::native::Handoffs>,
    pub events: Arc<SecurityEvents>,
    /// When the server started, for the operator's status page (US-152).
    pub started: std::time::Instant,
    /// The recent warnings and errors of the log (US-152); empty unless `main` installs the log layer.
    pub errors: Arc<ErrorLog>,
    /// The top of each leaderboard, read once a minute (US-182).
    pub leaderboards: Arc<crate::top_cache::TopCache<Vec<crate::db::ratings::BoardEntry>>>,
    /// The lobby's counts of players waiting and tables in play, read every few seconds (US-229).
    pub lobby_activity: Arc<crate::top_cache::TopCache<crate::tables::matchmaking::LobbyActivity>>,
    /// The aggregate landing-view counters (US-286): counting nothing unless `BEELOT_PRODUCT_COUNTERS` is on.
    pub measurement: Arc<crate::measurement::Measurement>,
}

impl AppState {
    /// A state on this configuration; a database URL that does not parse is an error, as in `db::connect` (US-190).
    pub fn new(config: Config, clock: Arc<dyn Clock>) -> anyhow::Result<Self> {
        let pool = MySqlPoolOptions::new().connect_lazy_with(crate::db::options(&config)?);
        let passkeys = Passkeys::new(
            &config.public_url,
            &config.android_cert_sha256,
            &config.limits,
            clock.clone(),
        )
        .expect("a public URL checked by the configuration");
        let leaderboard_cache = config.limits.leaderboard_cache;
        let lobby_activity_cache = config.limits.lobby_activity_cache;
        let measurement = Arc::new(crate::measurement::Measurement::new(
            config.product_counters,
        ));
        let state = Self {
            events: Arc::new(SecurityEvents::new(
                pool.clone(),
                &config.limits,
                clock.clone(),
            )),
            pool,
            passkeys: Arc::new(passkeys),
            handoffs: Arc::new(crate::auth::native::Handoffs::new(clock.clone())),
            rate_limits: Arc::new(RateLimits::new(&config, clock.clone())),
            solvers: limits::SolverGate::new(config.limits.max_concurrent_solves),
            registry: Arc::new(TableRegistry::new(&config.limits, clock.clone())),
            config: Arc::new(config),
            clock,
            sink: Arc::new(NoopSink),
            started: std::time::Instant::now(),
            errors: ErrorLog::new(),
            leaderboards: Arc::new(crate::top_cache::TopCache::new(leaderboard_cache)),
            lobby_activity: Arc::new(crate::top_cache::TopCache::new(lobby_activity_cache)),
            measurement,
        };
        Ok(state.wire_tables())
    }

    /// The tables hand the outcomes of their own changes to the sink and the database this state holds now.
    fn wire_tables(self) -> Self {
        let (sink, pool) = (self.sink.clone(), self.pool.clone());
        self.registry
            .on_outcome(move |outcome| hand_over_one(&sink, &pool, outcome));
        // Without a runtime (a test of the routing alone) there is no worker, and finished rounds are not analysed.
        if tokio::runtime::Handle::try_current().is_ok() {
            let queue = crate::mistakes::MistakeQueue::spawn(
                self.pool.clone(),
                self.config.limits.max_concurrent_mistake_solves,
            );
            self.registry.on_round_end(move |end| {
                queue.offer(end.account, end.input, end.at);
            });
        }
        self
    }

    /// The log that the status page shows: `main` gives the one its log layer feeds.
    pub fn with_error_log(mut self, errors: Arc<ErrorLog>) -> Self {
        self.errors = errors;
        self
    }

    /// Tables are set up by `setup`: tests deal from seeded generators. Call it before any table exists.
    pub fn with_table_setup(
        mut self,
        setup: impl Fn() -> TableSetup + Send + Sync + 'static,
    ) -> Self {
        self.registry =
            Arc::new(TableRegistry::new(&self.config.limits, self.clock.clone()).with_setup(setup));
        self.wire_tables()
    }

    pub fn with_pool(mut self, pool: MySqlPool) -> Self {
        self.events = Arc::new(SecurityEvents::new(
            pool.clone(),
            &self.config.limits,
            self.clock.clone(),
        ));
        self.pool = pool;
        self.wire_tables()
    }

    /// Whether cookies are only sent over HTTPS: when players reach Beelot through it.
    pub fn secure_cookies(&self) -> bool {
        self.config.public_url.starts_with("https://")
    }

    /// Finished matches go to `sink`.
    pub fn with_sink(mut self, sink: Arc<dyn MatchSink>) -> Self {
        self.sink = sink;
        self.wire_tables()
    }

    /// Hands a finished match to the sink, in the background.
    pub fn hand_over(&self, outcomes: impl IntoIterator<Item = crate::tables::Outcome>) {
        for outcome in outcomes {
            hand_over_one(&self.sink, &self.pool, outcome);
        }
    }
}

/// Hands one outcome of a table to the sink and the database, in the background.
fn hand_over_one(sink: &Arc<dyn MatchSink>, pool: &MySqlPool, outcome: crate::tables::Outcome) {
    if let Some(finished) = outcome.finished {
        let sink = sink.clone();
        tokio::spawn(async move { sink.record(finished).await });
    }
    // The players whose seat a bot took in a public match (US-231); a failure is logged, and the leave is forgotten.
    for leaver in outcome.leavers {
        let pool = pool.clone();
        tokio::spawn(async move {
            if let Err(error) =
                crate::db::leaves::record(&pool, leaver.account, leaver.match_id, leaver.at).await
            {
                tracing::warn!(%error, "could not record a leave");
            }
        });
    }
    // The score of a daily round (US-150); a failure is logged, and the attempt stays without a score.
    if let Some(result) = outcome.daily {
        let pool = pool.clone();
        tokio::spawn(async move {
            if let Err(error) =
                crate::db::daily::record(&pool, result.day, result.account, result.score).await
            {
                tracing::warn!(%error, "could not record a daily score");
            }
        });
    }
}

/// What the pages may load: only this origin's own files. No inline script or style, no plugin, no base override,
/// and nobody may frame the pages (sign-in, passkey and account deletion screens must not be clickjacked).
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self'; style-src 'self'; \
    img-src 'self' data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; \
    form-action 'self'; frame-ancestors 'none'";

/// Sent once players reach Beelot over HTTPS: browsers then refuse plain HTTP for a year.
const STRICT_TRANSPORT_SECURITY: &str = "max-age=31536000";

static REQUEST_ID: HeaderName = HeaderName::from_static("x-request-id");

pub fn router(state: AppState) -> Router {
    let static_dir = &state.config.static_dir;
    // The page's own files are sent gzipped to the browsers that accept it (US-208): a slow phone on a slow network waits for
    // about a third of the bytes. Only these: the API's answers carry tokens and echo what a player typed, which compression
    // would expose to a length-guessing attack, and the event stream must not be buffered.
    let compression = CompressionLayer::new()
        .gzip(true)
        .no_br()
        .no_deflate()
        .no_zstd();
    let index = compression.layer(ServeFile::new(static_dir.join("index.html")));
    let mut router = routes::api()
        .merge(routes::admin::routes())
        .route("/api/{*rest}", axum::routing::any(not_found));
    // The installed apps' minimum version (US-317): an older app gets 426 on every API route but the version's.
    router = router.layer(middleware::from_fn_with_state(
        state.clone(),
        crate::app_version::gate,
    ));
    // The table's addresses also tell the browser to fetch the table's script now, not once the first script has run.
    let table_link = crate::preload::table_link(static_dir)
        .map(|link| SetResponseHeaderLayer::appending(header::LINK, link));
    let spa_paths = route_manifest::spa_paths();
    for &path in &spa_paths {
        router = match (&table_link, route_manifest::is_table_preload(path)) {
            (Some(link), true) => router.route_service(
                path,
                ServiceBuilder::new()
                    .layer(link.clone())
                    .service(index.clone()),
            ),
            _ => router.route_service(path, index.clone()),
        };
    }
    for redirect in route_manifest::redirects() {
        let headers = [
            (header::LOCATION, redirect.target),
            (header::CACHE_CONTROL, redirect.cache),
        ];
        router = router.route(
            redirect.path,
            axum::routing::get(move || async move { (StatusCode::FOUND, headers) }),
        );
    }
    let files =
        compression.layer(ServeDir::new(static_dir).not_found_service(missing_files(static_dir)));
    let etags = etags::compute(static_dir, &spa_paths);
    let max_header_bytes = state.config.limits.max_header_bytes;
    let max_request_bytes = state.config.limits.max_request_bytes;
    let rate_limits = state.rate_limits.clone();
    let trust_forwarded = state.config.trust_forwarded_headers;
    let browser_traces = state.config.browser_traces;
    let secure_cookies = state.secure_cookies();
    let hsts = secure_cookies.then(|| {
        SetResponseHeaderLayer::overriding(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static(STRICT_TRANSPORT_SECURITY),
        )
    });

    // The table music (US-296), when the server keeps it: the sets' manifest and their tracks come from the music folder, and
    // until it has them these answer 404, so the frontend plays its loops. Neither is compressed (the tracks are audio).
    if let Some(music) = &state.config.music {
        router = router
            .route_service(
                "/music/sets.json",
                ServeFile::new(music.dir.join("sets.json")),
            )
            .nest_service("/music/sets", ServeDir::new(music.dir.join("sets")));
    }

    router.fallback_service(files).with_state(state).layer(
        ServiceBuilder::new()
            // How long each request takes, by route template (US-155); outermost, so it counts the other layers too.
            .layer(middleware::from_fn(crate::metrics::track))
            // The request's span (US-156): the metrics' layer is outside it, so the span only covers the answer.
            .layer(middleware::from_fn(move |request, next| {
                crate::traces::track(trust_forwarded, browser_traces, request, next)
            }))
            // Pages, scripts and texts are revalidated on every load (a 304 when unchanged), so a new version is never
            // hidden behind a browser's guess of how long a file stays fresh.
            .layer(SetResponseHeaderLayer::if_not_present(
                header::CACHE_CONTROL,
                HeaderValue::from_static("no-cache"),
            ))
            // A file the browser already holds in its current content costs a 304: each one is tagged with a hash of its
            // content (the build's files keep fixed names).
            .layer(middleware::from_fn(move |request, next| {
                etags::revalidate(etags.clone(), request, next)
            }))
            .layer(SetResponseHeaderLayer::overriding(
                header::REFERRER_POLICY,
                HeaderValue::from_static("no-referrer"),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                header::CONTENT_SECURITY_POLICY,
                HeaderValue::from_static(CONTENT_SECURITY_POLICY),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                header::X_CONTENT_TYPE_OPTIONS,
                HeaderValue::from_static("nosniff"),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                header::X_FRAME_OPTIONS,
                HeaderValue::from_static("DENY"),
            ))
            .layer(SetResponseHeaderLayer::overriding(
                HeaderName::from_static("permissions-policy"),
                HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
            ))
            .option_layer(hsts)
            .layer(SetRequestIdLayer::new(REQUEST_ID.clone(), MakeRequestUuid))
            .layer(TraceLayer::new_for_http().make_span_with(request_span))
            .layer(PropagateRequestIdLayer::new(REQUEST_ID.clone()))
            .layer(middleware::from_fn(move |request, next| {
                limit_headers(max_header_bytes, request, next)
            }))
            .layer(middleware::from_fn_with_state(
                rate_limits,
                limits::rate::rate_limit,
            ))
            .layer(middleware::from_fn(move |request, next| {
                csrf::protect(secure_cookies, request, next)
            }))
            .layer(middleware::from_fn(move |request, next| {
                limits::size::limit(max_request_bytes, request, next)
            })),
    )
}

async fn not_found() -> AppError {
    AppError::NotFound
}

/// What answers a path with no route and no file (US-268): a page the browser navigates to gets the app, which shows that
/// the page does not exist; anything else (a script, an image) gets the API's error. ServeDir sets the status to 404.
fn missing_files(static_dir: &Path) -> axum::routing::MethodRouter {
    let index = std::fs::read(static_dir.join("index.html"))
        .ok()
        .map(Bytes::from);
    axum::routing::any(
        move |method: Method, uri: Uri, headers: HeaderMap| async move {
            let accept = headers
                .get_all(header::ACCEPT)
                .iter()
                .filter_map(|value| value.to_str().ok());
            match (
                route_manifest::classify_not_found(&method, uri.path(), accept),
                index,
            ) {
                (NotFound::Document, Some(index)) => {
                    ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], index).into_response()
                }
                _ => AppError::NotFound.into_response(),
            }
        },
    )
}

/// One span per request with its method, its path and its request id. The query string is left out: it may carry
/// a player token.
fn request_span(request: &Request<Body>) -> tracing::Span {
    let request_id = request
        .headers()
        .get(&REQUEST_ID)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    if request.uri().path() == "/play/now" {
        // The direct-deal link's source label (US-283): an allowlisted word, never the raw query.
        let source = crate::direct_deal::source_label(request.uri().query());
        return tracing::info_span!(
            "request",
            method = %request.method(),
            path = %request.uri().path(),
            request_id = %request_id,
            source = %source,
        );
    }
    tracing::info_span!(
        "request",
        method = %request.method(),
        path = %request.uri().path(),
        request_id = %request_id,
    )
}

/// Refuses a request whose headers, names and values together, exceed the limit.
async fn limit_headers(max_bytes: usize, request: Request, next: Next) -> Response {
    let size: usize = request
        .headers()
        .iter()
        .map(|(name, value)| name.as_str().len() + value.len())
        .sum();
    if size > max_bytes {
        return StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE.into_response();
    }
    next.run(request).await
}
