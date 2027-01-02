// The installed apps' build settings (US-317, ADR-012, ADR-014). The web build sets neither, so it sends no version header
// and uses the page's own address; an app build sets both (`VITE_BEELOT_APP_VERSION`, `VITE_BEELOT_API_BASE`).
export const APP_VERSION_HEADER = "X-Beelot-App-Version";
export const APP_VERSION: string = import.meta.env.VITE_BEELOT_APP_VERSION ?? "";
export const API_BASE: string = import.meta.env.VITE_BEELOT_API_BASE ?? "";

// The API's address for a request: an app build sends `/api/…` requests to its own server address.
export function apiUrl(url: string): string {
  return API_BASE && url.startsWith("/api/") ? API_BASE + url : url;
}

// The request with the app's version header, when this is an app build. Plain objects only, like the CSRF echo.
export function withAppHeaders(options: RequestInit = {}): RequestInit {
  if (!APP_VERSION) return options;
  return { ...options, headers: { ...(options.headers as Record<string, string> | undefined), [APP_VERSION_HEADER]: APP_VERSION } };
}
