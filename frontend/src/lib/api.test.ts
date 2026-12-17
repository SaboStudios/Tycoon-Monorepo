import { describe, it, expect, vi, afterEach } from 'vitest';
import { generateIdempotencyKey } from './api';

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
