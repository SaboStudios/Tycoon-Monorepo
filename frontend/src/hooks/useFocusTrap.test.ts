import { renderHook, act } from '@testing-library/react';
import { useRef } from 'react';
import { useFocusTrap } from './useFocusTrap';

describe('useFocusTrap', () => {
  let container: HTMLDivElement;
  let outsideButton: HTMLButtonElement;
  let firstButton: HTMLButtonElement;
  let lastButton: HTMLButtonElement;

  beforeEach(() => {
    container = document.createElement('div');
    firstButton = document.createElement('button');
    firstButton.textContent = 'first';
    lastButton = document.createElement('button');
    lastButton.textContent = 'last';
    container.appendChild(firstButton);
    container.appendChild(lastButton);

    outsideButton = document.createElement('button');
    outsideButton.textContent = 'outside';

    document.body.appendChild(outsideButton);
    document.body.appendChild(container);
  });

  afterEach(() => {
    document.body.innerHTML = '';
  });

  it('traps keyboard focus within containerRef while active', () => {
    const { result } = renderHook(() => {
      const containerRef = useRef<HTMLDivElement>(null);
      containerRef.current = container;
      useFocusTrap(containerRef, true, jest.fn());
      return containerRef;
    });

    expect(result.current.current).toBe(container);

    firstButton.focus();
    expect(document.activeElement).toBe(firstButton);

    act(() => {
      const event = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true });
      document.dispatchEvent(event);
    });

    expect(container.contains(document.activeElement)).toBe(true);
  });

  it('calls onClose when Escape is pressed', () => {
    const onClose = jest.fn();

    renderHook(() => {
      const containerRef = useRef<HTMLDivElement>(null);
      containerRef.current = container;
      useFocusTrap(containerRef, true, onClose);
      return containerRef;
    });

    act(() => {
      const event = new KeyboardEvent('keydown', { key: 'Escape', bubbles: true });
      document.dispatchEvent(event);
    });

    expect(onClose).toHaveBeenCalledTimes(1);
  });

  it('returns focus to the previously focused element when deactivated', () => {
    outsideButton.focus();
    expect(document.activeElement).toBe(outsideButton);

    const { rerender } = renderHook(
      ({ active }: { active: boolean }) => {
        const containerRef = useRef<HTMLDivElement>(null);
        containerRef.current = container;
        useFocusTrap(containerRef, active, jest.fn());
        return containerRef;
      },
      { initialProps: { active: true } }
    );

    expect(container.contains(document.activeElement)).toBe(true);

    rerender({ active: false });

    expect(document.activeElement).toBe(outsideButton);
  });
});
