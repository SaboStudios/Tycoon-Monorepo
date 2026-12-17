import { describe, expect, it } from 'vitest';
import { getIdempotencyKeyForPurchase, purchasePayloadFingerprint } from './api';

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
