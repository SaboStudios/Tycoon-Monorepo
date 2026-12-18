import { describe, expect, it, vi } from "vitest";
import { useGameBoardLogic } from "./useGameBoardLogic";

describe("useGameBoardLogic", () => {
  it("returns a minimal static snapshot of placeholder game board state", () => {
    const state = useGameBoardLogic();
    expect(state.currentPlayer).toBe(state.players[0]);
    expect(state.players).toHaveLength(2);
    expect(state.board).toHaveLength(8);
    expect(typeof state.rollDice).toBe("function");
  });

  it("rollDice logs dice values to the console", () => {
    const logSpy = vi.spyOn(console, "log").mockImplementation(() => {});
    const { rollDice } = useGameBoardLogic();
    rollDice();
    expect(logSpy).toHaveBeenCalled();
    logSpy.mockRestore();
  });
});
