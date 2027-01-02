import { describe, expect, it } from "vitest";
import { APP_ADDRESS, appBuildProblem } from "./app-address";
import { apiUrl, withAppHeaders } from "./app-build";

describe("the app's build settings", () => {
  it("a web build, with no version, is not checked", () => {
    expect(appBuildProblem("", "http://localhost:8080")).toBeNull();
    expect(appBuildProblem("  ", "")).toBeNull();
  });

  it("an app build must connect to beelot.fr only (ADR-014)", () => {
    expect(appBuildProblem("1.0.0", APP_ADDRESS)).toBeNull();
    expect(appBuildProblem("1.0.0", "https://example.org")).toContain("https://beelot.fr");
    expect(appBuildProblem("1.0.0", "")).not.toBeNull();
  });

  it("a web build keeps the page's own address and sends no version", () => {
    expect(apiUrl("/api/version")).toBe("/api/version");
    const options = { method: "POST" };
    expect(withAppHeaders(options)).toBe(options);
  });
});
