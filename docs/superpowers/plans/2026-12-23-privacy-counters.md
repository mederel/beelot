# Privacy-approved landing counters implementation plan (US-286, #731)

Spec: [privacy-counters design](../specs/2026-12-23-privacy-counters-design.md). Review gate: [privacy-counters-review](../specs/2026-12-23-privacy-counters-review.md).

1. **Configuration.** Add `product_counters: bool` to `Config` (default `false`), read from `BEELOT_PRODUCT_COUNTERS`
   with the existing `flag` helper, plus tests for the default, `true` and a bad value.
2. **Measurement module.** `crates/beelot-server/src/measurement.rs`: `Measurement::new(enabled)`, fixed labels
   (`landing-<code>` for the ten landing codes, `other`), `record_landing_view(label, headers)`, `totals()`. Tests: off by
   default records nothing; on counts each label; unknown label goes to `other`.
3. **Eligibility.** `is_eligible_view(headers)`: `Accept` names `text/html`; not a prefetch; not a crawler `User-Agent`.
   Tests for each exclusion and for a plain browser.
4. **Wiring.** `AppState` gets `measurement: Arc<Measurement>`; the landing routes take `HeaderMap` and record their
   view after the page is built.
5. **Status page.** `routes/admin.rs` reports the totals, or "off". Test that the page shows the totals and says "off".
6. **Checks.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`.
7. **Not in this slice.** First-card and deal counters, the `/play/now` source metadata, and the privacy policy text
   change. Each waits for its own review.
