//! The server's logs (US-154), metrics (US-155) and traces (US-156), sent to an OpenTelemetry collector over OTLP.
//!
//! The export is off unless an OTLP endpoint is set in the standard `OpenTelemetry` variables. A log record holds the
//! time, the severity, the target (as the instrumentation scope) and the `message` of an event of Beelot's own crates,
//! and nothing else: the other fields of an event may hold names, tokens or addresses, so they are never read. The
//! records leave on the SDK's own thread, through a bounded queue, so a collector that does not answer never slows a
//! match.

use std::time::{Duration, SystemTime};

use anyhow::Context as _;
use opentelemetry::logs::{AnyValue, LogRecord as _, Logger as _, LoggerProvider as _, Severity};
use opentelemetry::trace::{
    SpanId, TraceContextExt as _, TraceFlags, TraceId, TracerProvider as _,
};
use opentelemetry::{Context, KeyValue};
use opentelemetry_otlp::{LogExporter, MetricExporter, SpanExporter};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::{SdkLogger, SdkLoggerProvider};
use opentelemetry_sdk::metrics::{PeriodicReader, SdkMeterProvider};
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context as LayerContext;

use crate::logs::{Detail, DetailVisitor, MAX_CHARS};
use crate::routes::version::VERSION;

/// What is exported: each signal has its own endpoint and protocol variables, then the shared ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    Logs,
    Metrics,
    Traces,
}

impl Signal {
    fn endpoint_variables(self) -> [&'static str; 2] {
        match self {
            Self::Logs => [
                "OTEL_EXPORTER_OTLP_LOGS_ENDPOINT",
                "OTEL_EXPORTER_OTLP_ENDPOINT",
            ],
            Self::Metrics => [
                "OTEL_EXPORTER_OTLP_METRICS_ENDPOINT",
                "OTEL_EXPORTER_OTLP_ENDPOINT",
            ],
            Self::Traces => [
                "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT",
                "OTEL_EXPORTER_OTLP_ENDPOINT",
            ],
        }
    }

    fn protocol_variables(self) -> [&'static str; 2] {
        match self {
            Self::Logs => [
                "OTEL_EXPORTER_OTLP_LOGS_PROTOCOL",
                "OTEL_EXPORTER_OTLP_PROTOCOL",
            ],
            Self::Metrics => [
                "OTEL_EXPORTER_OTLP_METRICS_PROTOCOL",
                "OTEL_EXPORTER_OTLP_PROTOCOL",
            ],
            Self::Traces => [
                "OTEL_EXPORTER_OTLP_TRACES_PROTOCOL",
                "OTEL_EXPORTER_OTLP_PROTOCOL",
            ],
        }
    }
}
/// The name the records carry when `OTEL_SERVICE_NAME` is not set.
const DEFAULT_SERVICE_NAME: &str = "beelot";
/// How long the pending records get at shutdown.
const FLUSH_TIMEOUT: Duration = Duration::from_secs(5);

