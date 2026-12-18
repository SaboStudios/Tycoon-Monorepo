import { validateAccountAssociation } from './manifest';

describe('validateAccountAssociation', () => {
  const host = 'example.com';

  const encodeHeader = (header: Record<string, unknown>) =>
    Buffer.from(JSON.stringify(header)).toString('base64url');

  const encodePayload = (payload: Record<string, unknown>) =>
    Buffer.from(JSON.stringify(payload)).toString('base64url');

  const buildAssociation = (
    header: Record<string, unknown>,
    payload: Record<string, unknown>,
  ) => `${encodeHeader(header)}.${encodePayload(payload)}.signature`;

  it('accepts a valid envelope with a positive fid, known key type, and matching domain', () => {
    const association = buildAssociation(
      { fid: 123, type: 'custody' },
      { domain: host },
    );

    expect(validateAccountAssociation(association, host)).toBe(true);
  });

  it('rejects a non-positive fid', () => {
    const association = buildAssociation(
      { fid: 0, type: 'custody' },
      { domain: host },
    );

    expect(validateAccountAssociation(association, host)).toBe(false);
  });

  it('rejects an unknown key type', () => {
    const association = buildAssociation(
      { fid: 123, type: 'unknown' },
      { domain: host },
    );

    expect(validateAccountAssociation(association, host)).toBe(false);
  });

  it('rejects a payload domain that does not match the deployment host', () => {
    const association = buildAssociation(
      { fid: 123, type: 'custody' },
      { domain: 'other.com' },
    );

    expect(validateAccountAssociation(association, host)).toBe(false);
  });
});
