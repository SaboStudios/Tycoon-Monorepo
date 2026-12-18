import { describe, expect, it, vi, afterEach } from 'vitest';
import {
  clearIdempotencyKeyForPurchase,
  generateIdempotencyKey,
  getIdempotencyKeyForPurchase,
  purchasePayloadFingerprint,
} from './api';

describe('purchasePayloadFingerprint', () => {
  it('is deterministic for identical SKU and quantity', () => {
    const payload = { sku: 'SKU-123', quantity: 2 };

    expect(purchasePayloadFingerprint(payload)).toBe(
      purchasePayloadFingerprint({ sku: 'SKU-123', quantity: 2 }),
    );
  });

  it('changes when the SKU changes', () => {
    expect(purchasePayloadFingerprint({ sku: 'SKU-123', quantity: 2 })).not.toBe(
      purchasePayloadFingerprint({ sku: 'SKU-456', quantity: 2 }),
    );
  });

  it('changes when the quantity changes', () => {
    expect(purchasePayloadFingerprint({ sku: 'SKU-123', quantity: 2 })).not.toBe(
      purchasePayloadFingerprint({ sku: 'SKU-123', quantity: 3 }),
    );
  });
});

describe('getIdempotencyKeyForPurchase', () => {
  it('reuses the same key for an identical payload across retries', () => {
    const payload = { sku: 'SKU-123', quantity: 2 };

    expect(getIdempotencyKeyForPurchase(payload)).toBe(
      getIdempotencyKeyForPurchase({ sku: 'SKU-123', quantity: 2 }),
    );
  });

  it('generates a new key when the SKU changes', () => {
    expect(getIdempotencyKeyForPurchase({ sku: 'SKU-123', quantity: 2 })).not.toBe(
      getIdempotencyKeyForPurchase({ sku: 'SKU-456', quantity: 2 }),
    );
  });

  it('generates a new key when the quantity changes', () => {
    expect(getIdempotencyKeyForPurchase({ sku: 'SKU-123', quantity: 2 })).not.toBe(
      getIdempotencyKeyForPurchase({ sku: 'SKU-123', quantity: 3 }),
    );
  });
});

describe('clearIdempotencyKeyForPurchase', () => {
  it('clears the cached key so a subsequent purchase is treated as a new intent', () => {
    const payload = { sku: 'SKU-123', quantity: 2 };
    const firstKey = getIdempotencyKeyForPurchase(payload);

    clearIdempotencyKeyForPurchase(payload);

    expect(getIdempotencyKeyForPurchase(payload)).not.toBe(firstKey);
  });

  it('does not clear the cached key for a different payload', () => {
    const payload = { sku: 'SKU-123', quantity: 2 };
    const otherPayload = { sku: 'SKU-456', quantity: 2 };
    const otherKey = getIdempotencyKeyForPurchase(otherPayload);

    clearIdempotencyKeyForPurchase(payload);

    expect(getIdempotencyKeyForPurchase(otherPayload)).toBe(otherKey);
  });
});

describe('generateIdempotencyKey', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('uses crypto.randomUUID when available', () => {
    const uuid = '123e4567-e89b-12d3-a456-426614174000';
    const randomUUID = vi.fn(() => uuid);
    vi.stubGlobal('crypto', { randomUUID });

    expect(generateIdempotencyKey()).toBe(uuid);
    expect(randomUUID).toHaveBeenCalledTimes(1);
  });

  it('falls back to a random hex string when crypto.randomUUID is unavailable', () => {
    vi.stubGlobal('crypto', {});

    const key = generateIdempotencyKey();

    expect(key).toMatch(/^[0-9a-f]+$/);
    expect(key.length).toBeGreaterThan(0);
  });
});
  });
});
