# Landing pages per language (US-227)

Issue: #553.

## Problem

Someone who searches "belote en ligne", "contrée gratuite" or "belote online gratis" finds nothing of Beelot: the server
serves one single-page app whose `index.html` says "Lancez une partie de belote" in French, runs a script before it shows
any text, and has no sitemap. The app also always opens in French unless a language was chosen in Settings.

## Design

- **Where.** The server renders the pages (`crates/beelot-server/src/routes/landing.rs`), like the invite preview
  (`routes/invite.rs`): `hreflang`, the canonical link, `og:url` and the sitemap's `<loc>` must be absolute URLs, and the
  origin is the install's `BEELOT_PUBLIC_URL`, which a static file built once cannot know.
- **Paths.** One page per UI language at `/{code}` (`/fr`, `/en`, `/de`, `/it`, `/nl`, `/hr`, `/bg`, `/hy`, `/el`, `/ar`),
  each its own route (a `/{code}` pattern would catch `/favicon.svg` before the static files).
- **Content**, per language: `<html lang dir>` (right to left for Arabic), a `<title>` and meta description with the terms
  people search for in that language, an `h1`, an introduction, three `h2` sections (the games, free with no account,
  play with friends or bots), and a "Play now" link. The words name the games each audience plays in Beelot (README):
  belote, contrée and coinche in French; klaverjassen and belote in Dutch; Jass (Schieber, Coiffeur, Differenzler) in
  German and Italian; bela in Croatian; белот in Bulgarian; Bazar Blot in Armenian; Pilotta and Vida in Greek; Moroccan
  belote in Arabic (not Saudi baloot, which Beelot does not play). The "Play now" words are those of the app's dictionaries.
- **Head.** A canonical link to itself; `<link rel="alternate" hreflang>` to every language's page, itself included, and
  `x-default` to `/en`; Open Graph (`og:type`, `og:site_name`, `og:title`, `og:description`, `og:url`, `og:locale`,
  `og:image` `/og-image.png` 1200×630, `og:image:alt`) and a Twitter summary card.
- **"Play now"** links to `/play/bot?lang={code}`, the route of the app's own "Play now". The app reads `lang` when it
  starts: a known code becomes the language and is stored (it wins over an earlier choice, since the player just chose
  that page), and the parameter is removed from the address.
- **Content security policy.** No script and no inline style: the look comes from `/landing.css` (in `web/public/`, so
  the build copies it into `static/`).
- **`/sitemap.xml`** lists every page with its `xhtml:link` alternates; **`/robots.txt`** allows everything but `/api/` and
  names the sitemap. Both use the public URL.

## Tests

- Rust (`routes/landing.rs`): every language of the app's `LANGUAGES` (read from `web/src/lib/i18n/i18n.svelte.ts`, so a new
  UI language fails the test until it has its page) has a page; the `hreflang` links of every page are absolute, include
  the page itself and `x-default`, and are reciprocal; no page has a `<script`, a `style` attribute or `<style`; each has
  the "Play now" link with its code; the sitemap lists every page; text is escaped.
- Router test: `/nl` answers 200 in HTML with the content security policy; `/sitemap.xml` and `/robots.txt` answer.
- Vitest: `?lang=nl` makes Dutch the language, stores it and leaves the address without the parameter; an unknown code is
  ignored.

## Not done

Paid acquisition and posting in communities (out of scope). The texts in languages other than French and English await a
native speaker's review, as the app's other new texts do.
