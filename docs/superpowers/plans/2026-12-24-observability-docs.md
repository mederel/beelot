# Observability docs (US-294) implementation plan

1. Read the merged code for the span rule, the allow-listed log fields, the normal log lines and the browser traces default
   (#775, #776, #777, #781, #782, #783, #786, #787).
2. `pages/docs/opentelemetry.html`: add the database-failure span rule and a paragraph on the normal activity lines.
3. Check the privacy policy's traces paragraph against those fields; it already matches, so leave it as it is.
4. Run `node tools/docs-site.mjs` so the search index matches the edited page, then `node tools/docs-site.mjs --check`.
5. Commit signed, open the pull request with `Closes #772`, turn on auto-merge.
