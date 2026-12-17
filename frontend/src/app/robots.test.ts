import { describe, expect, it, vi } from "vitest";
import robots from "./robots";

describe("robots", () => {
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it("blocks all crawlers in staging/development", () => {
    vi.stubEnv("NEXT_PUBLIC_APP_ENV", "staging");
    const result = robots();
    expect(result.rules).toEqual({
      userAgent: "*",
      disallow: "/",
    });
  });

  it("allows all crawlers in production", () => {
    vi.stubEnv("NEXT_PUBLIC_APP_ENV", "production");
    const result = robots();
    expect(Array.isArray(result.rules)).toBe(true);
    const allowRule = result.rules.find(
      (rule) => rule.userAgent === "*" && rule.allow === "/",
    );
    expect(allowRule).toBeDefined();
  });
});
