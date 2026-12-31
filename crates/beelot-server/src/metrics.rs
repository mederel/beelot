//! The server's metrics, exported through OpenTelemetry (US-155).
//!
//! The instruments come from the global meter, which is a no-op until `main` installs a provider
//! ([`crate::telemetry::start`]), so nothing here costs more than an atomic read when no endpoint is set. No attribute
//! holds a player, an account, a table identifier, an address or a path as requested: the route is the template the
//! router matched, the method is one of the standard ones, and the table kind is one of three words.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use axum::extract::{MatchedPath, Request};
use axum::middleware::Next;
use axum::response::Response;
use opentelemetry::metrics::{Counter, Histogram};
use opentelemetry::{KeyValue, global};
use tokio_util::sync::CancellationToken;

use crate::routes::health::database_reachable;
use crate::tables::TableRegistry;
use crate::tables::seats::TableKind;

/// The route of a request that matched none.
pub const UNMATCHED: &str = "unmatched";
/// How often the database is asked whether it answers, for `beelot.database.up`.
const DATABASE_CHECK_EVERY: Duration = Duration::from_secs(15);

fn meter() -> opentelemetry::metrics::Meter {
    global::meter("beelot")
}

/// The method as a bounded value: anything but the standard methods is `_OTHER`.
pub fn method_label(method: &str) -> &'static str {
    match method {
        "GET" => "GET",
        "POST" => "POST",
        "PUT" => "PUT",
        "DELETE" => "DELETE",
        "PATCH" => "PATCH",
        "HEAD" => "HEAD",
        "OPTIONS" => "OPTIONS",
        _ => "_OTHER",
    }
}

/// The kind of a table as the word the metrics use.
pub fn kind_label(kind: TableKind) -> &'static str {
    match kind {
        TableKind::Local => "local",
        TableKind::Private => "private",
        TableKind::Public => "public",
    }
}

/// The attributes of one request: the template of its route, never the path as requested.
pub fn request_attributes(method: &str, route: Option<&str>, status: u16) -> [KeyValue; 3] {
    [
        KeyValue::new("http.request.method", method_label(method)),
        KeyValue::new("http.route", route.unwrap_or(UNMATCHED).to_owned()),
        KeyValue::new("http.response.status_code", i64::from(status)),
    ]
}

fn request_duration() -> &'static Histogram<f64> {
    static HISTOGRAM: OnceLock<Histogram<f64>> = OnceLock::new();
    HISTOGRAM.get_or_init(|| {
        meter()
            .f64_histogram("http.server.request.duration")
            .with_unit("s")
            .with_description("The time to answer a request, until its response starts")
            .build()
    })
}

fn matches_counter(name: &'static str, description: &'static str) -> Counter<u64> {
    meter()
        .u64_counter(name)
        .with_description(description)
        .build()
}

/// What the status page shows of the seats' reconnections (US-233): counted since the server started, whatever the
/// metrics endpoint is.
#[derive(Debug, Default)]
struct SeatCounts {
    started: AtomicU64,
    abandoned: AtomicU64,
    reconnected: AtomicU64,
    reconnect_millis: AtomicU64,
    taken_over: AtomicU64,
    taken_back: AtomicU64,
}

fn seat_counts() -> &'static SeatCounts {
    static COUNTS: OnceLock<SeatCounts> = OnceLock::new();
    COUNTS.get_or_init(SeatCounts::default)
}

/// The reconnections since the server started, for the status page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReconnectionReport {
    pub reconnections: u64,
    /// The mean time a seat stayed disconnected before it came back.
    pub mean_reconnect: Duration,
    pub taken_over: u64,
    pub taken_back: u64,
    pub matches_started: u64,
    pub matches_abandoned: u64,
}

impl ReconnectionReport {
    /// The share of the matches begun that every human left to the bots, in percent; none before a match began.
    pub fn abandoned_percent(&self) -> Option<f64> {
        (self.matches_started > 0)
            .then_some(self.matches_abandoned as f64 * 100.0 / self.matches_started as f64)
    }
}

