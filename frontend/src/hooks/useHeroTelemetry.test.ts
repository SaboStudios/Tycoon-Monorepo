import { renderHook } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';

import type { HeroTelemetryEvent } from './useHeroTelemetry';

// ENABLED is read once at module load, so each test stubs the env flag and
// re-imports a fresh copy of the module.
async function loadHook(enabled: boolean) {
  vi.stubEnv('NEXT_PUBLIC_TELEMETRY_ENABLED', enabled ? 'true' : 'false');
  vi.resetModules();
  return import('./useHeroTelemetry');
}

function captureTelemetry() {
  const events: HeroTelemetryEvent[] = [];
  const listener = (e: Event) => {
    events.push((e as CustomEvent<HeroTelemetryEvent>).detail);
  };
  window.addEventListener('tycoon:telemetry', listener);
  return {
    events,
    stop: () => window.removeEventListener('tycoon:telemetry', listener),
  };
}

describe('useHeroTelemetry', () => {
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it('returns an object exposing a fire() function', async () => {
    const { useHeroTelemetry } = await loadHook(true);
    const { result } = renderHook(() => useHeroTelemetry());

    expect(typeof result.current.fire).toBe('function');
  });

  it('keeps the same fire() reference across re-renders', async () => {
    const { useHeroTelemetry } = await loadHook(true);
    const { result, rerender } = renderHook(() => useHeroTelemetry());

    const first = result.current.fire;
    rerender();
    rerender();

    expect(result.current.fire).toBe(first);
  });

  it('shares one fire() reference between separate hook instances', async () => {
    const { useHeroTelemetry, trackHeroEvent } = await loadHook(true);
    const a = renderHook(() => useHeroTelemetry());
    const b = renderHook(() => useHeroTelemetry());

    expect(a.result.current.fire).toBe(b.result.current.fire);
    expect(a.result.current.fire).toBe(trackHeroEvent);
  });

  it('fire() dispatches a tycoon:telemetry event with the event name when enabled', async () => {
    const { useHeroTelemetry } = await loadHook(true);
    const { result } = renderHook(() => useHeroTelemetry());
    const capture = captureTelemetry();

    result.current.fire('hero_cta_click');
    capture.stop();

    expect(capture.events).toHaveLength(1);
    expect(capture.events[0].name).toBe('hero_cta_click');
  });

  it('fire() payload carries only name and a non-negative integer elapsed', async () => {
    const { useHeroTelemetry } = await loadHook(true);
    const { result } = renderHook(() => useHeroTelemetry());
    const capture = captureTelemetry();

    result.current.fire('hero_view');
    capture.stop();

    const [payload] = capture.events;
    expect(Object.keys(payload).sort()).toEqual(['elapsed', 'name']);
    expect(Number.isInteger(payload.elapsed)).toBe(true);
    expect(payload.elapsed).toBeGreaterThanOrEqual(0);
  });

  it('fire() still works after a re-render', async () => {
    const { useHeroTelemetry } = await loadHook(true);
    const { result, rerender } = renderHook(() => useHeroTelemetry());
    rerender();
    const capture = captureTelemetry();

    result.current.fire('hero_multiplayer_click');
    capture.stop();

    expect(capture.events.map((e) => e.name)).toEqual(['hero_multiplayer_click']);
  });

  it('fire() dispatches nothing when telemetry is disabled', async () => {
    const { useHeroTelemetry } = await loadHook(false);
    const { result } = renderHook(() => useHeroTelemetry());
    const capture = captureTelemetry();

    result.current.fire('hero_join_room_click');
    capture.stop();

    expect(capture.events).toHaveLength(0);
  });
});
