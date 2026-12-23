# Design: invite previews and the direct-deal route `/play/now` (US-283)

**Issue:** #728, Phase 23.7.2. **Parent:** [complete experience remake](2026-12-19-complete-experience-remake-design.md), section 7 and the route table in section 6. **Builds on:** [first-game funnel](2026-12-19-first-game-funnel-design.md) (the deal controller and `usualGame`).

## Goal

A person who opens an invite link or a shared direct-deal link gets a safe preview, a clear join screen, and, for `/play/now`, a dealt game in one tap.

## What already exists

- `/join/{code}` is served by `routes/invite.rs`: the single page with Open Graph and Twitter tags, `robots noindex`, a localized generic title and description, and no table lookup. The page is the `invite` class in `route-manifest.json`, shown by `JoinTable.svelte`, which has the name field, Join, Watch, inline errors and the seat question. US-283 keeps these and adds the tests the issue asks for.

## What this story adds

1. **`/play/now`** is a new `spa` route (view `direct-deal`). It deals the usual game through the existing `createDealController` and `usualGame`, the same path as Home's one-tap deal. It then replaces its own address with `/play/bot/bidding/{id}` (or the online table for Crew), so a refresh opens the table and does not deal a second one. A failed deal shows the existing Retry state.
2. **Source label.** `/play/now?source=…` accepts one value from a fixed allowlist (`landing-en`, `landing-fr`, `landing-nl`, `pages`). Any other value becomes `other`, and no value is `none`. The label is recorded only as a bounded field on the request span.
3. **Tracing.** `app.rs::request_span` stays the only tracing change site. For `/play/now` only, it parses the query structurally (one `source` key, allowlisted) and never logs the raw query. Every other path keeps the existing span with no query.
4. **Tests.** Rust: the source parser (allowlisted, unknown, repeated, encoded and empty values), the invite tags (noindex, generic copy, no table data for any code), and the route classes. Frontend: the direct-deal model (replace-not-push after a deal; Crew goes to the online table) and the manifest test that `/join/{code}` stays one invite entry.

## Decisions

- **Replace, not push.** The deal navigates with `replace: true`, so Back does not return to a dealing screen and a refresh never creates a second table. Idempotent creation stays deferred (US-269); this is the cheap guard for the public route.
- **No private table state on crawlers.** The preview tags are built from the origin and the code only. The table is never looked up, so a crawler learns nothing beyond the generic card.
- **Labels are bounded.** `source` never leaves the server except as an allowlisted span field. No analytics counter is added here; the design requires a separate privacy review for eligible-landing and first-card counters, which this story does not ship.
- **Deployment order.** `/play/now` is new, so no shared link exists before the release. The compatibility artifact `/play/now → /play/bot` that the design asks for is needed only before a public CTA uses the route. The landing CTA migration is not part of this story and stays with US-282 and the later landing work.

## Out of scope

Landing CTAs pointing to `/play/now` (US-282 and the landing migration), counters and dashboards (US-286), and any change to the invite handler's output.

## Acceptance

Matches the issue: the crawler card and confirmation, `/play/now` dealing with the allowlisted source label, the four test groups above, `t()` for every new text with French and Dutch, and the bundle budget.