fn value(lookup: &impl Fn(&str) -> Option<String>, name: &str) -> Option<String> {
    lookup(name)
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn first(
    lookup: &impl Fn(&str) -> Option<String>,
    names: &[&'static str],
) -> Option<(&'static str, String)> {
    names
        .iter()
        .find_map(|name| value(lookup, name).map(|value| (*name, value)))
}

/// Whether `signal` is exported, from the standard variables read through `lookup`. An endpoint that is not an http or
/// https address, or a protocol other than `http/protobuf`, is refused with the name of the variable.
pub fn export_enabled(
    signal: Signal,
    lookup: impl Fn(&str) -> Option<String>,
) -> Result<bool, String> {
    if value(&lookup, "OTEL_SDK_DISABLED").is_some_and(|value| value.eq_ignore_ascii_case("true")) {
        return Ok(false);
    }
    let Some((name, endpoint)) = first(&lookup, &signal.endpoint_variables()) else {
        return Ok(false);
    };
    match url::Url::parse(&endpoint) {
        Ok(url) if matches!(url.scheme(), "http" | "https") && url.host_str().is_some() => {}
        _ => return Err(format!("{name} must be an http or https address")),
    }
    if let Some((name, protocol)) = first(&lookup, &signal.protocol_variables())
        && protocol != "http/protobuf"
    {
        return Err(format!(
            "{name} must be http/protobuf, the only protocol Beelot exports with"
        ));
    }
    Ok(true)
}

/// One log record, as it leaves the layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub at: SystemTime,
    pub level: Level,
    pub target: String,
    pub body: String,
    /// The allow-listed fields of the event (US-288): an error's kind, a status, a count or a duration.
    pub details: Vec<(&'static str, Detail)>,
    /// The trace identifier, the span identifier and the flags of the span the event was written in, if any (US-156).
    pub trace: Option<([u8; 16], [u8; 8], u8)>,
}

/// Where the records go.
pub trait Sink: Send + Sync + 'static {
    fn emit(&self, record: Record);
}

/// The `tracing` layer that hands the events of Beelot's crates to a [`Sink`].
pub struct LogsLayer<K>(K);

impl<K: Sink> LogsLayer<K> {
    pub fn new(sink: K) -> Self {
        Self(sink)
    }
}

impl<S: Subscriber, K: Sink> Layer<S> for LogsLayer<K> {
    fn on_event(&self, event: &Event<'_>, _context: LayerContext<'_, S>) {
        let metadata = event.metadata();
        if !metadata.target().starts_with("beelot") {
            return;
        }
        let mut visitor = DetailVisitor::default();
        event.record(&mut visitor);
        if let Some(message) = visitor.message {
            // The span the event was written in, so a log line leads to its trace and back (US-156).
            let context = Context::current();
            let span = context.span();
            let span_context = span.span_context();
            let trace = span_context.is_valid().then(|| {
                (
                    span_context.trace_id().to_bytes(),
                    span_context.span_id().to_bytes(),
                    span_context.trace_flags().to_u8(),
                )
            });
            self.0.emit(Record {
                at: SystemTime::now(),
                level: *metadata.level(),
                target: metadata.target().to_owned(),
                body: message.chars().take(MAX_CHARS).collect(),
                details: visitor.details,
                trace,
            });
        }
    }
}

/// The OpenTelemetry severity of a `tracing` level.
pub fn severity(level: Level) -> (Severity, &'static str) {
    match level {
        Level::TRACE => (Severity::Trace, "TRACE"),
        Level::DEBUG => (Severity::Debug, "DEBUG"),
        Level::INFO => (Severity::Info, "INFO"),
        Level::WARN => (Severity::Warn, "WARN"),
        Level::ERROR => (Severity::Error, "ERROR"),
    }
}

/// The sink that emits OpenTelemetry log records.
pub struct OtelSink(SdkLogger);

impl Sink for OtelSink {
    fn emit(&self, record: Record) {
        let (number, text) = severity(record.level);
        let mut log = self.0.create_log_record();
        log.set_timestamp(record.at);
        log.set_observed_timestamp(record.at);
        log.set_severity_number(number);
        log.set_severity_text(text);
        log.set_target(record.target);
        log.set_body(AnyValue::from(record.body));
        for (name, detail) in record.details {
            match detail {
                Detail::Number(number) => log.add_attribute(name, AnyValue::Int(number)),
                Detail::Text(text) => log.add_attribute(name, AnyValue::from(text)),
            }
        }
        if let Some((trace_id, span_id, flags)) = record.trace {
            log.set_trace_context(
                TraceId::from_bytes(trace_id),
                SpanId::from_bytes(span_id),
                Some(TraceFlags::new(flags)),
            );
        }
        self.0.emit(log);
    }
}

/// The running export: [`Telemetry::shutdown`] sends what is pending.
pub struct Telemetry {
    logs: Option<SdkLoggerProvider>,
    metrics: Option<SdkMeterProvider>,
    traces: Option<SdkTracerProvider>,
    /// The provider of the web client's spans, `beelot-web` (US-158).
    web: Option<SdkTracerProvider>,
}

impl Telemetry {
    /// Whether the metrics are exported: when they are not, nothing needs to observe the server's state.
    pub fn metrics_exported(&self) -> bool {
        self.metrics.is_some()
    }

    /// Whether the logs, the metrics and the spans are exported, in that order (US-289).
    pub fn exported(&self) -> [bool; 3] {
        [
            self.logs.is_some(),
            self.metrics.is_some(),
            self.traces.is_some(),
        ]
    }

    /// Sends the pending records, metrics and spans, for at most five seconds each. It blocks: call it off the async
    /// threads.
    pub fn shutdown(&self) {
        if let Some(logs) = &self.logs
            && let Err(error) = logs.shutdown_with_timeout(FLUSH_TIMEOUT)
        {
            tracing::warn!("the last logs could not be sent: {error}");
        }
        if let Some(metrics) = &self.metrics
            && let Err(error) = metrics.shutdown_with_timeout(FLUSH_TIMEOUT)
        {
            tracing::warn!("the last metrics could not be sent: {error}");
        }
        if let Some(traces) = &self.traces
            && let Err(error) = traces.shutdown_with_timeout(FLUSH_TIMEOUT)
        {
            tracing::warn!("the last spans could not be sent: {error}");
        }
        if let Some(web) = &self.web
            && let Err(error) = web.shutdown_with_timeout(FLUSH_TIMEOUT)
        {
            tracing::warn!("the last spans of the browser could not be sent: {error}");
        }
    }
}

/// What [`start`] gives: the handle that stops the export, and the layer that feeds the logs when they are exported.
pub struct Started {
    pub telemetry: Telemetry,
    pub logs: Option<LogsLayer<OtelSink>>,
}

/// Which signals the variables ask for.
#[derive(Debug, Clone, Copy)]
struct Wanted {
    logs: bool,
    metrics: bool,
    traces: bool,
    web: bool,
}

/// Starts the export of each signal the standard variables ask for. `None` when they ask for none, and an error naming
/// the variable when one is wrong. The metrics and tracer providers are installed as the global ones, so the instruments
/// of [`crate::metrics`] and the spans of [`crate::traces`] reach them without being passed around.
pub fn start() -> anyhow::Result<Option<Started>> {
    let lookup = |name: &str| std::env::var(name).ok();
    let wanted = Wanted {
        logs: export_enabled(Signal::Logs, lookup).map_err(anyhow::Error::msg)?,
        metrics: export_enabled(Signal::Metrics, lookup).map_err(anyhow::Error::msg)?,
        traces: export_enabled(Signal::Traces, lookup).map_err(anyhow::Error::msg)?,
        web: false,
    };
    let wanted = Wanted {
        web: wanted.traces && crate::browser_traces::requested(lookup),
        ..wanted
    };
    if !wanted.logs && !wanted.metrics && !wanted.traces {
        return Ok(None);
    }
    // The blocking HTTP client of an exporter cannot be built on an async runtime thread, so they are built on their own.
    let (logs, metrics, traces, web) = std::thread::spawn(move || build_providers(wanted))
        .join()
        .map_err(|_| anyhow::anyhow!("the OpenTelemetry exporters could not be built"))??;
    if let Some(metrics) = &metrics {
        opentelemetry::global::set_meter_provider(metrics.clone());
    }
    if let Some(traces) = &traces {
        opentelemetry::global::set_text_map_propagator(TraceContextPropagator::new());
        opentelemetry::global::set_tracer_provider(traces.clone());
        crate::traces::enable();
    }
    if let Some(web) = &web {
        crate::browser_traces::install(web.tracer("beelot-web"));
    }
    let layer = logs
        .as_ref()
        .map(|provider| LogsLayer::new(OtelSink(provider.logger("beelot"))));
    Ok(Some(Started {
        telemetry: Telemetry {
            logs,
            metrics,
            traces,
            web,
        },
        logs: layer,
    }))
}

fn resource() -> Resource {
    let mut resource = Resource::builder().with_attributes([
        KeyValue::new("service.version", VERSION),
        KeyValue::new("service.instance.id", uuid::Uuid::new_v4().to_string()),
    ]);
    if std::env::var_os("OTEL_SERVICE_NAME").is_none() {
        resource = resource.with_service_name(DEFAULT_SERVICE_NAME);
    }
    resource.build()
}

type Providers = (
    Option<SdkLoggerProvider>,
    Option<SdkMeterProvider>,
    Option<SdkTracerProvider>,
    Option<SdkTracerProvider>,
);

fn build_providers(wanted: Wanted) -> anyhow::Result<Providers> {
    // The endpoint, the headers, the timeout, the export interval and the sampler come from the standard variables,
    // which the exporters and the SDK read themselves.
    let resource = resource();
    let logs = if wanted.logs {
        let exporter = LogExporter::builder().with_http().build().context(
            "cannot set up the OpenTelemetry log exporter (see the OTEL_EXPORTER_OTLP_* variables)",
        )?;
        Some(
            SdkLoggerProvider::builder()
                .with_resource(resource.clone())
                .with_batch_exporter(exporter)
                .build(),
        )
    } else {
        None
    };
    let metrics = if wanted.metrics {
        let exporter = MetricExporter::builder().with_http().build().context(
            "cannot set up the OpenTelemetry metric exporter (see the OTEL_EXPORTER_OTLP_* variables)",
        )?;
        Some(
            SdkMeterProvider::builder()
                .with_resource(resource.clone())
                .with_reader(PeriodicReader::builder(exporter).build())
                .build(),
        )
    } else {
        None
    };
    let traces = if wanted.traces {
        let exporter = SpanExporter::builder().with_http().build().context(
            "cannot set up the OpenTelemetry span exporter (see the OTEL_EXPORTER_OTLP_* variables)",
        )?;
        Some(
            SdkTracerProvider::builder()
                .with_resource(resource)
                .with_batch_exporter(exporter)
                .build(),
        )
    } else {
        None
    };
    let web = if wanted.web {
        let exporter = SpanExporter::builder().with_http().build().context(
            "cannot set up the OpenTelemetry span exporter of the browser's spans (see the OTEL_EXPORTER_OTLP_* variables)",
        )?;
        let resource = Resource::builder()
            .with_service_name("beelot-web")
            .with_attributes([KeyValue::new("service.version", VERSION)])
            .build();
        Some(
            SdkTracerProvider::builder()
                .with_resource(resource)
                .with_id_generator(crate::browser_traces::ClientIds::default())
                .with_batch_exporter(exporter)
                .build(),
        )
    } else {
        None
    };
    Ok((logs, metrics, traces, web))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use tracing_subscriber::layer::SubscriberExt;

    use super::*;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        move |name| map.get(name).cloned()
    }

    #[test]
    fn nothing_is_exported_without_an_endpoint() {
        assert_eq!(export_enabled(Signal::Logs, env(&[])), Ok(false));
        assert_eq!(
            export_enabled(Signal::Logs, env(&[("OTEL_EXPORTER_OTLP_ENDPOINT", "  ")])),
            Ok(false)
        );
    }

    #[test]
    fn an_endpoint_turns_the_export_on_and_the_sdk_switch_turns_it_off() {
        let endpoint = ("OTEL_EXPORTER_OTLP_ENDPOINT", "http://collector:4318");
        assert_eq!(export_enabled(Signal::Logs, env(&[endpoint])), Ok(true));
        assert_eq!(
            export_enabled(
                Signal::Logs,
                env(&[(
                    "OTEL_EXPORTER_OTLP_LOGS_ENDPOINT",
                    "https://logs.example.org/v1/logs"
                )])
            ),
            Ok(true)
        );
        assert_eq!(
            export_enabled(
                Signal::Logs,
                env(&[endpoint, ("OTEL_SDK_DISABLED", "TRUE")])
            ),
            Ok(false)
        );
    }

    #[test]
    fn a_bad_endpoint_is_refused_by_name() {
        let error = export_enabled(
            Signal::Logs,
            env(&[("OTEL_EXPORTER_OTLP_ENDPOINT", "collector")]),
        )
        .unwrap_err();
        assert!(error.starts_with("OTEL_EXPORTER_OTLP_ENDPOINT "), "{error}");
        let error = export_enabled(
            Signal::Logs,
            env(&[
                ("OTEL_EXPORTER_OTLP_ENDPOINT", "http://collector:4318"),
                ("OTEL_EXPORTER_OTLP_LOGS_ENDPOINT", "ftp://collector"),
            ]),
        )
        .unwrap_err();
        assert!(
            error.starts_with("OTEL_EXPORTER_OTLP_LOGS_ENDPOINT "),
            "{error}"
        );
    }

    #[test]
    fn only_the_http_protobuf_protocol_is_accepted() {
        let endpoint = ("OTEL_EXPORTER_OTLP_ENDPOINT", "http://collector:4318");
        assert_eq!(
            export_enabled(
                Signal::Logs,
                env(&[endpoint, ("OTEL_EXPORTER_OTLP_PROTOCOL", "http/protobuf")])
            ),
            Ok(true)
        );
        let error = export_enabled(
            Signal::Logs,
            env(&[endpoint, ("OTEL_EXPORTER_OTLP_PROTOCOL", "grpc")]),
        )
        .unwrap_err();
        assert!(error.starts_with("OTEL_EXPORTER_OTLP_PROTOCOL "), "{error}");
    }

    #[test]
    fn the_metrics_have_their_own_endpoint_and_the_sdk_switch_covers_both() {
        let logs_only = (
            "OTEL_EXPORTER_OTLP_LOGS_ENDPOINT",
            "http://collector:4318/v1/logs",
        );
        assert_eq!(export_enabled(Signal::Logs, env(&[logs_only])), Ok(true));
        assert_eq!(
            export_enabled(Signal::Metrics, env(&[logs_only])),
            Ok(false)
        );
        let metrics_only = (
            "OTEL_EXPORTER_OTLP_METRICS_ENDPOINT",
            "http://collector:4318/v1/metrics",
        );
        assert_eq!(
            export_enabled(Signal::Metrics, env(&[metrics_only])),
            Ok(true)
        );
        assert_eq!(
            export_enabled(Signal::Logs, env(&[metrics_only])),
            Ok(false)
        );
        let both = [
            ("OTEL_EXPORTER_OTLP_ENDPOINT", "http://collector:4318"),
            ("OTEL_SDK_DISABLED", "true"),
        ];
        assert_eq!(export_enabled(Signal::Metrics, env(&both)), Ok(false));
        let error = export_enabled(
            Signal::Metrics,
            env(&[("OTEL_EXPORTER_OTLP_METRICS_ENDPOINT", "nope")]),
        )
        .unwrap_err();
        assert!(
            error.starts_with("OTEL_EXPORTER_OTLP_METRICS_ENDPOINT "),
            "{error}"
        );
    }

    #[test]
    fn the_traces_have_their_own_endpoint_too() {
        let traces_only = (
            "OTEL_EXPORTER_OTLP_TRACES_ENDPOINT",
            "http://collector:4318/v1/traces",
        );
        assert_eq!(
            export_enabled(Signal::Traces, env(&[traces_only])),
            Ok(true)
        );
        assert_eq!(export_enabled(Signal::Logs, env(&[traces_only])), Ok(false));
        let error = export_enabled(
            Signal::Traces,
            env(&[("OTEL_EXPORTER_OTLP_TRACES_PROTOCOL", "grpc"), traces_only]),
        )
        .unwrap_err();
        assert!(
            error.starts_with("OTEL_EXPORTER_OTLP_TRACES_PROTOCOL "),
            "{error}"
        );
    }

    #[test]
    fn levels_map_to_severities() {
        assert_eq!(severity(Level::WARN), (Severity::Warn, "WARN"));
        assert_eq!(severity(Level::ERROR).0, Severity::Error);
        assert_eq!(severity(Level::INFO).1, "INFO");
    }

    #[derive(Clone, Default)]
    struct Records(Arc<Mutex<Vec<Record>>>);

    impl Sink for Records {
        fn emit(&self, record: Record) {
            self.0.lock().unwrap().push(record);
        }
    }

    fn capture(emit: impl FnOnce()) -> Vec<Record> {
        let records = Records::default();
        let subscriber = tracing_subscriber::registry().with(LogsLayer::new(records.clone()));
        tracing::subscriber::with_default(subscriber, emit);
        records.0.lock().unwrap().clone()
    }

    #[test]
    fn a_warning_of_beelot_is_exported_with_its_severity_target_and_message() {
        let records =
            capture(|| tracing::warn!(target: "beelot_server::history", "could not record"));
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].level, Level::WARN);
        assert_eq!(records[0].target, "beelot_server::history");
        assert_eq!(records[0].body, "could not record");
    }

    #[test]
    fn the_other_fields_of_an_event_are_never_exported() {
        let records = capture(|| {
            tracing::error!(target: "beelot_server::test", player = "Alice", token = "secret-token", "a fixed message");
        });
        assert_eq!(records.len(), 1);
        let text = format!("{:?}", records[0]);
        assert!(
            !text.contains("Alice") && !text.contains("secret-token"),
            "{text}"
        );
        assert_eq!(records[0].body, "a fixed message");
    }

    #[test]
    fn only_the_allow_listed_fields_are_exported() {
        let records = capture(|| {
            tracing::warn!(
                target: "beelot_server::test",
                name = "Alice",
                token = "secret-token",
                player_id = 987_654_321_i64,
                "error.type" = "Alice",
                "beelot.count" = "secret-token",
                "beelot.duration_ms" = 1.5_f64,
                "http.response.status_code" = 404_u16,
                "beelot.count" = 3_u64,
                "a fixed message"
            );
        });
        assert_eq!(records.len(), 1);
        assert_eq!(
            records[0].details,
            [
                ("http.response.status_code", Detail::Number(404)),
                ("beelot.count", Detail::Number(3)),
            ]
        );
        let text = format!("{:?}", records[0]);
        assert!(
            !text.contains("Alice")
                && !text.contains("secret-token")
                && !text.contains("987654321"),
            "{text}"
        );
    }

    #[test]
    fn a_failed_database_call_is_logged_with_its_kind_and_status_not_its_message() {
        use axum::response::IntoResponse;

        let records = capture(|| {
            let _ = crate::error::AppError::from(sqlx::Error::RowNotFound).into_response();
        });
        assert_eq!(records.len(), 1);
        assert!(
            records[0].body.starts_with("request failed, support code "),
            "{}",
            records[0].body
        );
        assert_eq!(
            records[0].details,
            [
                ("error.type", Detail::Text("database")),
                ("http.response.status_code", Detail::Number(500)),
            ]
        );
        assert!(!format!("{:?}", records[0]).contains("no rows"));
    }

    #[test]
    fn the_events_of_other_crates_are_not_exported() {
        let records = capture(|| {
            tracing::error!(target: "sqlx::query", "slow query");
            tracing::warn!(target: "opentelemetry_sdk", "export failed");
        });
        assert!(records.is_empty());
    }

    #[test]
    fn an_event_carries_the_trace_and_span_of_the_context_it_was_written_in() {
        use opentelemetry::trace::{SpanContext, TraceState};

        let trace_id = TraceId::from_bytes([7; 16]);
        let span_id = SpanId::from_bytes([9; 8]);
        let context = Context::new().with_remote_span_context(SpanContext::new(
            trace_id,
            span_id,
            TraceFlags::SAMPLED,
            true,
            TraceState::default(),
        ));
        let inside = {
            let _guard = context.attach();
            capture(|| tracing::warn!(target: "beelot_server", "inside a request"))
        };
        assert_eq!(
            inside[0].trace,
            Some(([7; 16], [9; 8], TraceFlags::SAMPLED.to_u8()))
        );
        let outside = capture(|| tracing::warn!(target: "beelot_server", "outside any request"));
        assert_eq!(outside[0].trace, None);
    }

    #[test]
    fn a_long_message_is_cut() {
        let records =
            capture(|| tracing::info!(target: "beelot_server", "{}", "é".repeat(MAX_CHARS + 50)));
        assert_eq!(records[0].body.chars().count(), MAX_CHARS);
    }
}
