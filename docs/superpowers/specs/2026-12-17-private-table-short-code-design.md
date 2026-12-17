# US-252: join a private table by its short code, or by scanning it (design)

Issue #580.

## Why

A host shares a short code instead of a raw address, so that friends remember it, type it or scan it.

## Already in place

- A unique 6-character code per private table (`tables/codes.rs`), dropped with the table; join and watch are rate-limited.
- The lobby shows the code large, with "Copy" (confirmed by "Copied"), "Copy link" and "Share".
- `/join/{code}` has a link preview (title and picture) and opens the join form with the code typed in (US-212).

## What this story adds

1. **The home page takes a code.** A "Have a code?" card with the six boxes and a "Join table" button, above the game
   modes. It opens `/join/{code}`: the existing form, code filled in, cursor on the name.
2. **A QR code.** A "QR code" button in the lobby opens a sheet with the QR code of the invite link, drawn by the
   browser as inline SVG, dark on white. The library is loaded only when the sheet opens.
3. **Tests** the story names: full table refused (server), copy (component), join by code (e2e).

## Approaches

| Question | Chosen | Other | Why |
|---|---|---|---|
| Join from home | open `/join/{code}` | join at once from home | one join path; nobody is seated under a default name |
| Who draws the QR code | the browser (`uqr`, MIT, no dependencies) | the server (a Rust crate and an image route) | less code, no new route, lazy chunk |

## Decisions

- The code keeps its format (`ABC234`): `BEEL-1234` in the story is an example, and existing links keep working.
- A correct code of a full table answers "table full", which shows that the code exists. It gives no access; kept.
- New texts are translated in every UI language (`src/lib/i18n/`).

## Out of scope

Public codes for open tables; changing the existing links.
