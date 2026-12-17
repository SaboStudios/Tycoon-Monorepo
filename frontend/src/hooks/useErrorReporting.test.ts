import { renderHook, act } from '@testing-library/react';
import { useErrorReporting } from './useErrorReporting';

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
});
