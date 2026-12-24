//! The aggregate landing-view counters (US-286). They count how many eligible landing pages were viewed, per landing
//! page, in memory and since the server started. They are off unless `BEELOT_PRODUCT_COUNTERS` is on, which the
//! privacy review must approve first (`docs/superpowers/specs/2026-12-23-privacy-counters-review.md`).
//!
//! Nothing identifies a visitor: a label comes from the landing page's own code, never from the request, and the only
//! request data read is whether the request is a plain browser's page view. Nothing is logged or stored per visitor.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use axum::http::header::{ACCEPT, USER_AGENT};
use uuid::Uuid;

use crate::direct_deal::{SOURCES, allowed_source};

/// The landing pages' language codes (`routes::landing`), each counted under its own label.
pub const LANDING_CODES: [&str; 10] = ["fr", "en", "de", "it", "nl", "hr", "bg", "hy", "el", "ar"];

/// The label of anything outside the allowlist.
pub const OTHER: &str = "other";

/// Most tables remembered for their first card at once. Beyond it a new direct-deal table is still counted as dealt,
/// but its first card is not counted: the memory stays bounded.
pub const MAX_REMEMBERED_TABLES: usize = 4096;

/// How long a direct-deal table is remembered for its first card. A table whose first card comes later is not counted,
/// and its entry is dropped: retention is bounded in time as well as in number.
pub const REMEMBERED_FOR: Duration = Duration::from_secs(6 * 60 * 60);

