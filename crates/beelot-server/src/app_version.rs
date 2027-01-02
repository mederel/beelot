//! The version of the installed apps (US-317): each app sends its version in `X-Beelot-App-Version` with every API
//! request. An app older than `BEELOT_APP_MIN_VERSION` gets `426 Upgrade Required` and no table, so it can show its
//! update screen. The web client sends no such header and is never refused here (ADR-012).

use std::fmt;

use axum::Json;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use crate::app::AppState;

/// The request header that carries the app's version, such as `1.4.0`.
pub const HEADER: &str = "x-beelot-app-version";

/// A release version `major.minor.patch`, compared field by field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    /// Reads `major.minor.patch` with digits only: no prerelease or build suffix, and no missing part.
    pub fn parse(text: &str) -> Option<Version> {
        let mut parts = text.trim().split('.');
        let version = Version {
            major: number(parts.next()?)?,
            minor: number(parts.next()?)?,
            patch: number(parts.next()?)?,
        };
        parts.next().is_none().then_some(version)
    }
}

fn number(part: &str) -> Option<u64> {
    if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Refuses an API request from an app older than the minimum version; other requests pass.
///
/// `/api/version` is always answered, so an old app can read the minimum and show its update screen.
pub async fn gate(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let path = request.uri().path();
    if path == "/api/version" || !path.starts_with("/api/") {
        return next.run(request).await;
    }
    let Some(header_value) = request.headers().get(HEADER) else {
        return next.run(request).await;
    };
    let Some(version) = header_value.to_str().ok().and_then(Version::parse) else {
        return refusal(
            StatusCode::BAD_REQUEST,
            json!({ "error": "bad_app_version" }),
        );
    };
    match state.config.app_min_version {
        Some(minimum) if version < minimum => refusal(
            StatusCode::UPGRADE_REQUIRED,
            json!({ "error": "app_update_required", "minVersion": minimum.to_string() }),
        ),
        _ => next.run(request).await,
    }
}

fn refusal(status: StatusCode, body: serde_json::Value) -> Response {
    let mut response = (status, Json(body)).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_is_three_numbers() {
        assert_eq!(
            Version::parse("1.4.0"),
            Some(Version {
                major: 1,
                minor: 4,
                patch: 0
            })
        );
        assert_eq!(
            Version::parse(" 10.7.1 ").map(|v| v.to_string()),
            Some("10.7.1".into())
        );
        for text in [
            "",
            "1.4",
            "1.4.0.1",
            "1.4.x",
            "1.4.0-beta",
            "v1.4.0",
            "1..0",
            "-1.0.0",
        ] {
            assert_eq!(Version::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn versions_compare_by_number_not_by_text() {
        let older = Version::parse("1.9.0").unwrap();
        let newer = Version::parse("1.10.0").unwrap();
        assert!(older < newer);
    }
}
