import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { describe, expect, it } from 'vitest';
import { NodeFileSystem } from './NodeFileSystem';

describe('NodeFileSystem', () => {
  it('reads raw bytes without replacing invalid UTF-8 sequences', async () => {
    const dir = await fs.mkdtemp(path.join(os.tmpdir(), 'theme-check-node-fs-'));
    try {
      const filePath = path.join(dir, 'bad.liquid');
      const raw = new Uint8Array([0x3c, 0x70, 0x3e, 0xff, 0xfe]);
      await fs.writeFile(filePath, raw);
      const uri = pathToFileURL(filePath).toString();

      const bytes = await NodeFileSystem.readBytes!(uri);
      expect(Array.from(bytes)).toEqual(Array.from(raw));
      expect(await NodeFileSystem.readFile(uri)).toBe('<p>\ufffd\ufffd');
    } finally {
      await fs.rm(dir, { recursive: true, force: true });
    }
  });
});