pub fn reconnection_report() -> ReconnectionReport {
    let counts = seat_counts();
    let reconnections = counts.reconnected.load(Ordering::Relaxed);
    let total = counts.reconnect_millis.load(Ordering::Relaxed);
    ReconnectionReport {
        reconnections,
        mean_reconnect: Duration::from_millis(total.checked_div(reconnections).unwrap_or(0)),
        taken_over: counts.taken_over.load(Ordering::Relaxed),
        taken_back: counts.taken_back.load(Ordering::Relaxed),
        matches_started: counts.started.load(Ordering::Relaxed),
        matches_abandoned: counts.abandoned.load(Ordering::Relaxed),
    }
}

/// A seat came back after `away` without a bot having taken it.
pub fn seat_reconnected(kind: TableKind, away: Duration) {
    static HISTOGRAM: OnceLock<Histogram<f64>> = OnceLock::new();
    let counts = seat_counts();
    counts.reconnected.fetch_add(1, Ordering::Relaxed);
    counts.reconnect_millis.fetch_add(
        u64::try_from(away.as_millis()).unwrap_or(u64::MAX),
        Ordering::Relaxed,
    );
    HISTOGRAM
        .get_or_init(|| {
            meter()
                .f64_histogram("beelot.seats.reconnect.duration")
                .with_unit("s")
                .with_description("The time a seat stayed disconnected before its player came back")
                .build()
        })
        .record(
            away.as_secs_f64(),
            &[KeyValue::new("beelot.table.kind", kind_label(kind))],
        );
}

/// A bot's searched decision (US-242): the time it took and the samples it used, by kind (`card` or `bid`).
pub fn bot_decision(decision: &beelot_game::bot::load::Decision) {
    static TIME: OnceLock<Histogram<f64>> = OnceLock::new();
    static SAMPLES: OnceLock<Histogram<u64>> = OnceLock::new();
    let kind = [KeyValue::new(
        "beelot.bot.decision.kind",
        decision.kind.label(),
    )];
    TIME.get_or_init(|| {
        meter()
            .f64_histogram("beelot.bot.decision.duration")
            .with_unit("s")
            .with_description("The time a bot took to search a decision")
            .build()
    })
    .record(decision.elapsed.as_secs_f64(), &kind);
    SAMPLES
        .get_or_init(|| {
            meter()
                .u64_histogram("beelot.bot.decision.samples")
                .with_description(
                    "The samples a bot's search used: fewer when many tables search at once",
                )
                .build()
        })
        .record(decision.samples as u64, &kind);
}

/// A bot took the seat of a player who stayed away past the reconnection delay.
pub fn seat_taken_over(kind: TableKind) {
    static COUNTER: OnceLock<Counter<u64>> = OnceLock::new();
    seat_counts().taken_over.fetch_add(1, Ordering::Relaxed);
    COUNTER
        .get_or_init(|| {
            matches_counter(
                "beelot.seats.taken_over",
                "Seats a bot took over after a disconnection",
            )
        })
        .add(1, &[KeyValue::new("beelot.table.kind", kind_label(kind))]);
}

/// A player took their seat back from the bot that played it.
pub fn seat_taken_back(kind: TableKind) {
    static COUNTER: OnceLock<Counter<u64>> = OnceLock::new();
    seat_counts().taken_back.fetch_add(1, Ordering::Relaxed);
    COUNTER
        .get_or_init(|| {
            matches_counter(
                "beelot.seats.taken_back",
                "Seats a player took back from a bot",
            )
        })
        .add(1, &[KeyValue::new("beelot.table.kind", kind_label(kind))]);
}

/// Every human seat of a match in play went to a bot.
pub fn match_abandoned(kind: TableKind) {
    static COUNTER: OnceLock<Counter<u64>> = OnceLock::new();
    seat_counts().abandoned.fetch_add(1, Ordering::Relaxed);
    COUNTER
        .get_or_init(|| {
            matches_counter(
                "beelot.matches.abandoned",
                "Matches in play whose every human seat went to a bot after a disconnection",
            )
        })
        .add(1, &[KeyValue::new("beelot.table.kind", kind_label(kind))]);
}

