# Club artwork (US-281) — implementation plan

Spec: `docs/superpowers/specs/2026-12-23-club-artwork-design.md`.

1. Recolour `crates/beelot-server/web/public/favicon.svg` to the Club palette (same geometry).
2. Add `crates/beelot-server/web/build/artwork/og.html` and `render-artwork.mjs`; run the script to regenerate
   `icon-192.png`, `icon-512.png`, `icon-maskable-512.png`, `apple-touch-icon.png`, `og-image.png`, and
   `android/app/src/main/res/mipmap-xxxhdpi/ic_launcher.png`.
3. Set the manifest's `background_color` and `theme_color`, `index.html`'s theme-color, `landing.rs`'s theme-color meta
   and Android's `colors.xml` `background` to the Club values.
4. Recolour `android/store/feature-graphic.html` and re-render `feature-graphic.png`.
5. Extend `crates/beelot-server/web/tests/page.test.ts` with the manifest colour, icon size and theme-independence checks.
6. Run `cargo test -p beelot-server --test skeleton` (the manifest and asset routes) and the web unit tests that read
   the public folder; check the PNGs by eye.
7. Commit (signed), push to `claude/project-thread-45g3bm`, open the PR with `Closes #726`, and turn on auto-merge.
