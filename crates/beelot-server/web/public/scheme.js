// Applied before the page is painted (US-255), so that a chosen Day or Night, the chosen theme and a table never flash. The keys
// are those of src/lib/storage.ts, which a test compares. With System nothing is marked: the stylesheet follows the system.
try {
  const root = document.documentElement;
  const scheme = localStorage.getItem("beelot.color-scheme");
  if (scheme === "light" || scheme === "dark") root.dataset.scheme = scheme;
  const theme = localStorage.getItem("beelot.theme");
  if (theme) root.dataset.theme = theme;
  // A table is dark in both schemes: its addresses are the routes of route-manifest.json marked `preload`, which a test compares.
  if (/^\/(play\/bot\/(game|bidding)|online\/(private|public)\/table)\/[^/]+$/.test(location.pathname)) root.dataset.view = "table";
} catch {
  // Storage is blocked: the system decides, with the default theme.
}
