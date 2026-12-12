# Winnable Tutorial Lessons Implementation Plan

**Goal:** every tutorial lesson is won by the player's team (US-256, issue #614).

**Spec:** `docs/superpowers/specs/2026-12-12-winnable-tutorial-lessons-design.md`

## Global Constraints

- Only swap cards between hands; never touch a card of a lesson's script.
- Every lesson keeps the deck whole and its `teaches` reason.
- Commits are GPG-signed; PR titled `feat: …` with `Closes #614`, auto-merge on.

## Tasks

- [ ] Add the failing tests to `tutorial_tests.rs`: the player's team wins every lesson played out, and the player holds
  a top trump.
- [ ] Audit the six deals with the tests; record the result in the spec.
- [ ] Swap cards in the failing deals (`lead-trump`, `win-cheaply`, `follow-suit`, `cut`, `partners-trick`,
  `give-points`) until the tests pass repeatedly.
- [ ] Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`.
