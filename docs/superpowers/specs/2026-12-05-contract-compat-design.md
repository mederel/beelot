# A title that tells the truth about the contract (US-256)

Issue: to open (US-256, "User story" form, labels `user-story` and `phase:N`).

## Problem

The version of a release comes from the squash-merged pull request's title (`next-version.sh`): `fix:` is a patch, `feat:` a
minor, `!` a major. Nothing checks that the title matches what the change does to what other people rely on. The golden files
of `crates/beelot-server/tests/contract/` only force a person to regenerate them: a removed field or a removed configuration
variable can ship as a patch. The `pr-title` check only requires the `breaking` label when a title already has a `!`.

## Design

A step of the `pr-title` workflow (it already runs on `edited`, `labeled` and `unlabeled`, which `ci.yml` does not) compares
the contract files of the merge base with the pull request's, with `.github/scripts/contract-diff.mjs`, and fails when the
title asks for a smaller bump than the difference needs.

- **The contract** is `crates/beelot-server/tests/contract/*.json`:
  - the example snapshots (`api_contract.rs`, unchanged), what the frontend reads;
  - new, `config.json` (`tests/config_contract.rs`): every `BEELOT_*` variable `Config::from_vars` reads, with its kind (text,
    url, address, flag, list, path) and its default, what operators rely on. The same `UPDATE_CONTRACT=1` rewrites it. A second
    test reads `config.rs` and fails when a variable it reads is not listed, so the file cannot silently miss one.
- **Snapshots are compared by shape** (keys and types of the values, array items merged), not by value: the values depend on
  the example's deal, and a change of the shuffle would otherwise be a major. A `null` says nothing about a type.
- **Rules.** Breaking (major, a `!` title, and the existing rule gives it the `breaking` label): a removed or retyped field, a
  removed file, a removed variable, a variable whose kind or default changed. Additive (minor, `feat` or `!`): a new field,
  file or variable. Otherwise any title.
- **Escape hatch.** The label `contract-ok`, set by a person who read the report, turns the check off for an example that
  changed and not the contract. The job logs a notice when it is used. It must be created in the repository
  (`gh label create contract-ok`).
- The script is pure Node with no dependency, run with the version of `.node-version`. It prints each difference, so the log
  says what to fix.

## Tests

- `crates/beelot-server/frontend-tests/contract-diff.test.cjs` (run by the `lint` job): the shape comparison (removed, added,
  retyped, null, empty arrays, merged items), the configuration comparison, the bump of a title (same rules as
  `next-version.sh`), the judgement, the script's exit code on two folders, and the repository's own files against themselves.
- `tests/config_contract.rs`: the golden file, and the list of variables against the source.

## Not done

- A value whose meaning changes with the same shape (an enum value renamed) and a field no example shows are not seen.
- `OTEL_*` variables are the exporter's, not Beelot's; the REST routes and the event stream are covered only through the
  snapshots they carry.
- The `pr-title` job is only a required check if the ruleset lists it; to be checked in the repository settings.
