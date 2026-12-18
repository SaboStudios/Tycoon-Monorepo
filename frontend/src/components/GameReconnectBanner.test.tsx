import React from 'react';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { GameReconnectBanner, ERROR_COPY } from './GameReconnectBanner';

describe('GameReconnectBanner', () => {
  const baseProps = {
    isReconnecting: true,
    isSpectator: false,
    pendingIdempotencyKey: 'idem-123',
    lastEventSeq: 10,
    onResumeTurn: jest.fn(),
    onRoll: jest.fn(),
  };

  beforeEach(() => {
    jest.clearAllMocks();
  });

  it('renders the reconnect banner and resume-turn CTA after a WebSocket drop', () => {
    render(<GameReconnectBanner {...baseProps} />);

    expect(screen.getByText(/reconnect/i)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: /resume/i })).toBeInTheDocument();
  });

  it('never shows a roll or resume-turn CTA to spectators', () => {
    render(<GameReconnectBanner {...baseProps} isSpectator />);

    expect(screen.queryByRole('button', { name: /roll/i })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: /resume/i })).not.toBeInTheDocument();
  });

  it('reuses the pending idempotency key when resuming a turn', () => {
    render(<GameReconnectBanner {...baseProps} />);

    fireEvent.click(screen.getByRole('button', { name: /resume/i }));

    expect(baseProps.onResumeTurn).toHaveBeenCalledTimes(1);
    expect(baseProps.onResumeTurn).toHaveBeenCalledWith(
      expect.objectContaining({ idempotencyKey: 'idem-123' }),
    );
  });

  it('ignores reordered events with seq <= lastEventSeq and never replays them', () => {
    render(<GameReconnectBanner {...baseProps} />);

    const staleEvent = { seq: 10, type: 'ROLL' };
    const olderEvent = { seq: 9, type: 'ROLL' };

    fireEvent(window, new CustomEvent('game:event', { detail: staleEvent }));
    fireEvent(window, new CustomEvent('game:event', { detail: olderEvent }));

    expect(baseProps.onRoll).not.toHaveBeenCalled();
    expect(baseProps.onResumeTurn).not.toHaveBeenCalled();
  });

  it('surfaces only stable error codes and never renders hidden cards or PII', () => {
    render(
      <GameReconnectBanner
        {...baseProps}
        errorCode="ERR_RECONNECT_FAILED"
        hiddenCards={[{ id: 'card-1', value: 'AS' }]}
        playerEmail="player@example.com"
      />,
    );

    expect(screen.getByText('ERR_RECONNECT_FAILED')).toBeInTheDocument();
    expect(screen.queryByText('AS')).not.toBeInTheDocument();
    expect(screen.queryByText('player@example.com')).not.toBeInTheDocument();
  });

  describe('mapError via resume failure path', () => {
    const stableCodes = [
      'AUTH_EXPIRED',
      'FORBIDDEN_ROLE',
      'SPECTATOR_CANNOT_ROLL',
      'DUPLICATE_TAB',
      'STALE_EVENT',
      'RATE_LIMITED',
    ] as const;

    it.each(stableCodes)(
      'maps string error %s to its player-safe copy and reports the code',
      async (code) => {
        const onError = jest.fn();
        const onResumeTurn = jest.fn().mockRejectedValue(code);

        render(
          <GameReconnectBanner
            {...baseProps}
            onResumeTurn={onResumeTurn}
            onError={onError}
          />,
        );

        fireEvent.click(screen.getByRole('button', { name: /resume/i }));

        await waitFor(() => {
          expect(screen.getByText(ERROR_COPY[code])).toBeInTheDocument();
        });
        expect(onError).toHaveBeenCalledWith(code);
      },
    );

    it.each(stableCodes)(
      'maps object error with code %s to its player-safe copy and reports the code',
      async (code) => {
        const onError = jest.fn();
        const onResumeTurn = jest.fn().mockRejectedValue({ code });

        render(
          <GameReconnectBanner
            {...baseProps}
            onResumeTurn={onResumeTurn}
            onError={onError}
          />,
        );

        fireEvent.click(screen.getByRole('button', { name: /resume/i }));

        await waitFor(() => {
          expect(screen.getByText(ERROR_COPY[code])).toBeInTheDocument();
        });
        expect(onError).toHaveBeenCalledWith(code);
      },
    );

    it('maps unknown errors to UNKNOWN with generic connection-lost copy', async () => {
      const onError = jest.fn();
      const onResumeTurn = jest
        .fn()
        .mockRejectedValue(new Error('boom: secret internal detail'));

      render(
        <GameReconnectBanner
          {...baseProps}
          onResumeTurn={onResumeTurn}
          onError={onError}
        />,
      );

      fireEvent.click(screen.getByRole('button', { name: /resume/i }));

      await waitFor(() => {
        expect(screen.getByText(ERROR_COPY.UNKNOWN)).toBeInTheDocument();
      });
      expect(onError).toHaveBeenCalledWith('UNKNOWN');
      expect(screen.queryByText(/secret internal detail/)).not.toBeInTheDocument();
    });
  });
});
