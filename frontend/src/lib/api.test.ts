import { describe, expect, it } from 'vitest';
import { purchasePayloadFingerprint } from './api';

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
