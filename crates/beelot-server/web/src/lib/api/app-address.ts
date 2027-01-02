// The server address an app build connects to (ADR-014). CI gives it (`VITE_BEELOT_API_BASE`); the code fixes none. It must be
// an https origin: a scheme, a host and an optional port, with no path, query or user name. The Rust build (apps/shell/build.rs)
// reads the same value and applies the same rule.
export function appAddressProblem(base: string): string | null {
  if (!base) return "An app build needs VITE_BEELOT_API_BASE, the server's https address (ADR-014).";
  let origin: string;
  try {
    origin = new URL(base).origin;
  } catch {
    return `VITE_BEELOT_API_BASE is not an address: "${base}".`;
  }
  if (!base.startsWith("https://") || origin !== base) return `VITE_BEELOT_API_BASE must be an https origin such as https://host, not "${base}".`;
  return null;
}
