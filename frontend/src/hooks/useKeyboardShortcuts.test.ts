import { act, renderHook } from '@testing-library/react';
import { useKeyboardShortcuts, type OverlayShortcuts } from './useKeyboardShortcuts';

describe('useKeyboardShortcuts', () => {
  it('calls only the provided handler for its global shortcut', () => {
    const shortcuts: OverlayShortcuts = {
      onInventory: vi.fn(),
      onShop: vi.fn(),
      onSettings: vi.fn(),
      onHelp: vi.fn(),
    };
    renderHook(() => useKeyboardShortcuts(shortcuts));

    act(() => {
      for (const key of ['i', 's', ',', '?']) {
        document.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }));
      }
    });

    expect(shortcuts.onInventory).toHaveBeenCalledTimes(1);
    expect(shortcuts.onShop).toHaveBeenCalledTimes(1);
    expect(shortcuts.onSettings).toHaveBeenCalledTimes(1);
    expect(shortcuts.onHelp).toHaveBeenCalledTimes(1);
  });

  it.each([
    ['input', 'INPUT'],
    ['textarea', 'TEXTAREA'],
    ['select', 'SELECT'],
    ['contenteditable', 'DIV'],
  ])('suppresses shortcuts when focus is in an editable %s', (_name, tagName) => {
    const onInventory = vi.fn();
    renderHook(() => useKeyboardShortcuts({ onInventory }));

    const editable = document.createElement(tagName);
    if (tagName === 'DIV') {
      Object.defineProperty(editable, 'isContentEditable', { value: true });
    }
    document.body.appendChild(editable);

    act(() => {
      editable.dispatchEvent(new KeyboardEvent('keydown', { key: 'i', bubbles: true }));
    });

    expect(onInventory).not.toHaveBeenCalled();
    editable.remove();
  });

  it('allows omitting every handler', () => {
    expect(() => renderHook(() => useKeyboardShortcuts({}))).not.toThrow();

    act(() => {
      document.dispatchEvent(new KeyboardEvent('keydown', { key: 'i', bubbles: true }));
    });
  });
});
