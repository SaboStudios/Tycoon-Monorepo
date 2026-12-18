import { getNearContractId } from './config';

describe('getNearContractId', () => {
  const originalEnv = process.env.NEXT_PUBLIC_NEAR_CONTRACT_ID;

  afterEach(() => {
    if (originalEnv === undefined) {
      delete process.env.NEXT_PUBLIC_NEAR_CONTRACT_ID;
    } else {
      process.env.NEXT_PUBLIC_NEAR_CONTRACT_ID = originalEnv;
    }
  });

  it('returns the configured contract used for wallet sign-in', () => {
    process.env.NEXT_PUBLIC_NEAR_CONTRACT_ID = 'tycoon.testnet';

    expect(getNearContractId()).toBe('tycoon.testnet');
  });
});
