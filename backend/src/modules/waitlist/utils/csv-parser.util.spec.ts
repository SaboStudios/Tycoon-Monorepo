import { BadRequestException } from '@nestjs/common';
import { parseCsv } from './csv-parser.util';

describe('parseCsv', () => {
  it('parses a CSV with a header row and comma delimiter', () => {
    const csv = Buffer.from(
      'wallet_address,email_address,telegram_username\n0xABC,Test@Example.com,@Handle\n',
    );

    const rows = parseCsv(csv);

    expect(rows).toEqual([
      {
        wallet_address: '0xabc',
        email_address: 'test@example.com',
        telegram_username: '@handle',
      },
    ]);
  });

  it('silently skips blank rows', () => {
    const csv = Buffer.from(
      'wallet_address,email_address\n0xABC,test@example.com\n\n   \n0xDEF,other@example.com\n',
    );

    const rows = parseCsv(csv);

    expect(rows).toHaveLength(2);
    expect(rows[0].wallet_address).toBe('0xabc');
    expect(rows[1].wallet_address).toBe('0xdef');
  });

  it('throws when the header contains no recognised column', () => {
    const csv = Buffer.from('foo,bar\n1,2\n');

    expect(() => parseCsv(csv)).toThrow(BadRequestException);
  });
});
