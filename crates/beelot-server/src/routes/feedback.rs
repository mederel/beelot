//! The answer to "was this game fun?" (US-245). The route reads no session, no cookie and no address: it counts the
//! answer under the day, the game and the language, and nothing else. The game and the language must be ones the server
//! knows, so the table cannot be filled with free text.

use axum::Router;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::StatusCode;
use axum::routing::post;
use serde::Deserialize;

use crate::app::AppState;
use crate::db::feedback;
use crate::error::AppError;
use crate::routes::ApiJson;

pub fn routes() -> Router<AppState> {
    Router::new().route(
        "/api/feedback/fun",
        post(fun).layer(DefaultBodyLimit::max(1024)),
    )
}

/// The codes of the games, as `db::matches::variant_code` writes them.
pub const VARIANTS: [&str; 11] = [
    "CLASSIC",
    "CONTREE",
    "BELA",
    "BULGARIAN",
    "KLABERJASS",
    "KLAVERJAS",
    "BAZAR_BLOT",
    "PILOTTA",
    "SCHIEBER",
    "COIFFEUR",
    "DIFFERENZLER",
];

/// The languages of the app (`LANGUAGES` in the frontend; a test keeps the two together).
pub const LANGUAGES: [&str; 10] = ["en", "fr", "de", "it", "nl", "hr", "bg", "hy", "el", "ar"];

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Answer {
    fun: bool,
    variant: String,
    language: String,
}

async fn fun(
    State(state): State<AppState>,
    ApiJson(answer): ApiJson<Answer>,
) -> Result<StatusCode, AppError> {
    if !VARIANTS.contains(&answer.variant.as_str())
        || !LANGUAGES.contains(&answer.language.as_str())
    {
        return Err(AppError::BadRequest);
    }
    let day = state.clock.now().date();
    feedback::record_fun(
        &state.pool,
        day,
        &answer.variant,
        &answer.language,
        answer.fun,
    )
    .await
    .map_err(AppError::Internal)?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::matches::variant_code;
    use beelot_game::Variant;

    #[test]
    fn the_variants_are_the_codes_the_database_writes() {
        let all = [
            Variant::Classic,
            Variant::Contree,
            Variant::Bela,
            Variant::Bulgarian,
            Variant::Klaberjass,
            Variant::Klaverjas,
            Variant::BazarBlot,
            Variant::Pilotta,
            Variant::Schieber,
            Variant::Coiffeur,
            Variant::Differenzler,
        ];
        let codes: Vec<&str> = all.into_iter().map(variant_code).collect();
        assert_eq!(codes, VARIANTS);
    }

    #[test]
    fn the_languages_are_those_of_the_frontend() {
        let source = include_str!("../../web/src/lib/i18n/i18n.svelte.ts");
        let line = source
            .lines()
            .find(|line| line.starts_with("export const LANGUAGES"))
            .expect("LANGUAGES is exported");
        let listed: Vec<&str> = line[line.find("= [").unwrap() + 3..line.rfind(']').unwrap()]
            .split(',')
            .map(|code| code.trim().trim_matches('"'))
            .collect();
        assert_eq!(listed, LANGUAGES);
    }
}
