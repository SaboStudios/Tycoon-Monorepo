import { renderHook } from '@testing-library/react';
import { vi } from 'vitest';
import { track } from '@/lib/analytics';
import { hasAnalyticsConsent } from '@/lib/analytics/consent';
import { useShopTelemetry, type ShopItemTelemetryData } from './useShopTelemetry';

vi.mock('@/lib/analytics', () => ({ track: vi.fn() }));
vi.mock('@/lib/analytics/consent', () => ({ hasAnalyticsConsent: vi.fn() }));

const trackMock = track as unknown as ReturnType<typeof vi.fn>;
const consentMock = hasAnalyticsConsent as unknown as ReturnType<typeof vi.fn>;

// The only fields the module comment allows on a shop payload (#2320).
const ALLOWED_FIELDS = new Set([
  'route', 'item_id', 'item_name', 'item_category', 'item_rarity',
  'currency', 'value', 'item_count', 'source',
]);
const LINKABLE = /user|wallet|address|session|token|email/i;

// Caller data carrying identifying fields the hook must never forward.
const item = {
  itemId: 'skin-1',
  itemName: 'Golden Car',
  itemCategory: 'skins',
  itemRarity: 'rare',
  currency: 'USDC',
  value: 5,
  userId: 'user-42',
  walletAddress: 'GABCDEFWALLET',
  sessionToken: 'secret-session',
} as ShopItemTelemetryData;

function sentPayloads() {
  return trackMock.mock.calls.map(([, payload]) => payload as Record<string, unknown>);
}

function expectPrivacySafe(payload: Record<string, unknown>) {
  for (const key of Object.keys(payload)) {
    expect(ALLOWED_FIELDS.has(key)).toBe(true);
    expect(key).not.toMatch(LINKABLE);
  }
  for (const value of Object.values(payload)) {
    expect(String(value)).not.toMatch(/user-42|GABCDEFWALLET|secret-session/);
  }
}

describe('useShopTelemetry privacy guarantees', () => {
  beforeEach(() => {
    trackMock.mockReset();
    consentMock.mockReset().mockReturnValue(true);
  });

  it('sends grid views through track() with only allowed fields', () => {
    const { result } = renderHook(() => useShopTelemetry());
    result.current.trackGridViewed(12);

    expect(trackMock).toHaveBeenCalledWith('shop_grid_viewed', {
      route: '/shop', item_count: 12, source: 'page_load',
    });
    sentPayloads().forEach(expectPrivacySafe);
  });

  it('drops user ids, wallet addresses and session tokens from item impressions', () => {
    const { result } = renderHook(() => useShopTelemetry('/shop/skins'));
    result.current.trackItemImpression(item);

    expect(trackMock).toHaveBeenCalledTimes(1);
    expect(trackMock.mock.calls[0][0]).toBe('shop_item_impression');
    expect(sentPayloads()[0]).toMatchObject({ route: '/shop/skins', item_id: 'skin-1' });
    sentPayloads().forEach(expectPrivacySafe);
  });

  it('drops identifying fields from a confirmed purchase event', () => {
    const { result } = renderHook(() => useShopTelemetry());
    result.current.trackPurchaseInitiated(item, 'success');

    expect(trackMock).toHaveBeenCalledTimes(1);
    expect(sentPayloads()[0]).toMatchObject({ item_id: 'skin-1', currency: 'USDC', value: 5 });
    sentPayloads().forEach(expectPrivacySafe);
  });

  it('sends nothing for failed or conflicted purchases', () => {
    const { result } = renderHook(() => useShopTelemetry());
    result.current.trackPurchaseInitiated(item, 'error');
    result.current.trackPurchaseInitiated(item, 'conflict');
    expect(trackMock).not.toHaveBeenCalled();
  });

  it('sends nothing for a purchase when analytics consent is missing', () => {
    consentMock.mockReturnValue(false);
    const { result } = renderHook(() => useShopTelemetry());
    result.current.trackPurchaseInitiated(item, 'success');
    expect(trackMock).not.toHaveBeenCalled();
  });
});