fn totals_for(labels: impl Iterator<Item = &'static str>) -> BTreeMap<&'static str, AtomicU64> {
    labels.map(|label| (label, AtomicU64::new(0))).collect()
}

/// The counters, counting nothing when disabled. Landing views are counted per landing page; deals and first cards per
/// allowlisted source (US-283's labels, and `other`).
pub struct Measurement {
    enabled: bool,
    landing_views: BTreeMap<&'static str, AtomicU64>,
    deals: BTreeMap<&'static str, AtomicU64>,
    first_cards: BTreeMap<&'static str, AtomicU64>,
    /// The source and the deal time of each direct-deal table whose first card is not yet counted. Memory only.
    remembered: Mutex<HashMap<Uuid, (&'static str, Instant)>>,
}

impl Measurement {
    /// Counters for the ten landing pages, the sources and `other`, enabled or not.
    pub fn new(enabled: bool) -> Self {
        let sources = SOURCES.iter().copied().chain(std::iter::once(OTHER));
        Self {
            enabled,
            landing_views: totals_for(
                LANDING_CODES
                    .iter()
                    .map(|code| landing_label(code))
                    .chain(std::iter::once(OTHER)),
            ),
            deals: totals_for(sources.clone()),
            first_cards: totals_for(sources),
            remembered: Mutex::new(HashMap::new()),
        }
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
        bump(&self.landing_views, label);
    }

    /// Counts one direct-deal table, dealt from the `/play/now` link of `source`, and remembers its source until its
    /// first card or `REMEMBERED_FOR`. Nothing happens when the counters are off.
    pub fn record_deal(&self, source: &str, table: Uuid) {
        self.record_deal_at(source, table, Instant::now());
    }

    fn record_deal_at(&self, source: &str, table: Uuid, now: Instant) {
        if !self.enabled {
            return;
        }
        let label = allowed_source(source);
        bump(&self.deals, label);
        let mut remembered = self
            .remembered
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        remembered.retain(|_, (_, dealt)| now.saturating_duration_since(*dealt) < REMEMBERED_FOR);
        if remembered.len() < MAX_REMEMBERED_TABLES {
            remembered.insert(table, (label, now));
        }
    }

    /// Counts the first card of a table, once, if it was dealt from a direct-deal link within `REMEMBERED_FOR`. Nothing
    /// happens when the counters are off or the table was not dealt that way.
    pub fn record_first_card(&self, table: Uuid) {
        self.record_first_card_at(table, Instant::now());
    }

    fn record_first_card_at(&self, table: Uuid, now: Instant) {
        if !self.enabled {
            return;
        }
        let forgotten = self
            .remembered
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .remove(&table);
        if let Some((label, dealt)) = forgotten
            && now.saturating_duration_since(dealt) < REMEMBERED_FOR
        {
            bump(&self.first_cards, label);
        }
    }

    /// The landing-view totals per label, in label order. Empty when the counters are off.
    pub fn totals(&self) -> Vec<(&'static str, u64)> {
        read(&self.landing_views, self.enabled)
    }

    /// The direct-deal table totals per source, in label order. Empty when the counters are off.
    pub fn deal_totals(&self) -> Vec<(&'static str, u64)> {
        read(&self.deals, self.enabled)
    }

    /// The first-card totals per source, in label order. Empty when the counters are off.
    pub fn first_card_totals(&self) -> Vec<(&'static str, u64)> {
        read(&self.first_cards, self.enabled)
    }
}

fn bump(counters: &BTreeMap<&'static str, AtomicU64>, label: &str) {
    let key = counters.get_key_value(label).map_or(OTHER, |(key, _)| *key);
    counters[key].fetch_add(1, Ordering::Relaxed);
}

fn read(counters: &BTreeMap<&'static str, AtomicU64>, enabled: bool) -> Vec<(&'static str, u64)> {
    if !enabled {
        return Vec::new();
    }
    counters
        .iter()
        .map(|(label, total)| (*label, total.load(Ordering::Relaxed)))
        .collect()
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
    fn a_direct_deal_counts_per_source_and_its_first_card_once() {
        let measurement = Measurement::new(true);
        let dealt = Uuid::new_v4();
        measurement.record_deal("landing-en", dealt);
        measurement.record_deal("unknown-source", Uuid::new_v4());
        measurement.record_first_card(dealt);
        measurement.record_first_card(dealt);
        measurement.record_first_card(Uuid::new_v4());
        let count = |totals: Vec<(&str, u64)>, label: &str| {
            totals
                .into_iter()
                .find(|(name, _)| *name == label)
                .map(|(_, n)| n)
                .unwrap_or(0)
        };
        assert_eq!(count(measurement.deal_totals(), "landing-en"), 1);
        assert_eq!(count(measurement.deal_totals(), OTHER), 1);
        assert_eq!(count(measurement.first_card_totals(), "landing-en"), 1);
        assert_eq!(count(measurement.first_card_totals(), OTHER), 0);
    }

    #[test]
    fn the_deal_and_first_card_counters_are_off_by_default() {
        let measurement = Measurement::new(false);
        let dealt = Uuid::new_v4();
        measurement.record_deal("pages", dealt);
        measurement.record_first_card(dealt);
        assert!(measurement.deal_totals().is_empty());
        assert!(measurement.first_card_totals().is_empty());
    }

    #[test]
    fn a_first_card_after_the_memory_window_is_not_counted() {
        let measurement = Measurement::new(true);
        let (early, late) = (Uuid::new_v4(), Uuid::new_v4());
        let dealt = Instant::now();
        measurement.record_deal_at("landing-en", early, dealt);
        measurement.record_deal_at("landing-en", late, dealt);
        measurement.record_first_card_at(early, dealt + Duration::from_secs(60));
        measurement.record_first_card_at(late, dealt + REMEMBERED_FOR + Duration::from_secs(1));
        let first: u64 = measurement.first_card_totals().iter().map(|(_, n)| n).sum();
        assert_eq!(first, 1);
    }

    #[test]
    fn an_expired_table_is_dropped_when_a_new_deal_comes() {
        let measurement = Measurement::new(true);
        let dealt = Instant::now();
        let old = Uuid::new_v4();
        measurement.record_deal_at("pages", old, dealt);
        measurement.record_deal_at(
            "pages",
            Uuid::new_v4(),
            dealt + REMEMBERED_FOR + Duration::from_secs(1),
        );
        assert_eq!(measurement.remembered.lock().unwrap().len(), 1);
        assert!(!measurement.remembered.lock().unwrap().contains_key(&old));
    }

    #[test]
    fn a_table_beyond_the_memory_bound_is_dealt_but_its_first_card_is_not_counted() {
        let measurement = Measurement::new(true);
        for _ in 0..MAX_REMEMBERED_TABLES {
            measurement.record_deal("pages", Uuid::new_v4());
        }
        let overflow = Uuid::new_v4();
        measurement.record_deal("pages", overflow);
        measurement.record_first_card(overflow);
        let deals: u64 = measurement.deal_totals().iter().map(|(_, n)| n).sum();
        let first: u64 = measurement.first_card_totals().iter().map(|(_, n)| n).sum();
        assert_eq!(deals, MAX_REMEMBERED_TABLES as u64 + 1);
        assert_eq!(first, 0);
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
