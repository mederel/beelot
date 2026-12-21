# Design: idempotent table creation for direct deal (deferred)

**Status:** deferred. Extracted unchanged on 2026-12-20 from §5, §8 and §9 of the [first-game slice](2026-12-19-first-game-funnel-design.md), after the owner accepted the [design review](2026-12-20-remake-design-review.md) proposal to take it out of US-268 (issue #707). Its user story is US-269 (#710), which starts only with evidence; its tasks are kept in the [deferred plan](../plans/2026-12-20-idempotent-table-creation.md).

## 1. Why it is deferred, and when to resume it

The protocol below lets an automatic retry or a page refresh recover the exact table and token after a lost `POST /api/tables` response, with no duplicate. The first-game funnel does not need it: a lost response leaves at worst an unused bot table or lobby that idles out, which is today's exposure too. US-268 ships direct deal with one in-flight request per tap, the existing 12-second timeout and an explicit Retry that creates a new table.

Resume this work only with evidence: operational data showing lost creations, orphan tables or duplicate private lobbies causing real harm, or a later feature (such as Phase 23.7's public `/play/now`) whose review requires refresh recovery. The story must then re-check every reference below against the code of that time: §-references inside the extracted text point at this document, and "the slice" means the first-game slice as amended.

## 2. Direct-deal idempotency contract

The existing `POST /api/tables` body and response **schema** remain unchanged. An optional `Idempotency-Key` header is additive. A conforming client may automatically retry for **24 hours**, but same-table recovery lasts only while the table is inside its existing idle/retention lifetime and its access has not been revoked. Otherwise the server returns `410 idempotency-expired` and the player must explicitly start a new game. Minimal server tombstones remain for **48 hours**.

| Protocol constant | Value | Meaning |
| --- | --- | --- |
| `recoveryWindowSeconds` | `86400` | Maximum automatic-retry/replay window; it does not extend a table’s life |
| Tombstone retention | `172800` seconds (48h) | Nightly deletion boundary for tombstones and stale `creating` records |
| Creation lease | 30s | Must exceed the additive 10s server write timeout and the client’s existing 12s request timeout |
| Creation write timeout | 10s | Additive server bound for the reliable write receipt and per-shard flush, leaving response time inside the client’s 12s timeout |

These are protocol constants tested with fake clocks, not deployment estimates.

### 2.1 Capability negotiation and exact client intent

1. The additive backend exposes `idempotentTableCreation: boolean` and `recoveryWindowSeconds: 86400` through `/api/version`, controlled by `BEELOT_IDEMPOTENT_TABLE_CREATION` (default `false`). Once those fields exist, the version response is `Cache-Control: no-store`. The client fetches it with `cache: "no-store"`, excludes it from service-worker precache/runtime caches and never persists the result. It re-reads the capability immediately before **every** idempotent POST—initial send, automatic Retry and refresh recovery. A cached `true` response therefore cannot authorize a header after rollback.
2. Only a 2xx valid-JSON response can authorize the header; it must contain `idempotentTableCreation: true` and exactly `recoveryWindowSeconds: 86400`, and the browser must provide both `crypto.getRandomValues` and `crypto.subtle.digest`. A 2xx valid response with absent/false/mismatched fields, or unavailable Web Crypto, definitively selects legacy explicit Setup, sends no header and clears the automatic intent. **Any non-2xx response**, including a parseable JSON error/proxy body, is transient, as are unreachable, unparseable, non-JSON/proxy-HTML or otherwise unreadable 2xx responses: they send no POST, preserve the intent until expiry and show an inline Retry, honoring any `Retry-After`; Retry must revalidate capability first. When the compatibility build disables the capability, a request that nevertheless supplies the header gets `409 idempotency-unsupported` and creates nothing; header-less creation is unchanged.
3. Generate 32 random bytes with Web Crypto and encode the secret as unpadded base64url (43 ASCII characters). Treat it as a bearer secret with the same protection as `Authorization`. Build the payload with `createRequest`, including every seat/owner name, and serialize once with `JSON.stringify`. Persist `{version: 1, secret, bodyText, fingerprint, createdAt, expiresAt, state: "pending"}` in `beelot.direct-deal-intent` **before** sending. `expiresAt = createdAt + 24h`; `fingerprint = SHA256("beelot/create-body/v1" || 0x00 || bodyText UTF-8 bytes)`, exactly the server algorithm below. The server’s own `recovery_expires_at` remains authoritative; a `410` clears the local intent.
4. Add `api.createTableRaw(bodyText, key)`: it sends `bodyText` itself, not a fresh serialization, with the current JSON Content-Type, CSRF behavior and 12s timeout, plus `Idempotency-Key`. Never put the secret in a URL, log, analytics event or error report.
5. Before the earlier of local/server expiry, network/5xx, `429` and in-progress Retry uses the same `bodyText` and secret only after a fresh successful capability check, honoring `Retry-After`. Validation and CSRF failures preserve choices and stop automatic submission; `409 idempotency-conflict`, `409 idempotency-unsupported` and `410` clear the automatic intent, while `409 idempotency-in-progress` remains retryable under the rule above. No error path blindly creates a replacement.
6. On success, pass the response through the existing API `access()` session-token write. The additive raw API lives in `client.ts` and uses a checked `access`/`saveTableSession` path: `writeJson`’s boolean result must be checked rather than discarded, with no second token writer. Clear the pending intent **only after that write is verified**, then update Recent/setup memory and navigate. If the session-token write fails, retain the intent and show recovery UI so a retry can obtain the same token. A deliberate new game creates a fresh secret and intent.
7. At expiry the client clears/expires the local intent and never automatically submits it, even if a tombstone remains. It offers reviewed Setup or an explicit new game with a fresh secret.

### 2.2 Exact server bytes, fingerprint and token derivation

The create handler preserves the current middleware `limits::size::limit` and axum body-limit behavior, including declared and streamed bodies. Its raw-`Bytes` extractor reproduces the current `ApiJson` Content-Type check (including `application/*+json`), maps body-read/length rejections to the current 413 and Content-Type/JSON failures to the current 400, then deserializes `CreateRequest` from those same bytes with `serde_json::from_slice`. The existing middleware ordering remains: its size check runs before extraction. Contract tests pin wrong/missing Content-Type, JSON suffix types, malformed JSON and declared/streamed over-limit bodies rather than assuming a new precedence.

A present key must be exactly 43 unpadded base64url characters decoding to 32 bytes; an invalid key, or an `Idempotency-Key` header supplied more than once, gets the existing 400 and creates nothing. A previously seen key follows §2.3.1 rather than being rejected as “repeated.” A missing key selects the unchanged header-less path. For validated raw header bytes `K`, exact body bytes `B`, 16 UUID bytes `T`, and recorded `actor_code` bytes `A` (`device` for `kind: "LOCAL"`, `seat:0` for `kind: "PRIVATE"`):

```text
key_hash     = SHA256("beelot/create-intent/v1" || 0x00 || K)
request_hash = SHA256("beelot/create-body/v1"   || 0x00 || B)
player_token = base64url_no_pad(
                 SHA256("beelot/table-access/v1" || 0x00 || T || A || 0x00 || K)
               )
```

`player_token` is 32 bytes encoded as 43 characters, matching the current shape. The table stores only its ordinary SHA-256 token hash through existing token persistence. The intent stores no raw `K`, no `B` and no plaintext `player_token`.

On replay of a `complete`, unrevoked record inside its recovery window, the server recomputes the token from supplied `K` and recorded `T`/`A`, then follows the live/restore-on-demand lookup in §2.4. It verifies that the token hash currently belongs to **any actor at that same table**; the recorded actor is the derivation input, not a permanent seat, so a legitimate seat move does not invalidate the token. A missing token, revoked marker, mismatched table or table beyond its existing lifetime gets `410 idempotency-expired`; the server never issues a replacement or repairs a missing token. It returns the same table ID, token and still-matching private invite code. A complete code never changes.

### 2.3 Persistent lease, invite locking and atomic durable completion

Add migration `0021_table_creation_intent.sql`. The record contains `key_hash` (primary key), `request_hash`, nullable `table_id`, nullable `actor` stored as the `actor_code` string, nullable `account_id` copied from `session.account()`, nullable `invite_code`, `status` (`creating`, `complete`, `expired`, `erased`), `lease_expires`, `token_write_confirmed`, `access_revoked`, `created_at`, `recovery_expires_at` and `tombstone_expires_at`. Indexes cover `table_id`, `account_id` and non-null `invite_code`; the last is unique. It contains no plaintext key, body or player token. Here `token_write_confirmed` means that the single atomic origin+token write described below is confirmed durable.

On insert, `created_at` is the server clock’s now, `recovery_expires_at = created_at + 24h`, `lease_expires = created_at + 30s`, `tombstone_expires_at` is null, `token_write_confirmed = false` and `access_revoked = false`.

Creation uses this sequence:

1. Parse the exact bytes and compute hashes. For an existing key, compare request hash **before** semantic validation: a different body gets `409 idempotency-conflict`; a complete matching record replays under §2.2; an expired/erased tombstone or revoked record gets `410`. A `creating` record whose lease elapsed keeps its recorded IDs and revalidates the same body. An unexpired lease gets `409 idempotency-in-progress` with `Retry-After` rounded up to the remaining lease seconds.
2. For a new key, validate with existing pure validators. Prepare a UUID **without incrementing counts**. Do not precompute a private invite code outside the registry lock.
3. Atomically insert/acquire the lease using unique `key_hash`. One worker wins the conditional compare-and-swap for a `creating` record whose lease elapsed. Startup marks the previous process’s interrupted leases recoverable **before restoring tables or accepting traffic**.
4. Introduce a registry-wide `TableRegistry::creation` async mutex, distinct from the existing matchmaking mutex. Header-less `create_private`, idempotent private creation/replay restoration and private restore insertion all take it; startup restoration runs before traffic. The critical section reserves capacity, checks the live registry and intent reservations, generates a code, inserts it with **insert-if-absent** semantics and records it in the intent before the first response. A pre-complete collision generates a fresh code and atomically updates the intent; a complete code never changes and no path overwrites a live mapping. The non-null unique index backs idempotent reservations. The deployment assumption remains one server process per database, as the live registry/code map is in memory; the database index is not represented as a multi-replica lock.
5. The additive registry/spawn path accepts the prepared UUID/code and derived token. Its **first origin write and derived-token write are one `Change` and one database transaction**. Concretely, the derived hash/actor enters through `Resume.tokens`, and an idempotent variant of `task::spawn` makes its first `task.save()` reliable and returns the write receipt; the current separate fire-and-forget `issue_token()` enqueue is not used for this path. Header-less creation keeps its current behavior.
6. Add an explicit reliability mechanism rather than treating queue drain as durability:
   - `TableStore::save` and `remove` return `Result<(), SaveError>`; existing fire-and-forget callers retain their log-and-continue behavior.
   - `Writer::try_change(...) -> Result<WriteReceipt, WriteRefused>` reports a full/closed queue instead of dropping the write. The receipt resolves with the actual database commit result, not merely enqueue success.
   - New `Writer::flush_shard(table)` uses the existing `Writer::shard(table)` index as a **per-shard** ordering barrier, not the current all-shard `flush()`. The write receipt is authoritative for this table’s own database commit; the flush is authoritative only for shard ordering. Both share one 10s deadline. A flush failure after the receipt committed still leaves `creating`, and retry reconciles through get-by-id. `Writer::try_remove` provides the equivalent confirmed removal path for intent-bearing tables.
   - Queue refusal, write failure, receipt failure, flush failure or timeout leaves the record `creating` with `token_write_confirmed=false` and returns a retryable error; it never marks `complete`.
7. Only after that durability evidence may the server set `token_write_confirmed = true` and `status = complete`. A crash after the atomic commit but before this marker leaves `creating`; retry uses the additive `DbTableStore` get-by-id query to verify the same origin/options and derived token hash, then marks complete without recreating or rewriting anything. If no origin exists, retry may perform the same prepared atomic write once. An origin without its derived token, or a mismatched token/origin, gets `410` and is never “repaired”; the atomic write makes that state abnormal rather than a normal crash window.
8. Revocation and removal have explicit async ordering:
   - **Client-only Forget is not a server revocation.** It clears local resume/intent state and adds no API call or server interaction. Registry-initiated and idle table removal follow the async path below; account erasure follows §2.4.
   - For an intent-bearing table, additive async `Removal::remove_intent` is awaited in `Task::run`’s normal async exit and in the act/wake/release removal paths **before** `Drop`. It is idempotent across those await sites: repeated calls re-check the live map/intent status, counts and codes are removed at most once, a late call never removes another table’s code, and the marker commit, tombstone transaction and `try_remove` are each safe to repeat. It awaits the direct `access_revoked = true` commit, not through the `Writer` queue, then the confirmed `try_remove`/per-shard barrier before success. Marker failure aborts before in-memory cleanup with table/token unchanged and retries; removal failure after the marker keeps access revoked and retries. Normal exit does not reach `Drop` until persistent removal succeeds. For these tables `Drop` retains only in-memory map/count/code cleanup and performs no database or queue work. An accidental panic on an intent-bearing table leaves its saved row restorable within the earlier lifetime cutoff because `Drop` does no queue work—a deliberate divergence from a header-less panic, whose `Drop` still queues removal. Server cancellation follows the existing cancellation guard and leaves the saved row for normal startup restoration in both paths. The lifetime cutoff and purge tombstone bound both cases; neither is represented as a deliberate player revocation or allowed to hold shutdown open indefinitely.
   - For `Action::Leave`, seat release and `release_account` on an intent-bearing table, the task retains the action slot and applies the existing rules through additive pure prevalidation, so the state cannot change before apply. A refusal produces no marker and no mutation; apply’s own refusal atomicity is characterization-tested. After valid prevalidation, it awaits the direct marker commit **before** `table.apply` or token revocation; marker failure returns a retryable error with table and token unchanged. If the subsequent apply defensively fails, the token is not revoked and a direct compensating transaction clears the marker before the original refusal is returned. Compensation may clear only a `creating`/`complete` marker and never an `erased`/`expired` tombstone or a removal already in progress. If compensation itself fails, the marker remains fail-closed, the token is not revoked, and the error/operator log makes the recovery-unavailable state explicit. Other action-driven revocations use this same validate → marker → apply/revoke → compensation ordering.
   - Within this idempotent protocol, revoked access and every record with a missing token get `410`; no interrupted-write repair or replay can resurrect them. Existing header-less table-action token persistence remains unchanged and separately characterized rather than being given a new guarantee here.

### 2.4 Restore-on-demand, tombstones, expiry and account erasure

When a complete or durably written `creating` record’s table is absent from the live registry, the server uses the additive `DbTableStore` get-by-id query:

- A database/read failure returns a retryable error and changes no state.
- No saved row, or a row beyond the earlier applicable `idle_expiry`/retention cutoff, produces an `expired` tombstone and `410`; an old saved row is not revived merely because nightly purge has not run yet. If the tombstone write itself fails, the server returns a retryable error and still does not restore the row.
- A row still inside the earlier applicable lifetime cutoff is revived under `TableRegistry::creation` with the same ID, options, token hashes and invite code, before actor verification and replay. The mutex re-checks the live map and reserves capacity exactly once; capacity refusal leaves the saved row/intent unchanged and returns the current retryable `CapacityExceeded`. Startup restoration uses the same insert-if-absent and count-reconciliation helper, never double-counting a live table. If the revived invite code is already held by another live table, insert-if-absent fails with `409 idempotency-conflict`: no mapping is overwritten and the table is not revived. Restart recovery therefore returns the same access only while the table still lives and its capacity/code identity is intact.

Normal table removal and retention **do not cascade-delete the intent**:

- Intent-bearing live removal uses the confirmed `Writer::try_remove` path after its direct revocation marker. `DbTableStore::remove` becomes one transaction that marks the intent `expired`, sets `access_revoked=true`, minimizes it and deletes `saved_table`. The retention `purge` becomes one transaction: select doomed IDs, tombstone their intents, then delete their saved tables. Queue refusal or transaction failure is returned/retried and logged. For live removal the direct marker still forces `410`; after a purge rollback, the get-by-id lifetime check refuses late restoration with `410`. Nightly removal is retried rather than silently claiming minimization.
- A tombstone nulls `table_id`, `actor`, `account_id` and `invite_code` and sets `tombstone_expires_at = now + 48h`. Only key/request hashes, status, non-personal durability/revocation flags and timestamps remain.
- Account erasure first selects intents by `account_id` **or** by `table_id` through the account-table/`table_seat_link` index, including `creating` rows whose `table_id` is still null. In the same transaction, before account links are removed, it marks them `erased`, sets `access_revoked=true`, minimizes them and sets their tombstone expiry. After commit, the existing `registry.release_account` revokes live seats. This closes both the null-table and live-table erasure paths.
- While a tombstone or revocation marker exists, replay returns `410 idempotency-expired`; the key is not mistaken for a first-time key. The client clears its intent and requires an explicit new action.
- The nightly job deletes only `expired`/`erased` tombstones whose `tombstone_expires_at <= now` and stale `creating` records whose `created_at <= now - 48h`. A `complete` record remains while its table is active, although replay after `recovery_expires_at` returns `410`. A complete revoked record whose removal transaction failed remains for the retrying removal job; it is not deleted as though minimization had succeeded.
- After 24 hours a conforming client has stopped and cleared/expired the intent. After 48 hours an old key may be indistinguishable from a new one, but no conforming client sends it automatically; any later request is an explicit new action with a fresh client secret. The no-duplicate guarantee covers conforming automatic behavior, not a malicious caller replaying credentials manually.
- Add additive `AppError` 410 and specific in-progress/unsupported responses carrying the required headers; current `Conflict` does not provide `Retry-After`. `idempotency-conflict`, `idempotency-in-progress`, `idempotency-expired` and `idempotency-unsupported` use the normal localized message catalogue.

### 2.5 Rate limiting and concurrency

Every POST attempt, including a known replay, consumes the existing general and creation budgets; every capability GET consumes the existing general request budget. There is **no** header-based bypass. A `429` retries the same intent after `Retry-After`, never with a fresh key and never beyond expiry. Concurrent same-key calls produce one lease holder and in-progress responses for the others. Invite-code insertion, prepared-table checks and restore-on-demand insertion occur inside the creation critical sections above, so concurrent codes cannot be overwritten.

### 2.6 Recovery matrix

| Case | Required result |
| --- | --- |
| Double click/tap | One pending submission and one table |
| Response lost, then Retry inside 24h while the table lives | Fresh capability check, then same table ID and same derived player token |
| Capability read fails transiently | No POST; intent preserved and explicit Retry revalidates first |
| Refresh with seat/owner names | Exact persisted `bodyText` and domain-matched fingerprint are reused |
| Same key, changed bytes | `409 idempotency-conflict`; no table created |
| Concurrent same-key requests | One lease holder; others receive in-progress/`Retry-After` and create nothing |
| Restart after durable completion, table still inside its lifetime | Persistent record + get-by-id/restore-on-demand returns the same access |
| Saved table absent or beyond its existing idle/retention lifetime | `expired` tombstone/`410`, never late resurrection |
| Crash after atomic origin+token commit but before `complete` | Verify durable rows and mark complete without recreating or rewriting |
| Queue refusal/write/flush failure before atomic commit | Remain `creating`; a later retry performs the prepared atomic write at most once |
| Origin without derived token, or mismatched durable rows | `410`; no partial-token repair |
| Token deliberately revoked, table removed or account erased | Direct `access_revoked`/tombstone blocks replay; `410`, never resurrection |
| Owner moved seats | Token hash is accepted under its current actor at the same table; recorded `seat:0` remains only the derivation input |
| Leave marker failure or defensive apply failure | Marker failure leaves table/token unchanged; apply failure does not revoke the token and compensation clears the marker, or fails closed with an explicit error |
| Restore capacity or invite-code collision | Capacity refusal changes no count/row and is retryable; a code collision returns `409` without overwrite or revival |
| `429` or in-progress | Same intent after `Retry-After` and a fresh capability check, never beyond expiry |
| Validation error or CSRF 403 | Choices preserved; automatic submission stops and explicit guidance is shown |
| Table purged or recovery window elapsed | `410`; clear intent and require explicit new action. A purged/expired table also receives its tombstone |
| Tombstone older than 48h | Conforming client already expired at 24h and sends no automatic request |
| New client, old/rolled-back server or stale cached capability | `no-store` revalidation sends no header/automatic POST: definitive false opens legacy Setup; a transient/non-2xx read preserves the intent for explicit revalidated Retry |
| Old client, new server | Header-less behavior is unchanged |
| Wrong/missing JSON Content-Type, malformed JSON or over-limit body | Current 400/413 behavior and middleware ordering are preserved |
| Web Crypto unavailable outside a secure context | Legacy Setup, no header and no automatic retry |
| Deliberate new game | Fresh intent and a new table |

### 2.7 Cache, telemetry and header threat model

Initial and replayed **idempotent** creation responses receive `Cache-Control: no-store`. Header-less requests retain the current handler path and current `no-cache` behavior. The capability response and client fetch follow §2.1’s stronger `no-store`/network-only rule. Raw keys, exact bodies, player tokens and access responses are excluded from Beelot’s logs, traces, browser telemetry and product counters; the current traces already structurally exclude headers and must stay that way.

`Idempotency-Key` is now a bearer secret at creation, equivalent in sensitivity to `Authorization`. HTTPS and header redaction are required at Beelot and documented reverse proxies; operator documentation explicitly names both headers as never-log values. This adds a creation-header exposure to the existing Authorization-header threat model rather than pretending intermediaries are trusted.

### 2.8 Blocked session storage and local expiry

If the intent cannot be persisted, same-page double-submit protection and in-memory Retry still work, but refresh recovery cannot be promised. Before any POST, the UI explains this and requires **Continue without refresh recovery** or cancels to Setup. Every in-memory Retry still revalidates capability. After a refresh in that degraded mode, it does not auto-create; it asks for an explicit new action.

At 24 hours the client clears/expires the local intent and never automatically submits it, even if a tombstone remains. The table’s existing idle/retention lifetime can end recovery earlier; the UI then explains that the attempt expired and offers reviewed Setup or an explicit new game. Session storage lasting longer than a table therefore cannot cause an automatic replacement.


## 3. Acceptance tests (extracted from the slice's §8)

### Rust/API contracts

- No-header creation retains its current body/response/schema/cache behavior. Capability-disabled creation rejects a supplied header with `409 idempotency-unsupported` and creates nothing.
- `/api/version` capability responses are `no-store`; client fetches use `cache: "no-store"` and the service worker never caches them. A fake-cache/fake-clock rollback test proves a stale cached `true` cannot authorize a header. Every initial send/retry/refresh revalidates; every non-2xx response (including parseable JSON errors), unreachable, unparseable and proxy-HTML responses are transient, send no POST and preserve the intent.
- Published test vectors for `key_hash`, `request_hash` and `player_token`; invalid keys and multiply supplied `Idempotency-Key` headers fail closed, while a previously seen valid key follows replay; no plaintext key/body/token appears in the intent row, saved tokens, logs or telemetry.
- Raw-body contract tests preserve declared/streamed size limits, middleware ordering, wrong/missing Content-Type, `application/*+json`, malformed JSON and the current 400/413 mappings.
- Same key/body returns the same access and one table while the table lives; changed bytes return `409`, including meaning-equivalent but byte-different JSON. Seat/owner names survive refresh.
- Fake-clock lease tests cover the 30s lease, rounded `Retry-After`, one winner after lease elapsed, startup recovery before traffic, the 10s server write timeout inside the client’s 12s timeout, the 24h replay cutoff and 48h tombstone/stale-`creating` deletion boundaries. A complete active-table record is not nightly-purged merely because its replay window elapsed.
- Reliable-writer fault injection covers full/closed queues, database save error, receipt failure, per-shard flush failure and timeout. Each leaves `creating` + `token_write_confirmed=false`, returns a retryable error and never marks complete. Tests prove the origin and derived token share one atomic transaction, a crash after commit/before `complete` only verifies and marks, and origin-without-token/mismatch returns `410` without repair.
- Concurrent private creation across header-less, idempotent and restore paths takes `TableRegistry::creation`; insert-if-absent never overwrites a live code, pre-complete collisions update the intent atomically and complete codes never change.
- Restore-on-demand returns the same access inside the earlier idle/retention cutoff; absent/expired saved rows become tombstones with `410`; database failure is retryable without state changes. Capacity is reserved exactly once, startup never double-counts, and an invite-code collision returns `409` without overwrite/revival. A seat move accepts the same token under its current actor at the same table.
- Every server revocation call site writes `access_revoked` directly before access removal/success. Tests prove `Task::run`’s async exit performs marker/confirmed removal before `Drop`, while `Drop` does no intent-bearing database work. Leave/seat-release tests cover pure prevalidation, apply-refusal atomicity, marker failure with unchanged table/token, defensive apply failure, the ban on clearing erasure/tombstone/removal markers, and compensation failure failing closed. Client-only Forget adds no API call. Double-invocation tests cover act-plus-exit removal after success and after failure, including count/code idempotence. Panic/cancellation tests pin the intent-bearing restorable row, the different header-less panic removal and bounded purge. Revoked access and missing tokens return `410`. Account erasure covers both `account_id` rows with null `table_id` and `table_id`/account-link rows before links are removed.
- Intent-bearing removal uses confirmed write/remove receipts. Tombstone/remove and purge transactions roll back cleanly on injected failure; the live-removal revocation marker or the post-purge lifetime check still forces `410`, nightly retries remain visible and no silent queue drop or false minimization is claimed.
- Every POST attempt, including replay, consumes general/creation budgets; capability GETs consume the general budget. Validation and CSRF 403 stop automatic submission. Idempotent responses are `no-store`; in-progress/unsupported responses carry their specified status/headers.
- The post-`0021` capability-disabled compatibility server+static artifact starts against a database where `0021` is already applied, rejects idempotent headers and still runs intent aging. A pre-`0021` binary is explicitly not a valid rollback target after that migration.


### Browser

- Refresh/Retry/double-submit produce one table and token while the table lives; a deliberate new game produces a fresh one; blocked session storage requires explicit degraded-mode consent. A failed session-token write retains the intent for recovery instead of clearing it.
- Capability false/absent or Web Crypto unavailable selects explicit Setup with no header and no automatic retry.
- Exact intent serialization, fingerprint stability, blocked-session consent and unavailable-Web-Crypto fallback.

## 4. Release and rollback (extracted from the slice's §9)

1. **Phase 23.0 compatibility release:** ship the classified manifest work and `/games → /play/bot` with the current legacy UI. This pre-`0021` artifact is a rollback target only until the additive migration is applied.
2. **Additive backend compatibility release:** land migration `0021`, the reliable writer/intent store, restore/removal/retention jobs and `/api/version` fields with `BEELOT_IDEMPOTENT_TABLE_CREATION=false`, while continuing to ship the legacy static UI. Document the new configuration variable in `pages/docs/configuration.html`. This **post-`0021` server+static artifact becomes the mandatory rollback target** once the migration runs; its startup against an already-migrated database is a release gate. Header-less behavior is unchanged and a supplied idempotency header is rejected without creating a table.
3. **UI slice:** enable the capability and release the new static UI only after every acceptance test and reviewed translation is ready. Retain the step-2 compatibility artifact immediately deployable.
4. **Rollback:** redeploy the step-2 server and static artifact together with the capability disabled; never return to a pre-`0021` binary after migration. Fresh `no-store` capability reads make cached new clients fail closed to legacy Setup on a definitive refusal or preserved-intent explicit Retry on a transient read, and any header that nevertheless arrives is rejected. Active tables and saves remain valid. Intent rows are inert to creation/replay while disabled, but the retained nightly job continues the same 24h/48h aging rules; they are not erased or resurrected. A later re-enable uses fresh client intents after the definitive disabled response cleared automatic ones.
5. **Phase 23.7:** expose `/play/now` only after this slice’s recovery evidence is accepted and its own compatibility artifact containing `/play/now → /play/bot` is deployable. Apply the same post-migration server+static rollback rule.
