//! Content ETags for the page's own files, so that a file revalidated on every load costs a `304` when it is unchanged.
//!
//! The build's files keep fixed names (`assets/app.js`); `Last-Modified` alone cannot tell a new build from an old one when
//! a package gives its files an older date than the last build's, so each file is tagged with a hash of its content.

use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::Request;
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::Response;
use sha2::{Digest, Sha256};

/// The tag of each file served from the static folder, by the path it is asked for. The music is left out: it is big and
/// never changes under a name.
pub type Etags = Arc<HashMap<String, HeaderValue>>;

/// Hashes every file of `dir` but the music; a path that cannot be read is left without a tag.
pub fn compute(dir: &Path, pages: &[&str]) -> Etags {
    let mut tags = HashMap::new();
    walk(dir, "", &mut tags);
    if let Some(index) = tags.get("/index.html").cloned() {
        tags.insert("/".to_string(), index.clone());
        for page in pages {
            tags.insert((*page).to_string(), index.clone());
        }
    }
    Arc::new(tags)
}

fn walk(dir: &Path, prefix: &str, tags: &mut HashMap<String, HeaderValue>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{prefix}/{name}");
        let file = entry.path();
        if file.is_dir() {
            if path != "/music" {
                walk(&file, &path, tags);
            }
        } else if let Ok(bytes) = std::fs::read(&file) {
            let digest = Sha256::digest(&bytes);
            let mut tag = String::from("W/\"");
            for byte in digest.iter().take(10) {
                let _ = write!(tag, "{byte:02x}");
            }
            tag.push('"');
            if let Ok(value) = HeaderValue::from_str(&tag) {
                tags.insert(path, value);
            }
        }
    }
}

/// Whether the request's `If-None-Match` names `tag` (compared weakly) or is `*`.
fn matches(request: &Request, tag: &HeaderValue) -> bool {
    let bare = |value: &str| value.trim().trim_start_matches("W/").to_string();
    let Ok(tag) = tag.to_str() else {
        return false;
    };
    let tag = bare(tag);
    request
        .headers()
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|candidate| candidate.trim() == "*" || bare(candidate) == tag)
}

/// Answers `304` to a request that already holds the file's current content, and tags the full answers.
pub async fn revalidate(etags: Etags, request: Request<Body>, next: Next) -> Response {
    let tag = match *request.method() {
        Method::GET | Method::HEAD => etags.get(request.uri().path()).cloned(),
        _ => None,
    };
    let Some(tag) = tag else {
        return next.run(request).await;
    };
    if matches(&request, &tag) {
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::NOT_MODIFIED;
        response.headers_mut().insert(header::ETAG, tag);
        return response;
    }
    let mut response = next.run(request).await;
    if response.status() == StatusCode::OK {
        response.headers_mut().insert(header::ETAG, tag);
    }
    response
}