/// A match was dealt at a table of `kind`.
pub fn match_started(kind: TableKind) {
    seat_counts().started.fetch_add(1, Ordering::Relaxed);
    static COUNTER: OnceLock<Counter<u64>> = OnceLock::new();
    COUNTER
        .get_or_init(|| matches_counter("beelot.matches.started", "Matches begun"))
        .add(1, &[KeyValue::new("beelot.table.kind", kind_label(kind))]);
}

/// A match reached its target at a table of `kind`.
pub fn match_completed(kind: TableKind) {
    static COUNTER: OnceLock<Counter<u64>> = OnceLock::new();
    COUNTER
        .get_or_init(|| {
            matches_counter("beelot.matches.completed", "Matches played to their target")
        })
        .add(1, &[KeyValue::new("beelot.table.kind", kind_label(kind))]);
}

/// A table's save was refused because the queue of the writer was full (US-172).
pub fn save_queue_full() {
    static COUNTER: OnceLock<Counter<u64>> = OnceLock::new();
    COUNTER
        .get_or_init(|| {
            matches_counter(
                "beelot.tables.saves_refused",
                "Table saves refused by a full queue",
            )
        })
        .add(1, &[]);
}

/// Records how long each request took, with its route template, method and status. It never reads the body.
pub async fn track(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = request.method().as_str().to_owned();
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(|path| path.as_str().to_owned());
    let response = next.run(request).await;
    request_duration().record(
        started.elapsed().as_secs_f64(),
        &request_attributes(&method, route.as_deref(), response.status().as_u16()),
    );
    response
}

