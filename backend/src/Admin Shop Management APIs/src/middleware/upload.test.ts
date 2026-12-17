import fs from 'fs';
import os from 'os';
import path from 'path';
import { Request, Response, NextFunction } from 'express';
import { rejectExecutables } from './upload';

describe('rejectExecutables', () => {
  let tmpDir: string;

  beforeEach(() => {
    tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), 'reject-executables-'));
  });

  afterEach(() => {
    fs.rmSync(tmpDir, { recursive: true, force: true });
  });

  const makeReq = (filePath: string): Request =>
    ({
      file: { path: filePath },
      files: [{ path: filePath }],
    } as unknown as Request);

  it('removes the file and forwards a 400 error when executable magic bytes are detected', () => {
    const filePath = path.join(tmpDir, 'malicious.png');
    // MZ header (Windows PE executable)
    fs.writeFileSync(filePath, Buffer.from([0x4d, 0x5a, 0x90, 0x00, 0x03, 0x00, 0x00, 0x00]));

    const req = makeReq(filePath);
    const res = {} as Response;
    const next = jest.fn() as unknown as NextFunction;

    rejectExecutables(req, res, next);

    expect(fs.existsSync(filePath)).toBe(false);
    expect(next).toHaveBeenCalledTimes(1);
    const err = (next as jest.Mock).mock.calls[0][0];
    expect(err).toBeInstanceOf(Error);
    expect(err.status).toBe(400);
  });

  it('calls next without error for non-executable uploads', () => {
    const filePath = path.join(tmpDir, 'image.png');
    // PNG magic bytes
    fs.writeFileSync(filePath, Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]));

    const req = makeReq(filePath);
    const res = {} as Response;
    const next = jest.fn() as unknown as NextFunction;

    rejectExecutables(req, res, next);

    expect(fs.existsSync(filePath)).toBe(true);
    expect(next).toHaveBeenCalledTimes(1);
    expect((next as jest.Mock).mock.calls[0][0]).toBeUndefined();
  });
});
