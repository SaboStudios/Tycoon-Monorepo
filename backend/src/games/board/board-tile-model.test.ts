import { describe, expect, it } from "vitest";
import { applyCashDelta, computeRulesetHash, goldenRuleVectors, settleTrade } from "./board-tile-model";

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

describe("applyCashDelta", () => {
  it("returns a new state plus the event to persist for replay without mutating the input", () => {
    const input = { cash: 1000 };
    const snapshot = { ...input };

    const result = applyCashDelta(input, -250);

    expect(result.state).not.toBe(input);
    expect(result.state.cash).toBe(750);
    expect(result.event).toEqual({ delta: -250, cash: 750 });
    expect(input).toEqual(snapshot);
  });
});

describe("goldenRuleVectors", () => {
  it("returns a non-empty table of golden vectors for the tile rule family", () => {
    const vectors = goldenRuleVectors();

    expect(Array.isArray(vectors)).toBe(true);
    expect(vectors.length).toBeGreaterThan(0);
  });

  it("is deterministic so unit tests and the games-replay rebuild equality check can rely on it", () => {
    const first = goldenRuleVectors();
    const second = goldenRuleVectors();

    expect(second).toEqual(first);
  });
});

describe("settleTrade", () => {
  it("settles a pending trade", () => {
    const result = settleTrade({
      tradeId: "trade-1",
      status: "pending",
      expiresAtTurn: 10,
      currentTurn: 5,
    });

    expect(result).toEqual({ ok: true, tradeId: "trade-1", status: "settled" });
  });

  it("rejects a stale trade expired by turn", () => {
    const result = settleTrade({
      tradeId: "trade-2",
      status: "pending",
      expiresAtTurn: 5,
      currentTurn: 10,
    });

    expect(result).toEqual({ ok: false, error: "trade_expired" });
  });

  it("is idempotent and returns a no-op error for an already-settled trade", () => {
    const result = settleTrade({
      tradeId: "trade-3",
      status: "settled",
      expiresAtTurn: 10,
      currentTurn: 5,
    });

    expect(result).toEqual({ ok: false, error: "trade_already_settled" });
  });
});
  });
});
