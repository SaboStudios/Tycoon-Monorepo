import { isValidPrice } from './validation';

describe('isValidPrice', () => {
  it('accepts a positive numeric price', () => {
    expect(isValidPrice(10)).toBe(true);
    expect(isValidPrice(0.5)).toBe(true);
  });

  it('rejects non-positive, non-numeric, and missing prices', () => {
    expect(isValidPrice(0)).toBe(false);
    expect(isValidPrice(-5)).toBe(false);
    expect(isValidPrice(NaN)).toBe(false);
    expect(isValidPrice('10' as unknown as number)).toBe(false);
    expect(isValidPrice(undefined as unknown as number)).toBe(false);
  });
});
