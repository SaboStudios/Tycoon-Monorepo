import { describe, expect, it } from "vitest";
import { isLikelyUserRejectedError } from "./errors";

describe("isLikelyUserRejectedError", () => {
  it("returns true when the wallet declines signing", () => {
    expect(isLikelyUserRejectedError(new Error("User rejected the request"))).toBe(true);
    expect(isLikelyUserRejectedError(new Error("User denied transaction signature"))).toBe(true);
    expect(isLikelyUserRejectedError(new Error("User canceled"))).toBe(true);
  });

  it("returns false for non-rejection errors", () => {
    expect(isLikelyUserRejectedError(new Error("Network request failed"))).toBe(false);
    expect(isLikelyUserRejectedError(new Error("Insufficient funds"))).toBe(false);
    expect(isLikelyUserRejectedError(null)).toBe(false);
    expect(isLikelyUserRejectedError(undefined)).toBe(false);
  });
});
