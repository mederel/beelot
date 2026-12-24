//! The errors a request can end with, and the JSON body each one answers:
//! `{"error": code, "message": english, "code": message code, "params": {...}}`.
//!
//! `error` says what failed and several messages may share it; `code` and `params` name the text the frontend shows in
//! the player's language. The English `message` stays for one release, for pages loaded before the deploy.

use axum::Json;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use beelot_table::messages::{self as msg, Message};
use opentelemetry::trace::TraceContextExt as _;
use opentelemetry_sdk::trace::{IdGenerator as _, RandomIdGenerator};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    /// A server setting the operator has not set: answered as a 404, but the server is at fault, so the request's span is
    /// marked as failed (US-287). `setting` names the setting, never its value.
    #[error("misconfigured: {setting}")]
    Misconfigured { setting: &'static str },
    /// A body or a parameter that cannot be read.
    #[error("bad request")]
    BadRequest,
    #[error("{message}")]
    Conflict {
        code: &'static str,
        message: Message,
    },
    /// A bad player token, a failed passkey, or a guest where an account is needed.
    #[error("{message}")]
    Unauthorized {
        code: &'static str,
        message: Message,
    },
    /// A missing CSRF token (`reason` is `None`), or a refusal the frontend acts on through its reason.
    #[error("forbidden")]
    Forbidden { reason: Option<&'static str> },
    #[error("payload too large")]
    PayloadTooLarge,
    #[error("rate limited")]
    RateLimited { retry_after_secs: u64 },
    #[error("capacity exceeded")]
    CapacityExceeded,
    /// Every solve the server allows at once is running (US-173): the hint and the analysis are tried again shortly.
    #[error("solvers busy")]
    SolverBusy,
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl From<beelot_table::Refusal> for AppError {
    fn from(refusal: beelot_table::Refusal) -> Self {
        use beelot_table::Refusal;
        match refusal {
            Refusal::NotFound => AppError::NotFound,
            Refusal::NotSeated => AppError::table_unauthorized(),
            Refusal::Conflict { code, message } => AppError::Conflict { code, message },
            Refusal::Internal(message) => AppError::Internal(anyhow::anyhow!(message)),
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        AppError::Internal(error.into())
    }
}

impl AppError {
    /// A conflict carrying its message.
    pub fn conflict(code: &'static str, message: Message) -> Self {
        AppError::Conflict { code, message }
    }

    /// A refusal for a guest where an account is needed.
    pub fn sign_in_required(message: Message) -> Self {
        AppError::Unauthorized {
            code: "sign-in-required",
            message,
        }
    }

    /// A missing or bad player token.
    pub fn table_unauthorized() -> Self {
        AppError::Unauthorized {
            code: "unauthorized",
            message: msg::TABLE_UNAUTHORIZED,
        }
    }

    pub fn status(&self) -> StatusCode {
        match self {
            AppError::NotFound | AppError::Misconfigured { .. } => StatusCode::NOT_FOUND,
            AppError::BadRequest => StatusCode::BAD_REQUEST,
            AppError::Conflict { .. } => StatusCode::CONFLICT,
            AppError::Unauthorized { .. } => StatusCode::UNAUTHORIZED,
            AppError::Forbidden { .. } => StatusCode::FORBIDDEN,
            AppError::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            AppError::RateLimited { .. } => StatusCode::TOO_MANY_REQUESTS,
            AppError::CapacityExceeded | AppError::SolverBusy => StatusCode::SERVICE_UNAVAILABLE,
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

/// The kind of an internal error, as the logs name it (US-288, US-290): a database failure, or any other.
pub fn error_kind(error: &anyhow::Error) -> &'static str {
    if error.downcast_ref::<sqlx::Error>().is_some() {
        "database"
    } else {
        "internal"
    }
}

/// Set on the response to an invitation code that names no table, so the rate limit can count the guess.
#[derive(Debug, Clone, Copy)]
pub struct InvalidCode;

/// Set on the response of a server fault answered with a client status (a misconfiguration): the request's span is marked
/// as failed with this description (US-287). The description never carries the error's text.
#[derive(Debug, Clone, Copy)]
pub struct SpanFailure(pub &'static str);

fn body(code: &str, message: &Message) -> serde_json::Value {
    json!({ "error": code, "message": message.english(), "code": message.code, "params": message.params })
}

/// The support code of a server fault (US-292): the first eight characters of the request's trace identifier, so the code
/// links to the request's span and to the log lines that carry the same trace. Without a trace (the spans are not exported)
/// it is random. It holds nothing about the request.
pub fn support_code() -> String {
    let context = opentelemetry::Context::current();
    let span_context = context.span().span_context().clone();
    let trace_id = if span_context.is_valid() {
        span_context.trace_id()
    } else {
        RandomIdGenerator::default().new_trace_id()
    };
    trace_id.to_string()[..8].to_owned()
}

/// The body of a server fault, with its support code (US-292).
fn with_support(mut value: serde_json::Value, support: &str) -> serde_json::Value {
    value["support"] = support.into();
    value
}

fn retry_after(mut response: Response, seconds: u64) -> Response {
    response
        .headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
    response
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        // A refusal writes no other log line: so every 4xx is logged here, at info (the default filter keeps it), inside the
        // request's span, which says the route. A misconfiguration logs its own warning below instead.
        if status.is_client_error() && !matches!(self, AppError::Misconfigured { .. }) {
            tracing::info!(status = status.as_u16(), "the request was refused");
        }
        match self {
            AppError::NotFound => {
                (status, Json(body("not-found", &msg::NOT_FOUND))).into_response()
            }
            AppError::Misconfigured { setting } => {
                tracing::warn!(setting, "a misconfiguration answered a request with 404");
                let mut response =
                    (status, Json(body("not-found", &msg::NOT_FOUND))).into_response();
                response
                    .extensions_mut()
                    .insert(SpanFailure("misconfigured"));
                response
            }
            AppError::BadRequest => {
                (status, Json(body("bad-request", &msg::BAD_REQUEST))).into_response()
            }
            AppError::Conflict { code, message } => {
                let mut response = (status, Json(body(code, &message))).into_response();
                if code == "invalid-code" {
                    response.extensions_mut().insert(InvalidCode);
                }
                response
            }
            AppError::Unauthorized { code, message } => {
                (status, Json(body(code, &message))).into_response()
            }
            AppError::Forbidden { reason: None } => {
                (status, Json(body("csrf", &msg::FORBIDDEN))).into_response()
            }
            AppError::Forbidden {
                reason: Some(reason),
            } => {
                let message = match reason {
                    "reauthenticate" => msg::REAUTHENTICATE,
                    _ => msg::FORBIDDEN,
                };
                let mut value = body(reason, &message);
                value["reason"] = reason.into();
                (status, Json(value)).into_response()
            }
            AppError::PayloadTooLarge => (
                status,
                Json(body("payload-too-large", &msg::PAYLOAD_TOO_LARGE)),
            )
                .into_response(),
            AppError::RateLimited { retry_after_secs } => retry_after(
                (status, Json(body("rate-limited", &msg::RATE_LIMITED))).into_response(),
                retry_after_secs,
            ),
            AppError::CapacityExceeded => {
                // A saturated server is logged, so an overload shows in OpenObserve (US-287).
                let support = support_code();
                tracing::warn!(
                    status = status.as_u16(),
                    "the server is at capacity, support code {support}"
                );
                retry_after(
                    (
                        status,
                        Json(with_support(
                            body("capacity-exceeded", &msg::BUSY),
                            &support,
                        )),
                    )
                        .into_response(),
                    60,
                )
            }
            AppError::SolverBusy => {
                let support = support_code();
                tracing::warn!(
                    status = status.as_u16(),
                    "every solver is busy, support code {support}"
                );
                retry_after(
                    (
                        status,
                        Json(with_support(
                            body("solver-busy", &msg::SOLVER_BUSY),
                            &support,
                        )),
                    )
                        .into_response(),
                    5,
                )
            }
            AppError::Internal(error) => {
                // The kind and the status are exported (US-288); the error's text stays in the local log only.
                let kind = error_kind(&error);
                // The support code is the one the page shows, so the operator finds the request from it (US-292).
                let support = support_code();
                tracing::warn!(
                    error = %format!("{error:#}"),
                    "error.type" = kind,
                    "http.response.status_code" = status.as_u16(),
                    "request failed, support code {support}"
                );
                (
                    status,
                    Json(with_support(body("internal", &msg::INTERNAL), &support)),
                )
                    .into_response()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_database_failure_is_named_as_such_and_anything_else_as_internal() {
        let database = anyhow::Error::from(sqlx::Error::RowNotFound);
        assert_eq!(error_kind(&database), "database");
        assert_eq!(error_kind(&anyhow::anyhow!("a bug")), "internal");
    }

    use axum::body::to_bytes;

    use super::*;

    async fn parts(error: AppError) -> (StatusCode, Option<String>, serde_json::Value) {
        let response = error.into_response();
        let status = response.status();
        let retry = response
            .headers()
            .get(header::RETRY_AFTER)
            .map(|v| v.to_str().unwrap().to_owned());
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, retry, serde_json::from_slice(&bytes).unwrap())
    }

    /// Records the events of one thread, so a test can read what was logged.
    #[derive(Clone, Default)]
    struct Recorded(std::sync::Arc<std::sync::Mutex<Vec<(tracing::Level, String)>>>);

    impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Recorded {
        fn on_event(
            &self,
            event: &tracing::Event<'_>,
            _context: tracing_subscriber::layer::Context<'_, S>,
        ) {
            struct Fields(String);
            impl tracing::field::Visit for Fields {
                fn record_debug(
                    &mut self,
                    field: &tracing::field::Field,
                    value: &dyn std::fmt::Debug,
                ) {
                    self.0.push_str(&format!("{}={:?} ", field.name(), value));
                }
            }
            let mut fields = Fields(String::new());
            event.record(&mut fields);
            self.0
                .lock()
                .unwrap()
                .push((*event.metadata().level(), fields.0));
        }
    }

    /// A refusal is logged with its status, so an operator sees a 404 that the page shows only as a generic error.
    #[tokio::test]
    async fn a_refused_request_is_logged_with_its_status() {
        use tracing_subscriber::layer::SubscriberExt;

        let recorded = Recorded::default();
        let subscriber = tracing_subscriber::registry().with(recorded.clone());
        let _guard = tracing::subscriber::set_default(subscriber);

        let (status, _, _) = parts(AppError::NotFound).await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let events = recorded.0.lock().unwrap();
        assert!(
            events
                .iter()
                .any(|(level, fields)| *level == tracing::Level::INFO
                    && fields.contains("status=404")),
            "{events:?}"
        );
    }

    /// A table's refusals answer what the table's `AppError`s answered before the rules moved to `beelot-table`.
    #[tokio::test]
    async fn a_tables_refusals_answer_the_same_statuses_codes_and_messages() {
        use beelot_table::Refusal;

        let (status, _, body) =
            parts(Refusal::conflict("seat-taken", msg::SEAT_TAKEN).into()).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(body["error"], "seat-taken");
        assert_eq!(body["message"], "That seat is taken.");
        assert_eq!(body["code"], "seat-taken");
        assert_eq!(body["params"], json!({}));

        let (status, _, body) = parts(Refusal::NotFound.into()).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "not-found");

        let (status, _, body) = parts(Refusal::NotSeated.into()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["message"], msg::TABLE_UNAUTHORIZED.english());

        let (status, _, body) =
            parts(Refusal::Internal("a bot made an illegal move".into()).into()).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(
            !body.to_string().contains("illegal"),
            "an internal error stays opaque"
        );
    }

    #[tokio::test]
    async fn each_error_has_its_status_and_body() {
        let (status, _, body) = parts(AppError::conflict(
            "not-your-turn",
            msg::NOT_YOUR_TURN_TO_BID,
        ))
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(
            body,
            json!({"error": "not-your-turn", "message": "It is not your turn to bid.", "code": "not-your-turn-to-bid", "params": {}})
        );

        let (status, _, body) = parts(AppError::table_unauthorized()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(body["message"], msg::TABLE_UNAUTHORIZED.english());

        let (status, _, body) = parts(AppError::Forbidden { reason: None }).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(
            body,
            json!({"error": "csrf", "message": "Forbidden", "code": "forbidden", "params": {}})
        );

        let (_, _, body) = parts(AppError::Forbidden {
            reason: Some("reauthenticate"),
        })
        .await;
        assert_eq!(
            body,
            json!({"error": "reauthenticate", "message": msg::REAUTHENTICATE.english(), "code": "reauthenticate", "params": {}, "reason": "reauthenticate"})
        );

        let (status, retry, body) = parts(AppError::RateLimited {
            retry_after_secs: 12,
        })
        .await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(retry.as_deref(), Some("12"));
        assert_eq!(body["message"], msg::RATE_LIMITED.english());
        assert_eq!(body["code"], "rate-limited");

        let (status, retry, body) = parts(AppError::CapacityExceeded).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(retry.as_deref(), Some("60"));
        assert_eq!(body["message"], msg::BUSY.english());

        let (status, retry, body) = parts(AppError::SolverBusy).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(retry.as_deref(), Some("5"));
        assert_eq!(body["code"], "solver-busy");
        assert_eq!(body["message"], msg::SOLVER_BUSY.english());
    }

    /// A misconfiguration answers as a 404 with the same body, logs a warning naming the setting (never its value), and
    /// marks its span; a plain 404 does neither (US-287).
    #[tokio::test]
    async fn a_misconfiguration_answers_404_logs_its_setting_and_marks_its_span() {
        use tracing_subscriber::layer::SubscriberExt;

        let recorded = Recorded::default();
        let subscriber = tracing_subscriber::registry().with(recorded.clone());
        let _guard = tracing::subscriber::set_default(subscriber);

        let response = AppError::Misconfigured {
            setting: "BEELOT_DAILY_DEAL_SECRET",
        }
        .into_response();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            response.extensions().get::<SpanFailure>().map(|f| f.0),
            Some("misconfigured")
        );
        assert!(
            AppError::NotFound
                .into_response()
                .extensions()
                .get::<SpanFailure>()
                .is_none()
        );

        let (status, _, body) = parts(AppError::Misconfigured {
            setting: "BEELOT_DAILY_DEAL_SECRET",
        })
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(
            body,
            json!({"error": "not-found", "message": msg::NOT_FOUND.english(), "code": msg::NOT_FOUND.code, "params": {}})
        );

        let events = recorded.0.lock().unwrap();
        assert!(
            events
                .iter()
                .any(|(level, fields)| *level == tracing::Level::WARN
                    && fields.contains("BEELOT_DAILY_DEAL_SECRET")),
            "{events:?}"
        );
    }

    #[tokio::test]
    async fn a_saturated_server_logs_a_warning_with_its_status() {
        use tracing_subscriber::layer::SubscriberExt;

        let recorded = Recorded::default();
        let subscriber = tracing_subscriber::registry().with(recorded.clone());
        let _guard = tracing::subscriber::set_default(subscriber);

        let (status, _, _) = parts(AppError::CapacityExceeded).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        let (status, _, _) = parts(AppError::SolverBusy).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);

        let events = recorded.0.lock().unwrap();
        assert!(
            events
                .iter()
                .any(|(level, fields)| *level == tracing::Level::WARN
                    && fields.contains("status=503")),
            "{events:?}"
        );
    }

    #[tokio::test]
    async fn a_server_fault_carries_a_support_code_of_eight_hex_characters() {
        let (status, _, body) = parts(AppError::Internal(anyhow::anyhow!("boom"))).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        let support = body["support"].as_str().expect("a support code");
        assert_eq!(support.len(), 8);
        assert!(support.bytes().all(|b| b.is_ascii_hexdigit()), "{support}");

        // A client fault has none.
        let (_, _, body) = parts(AppError::NotFound).await;
        assert!(body.get("support").is_none());
    }

    #[tokio::test]
    async fn internal_errors_have_an_opaque_body() {
        let (status, _, body) =
            parts(AppError::Internal(anyhow::anyhow!("db password=hunter2"))).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(!body.to_string().contains("hunter2"));
        assert_eq!(body["error"], "internal");
    }
}
