use std::sync::Arc;

use anyhow::Context;
use beelot_server::app::{AppState, router};
use beelot_server::clock::SystemClock;
use beelot_server::config::Config;
use beelot_server::history::HistoryRecorder;
use beelot_server::jobs;
use beelot_server::logs::ErrorLog;
use beelot_server::routes::admin::MIN_TOKEN_CHARS;
use tokio_util::sync::CancellationToken;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = Config::from_env()?;
    // The recent warnings and errors are kept for the operator's status page (US-152), next to the formatted log.
    let errors = ErrorLog::new();
    // The logs go to an OpenTelemetry collector too when the standard OTEL_* variables ask for it (US-154).
    let (telemetry, otel_layer) = match beelot_server::telemetry::start()? {
        Some(started) => (Some(started.telemetry), started.logs),
        None => (None, None),
    };
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer())
        .with(errors.layer())
        .with(otel_layer)
        .init();

    // Without the key there is no daily deal; say so at start-up, since the page only shows a generic error (US-150).
    if config.daily_deal_secret.trim().is_empty() {
        tracing::warn!("BEELOT_DAILY_DEAL_SECRET is not set: there is no daily deal");
    }

    let bind = config.bind;
    // The privacy policy is never published incomplete, and security events need their token key (US-129).
    let problems = beelot_server::privacy::startup_problems(&config);
    if !problems.is_empty() {
        anyhow::bail!(
            "the server does not start with an incomplete privacy configuration (see the README):\n  {}",
            problems.join("\n  ")
        );
    }
    beelot_server::privacy::tokens::init(&config.ip_token_secret);
    // The bots search on fewer samples when more tables search than the cores allow, and each decision is measured (US-242).
    beelot_game::bot::load::set_cores(config.bot_cores);
    beelot_game::bot::load::set_observer(beelot_server::metrics::bot_decision);
    let admin_token = config.admin_token.trim();
    if !admin_token.is_empty() && admin_token.chars().count() < MIN_TOKEN_CHARS {
        anyhow::bail!(
            "BEELOT_ADMIN_TOKEN is too short: use at least {MIN_TOKEN_CHARS} characters (see the README)"
        );
    }
    // A URL that does not parse stops the start here, with the variable's name, before any connection.
    beelot_server::db::options(&config)?;
    let pool = beelot_server::db::connect_with_retry(&config, beelot_server::db::CONNECT_PATIENCE)
        .await
        .context("cannot reach the database: is `docker compose up -d --wait` running?")?;
    let history = Arc::new(HistoryRecorder::new(pool.clone()));
    let state = AppState::new(config, Arc::new(SystemClock))?
        .with_pool(pool)
        .with_sink(history)
        .with_error_log(errors);
    // The tables are saved as they change, and those active in the last two hours come back (US-169).
    // The start-up line says which optional features are on or off, with the versions (US-289). It goes after the
    // database answers and before the listener binds.
    let database_version = beelot_server::db::version(&state.pool)
        .await
        .unwrap_or_else(|error| {
            tracing::warn!(%error, "cannot read the database version");
            "unknown".to_owned()
        });
    let features = beelot_server::startup::Features::new(
        &state.config,
        beelot_server::browser_traces::active(&state.config),
        telemetry
            .as_ref()
            .map_or([false; 3], beelot_server::telemetry::Telemetry::exported),
    );
    tracing::info!(
        "{}",
        features.line(&database_version, beelot_server::routes::version::VERSION)
    );
    let restored = state
        .registry
        .keep_in(Arc::new(beelot_server::db::tables::DbTableStore::new(
            state.pool.clone(),
        )))
        .await;
    if restored > 0 {
        tracing::info!(
            "beelot.count" = restored,
            "restored the tables saved before the restart"
        );
    }
    let cancel = CancellationToken::new();
    let mut background = jobs::spawn_all(state.clone(), cancel.clone());
    // The table music (US-296) is fetched in the background, so the server serves at once; a failure is logged once, and the
    // frontend keeps its loops.
    if let Some(settings) = state.config.music.clone() {
        tokio::spawn(async move {
            match beelot_server::music::ensure(&settings).await {
                Ok(true) => {
                    tracing::info!(dir = %settings.dir.display(), "the table music is installed")
                }
                Ok(false) => tracing::debug!("the table music is already installed"),
                Err(error) => {
                    tracing::warn!(error = %error, "the table music could not be installed; the loops play")
                }
            }
        });
    }
    // The gauges of the metrics (US-155) and the task that asks the database whether it answers: only when exported.
    if telemetry
        .as_ref()
        .is_some_and(beelot_server::telemetry::Telemetry::metrics_exported)
    {
        background.push(beelot_server::metrics::observe(
            state.registry.clone(),
            state.pool.clone(),
            cancel.clone(),
        ));
    }
    let registry = state.registry.clone();
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .with_context(|| format!("cannot listen on {bind}"))?;
    tracing::info!(%bind, "listening");
    axum::serve(
        listener,
        router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    cancel.cancel();
    for job in background {
        job.await.ok();
    }
    // The tables' tasks stop with the server.
    registry.shutdown().await;
    if let Some(telemetry) = telemetry {
        // Sending the pending logs blocks for a moment, so it leaves the async threads.
        tokio::task::spawn_blocking(move || telemetry.shutdown())
            .await
            .ok();
    }
    Ok(())
}

/// Resolves on Ctrl-C or SIGTERM.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.ok();
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
    tracing::info!("shutting down");
}
