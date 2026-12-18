import { Request, Response, NextFunction } from 'express';
import { isValidPrice, validateShopItem } from './validation';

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

describe('validateShopItem', () => {
  const createResponse = () => {
    const res: Partial<Response> = {};
    res.status = jest.fn().mockReturnValue(res);
    res.json = jest.fn().mockReturnValue(res);
    return res as Response;
  };

  const createRequest = (body: unknown) =>
    ({ body } as unknown as Request);

  it('calls next for a valid shop item with a positive finite price', () => {
    const req = createRequest({ name: 'Widget', price: 9.99 });
    const res = createResponse();
    const next = jest.fn() as NextFunction;

    validateShopItem(req, res, next);

    expect(next).toHaveBeenCalledTimes(1);
    expect(res.status).not.toHaveBeenCalled();
  });

  it('rejects a zero price', () => {
    const req = createRequest({ name: 'Widget', price: 0 });
    const res = createResponse();
    const next = jest.fn() as NextFunction;

    validateShopItem(req, res, next);

    expect(next).not.toHaveBeenCalled();
    expect(res.status).toHaveBeenCalledWith(400);
  });

  it('rejects a negative price', () => {
    const req = createRequest({ name: 'Widget', price: -5 });
    const res = createResponse();
    const next = jest.fn() as NextFunction;

    validateShopItem(req, res, next);

    expect(next).not.toHaveBeenCalled();
    expect(res.status).toHaveBeenCalledWith(400);
  });

  it('rejects a non-finite price', () => {
    const req = createRequest({ name: 'Widget', price: Infinity });
    const res = createResponse();
    const next = jest.fn() as NextFunction;

    validateShopItem(req, res, next);

    expect(next).not.toHaveBeenCalled();
    expect(res.status).toHaveBeenCalledWith(400);
  });

  it('rejects a non-numeric price', () => {
    const req = createRequest({ name: 'Widget', price: 'free' });
    const res = createResponse();
    const next = jest.fn() as NextFunction;

    validateShopItem(req, res, next);

    expect(next).not.toHaveBeenCalled();
    expect(res.status).toHaveBeenCalledWith(400);
  });
});
