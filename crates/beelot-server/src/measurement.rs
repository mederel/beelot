//! The aggregate landing-view counters (US-286). They count how many eligible landing pages were viewed, per landing
//! page, in memory and since the server started. They are off unless `BEELOT_PRODUCT_COUNTERS` is on, which the
//! privacy review must approve first (`docs/superpowers/specs/2026-12-23-privacy-counters-review.md`).
//!
//! Nothing identifies a visitor: a label comes from the landing page's own code, never from the request, and the only
//! request data read is whether the request is a plain browser's page view. Nothing is logged or stored per visitor.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use axum::http::HeaderMap;
use axum::http::header::{ACCEPT, USER_AGENT};

/// The landing pages' language codes (`routes::landing`), each counted under its own label.
pub const LANDING_CODES: [&str; 10] = ["fr", "en", "de", "it", "nl", "hr", "bg", "hy", "el", "ar"];

/// The label of anything outside the allowlist.
pub const OTHER: &str = "other";

/// The counters: one total per allowlisted label, counting nothing when disabled.
pub struct Measurement {
    enabled: bool,
    totals: BTreeMap<&'static str, AtomicU64>,
}

impl Measurement {
    /// Counters for the ten landing pages and `other`, enabled or not.
    pub fn new(enabled: bool) -> Self {
        let totals = LANDING_CODES
            .iter()
            .map(|code| (landing_label(code), AtomicU64::new(0)))
            .chain(std::iter::once((OTHER, AtomicU64::new(0))))
            .collect();
        Self { enabled, totals }
    }

    /// Whether the counters count at all (`BEELOT_PRODUCT_COUNTERS`).
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Counts one eligible view of the landing page `label`. Nothing happens when the counters are off or the request
    /// is not eligible; a label outside the allowlist counts as `other`.
    pub fn record_landing_view(&self, label: &str, headers: &HeaderMap) {
        if !self.enabled || !is_eligible_view(headers) {
            return;
        }
        let key = self
            .totals
            .get_key_value(label)
            .map_or(OTHER, |(key, _)| *key);
        self.totals[key].fetch_add(1, Ordering::Relaxed);
    }

    /// The totals per label, in label order. Empty when the counters are off.
    pub fn totals(&self) -> Vec<(&'static str, u64)> {
        if !self.enabled {
            return Vec::new();
        }
        self.totals
            .iter()
            .map(|(label, total)| (*label, total.load(Ordering::Relaxed)))
            .collect()
    }
}

/// The label of a landing page: `landing-<code>`, or `other` for a code outside the landing pages.
pub fn landing_label(code: &str) -> &'static str {
    match code {
        "fr" => "landing-fr",
        "en" => "landing-en",
        "de" => "landing-de",
        "it" => "landing-it",
        "nl" => "landing-nl",
        "hr" => "landing-hr",
        "bg" => "landing-bg",
        "hy" => "landing-hy",
        "el" => "landing-el",
        "ar" => "landing-ar",
        _ => OTHER,
    }
}

/// Whether a request is a page view worth counting: an HTML request from a browser, not a prefetch, not a crawler.
pub fn is_eligible_view(headers: &HeaderMap) -> bool {
    let html = headers
        .get(ACCEPT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|accept| accept.contains("text/html"));
    let prefetch = headers
        .get("purpose")
        .or_else(|| headers.get("sec-purpose"))
        .and_then(|value| value.to_str().ok())
        .is_some_and(|purpose| purpose.to_ascii_lowercase().contains("prefetch"));
    let crawler = headers
        .get(USER_AGENT)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|agent| {
            let agent = agent.to_ascii_lowercase();
            ["bot", "crawl", "spider", "slurp"]
                .iter()
                .any(|word| agent.contains(word))
        });
    html && !prefetch && !crawler
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn browser() -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("text/html,application/xhtml+xml"),
        );
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static("Mozilla/5.0 (X11; Linux x86_64) Firefox/140.0"),
        );
        headers
    }

    fn total(measurement: &Measurement, label: &str) -> u64 {
        measurement
            .totals()
            .into_iter()
            .find(|(name, _)| *name == label)
            .map(|(_, n)| n)
            .unwrap_or(0)
    }

    #[test]
    fn the_counters_are_off_by_default_and_count_nothing() {
        let measurement = Measurement::new(false);
        measurement.record_landing_view("landing-en", &browser());
        assert!(!measurement.enabled());
        assert!(measurement.totals().is_empty());
    }

    #[test]
    fn an_enabled_counter_counts_each_landing_and_other_apart() {
        let measurement = Measurement::new(true);
        measurement.record_landing_view(landing_label("en"), &browser());
        measurement.record_landing_view(landing_label("en"), &browser());
        measurement.record_landing_view(landing_label("fr"), &browser());
        measurement.record_landing_view("landing-xx", &browser());
        assert_eq!(total(&measurement, "landing-en"), 2);
        assert_eq!(total(&measurement, "landing-fr"), 1);
        assert_eq!(total(&measurement, "landing-de"), 0);
        assert_eq!(total(&measurement, OTHER), 1);
        assert_eq!(measurement.totals().len(), 11);
    }

    #[test]
    fn every_landing_code_has_its_own_label() {
        for code in LANDING_CODES {
            assert_eq!(landing_label(code), format!("landing-{code}"));
        }
        assert_eq!(landing_label("xx"), OTHER);
        assert_eq!(landing_label("en/../x"), OTHER);
    }

    #[test]
    fn a_plain_browser_page_view_is_eligible() {
        assert!(is_eligible_view(&browser()));
    }

    #[test]
    fn a_json_request_is_not_a_page_view() {
        let mut headers = browser();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        assert!(!is_eligible_view(&headers));
        assert!(!is_eligible_view(&HeaderMap::new()));
    }

    #[test]
    fn a_prefetch_is_not_counted() {
        for (name, value) in [
            ("purpose", "prefetch"),
            ("sec-purpose", "prefetch;anonymous-client-ip"),
        ] {
            let mut headers = browser();
            headers.insert(name, HeaderValue::from_static(value));
            assert!(!is_eligible_view(&headers), "{name}: {value}");
        }
    }

    #[test]
    fn a_crawler_is_not_counted() {
        for agent in [
            "Googlebot/2.1",
            "Mozilla/5.0 (compatible; bingbot/2.0)",
            "SomeCrawler/1.0",
            "Spider",
            "Yahoo Slurp",
        ] {
            let mut headers = browser();
            headers.insert(USER_AGENT, HeaderValue::from_str(agent).unwrap());
            assert!(!is_eligible_view(&headers), "{agent}");
        }
    }

    #[test]
    fn a_request_without_an_agent_is_counted_as_a_page_view() {
        let mut headers = browser();
        headers.remove(USER_AGENT);
        assert!(is_eligible_view(&headers));
    }
}
