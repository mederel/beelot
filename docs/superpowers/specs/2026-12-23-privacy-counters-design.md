# Privacy-approved landing counters design (US-286, #731)

Phase 23.7.3. Follows the [program design](2026-12-19-complete-experience-remake-design.md), section 10 (Measurement and
privacy). The privacy review that gates enabling this is [privacy-counters-review](2026-12-23-privacy-counters-review.md).

## Goal

Give the operator aggregate counts of eligible landing views per landing page, so that the first-game funnel can later
be judged, without tracking anyone. The counters are built, tested and disabled by default.

## Scope of this slice

In:
- `BEELOT_PRODUCT_COUNTERS` (default `false`), read by the configuration.
- `measurement` module: a fixed label allowlist (the ten landing language codes as `landing-<code>`, plus `other`),
  one atomic total per label, and a no-op when disabled.
- Eligibility check on the landing handler: `Accept` names `text/html`; no `Purpose`/`Sec-Purpose` prefetch; `User-Agent`
  not a crawler.
- Totals shown on `/admin/status` (operator token), or "off".

Out (each needs its own review and story):
- First-card and deal counters. The first-card event lives in the table engine and is not wired here.
- `/play/now?source=` memory-only metadata. The source allowlist from US-283 is untouched.
- GitHub Pages conversion, which stays **not measured**.
- Any change to `request_span`: no query or header value enters the tracing.

## Design

- `Measurement` holds `enabled: bool` and a `BTreeMap<&'static str, AtomicU64>`. Labels are `&'static str` from code.
  `record_landing_view(label, headers)` does nothing when disabled, when the request is not eligible, and otherwise
  increments the label (or `other`). Nothing is logged.
- `AppState` gets `measurement: Arc<Measurement>`, built from the configuration in `AppState::new`.
- Eligibility is a pure function over `HeaderMap`, so it is unit-tested without a server.
- The status page adds one section; with the counters off, it says so.

## Acceptance (from #731) and how this slice meets it

| Criterion | Met by |
| --- | --- |
| Separate privacy review first, north star unavailable until approved | Review file, pending; the status page says "off" by default |
| Aggregate, operator-controlled, off by default | Config flag, default `false` |
| No client identifier, fingerprint, cookie or third party | Only per-label totals are kept |
| Fixed allowlist with `other` | `measurement` labels |
| GitHub Pages marked not measured | Stated here and in the review; no Pages code changed |
| Off by default and no raw values in logs | Tests; nothing logged |
| Text through `t()` | No new user-facing text in the frontend; the status page is operator-only English |

Open: the first-card counter and the deal counters, required for the north-star ratio, remain to be built in a later
slice after the review of those counters is approved.
