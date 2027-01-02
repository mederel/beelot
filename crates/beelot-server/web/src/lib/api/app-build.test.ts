import { describe, expect, it } from "vitest";
import { appAddressProblem } from "./app-address";
import { apiUrl, withAppHeaders } from "./app-build";

describe("the app's server address (ADR-014)", () => {
  it("is given by CI, as an https origin", () => {
    expect(appAddressProblem("https://example.org")).toBeNull();
    expect(appAddressProblem("https://example.org:8443")).toBeNull();
  });

  it("fails without an address, and with anything but an https origin", () => {
    expect(appAddressProblem("")).toContain("VITE_BEELOT_API_BASE");
    expect(appAddressProblem("http://example.org")).not.toBeNull();
    expect(appAddressProblem("example.org")).not.toBeNull();
    expect(appAddressProblem("https://example.org/api")).not.toBeNull();
    expect(appAddressProblem("https://example.org/")).not.toBeNull();
    expect(appAddressProblem("https://user@example.org")).not.toBeNull();
    expect(appAddressProblem("not a url")).not.toBeNull();
  });
});

describe("the web build keeps the page's own address and sends no version", () => {
  it("leaves the requests as they are", () => {
    expect(apiUrl("/api/version")).toBe("/api/version");
    const options = { method: "POST" };
    expect(withAppHeaders(options)).toBe(options);
  });
});
