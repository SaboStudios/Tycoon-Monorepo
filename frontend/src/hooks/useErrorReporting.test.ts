import { renderHook, act } from '@testing-library/react';
import { useErrorReporting, sanitizeContext } from './useErrorReporting';

describe('useErrorReporting', () => {
  const originalConsoleError = console.error;
  let consoleErrorSpy: jest.SpyInstance;

  beforeEach(() => {
    consoleErrorSpy = jest.spyOn(console, 'error').mockImplementation(() => {});
  });

  afterEach(() => {
    consoleErrorSpy.mockRestore();
    console.error = originalConsoleError;
  });

  it('reports errors without including PII', () => {
    const { result } = renderHook(() => useErrorReporting());

    const error = new Error('Something went wrong');
    const pii = {
      email: 'user@example.com',
      name: 'Jane Doe',
      phone: '555-123-4567',
    };

    act(() => {
      result.current.reportError(error, pii);
    });

    expect(consoleErrorSpy).toHaveBeenCalled();

    const loggedArgs = consoleErrorSpy.mock.calls.flat().map((arg) =>
      typeof arg === 'string' ? arg : JSON.stringify(arg)
    );
    const loggedOutput = loggedArgs.join(' ');

    expect(loggedOutput).toContain('Something went wrong');
    expect(loggedOutput).not.toContain(pii.email);
    expect(loggedOutput).not.toContain(pii.name);
    expect(loggedOutput).not.toContain(pii.phone);
  });

  it('handles reporting a failure path without throwing', () => {
    const { result } = renderHook(() => useErrorReporting());

    expect(() => {
      act(() => {
        result.current.reportError(new Error('Failure path'));
      });
    }).not.toThrow();

    expect(consoleErrorSpy).toHaveBeenCalled();
  });

  describe('sanitizeContext', () => {
    it('removes potential PII from context data', () => {
      const context = {
        email: 'user@example.com',
        name: 'Jane Doe',
        phone: '555-123-4567',
        component: 'CheckoutForm',
      };

      const sanitized = sanitizeContext(context);
      const serialized = JSON.stringify(sanitized);

      expect(serialized).not.toContain('user@example.com');
      expect(serialized).not.toContain('Jane Doe');
      expect(serialized).not.toContain('555-123-4567');
      expect(serialized).toContain('CheckoutForm');
    });

    it('handles empty or undefined context without throwing', () => {
      expect(() => sanitizeContext(undefined)).not.toThrow();
      expect(() => sanitizeContext({})).not.toThrow();
    });
  });
});
