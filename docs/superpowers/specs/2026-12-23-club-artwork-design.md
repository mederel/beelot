# Club artwork: icons, splash, theme colours and store assets (US-281)

Issue #726, Phase 23.6 story 23.6.4. Follows the program design
(`2026-12-19-complete-experience-remake-design.md`), which says that the default Club artwork regenerates the favicon,
the PWA and Android icons, the splash and theme colours, the OG image and the store assets, and that external brand
assets never change with a player's local theme.

## Decisions

- **Club Honey is the artwork.** Its colours are the Club tokens of the design: paper `#f5f0e6`, club green `#0e4f41`,
  honey `#f2b84b`, ink `#17231f`. The artwork does not follow the player's theme key or Day/Night setting.
- **Splash and theme colours.** The manifest `background_color` (the splash) becomes paper `#f5f0e6`; `theme_color`
  (the browser and status bar) becomes club green `#0e4f41`. `index.html`, the server's landing page meta tag and the
  Android `background` colour (launch screen and system bars) use the same values, so the launch looks the same
  everywhere.
- **Mark.** The owl of `favicon.svg` keeps its shape and is redrawn in the Club palette: a green lacquered tile with a
  honey body and paper wings, outlined in ink. The source is `favicon.svg`; every raster is rendered from it.
- **Rasters are rendered, not hand-drawn.** `crates/beelot-server/web/build/render-artwork.mjs` renders, with the
  frontend's Playwright and the same Chromium as the feature graphic: `icon-192.png`, `icon-512.png`,
  `icon-maskable-512.png` (the mark inside the 80 % safe zone on a full green bleed), `apple-touch-icon.png` (180 px),
  `og-image.png` (1200×630, from `build/artwork/og.html`), and the Android launcher `mipmap-xxxhdpi/ic_launcher.png`
  (192 px). The script is run by hand; the PNGs are committed, as the rest of the static assets are.
- **Store assets.** `android/store/feature-graphic.html` is recoloured to Club and rendered with the existing
  `render-feature-graphic.mjs`.
- **Unchanged:** the TWA URLs, `assetlinks.json`, the passkey relations, the manifest's paths and icon sources, and the
  route manifest. No CSS or script changes, so the bundle budgets stay as they are.

## Out of scope

- The marketing pages under `pages/` and the store screenshots of the app: those are US-282.
- Localized OG images: the program asks for them with the marketing pages; this story ships the one OG image.
- Regenerating the approved app screenshots in `e2e/screenshots`: no screen changes here, and those images are made in
  Playwright's pinned container.

## Tests

- The manifest names the Club colours, its icons exist, and no icon or manifest field depends on a theme.
- The PNGs have the sizes they are used at (192, 512, 180, 1200×630, 192), and the OG image stays under 300 kB.
- `index.html`, the landing meta tag and `colors.xml` carry the same theme and background colours as the manifest.
- The Android launch colour and the manifest's `background_color` are equal.
