import { generateNonce } from './middleware';

describe('generateNonce', () => {
  it('returns a non-empty string', () => {
    const nonce = generateNonce();
    expect(typeof nonce).toBe('string');
    expect(nonce.length).toBeGreaterThan(0);
  });

  it('generates a cryptographically secure nonce of sufficient length', () => {
    const nonce = generateNonce();
    // 16 random bytes base64-encoded produce at least 22 characters.
    expect(nonce.length).toBeGreaterThanOrEqual(22);
    expect(nonce).toMatch(/^[A-Za-z0-9+/=]+$/);
  });

  it('produces unique nonces on each call', () => {
    const nonces = new Set(Array.from({ length: 100 }, () => generateNonce()));
    expect(nonces.size).toBe(100);
  });

  it('uses crypto.getRandomValues for cryptographic security', () => {
    const spy = jest.spyOn(globalThis.crypto, 'getRandomValues');
    try {
      generateNonce();
      expect(spy).toHaveBeenCalled();
    } finally {
      spy.mockRestore();
    }
  });
});
