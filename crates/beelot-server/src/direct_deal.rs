//! The source of a direct-deal link, `/play/now?source=…` (US-283). The label is the only thing of the query a trace
//! may keep: it is one of a fixed allowlist, an unknown value becomes `other`, and the raw query is never logged.

/// The labels a link may name. Anything else is `other`.
pub const SOURCES: [&str; 4] = ["landing-en", "landing-fr", "landing-nl", "pages"];

/// The allowlisted label of one source value, `other` for anything else (US-286 counts deals per label).
pub fn allowed_source(value: &str) -> &'static str {
    SOURCES
        .iter()
        .find(|source| **source == value)
        .copied()
        .unwrap_or("other")
}

/// The bounded label of a `/play/now` query: `none` without a `source` key, `other` for a value outside the allowlist,
/// and `other` when the key is given more than once, so that a link cannot choose its own label by repetition.
pub fn source_label(query: Option<&str>) -> &'static str {
    let Some(query) = query else { return "none" };
    let values: Vec<&str> = query
        .split('&')
        .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
        .filter(|(key, _)| *key == "source")
        .map(|(_, value)| value)
        .collect();
    match values.as_slice() {
        [] => "none",
        [value] => SOURCES
            .iter()
            .find(|source| **source == *value)
            .copied()
            .unwrap_or("other"),
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_allowlisted_source_is_kept() {
        for source in SOURCES {
            assert_eq!(source_label(Some(&format!("source={source}"))), source);
        }
        assert_eq!(source_label(Some("lang=nl&source=pages")), "pages");
    }

    #[test]
    fn an_unknown_source_is_other() {
        for query in [
            "source=landing-de",
            "source=PAGES",
            "source=pages%2F",
            "source=pages/../x",
            "source=",
            "source",
            "source=pages&source=landing-en",
        ] {
            assert_eq!(source_label(Some(query)), "other", "{query}");
        }
    }

    #[test]
    fn no_source_is_none() {
        assert_eq!(source_label(None), "none");
        assert_eq!(source_label(Some("lang=fr")), "none");
        assert_eq!(source_label(Some("")), "none");
    }
}
