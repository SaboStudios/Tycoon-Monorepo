import { describe, expect, it } from "vitest";
import { computeRulesetHash } from "./board-tile-model";

describe("computeRulesetHash", () => {
  it("is deterministic for the canonical ruleset", () => {
    const first = computeRulesetHash();
    const second = computeRulesetHash();

    expect(first).toBe(second);
    expect(first).toMatch(/^[a-f0-9]{64}$/);
  });

  it("changes when the ruleset changes so stale replays/actions can be rejected", () => {
    const canonical = computeRulesetHash();
    const altered = computeRulesetHash({ ...canonicalRuleset(), tileCosts: { ...canonicalRuleset().tileCosts, 0: 999 } });

    expect(altered).not.toBe(canonical);
  });
});
