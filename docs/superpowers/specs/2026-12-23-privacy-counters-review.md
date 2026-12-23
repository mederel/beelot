# Privacy review: landing-view counters (US-286, #731)

**Status: pending approval by E.** Until this review is approved and recorded here, the counters ship disabled
(`BEELOT_PRODUCT_COUNTERS` unset or `false`) and the north-star conversion stays reported as **unavailable**. Nothing
in this file approves itself: the status changes only when E writes the approval below.

## The north-star conversion shown

- Shown only when the operator has switched the counters on, which follows this review's approval. While the counters are
  off, the status page shows no ratio.
- Per source (`landing-en`, `landing-fr`, `landing-nl`): first cards over eligible landing views of the same source, with
  the counts and a percentage. `pages` (GitHub Pages) has no view count, so it is shown as **not measured**. `other` has
  no ratio.
- The ratio is computed from the in-memory totals above and nothing else. No individual's path is reconstructed.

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
- Memory-only table sources are forgotten when the table's first card is counted, or when the server restarts.
- **Direct-deal counters** (built in this PR, off by default): per source, the number of tables dealt from a
  `/play/now?source=` link, and the number of those tables where a player plays its first card. A source is the allowlisted
  word from US-283 (`landing-en`, `landing-fr`, `landing-nl`, `pages`) or `other`; a deal without a source is not counted.
  The source is sent by the `/play/now` page with the table request and kept in memory only, until the table's first card
  is counted (at most 4096 such tables are remembered; beyond that a table is dealt but its first card is not counted).
  Nothing about the table or player is stored with the count, and the first card is counted once per table, whoever plays it.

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
