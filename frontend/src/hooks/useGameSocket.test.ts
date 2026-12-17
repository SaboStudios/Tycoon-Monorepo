import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { renderHook, act } from '@testing-library/react';
import { useGameSocket } from './useGameSocket';

describe('useGameSocket resolveUrl', () => {
  const originalWebSocket = globalThis.WebSocket;
  let instances: MockWebSocket[] = [];

  class MockWebSocket {
    static CONNECTING = 0;
    static OPEN = 1;
    static CLOSING = 2;
    static CLOSED = 3;

    url: string;
    readyState = MockWebSocket.CONNECTING;
    onopen: ((ev: Event) => void) | null = null;
    onclose: ((ev: CloseEvent) => void) | null = null;
    onerror: ((ev: Event) => void) | null = null;
    onmessage: ((ev: MessageEvent) => void) | null = null;
    sent: string[] = [];
    close = vi.fn(() => {
      this.readyState = MockWebSocket.CLOSED;
    });
    send = vi.fn((data: string) => {
      this.sent.push(data);
    });

    constructor(url: string) {
      this.url = url;
      instances.push(this);
    }
  }

  beforeEach(() => {
    instances = [];
    // @ts-expect-error test double
    globalThis.WebSocket = MockWebSocket;
  });

  afterEach(() => {
    globalThis.WebSocket = originalWebSocket;
    vi.restoreAllMocks();
  });

  it('reconnects and requests a snapshot/replay when resolveUrl is called', () => {
    const { result } = renderHook(() => useGameSocket('game-1'));

    expect(instances).toHaveLength(1);
    const first = instances[0];

    act(() => {
      result.current.resolveUrl();
    });

    // Reconnect: a new socket is created and the previous one is closed.
    expect(instances.length).toBeGreaterThanOrEqual(2);
    expect(first.close).toHaveBeenCalled();

    const latest = instances[instances.length - 1];
    // Request snapshot/replay: the new socket sends a snapshot/replay request.
    expect(latest.sent.some((msg) => /snapshot|replay/i.test(msg))).toBe(true);
  });

  it('is safe to call repeatedly', () => {
    const { result } = renderHook(() => useGameSocket('game-1'));

    expect(() => {
      act(() => {
        result.current.resolveUrl();
        result.current.resolveUrl();
        result.current.resolveUrl();
      });
    }).not.toThrow();

    const latest = instances[instances.length - 1];
    expect(latest.sent.some((msg) => /snapshot|replay/i.test(msg))).toBe(true);
  });
});
