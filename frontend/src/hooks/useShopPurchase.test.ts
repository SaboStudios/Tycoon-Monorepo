import { renderHook, act } from '@testing-library/react';
import { vi } from 'vitest';
import { buildIdempotencyKey, useShopPurchase } from './useShopPurchase';

const ok = (body: any, status = 200) =>
  Promise.resolve({ ok: status < 400, status, json: async () => body } as Response);

const conflict = (body: any = { message: 'Conflict' }) =>
  Promise.resolve({ ok: false, status: 409, json: async () => body } as Response);

describe('buildIdempotencyKey', () => {
  it('returns the same key for the same SKU and quantity', () => {
    const a = buildIdempotencyKey({ sku: 'skin-1', quantity: 2 });
    const b = buildIdempotencyKey({ sku: 'skin-1', quantity: 2 });
    expect(a).toBe(b);
  });

  it('returns a different key for a different quantity', () => {
    const a = buildIdempotencyKey({ sku: 'skin-1', quantity: 2 });
    const b = buildIdempotencyKey({ sku: 'skin-1', quantity: 3 });
    expect(a).not.toBe(b);
  });

  it('does not embed a timestamp or UUID', () => {
    const key = buildIdempotencyKey({ sku: 'skin-1', quantity: 2 });
    expect(key).not.toMatch(/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/i);
    expect(key).not.toContain(Date.now().toString(36));
  });
});

// #2321: "Same SKU + quantity => same key, so retries/reconnects reuse it; a
// different payload yields a different key."
describe('buildIdempotencyKey documented contract', () => {
  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it('returns a different key for a different SKU with the same quantity', () => {
    const a = buildIdempotencyKey({ sku: 'skin-1', quantity: 2 });
    const b = buildIdempotencyKey({ sku: 'skin-2', quantity: 2 });
    expect(a).not.toBe(b);
  });

  it('depends only on the payload values, not object identity or key order', () => {
    const a = buildIdempotencyKey({ sku: 'dice-gold', quantity: 1 });
    const b = buildIdempotencyKey(JSON.parse('{"quantity":1,"sku":"dice-gold"}'));
    expect(a).toBe(b);
  });

  it('gives every distinct payload in a set its own key', () => {
    const payloads = [
      { sku: 'skin-1', quantity: 1 },
      { sku: 'skin-1', quantity: 10 },
      { sku: 'skin-10', quantity: 1 },
      { sku: 'skin-2', quantity: 1 },
    ];
    const keys = payloads.map(buildIdempotencyKey);
    expect(new Set(keys).size).toBe(payloads.length);
  });

  it('does not read the clock or randomness', () => {
    const random = vi.spyOn(Math, 'random');
    vi.useFakeTimers();
    vi.setSystemTime(new Date('2024-01-01T00:00:00Z'));
    const before = buildIdempotencyKey({ sku: 'skin-1', quantity: 2 });
    vi.setSystemTime(new Date('2030-06-15T12:00:00Z'));
    const after = buildIdempotencyKey({ sku: 'skin-1', quantity: 2 });
    expect(after).toBe(before);
    expect(random).not.toHaveBeenCalled();
  });

  it('is reused by the hook when a failed purchase is retried', async () => {
    global.fetch = vi
      .fn()
      .mockRejectedValueOnce(new TypeError('Network request failed'))
      .mockReturnValueOnce(ok({ message: 'Server error' }, 500))
      .mockReturnValueOnce(ok({ orderId: 'o1' }));
    const { result } = renderHook(() => useShopPurchase());
    const outcomes: string[] = [];
    for (let i = 0; i < 3; i += 1) {
      await act(async () => {
        const outcome = await result.current.purchase({ sku: 'skin-1', quantity: 2 });
        outcomes.push(outcome.status);
      });
    }
    const keys = (fetch as ReturnType<typeof vi.fn>).mock.calls.map(
      ([, init]: [string, RequestInit]) =>
        (init.headers as Record<string, string>)['Idempotency-Key'],
    );
    expect(outcomes).toEqual(['error', 'error', 'success']);
    expect(keys).toEqual(Array(3).fill(buildIdempotencyKey({ sku: 'skin-1', quantity: 2 })));
  });
});

describe('useShopPurchase', () => {
  beforeEach(() => {
    global.fetch = vi.fn();
  });

  it('reuses the same Idempotency-Key for the same payload', async () => {
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({ orderId: 'o1' }));
    const { result } = renderHook(() => useShopPurchase());
    await act(async () => {
      await result.current.purchase({ sku: 'skin-1', quantity: 2 });
    });
    await act(async () => {
      await result.current.purchase({ sku: 'skin-1', quantity: 2 });
    });
    const keys = (fetch as ReturnType<typeof vi.fn>).mock.calls.map(
      ([, init]: [string, RequestInit]) =>
        (init.headers as Record<string, string>)['Idempotency-Key'],
    );
    expect(keys).toHaveLength(2);
    expect(keys[0]).toBe(keys[1]);
  });

  it('uses a different Idempotency-Key when the quantity changes', async () => {
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({ orderId: 'o1' }));
    const { result } = renderHook(() => useShopPurchase());
    await act(async () => {
      await result.current.purchase({ sku: 'skin-1', quantity: 2 });
    });
    await act(async () => {
      await result.current.purchase({ sku: 'skin-1', quantity: 3 });
    });
    const keys = (fetch as ReturnType<typeof vi.fn>).mock.calls.map(
      ([, init]: [string, RequestInit]) =>
        (init.headers as Record<string, string>)['Idempotency-Key'],
    );
    expect(keys[0]).not.toBe(keys[1]);
  });

  // #2163: a mocked 409 must resolve to the distinct `conflict` status, not a
  // generic `error`, and must not retry the request on its own.
  it('resolves a 409 response to status "conflict", not "error", and calls fetch once', async () => {
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(conflict());
    const { result } = renderHook(() => useShopPurchase());

    let purchaseResult: Awaited<ReturnType<typeof result.current.purchase>> | undefined;
    await act(async () => {
      purchaseResult = await result.current.purchase({ sku: 'skin-1', quantity: 2 });
    });

    expect(purchaseResult?.status).toBe('conflict');
    expect(purchaseResult?.status).not.toBe('error');
    expect(fetch).toHaveBeenCalledTimes(1);
  });

  // #2162: shop-api's idempotency contract depends on this exact header name.
  // A rename would silently disable deduplication, so pin it in a test.
  it('sends a non-empty Idempotency-Key header on the POST purchase request', async () => {
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({ orderId: 'o1' }));
    const { result } = renderHook(() => useShopPurchase());

    await act(async () => {
      await result.current.purchase({ sku: 'skin-1', quantity: 2 });
    });

    expect(fetch).toHaveBeenCalledTimes(1);
    const [, init] = (fetch as ReturnType<typeof vi.fn>).mock.calls[0] as [string, RequestInit];
    expect(init.method).toBe('POST');
    const headerValue = (init.headers as Record<string, string>)['Idempotency-Key'];
    expect(typeof headerValue).toBe('string');
    expect(headerValue.length).toBeGreaterThan(0);
  });
});
