//! The routes of the pages (US-268): one list, `web/src/lib/models/route-manifest.json`, that the server and the frontend
//! both read, so that a page cannot be known to one and not to the other.

use std::sync::LazyLock;

use axum::http::Method;
use serde::Deserialize;

static MANIFEST: LazyLock<Manifest> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../web/src/lib/models/route-manifest.json"))
        .expect("a valid route manifest, which the tests read")
});

#[derive(Deserialize)]
struct Manifest {
    routes: Vec<RouteEntry>,
}

/// How the server answers a route.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ServingClass {
    /// `index.html` and a view of the frontend.
    Spa,
    /// The invite page, which the server fills itself (`routes::invite`); the frontend shows its view.
    Invite,
    /// A temporary redirect to another route.
    Redirect,
    /// A page the server renders, which is none of the frontend's.
    ServerOnly,
}

/// A route of the manifest; the fields only the frontend reads are left out.
#[derive(Deserialize)]
struct RouteEntry {
    path: String,
    class: ServingClass,
    /// False for an address only the frontend knows: `/index.html`, a file for the server.
    #[serde(default = "yes")]
    server: bool,
    /// Whether the page's answer asks the browser for the table's script at once.
    #[serde(default)]
    preload: bool,
    target: Option<String>,
    cache: Option<String>,
    /// The values a `{slug}` may take: each is a route of its own for the server.
    #[serde(default)]
    slugs: Vec<String>,
}

fn yes() -> bool {
    true
}

pub struct Redirect {
    pub path: &'static str,
    pub target: &'static str,
    /// The `Cache-Control` of the answer.
    pub cache: &'static str,
}

/// The paths of the routes with a `{slug}`, one for each value.
static SLUG_PATHS: LazyLock<Vec<String>> = LazyLock::new(|| {
    MANIFEST
        .routes
        .iter()
        .flat_map(|route| {
            route
                .slugs
                .iter()
                .map(|slug| route.path.replace("{slug}", slug))
        })
        .collect()
});

/// The paths answered with `index.html`.
pub fn spa_paths() -> Vec<&'static str> {
    MANIFEST
        .routes
        .iter()
        .filter(|route| route.class == ServingClass::Spa && route.server && route.slugs.is_empty())
        .map(|route| route.path.as_str())
        .chain(SLUG_PATHS.iter().map(String::as_str))
        .collect()
}

pub fn redirects() -> impl Iterator<Item = Redirect> {
    MANIFEST
        .routes
        .iter()
        .filter(|route| route.class == ServingClass::Redirect)
        .map(|route| Redirect {
            path: &route.path,
            target: route.target.as_deref().expect("a redirect has a target"),
            cache: route.cache.as_deref().unwrap_or("no-cache"),
        })
}

pub fn redirect_for(path: &str) -> Option<Redirect> {
    redirects().find(|redirect| redirect.path == path)
}

/// Whether the route `path`, as the manifest writes it, is a table's.
pub fn is_table_preload(path: &str) -> bool {
    MANIFEST
        .routes
        .iter()
        .any(|route| route.preload && route.path == path)
}

/// What a request with no route and no file was after.
#[derive(Debug, PartialEq, Eq)]
pub enum NotFound {
    /// A page the browser navigates to.
    Document,
    Other,
}

const FILE_FOLDERS: [&str; 5] = [
    "/assets/",
    "/music/",
    "/fonts/",
    "/images/",
    "/.well-known/",
];
const FILE_EXTENSIONS: [&str; 16] = [
    "js", "css", "png", "jpg", "jpeg", "svg", "webp", "ico", "ogg", "woff", "woff2", "json", "txt",
    "xml", "asc", "repo",
];

pub fn classify_not_found<'a>(
    method: &Method,
    path: &str,
    mut accept: impl Iterator<Item = &'a str>,
) -> NotFound {
    let file = FILE_FOLDERS.iter().any(|folder| path.starts_with(folder))
        || path == "/manifest.webmanifest"
        || path.rsplit_once('.').is_some_and(|(_, extension)| {
            FILE_EXTENSIONS
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
        });
    let api = path == "/api" || path.starts_with("/api/");
    if (method == Method::GET || method == Method::HEAD)
        && !api
        && !file
        && accept.any(|value| value.contains("text/html"))
    {
        NotFound::Document
    } else {
        NotFound::Other
    }
}
