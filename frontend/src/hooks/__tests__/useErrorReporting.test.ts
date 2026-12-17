import { describe, it, expect } from 'vitest';
import { sanitizeUrl } from '../useErrorReporting';

describe('sanitizeUrl', () => {
  it('removes query params that might contain PII', () => {
    const result = sanitizeUrl('https://example.com/path?token=secret&email=user@example.com');
    expect(result).toBe('https://example.com/path');
  });

  it('removes query params while preserving the hash fragment', () => {
    const result = sanitizeUrl('https://example.com/path?token=secret#section');
    expect(result).toBe('https://example.com/path#section');
  });

  it('leaves URLs without query params unchanged', () => {
    const result = sanitizeUrl('https://example.com/path');
    expect(result).toBe('https://example.com/path');
  });
});
