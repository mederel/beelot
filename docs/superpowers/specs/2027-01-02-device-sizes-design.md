# US-308: the layout checks cover Android and iOS tablets in both orientations

Issue #836 (phase 26). Design of the sizes part of the story; the layout checks themselves are US-201 to US-209.

## What changes

The device matrix (`crates/beelot-server/web/e2e/devices.ts`) gets three entries the app is run on and the list did not have:

- `tablet-834`: an iPad Pro 11 (and iPad Air) in portrait, 834 by 1194 px.
- `tablet-landscape-1194`: the same tablet on its side, 1194 by 834 px.
- `android-tablet-800`: a Galaxy Tab S class Android tablet in portrait, 800 by 1280 px, with a tablet user agent.

Every layout layer that runs on a tablet (key screens, pages, extremes, screenshots of the tablet size) picks them up from the list. The matrix test keeps the list honest: each entry has a reason and each project runs its device.

## What does not change

- No new screens and no new checks: this story adds sizes only.
- The desktop shell (`apps/shell/`, PR #862) is not run here. Running the same checks inside the app build on each mobile system needs Android and iOS toolchains that this repository's CI does not yet have; that part is left to the app stories (US-302 to US-307 and later).

## Checks

- `e2e/matrix.spec.ts` passes on the new list.
- The key-screen, page and extreme checks pass on the three new sizes, except the two that need the API server (`/stats`, the friend join), which fail the same way on the existing tablet size when no server runs here.

## Not checked by Claude

E checks the layout on a real tablet and a real phone (per the story).
