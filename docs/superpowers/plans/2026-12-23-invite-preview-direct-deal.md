# Plan: invite previews and `/play/now` (US-283)

Spec: [invite-preview-direct-deal-design](../specs/2026-12-23-invite-preview-direct-deal-design.md). Issue #728.

1. **Manifest.** Add `/play/now` (`spa`, view `direct-deal`, tab `null`) to `route-manifest.json`. The Rust manifest test and the frontend manifest test must both pass.
2. **Source parser (Rust).** New `src/direct_deal.rs`: `source_label(query: Option<&str>) -> &'static str` over the allowlist; unit tests for each case in the spec.
3. **Span (Rust).** In `app.rs::request_span`, add a `source` field only when the path is `/play/now`, from the parser. Nothing else changes.
4. **Invite tests (Rust).** In `routes/invite.rs`, tests that the tags contain `noindex`, the generic copy in each language, and no code beyond the one in the link.
5. **Route model (web).** `routes.ts`: add the `direct-deal` view. `direct-deal-model.ts`: the pure function that gives the replace target from a deal result (`/play/bot/bidding/{id}` or `/online/private/table/{id}`), with a unit test.
6. **Screen (web).** `features/play/DirectDeal.svelte`: calls `createDealController` with `usualGame`, shows dealing, failure and Retry, and navigates with `replace`. `App.svelte` renders it for the view.
7. **i18n.** New texts through `t()` with entries in `fr.ts` and `nl.ts`.
8. **Verify.** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`; in `web/`: `npm run check`, `npm run lint`, `npm test` (which builds first, so the bundle budget is checked).
9. **Ship.** Commit signed, push to `claude/project-thread-vgwx2p`, open the PR with `Closes #728`, auto-merge, watch CI.
