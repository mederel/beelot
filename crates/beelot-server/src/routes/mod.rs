//! The HTTP API, one module per area.

pub mod account;
pub mod admin;
pub mod app;
pub mod assetlinks;
pub mod clubs;
pub mod daily;
pub mod events;
pub mod feedback;
pub mod friends;
pub mod hands;
pub mod health;
pub mod invite;
pub mod landing;
pub mod leaderboard;
pub mod lobby;
pub mod passkeys;
pub mod privacy;
pub mod statistics;
pub mod tables;
pub mod tournaments;
pub mod version;

use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{FromRequest, Request};
use axum::http::HeaderMap;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::app::AppState;
use crate::error::AppError;

pub fn api() -> Router<AppState> {
    tables::routes()
        .merge(events::routes())
        .merge(feedback::routes())
        .merge(account::routes())
        .merge(passkeys::routes())
        .merge(app::routes())
        .merge(statistics::routes())
        .merge(leaderboard::routes())
        .merge(lobby::routes())
        .merge(daily::routes())
        .merge(friends::routes())
        .merge(clubs::routes())
        .merge(tournaments::routes())
        .merge(privacy::routes())
        .merge(version::routes())
        .merge(crate::browser_traces::routes())
        .merge(health::routes())
        .merge(assetlinks::routes())
        .merge(hands::routes())
        .merge(invite::routes())
        .merge(landing::routes())
}

/// A JSON body; one that cannot be read is a bad request with the usual error body.
pub struct ApiJson<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for ApiJson<T> {
    type Rejection = AppError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(request, state).await {
            Ok(axum::Json(value)) => Ok(ApiJson(value)),
            Err(JsonRejection::BytesRejection(_)) => Err(AppError::PayloadTooLarge),
            Err(_) => Err(AppError::BadRequest),
        }
    }
}

/// Runs work that locks tables off the async threads: a table's lock may be held for a while by its bots' search.
pub async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| AppError::Internal(error.into()))
}

/// A table id from the path; anything else names no table.
pub fn table_id(id: &str) -> Result<Uuid, AppError> {
    id.parse().map_err(|_| AppError::NotFound)
}

/// The token of `Authorization: Bearer <token>`.
pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::trim)
}
