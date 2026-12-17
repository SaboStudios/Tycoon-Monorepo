import { describe, expect, it, vi } from "vitest";
import sitemap from "./sitemap";

describe("sitemap", () => {
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it("returns an empty sitemap in staging/development", () => {
    vi.stubEnv("NEXT_PUBLIC_APP_ENV", "staging");
    expect(sitemap()).toEqual([]);
  });

  it("returns the public routes in production", () => {
    vi.stubEnv("NEXT_PUBLIC_APP_ENV", "production");
    const result = sitemap();
    expect(Array.isArray(result)).toBe(true);
    expect(result.length).toBeGreaterThan(0);
    expect(result[0].url).toContain("http://localhost:3000");
  });
});
