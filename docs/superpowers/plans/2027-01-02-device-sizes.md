# US-308 device sizes: implementation plan

Spec: `docs/superpowers/specs/2027-01-02-device-sizes-design.md`.

1. Add the three tablet entries to `e2e/devices.ts`, each with its reason.
2. Run `e2e/matrix.spec.ts` (the list and the projects agree).
3. Run `e2e/key-screens.spec.ts` and `e2e/pages.spec.ts` on the three new projects against the built frontend.
4. Update the count of sizes in `pages/docs/layout-tests.html` (14 to 17) and regenerate the docs search index (`node tools/docs-site.mjs`).
5. Run the frontend checks: `npm run check`, `npm run lint`, `npm test`.
6. Commit signed, open the PR with `Closes #836`, set auto-merge, and list the device checks that need E.
