import { describe, expect, it } from 'vitest';
import { settleTrade } from './board-tile-model';

describe('settleTrade', () => {
  it('settles a pending trade', () => {
    const result = settleTrade({
      tradeId: 'trade-1',
      status: 'pending',
      expiresAtTurn: 10,
      currentTurn: 5,
    });

    expect(result).toEqual({ ok: true, tradeId: 'trade-1', status: 'settled' });
  });

  it('rejects a stale trade expired by turn', () => {
    const result = settleTrade({
      tradeId: 'trade-2',
      status: 'pending',
      expiresAtTurn: 5,
      currentTurn: 10,
    });

    expect(result).toEqual({ ok: false, error: 'trade_expired' });
  });

  it('is idempotent and returns a no-op error for an already-settled trade', () => {
    const result = settleTrade({
      tradeId: 'trade-3',
      status: 'settled',
      expiresAtTurn: 10,
      currentTurn: 5,
    });

    expect(result).toEqual({ ok: false, error: 'trade_already_settled' });
  });
});
