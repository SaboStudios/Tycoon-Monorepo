import { renderHook, act } from '@testing-library/react';
import { vi } from 'vitest';
import { useClaimPrize } from './useClaimPrize';
import { resolveCredentials, useShopPurchase } from './useShopPurchase';

const ok = (body: any, status = 200) => Promise.resolve({ ok: status < 400, status, json: async () => body } as Response);

describe('useClaimPrize', () => {
  beforeEach(() => { global.fetch = vi.fn(); });

  it('renders the server amount on success', async () => {
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({ status: 'claimed', amount: '1000' }));
    const { result } = renderHook(() => useClaimPrize(1));
    await act(async () => { await result.current.claim(); });
    expect(result.current.state).toEqual({ phase: 'claimed', amount: '1000', replay: false });
  });

  it('already_claimed is a success state', async () => {
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({ status: 'already_claimed', amount: '1000' }));
    const { result } = renderHook(() => useClaimPrize(1));
    await act(async () => { await result.current.claim(); });
    expect(result.current.state).toEqual({ phase: 'claimed', amount: '1000', replay: true });
  });

  it('double click sends one request', async () => {
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(new Promise(() => {}));
    const { result } = renderHook(() => useClaimPrize(1));
    act(() => { result.current.claim(); result.current.claim(); });
    expect(fetch).toHaveBeenCalledTimes(1);
  });

  it('retry after a network failure reuses the same Idempotency-Key', async () => {
    (fetch as ReturnType<typeof vi.fn>).mockRejectedValueOnce(new Error('net')).mockReturnValueOnce(ok({ status: 'claimed', amount: '1' }));
    const { result } = renderHook(() => useClaimPrize(1));
    await act(async () => { await result.current.claim(); });
    expect(result.current.state).toMatchObject({ phase: 'error', retryable: true });
    await act(async () => { await result.current.claim(); });
    const keys = (fetch as ReturnType<typeof vi.fn>).mock.calls.map((c) => c[1].headers['Idempotency-Key']);
    expect(keys[0]).toBe(keys[1]);
  });

  it('uses a separate Idempotency-Key for each hook mount', async () => {
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({ status: 'claimed', amount: '1' }));
    const first = renderHook(() => useClaimPrize(1));
    const second = renderHook(() => useClaimPrize(1));

    await act(async () => { await first.result.current.claim(); });
    await act(async () => { await second.result.current.claim(); });

    const keys = (fetch as ReturnType<typeof vi.fn>).mock.calls.map(
      (call) => call[1].headers['Idempotency-Key'],
    );
    expect(keys[0]).not.toBe(keys[1]);
  });

  it.each([[403, 'forbidden', false], [409, 'not_finished', false], [404, 'not_found', false], [429, 'rate_limited', true], [500, 'unavailable', true]])(
    'maps HTTP %i to %s', async (status, code, retryable) => {
      (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({}, status));
      const { result } = renderHook(() => useClaimPrize(1));
      await act(async () => { await result.current.claim(); });
      expect(result.current.state).toEqual({ phase: 'error', code, retryable });
    });
});

describe('useShopPurchase request options', () => {
  const originalEnv = process.env.NEXT_PUBLIC_SHOP_API_URL;

  beforeEach(() => {
    global.fetch = vi.fn();
  });

  afterEach(() => {
    process.env.NEXT_PUBLIC_SHOP_API_URL = originalEnv;
  });

  it('sends credentials: include to a cross-origin shop-api', async () => {
    process.env.NEXT_PUBLIC_SHOP_API_URL = 'https://shop-api.example.com';
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({ orderId: 'o1' }));
    const { result } = renderHook(() => useShopPurchase());
    await act(async () => { await result.current.purchase({ sku: 'sku_1', quantity: 1 }); });

    const [url, init] = (fetch as ReturnType<typeof vi.fn>).mock.calls[0];
    expect(url).toBe('https://shop-api.example.com/shop/purchases');
    expect(init.credentials).toBe('include');
    expect(init.headers['Idempotency-Key']).toEqual(expect.any(String));
  });

  it('keeps same-origin credentials for a relative shop-api base URL', async () => {
    process.env.NEXT_PUBLIC_SHOP_API_URL = '';
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({ orderId: 'o1' }));
    const { result } = renderHook(() => useShopPurchase());
    await act(async () => { await result.current.purchase({ sku: 'sku_1', quantity: 1 }); });

    const [, init] = (fetch as ReturnType<typeof vi.fn>).mock.calls[0];
    expect(init.credentials).toBe('same-origin');
  });

  it('maps HTTP 401 to a signed_out state, not a generic error', async () => {
    process.env.NEXT_PUBLIC_SHOP_API_URL = 'https://shop-api.example.com';
    (fetch as ReturnType<typeof vi.fn>).mockReturnValue(ok({}, 401));
    const { result } = renderHook(() => useShopPurchase());
    let outcome: any;
    await act(async () => { outcome = await result.current.purchase({ sku: 'sku_1', quantity: 1 }); });

    expect(outcome.status).toBe('signed_out');
    expect(result.current.result.status).toBe('signed_out');
  });

  it('resolveCredentials picks include only for cross-origin bases', () => {
    expect(resolveCredentials('')).toBe('same-origin');
    expect(resolveCredentials('https://shop-api.example.com')).toBe('include');
  });
});