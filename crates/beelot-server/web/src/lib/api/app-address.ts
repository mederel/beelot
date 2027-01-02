// The address the installed apps connect to (ADR-014): the first version has one, set at build time. Kept apart from the
// app's build settings so the build's configuration can check it too.
export const APP_ADDRESS = "https://beelot.fr";

// A build of an app (it sets a version) must use the app address; the web build sets neither and is not checked.
export function appBuildProblem(version: string, base: string): string | null {
  if (!version.trim()) return null;
  return base === APP_ADDRESS ? null : `An app build must connect to ${APP_ADDRESS} (ADR-014), not to "${base}".`;
}