/// Registers the gauges that read the server's state each time the metrics are exported, and the task that asks the
/// database whether it answers. The task stops with `cancel`.
pub fn observe(
    registry: Arc<TableRegistry>,
    pool: sqlx::MySqlPool,
    cancel: CancellationToken,
) -> tokio::task::JoinHandle<()> {
    let meter = meter();
    let tables = registry.clone();
    let _ = meter
        .u64_observable_gauge("beelot.tables.open")
        .with_description("Open tables, by kind")
        .with_callback(move |observer| {
            for (kind, count) in tables.kind_counts() {
                observer.observe(
                    u64::try_from(count).unwrap_or(u64::MAX),
                    &[KeyValue::new("beelot.table.kind", kind_label(kind))],
                );
            }
        })
        .build();
    let players = registry;
    let _ = meter
        .u64_observable_gauge("beelot.players.connected")
        .with_description("Human players with an open event stream at their seat")
        .with_callback(move |observer| {
            observer.observe(
                u64::try_from(players.connected_players()).unwrap_or(u64::MAX),
                &[],
            );
        })
        .build();
    // The export callback cannot wait on the database, so a task keeps the last answer.
    let up = Arc::new(AtomicBool::new(true));
    let read = up.clone();
    let _ = meter
        .u64_observable_gauge("beelot.database.up")
        .with_description("1 when the database answers, 0 when it does not")
        .with_callback(move |observer| {
            observer.observe(u64::from(read.load(Ordering::Relaxed)), &[]);
        })
        .build();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(DATABASE_CHECK_EVERY);
        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                _ = tick.tick() => up.store(database_reachable(&pool).await, Ordering::Relaxed),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request as HttpRequest, StatusCode};
    use axum::middleware::from_fn;
    use axum::routing::get;
    use tower::ServiceExt;

    use super::*;

    fn value<'a>(attributes: &'a [KeyValue], key: &str) -> Option<&'a opentelemetry::Value> {
        attributes
            .iter()
            .find(|attribute| attribute.key.as_str() == key)
            .map(|attribute| &attribute.value)
    }

    #[test]
    fn only_the_standard_methods_are_named() {
        assert_eq!(method_label("GET"), "GET");
        assert_eq!(method_label("PATCH"), "PATCH");
        assert_eq!(method_label("BREW"), "_OTHER");
        assert_eq!(method_label("get"), "_OTHER");
    }

    #[test]
    fn the_table_kinds_are_three_words() {
        assert_eq!(kind_label(TableKind::Local), "local");
        assert_eq!(kind_label(TableKind::Private), "private");
        assert_eq!(kind_label(TableKind::Public), "public");
    }

    #[test]
    fn a_request_has_a_route_a_method_and_a_status_and_nothing_else() {
        let attributes = request_attributes("POST", Some("/api/tables/{id}/bid"), 409);
        assert_eq!(attributes.len(), 3);
        assert_eq!(
            value(&attributes, "http.route").map(ToString::to_string),
            Some("/api/tables/{id}/bid".to_owned())
        );
        assert_eq!(
            value(&attributes, "http.response.status_code").map(ToString::to_string),
            Some("409".to_owned())
        );
        let unmatched = request_attributes("GET", None, 404);
        assert_eq!(
            value(&unmatched, "http.route").map(ToString::to_string),
            Some(UNMATCHED.to_owned())
        );
    }

    /// The route the middleware sees for each request, to prove two identifiers give one route.
    async fn seen_routes(paths: &[&str]) -> Vec<Option<String>> {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let record = seen.clone();
        let app = Router::new()
            .route("/api/tables/{id}", get(|| async { "table" }))
            .layer(from_fn(move |request: Request, next: Next| {
                let record = record.clone();
                async move {
                    record.lock().unwrap().push(
                        request
                            .extensions()
                            .get::<MatchedPath>()
                            .map(|path| path.as_str().to_owned()),
                    );
                    next.run(request).await
                }
            }));
        for path in paths {
            let response = app
                .clone()
                .oneshot(HttpRequest::get(*path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert!(
                response.status() == StatusCode::OK || response.status() == StatusCode::NOT_FOUND
            );
        }
        seen.lock().unwrap().clone()
    }

    #[tokio::test]
    async fn two_tables_are_one_route() {
        let routes = seen_routes(&["/api/tables/7f3a", "/api/tables/c91b"]).await;
        assert_eq!(
            routes,
            vec![Some("/api/tables/{id}".to_owned()); 2],
            "the route is the template, not the path"
        );
    }

    #[tokio::test]
    async fn the_tracking_middleware_leaves_the_response_alone() {
        let app = Router::new()
            .route(
                "/api/tables/{id}",
                get(|| async { (StatusCode::CONFLICT, "no") }),
            )
            .layer(from_fn(track));
        let response = app
            .oneshot(
                HttpRequest::get("/api/tables/1")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::CONFLICT);
    }
}

/// Counts the matches of the tables in the metrics.
#[derive(Debug, Clone, Copy, Default)]
pub struct MatchMetrics;

impl beelot_table::Observer for MatchMetrics {
    fn match_started(&self, kind: TableKind) {
        match_started(kind);
    }

    fn match_completed(&self, kind: TableKind) {
        match_completed(kind);
    }

    fn seat_reconnected(&self, kind: TableKind, away: Duration) {
        seat_reconnected(kind, away);
    }

    fn seat_taken_over(&self, kind: TableKind) {
        seat_taken_over(kind);
    }

    fn seat_taken_back(&self, kind: TableKind) {
        seat_taken_back(kind);
    }

    fn match_abandoned(&self, kind: TableKind) {
        match_abandoned(kind);
    }
}

#[cfg(test)]
mod reconnection_tests {
    use super::*;

    #[test]
    fn the_share_of_abandoned_matches_waits_for_a_match() {
        let none = ReconnectionReport {
            reconnections: 0,
            mean_reconnect: Duration::ZERO,
            taken_over: 0,
            taken_back: 0,
            matches_started: 0,
            matches_abandoned: 0,
        };
        assert_eq!(none.abandoned_percent(), None);
        let some = ReconnectionReport {
            matches_started: 8,
            matches_abandoned: 2,
            ..none
        };
        assert_eq!(some.abandoned_percent(), Some(25.0));
    }
}
