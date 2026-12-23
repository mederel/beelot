# Privacy review: landing-view counters (US-286, #731)

**Status: pending approval by E.** Until this review is approved and recorded here, the counters ship disabled
(`BEELOT_PRODUCT_COUNTERS` unset or `false`) and the north-star conversion stays reported as **unavailable**. Nothing
in this file approves itself: the status changes only when E writes the approval below.

## What is counted

- **Eligible landing views** per landing page: a successful `GET /{code}` of a server-rendered landing page whose
  `Accept` header names `text/html`.
- Excluded from the count: requests with `Purpose: prefetch` or `Sec-Purpose` containing `prefetch`, and requests whose
  `User-Agent` names a crawler (contains `bot`, `crawl`, `spider` or `slurp`, case ignored).
- The label is the landing page's own fixed language code (`landing-en`, `landing-fr`, …). It comes from the code, never
  from the request. Unknown labels collapse to `other`.

## What is not counted or stored

- No client identifier, IP address, fingerprint, cookie, user agent, referrer or query value is stored or logged.
  Only a per-label total is kept, in memory, from the server's start.
- No third party, pixel or vendor. Nothing is written to the database.
- Counts reset when the server restarts; nothing is exported.
- **Planned, not in this PR** (they ship in a follow-up PR, off by default, and are covered by this same review once it is written):
  - *First-card counter*: per source, the number of tables where a human seat plays its first card. Counted once per table,
    with no seat or player identity kept.
  - *Deal counter*: per source, the number of tables dealt from a `/play/now?source=` link. The source label is the
    allowlisted word from US-283 (`landing-en`, `landing-fr`, `landing-nl`, `pages`, or `other`), kept as memory-only table
    metadata until the first card or the table is removed; it is never saved, exported or joined to a visitor.
  - Both reuse the same allowlist and `other` bucket, the same no-identifier and no-logging rules, and the same operator switch.

## Data subject impact

The counts are sums over all visitors of a page. They cannot be joined to a person, a session or another count, so no
individual's path can be rebuilt from them. The existing "no analytics" promise in the README and the privacy policy
stays true while the counters are disabled. Before enabling them in production, the privacy policy text must be
updated and reviewed in each of its languages (see the spec's section 10).

## Operator control

- `BEELOT_PRODUCT_COUNTERS=true` turns them on; the default is off.
- The operator's status page (`/admin/status`, `BEELOT_ADMIN_TOKEN`) shows the totals, and says "off" when disabled.

## Decision

- [ ] Approved for enabling in production, by: ____ on ____
- [ ] Changes requested: ____

Approval is required before anyone sets `BEELOT_PRODUCT_COUNTERS=true` on the production server.
