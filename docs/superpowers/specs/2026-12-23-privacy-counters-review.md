# Privacy review: landing-view counters (US-286, #731)

**Status: pending approval by E.** Until this review is approved and recorded here, the counters ship disabled
(`BEELOT_PRODUCT_COUNTERS` unset or `false`) and the north-star conversion stays reported as **unavailable**. Nothing
in this file approves itself: the status changes only when E writes the approval below.

## The north-star conversion shown

- Shown only when the operator has switched the counters on, which follows this review's approval. While the counters are
  off, the status page shows no ratio.
- Per source (`landing-en`, `landing-fr`, `landing-nl`): first cards over eligible landing views of the same source, with
  the counts and a percentage. `pages` (GitHub Pages) has no view count, so it is shown as **not measured**. `other` has
  no ratio.
- The ratio is computed from the in-memory totals above. It is not shown for a source with fewer than 20 eligible landing
  views ("not enough data yet"), so single visits cannot be inferred from a tiny count.

## What is counted

- **Eligible landing views** per landing page: a successful `GET /{code}` of a server-rendered landing page whose
  `Accept` header names `text/html`.
- Excluded from the count: requests with `Purpose: prefetch` or `Sec-Purpose` containing `prefetch`, and requests whose
  `User-Agent` names a crawler (contains `bot`, `crawl`, `spider` or `slurp`, case ignored).
- The label is the landing page's own fixed language code (`landing-en`, `landing-fr`, …). It comes from the code, never
  from the request. Unknown labels collapse to `other`.

## What is not counted or stored

- No client identifier, IP address, fingerprint, cookie, user agent, referrer or query value is stored or logged.
  Only a per-label total is kept, in memory, from the server's start.
- No third party, pixel or vendor. Nothing is written to the database.
- Counts reset when the server restarts; nothing is exported.
- Memory-only table sources are forgotten when the table's first card is counted, or when the server restarts.
- **Direct-deal counters** (built in this PR, off by default): per source, the number of tables dealt from a
  `/play/now?source=` link, and the number of those tables where a player plays its first card. A source is the allowlisted
  word from US-283 (`landing-en`, `landing-fr`, `landing-nl`, `pages`) or `other`; a deal without a source is not counted.
  The source is sent by the `/play/now` page with the table request and kept in memory only, with the table's id and
  deal time. An entry is dropped when its first card is counted, when it is six hours old, or when the server restarts;
  at most 4096 are remembered, and beyond that a table is dealt but its first card is not counted. The first card is
  counted once per table, whoever plays it.
- **Known limitation, under review:** the table id is a pseudonymous identifier (it is the registry's table id), and for up
  to six hours it links a deal from a source to a first card. The aggregate totals do not carry it, but the in-memory link
  is personal data under GDPR (Art. 4(5)). The reviewer asked for either a redesign that keeps no per-table identifier, or a
  documented legal basis. This decision is open; see the checklist below.

## Data subject impact

The landing-page totals are sums over all visitors of a page. They cannot be joined to a person, a session or another
count. The deal and first-card counts are also sums, but they are computed from a memory-only link between a landing
source and a table's pseudonymous identifier, kept for up to six hours (see "Known limitation" above). Within that window
the link can place one table, and through the database's saved-table records possibly one signed-in account, under a
source. So the deal and first-card counts are not "aggregate only" in the sense this section used to claim; they are
pseudonymous personal data in memory, and the review must weigh them as such. The existing "no analytics" promise in the
README and the privacy policy stays true while the counters are disabled. Before enabling them in production, the privacy policy text must be
updated and reviewed in each of its languages (see the spec's section 10).

## Operator control

- `BEELOT_PRODUCT_COUNTERS=true` turns them on; the default is off.
- The operator's status page (`/admin/status`, `BEELOT_ADMIN_TOKEN`) shows the totals, and says "off" when disabled.

## Policy text: landing-page totals (approved by E on 2026-12-24)

This paragraph holds whichever option is chosen for the deal and first-card counters, so it is drafted now. It is **not**
in `privacy-policy.json` yet: the policy describes what the server does, and the counters are off. It goes in with the
change that enables them. E approved the text on 2026-12-24 ("Approving policy and text."). The spec asks for native-speaker review of legal copy;
E's approval covers the French and Dutch text.

- **EN:** Aggregate landing-page counts. When the operator turns them on, Beelot counts how many times each landing page
  was viewed by a browser, per language, as totals since the server started. The counts keep no IP address, cookie, user
  agent or identifier, are not stored in the database, are not logged and are not sent to any third party. Prefetches and
  crawlers are not counted. Only the operator sees the totals.
- **FR:** Totaux agrégés des pages d'accueil. Lorsque l'opérateur les active, Beelot compte combien de fois chaque
  page d'accueil, par langue, a été consultée depuis un navigateur, sous forme de totaux depuis le démarrage du serveur.
  Ces totaux ne conservent aucune adresse IP, aucun cookie, aucun user agent ni identifiant, ne sont pas enregistrés en
  base de données, ne sont pas journalisés et ne sont envoyés à aucun tiers. Les préchargements et les robots ne sont pas
  comptés. Seul l'opérateur voit les totaux.
- **NL:** Geaggregeerde tellingen van de startpagina's. Wanneer de beheerder ze inschakelt, telt Beelot hoe vaak elke
  startpagina per taal door een browser is bekeken, als totalen sinds de server is gestart. De tellingen bewaren geen
  IP-adres, cookie, user agent of identificatie, worden niet in de database opgeslagen, niet gelogd en niet naar een derde
  partij gestuurd. Vooraf geladen pagina's en crawlers worden niet geteld. Alleen de beheerder ziet de totalen.

## Legitimate-interest note: deal and first-card counts

Written after the review's question on the per-table link. The reviewer should confirm it; this is the operator's
reasoning, not legal advice.

- **Purpose:** to count, in aggregate, how many direct-deal tables from each landing source reach a first card, which is
  the north-star ratio of the first-game funnel.
- **Data:** the table's pseudonymous identifier, the source label and the deal time. Kept in memory only, for at most six
  hours, dropped at the first card, at the six-hour limit, or on restart. Nothing is written to the database by this
  code. The database already links saved tables to signed-in accounts (`saved_table`, `table_seat_link`), so the link
  is not new information about a person; the counter adds only the landing source.
- **Necessity:** counting a first card once per table, and attributing it to a source, needs a per-table key for those
  six hours. Alternatives considered: a client-side increment with only the source label (no server-side once-per-table
  check, so it can be inflated), or dropping first-card counting altogether (the other option on the card).
- **Balance:** the operator's interest is measuring whether the first-game funnel works. Visitors' interest is not
  being tracked. Safeguards: off by default; memory only; six hours; the totals are the only output; the ratio is hidden
  below 20 landing views; no cookie, no third party, no client identifier.
- **Conclusion:** proportionate for the operator to enable only after this review is approved and the policy paragraph
  is published. Enabling before either is not.

## Blocking before enabling in production

- [x] The per-table link: the legitimate-interest note above is accepted (E, on 2026-12-24).
- [x] The privacy policy text is reviewed in EN, FR and NL and shipped: the landing totals and the traces paragraphs, in the data section of `privacy-policy.json` (approved by E on 2026-12-24).
- [x] The privacy review is approved by E (2026-12-24, "Approving policy and text.").

## Decision

- [ ] Approved for enabling in production: the review and text are approved; the switch `BEELOT_PRODUCT_COUNTERS` is not set, and setting it is a separate decision for E.
- [ ] Changes requested: ____

Approval is required before anyone sets `BEELOT_PRODUCT_COUNTERS=true` on the production server.
