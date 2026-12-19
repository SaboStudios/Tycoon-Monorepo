import { act, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import GameWaitingClient from './GameWaitingClient';

vi.mock('@/components/game/GameWaiting', () => ({
  default: () => <div data-testid="game-waiting">GameWaiting</div>,
}));

describe('GameWaitingClient', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('shows mock loading state and assumes registered for the demo', () => {
    render(<GameWaitingClient />);

    expect(screen.getByText('ENTERING LOBBY...')).toBeInTheDocument();
    expect(screen.getByText('Verifying credentials...')).toBeInTheDocument();
    expect(
      screen.queryByText('Please register to join the game.')
    ).not.toBeInTheDocument();
  });

  it('renders GameWaiting inside the page content after the mock timeout', () => {
    const { container } = render(<GameWaitingClient />);

    expect(screen.queryByTestId('game-waiting')).not.toBeInTheDocument();

    act(() => {
      vi.advanceTimersByTime(2000);
    });

    const gameWaiting = screen.getByTestId('game-waiting');
    expect(gameWaiting).toBeInTheDocument();
    expect(container).toContainElement(gameWaiting);
    expect(
      screen.queryByText('Please register to join the game.')
    ).not.toBeInTheDocument();
  });
});