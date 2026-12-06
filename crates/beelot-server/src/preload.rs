//! The table's script, fetched while the page's first script downloads.
//!
//! The table is a chunk that loads when its address is opened (the other pages' costs stay out of the home page). Left to the
//! page, it is asked for only once the first script has run: one more round trip on a slow phone, which pushed the table's
//! first paint from 2.6 s to 3.3 s. A `Link: rel=modulepreload` header on the four table addresses starts the downloads with the
//! page itself. The list is read from the build at start-up (the chunk, and every chunk it imports that the page does not
//! already preload), so a new build needs no change here.

use std::collections::BTreeSet;
use std::path::Path;

use axum::http::HeaderValue;

/// The chunk of the table, as the build names it.
const TABLE_CHUNK: &str = "assets/TableView.js";

/// The files a module imports at once: `from"./x.js"` (any quote), as paths under `assets/`.
fn static_imports(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find("from") {
        rest = &rest[at + 4..];
        let after = rest.trim_start();
        let Some(quote) = after
            .chars()
            .next()
            .filter(|c| matches!(c, '"' | '\'' | '`'))
        else {
            continue;
        };
        let Some(name) = after[1..].strip_prefix("./") else {
            continue;
        };
        if let Some(end) = name.find(quote)
            && name[..end].ends_with(".js")
            && !name[..end].contains('/')
        {
            found.push(format!("assets/{}", &name[..end]));
        }
    }
    found
}

/// The scripts `index.html` loads: its own and the ones it preloads.
fn loaded_by_index(index: &str) -> BTreeSet<String> {
    let mut loaded = BTreeSet::new();
    for marker in ["src=\"/", "href=\"/"] {
        for part in index.split(marker).skip(1) {
            let name = part.split('"').next().unwrap_or("");
            if name.starts_with("assets/") && name.ends_with(".js") {
                loaded.insert(name.to_string());
            }
        }
    }
    loaded
}

/// The `Link` header of the table's addresses, or `None` when the build has no table chunk (a test folder, an older build).
pub fn table_link(static_dir: &Path) -> Option<HeaderValue> {
    let index = std::fs::read_to_string(static_dir.join("index.html")).ok()?;
    let mut have = loaded_by_index(&index);
    let mut wanted = vec![TABLE_CHUNK.to_string()];
    let mut queue = vec![TABLE_CHUNK.to_string()];
    while let Some(file) = queue.pop() {
        let source = std::fs::read_to_string(static_dir.join(&file)).ok()?;
        for next in static_imports(&source) {
            if have.insert(next.clone()) {
                wanted.push(next.clone());
                queue.push(next);
            }
        }
    }
    let links: Vec<String> = wanted
        .iter()
        .map(|file| format!("</{file}>; rel=modulepreload; crossorigin"))
        .collect();
    HeaderValue::from_str(&links.join(", ")).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_are_read_with_any_quote_and_dynamic_ones_are_left() {
        let source = r#"import{a}from"./a.js";import {b} from './b.js';import c from`./c.js`;x=import("./lazy.js");import d from"https://x/y.js";import e from"./sub/f.js""#;
        assert_eq!(
            static_imports(source),
            ["assets/a.js", "assets/b.js", "assets/c.js"]
        );
    }

    #[test]
    fn the_index_names_its_script_and_its_preloads() {
        let index = r#"<script type="module" src="/assets/app.js"></script><link rel="modulepreload" href="/assets/x.js"><link rel="icon" href="/favicon.svg">"#;
        let loaded: Vec<_> = loaded_by_index(index).into_iter().collect();
        assert_eq!(loaded, ["assets/app.js", "assets/x.js"]);
    }

    #[test]
    fn the_link_lists_the_chunk_and_what_it_adds_to_the_page() {
        let dir = std::env::temp_dir().join(format!("beelot-preload-{}", std::process::id()));
        let assets = dir.join("assets");
        std::fs::create_dir_all(&assets).unwrap();
        std::fs::write(
            dir.join("index.html"),
            r#"<script src="/assets/app.js"></script><link rel="modulepreload" href="/assets/shared.js">"#,
        )
        .unwrap();
        std::fs::write(
            assets.join("TableView.js"),
            r#"import{a}from"./shared.js";import{b}from"./cards.js""#,
        )
        .unwrap();
        std::fs::write(assets.join("cards.js"), r#"import{a}from"./icons.js""#).unwrap();
        std::fs::write(assets.join("icons.js"), "").unwrap();
        let link = table_link(&dir).unwrap();
        let link = link.to_str().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(link.starts_with("</assets/TableView.js>; rel=modulepreload; crossorigin"));
        assert!(link.contains("</assets/cards.js>") && link.contains("</assets/icons.js>"));
        assert!(!link.contains("shared.js"), "the page already preloads it");
    }

    #[test]
    fn a_build_without_the_chunk_has_no_link() {
        assert!(table_link(Path::new("/nonexistent")).is_none());
    }
}
