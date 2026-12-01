import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { buildGrammars, packageDir, renderGrammars } from './build';

describe('Module: build', () => {
  describe('Unit: renderGrammars', () => {
    it('renders the committed grammars from their YAML', async () => {
      const grammars = await renderGrammars(packageDir);

      expect(Object.keys(grammars).sort()).toEqual([
        'liquid-injection.tmLanguage.json',
        'liquid.tmLanguage.json',
      ]);
      for (const [fileName, json] of Object.entries(grammars)) {
        const committed = await fs.readFile(path.join(packageDir, 'grammars', fileName), 'utf8');
        expect(json, `Run pnpm --filter @shopify/liquid-tm-grammar build`).toBe(committed);
      }
    });
  });

  describe('Unit: buildGrammars', () => {
    let sourceDir: string;

    // Each test builds a copy of the YAML sources, so that it can break them.
    beforeEach(async () => {
      sourceDir = await fs.mkdtemp(path.join(os.tmpdir(), 'liquid-tm-grammar-'));
      for (const file of ['base-syntax.yml', 'liquid.yml', 'liquid-injection.yml', 'liquid']) {
        await fs.cp(path.join(packageDir, file), path.join(sourceDir, file), { recursive: true });
      }
    });

    afterEach(async () => {
      await fs.rm(sourceDir, { recursive: true, force: true });
    });

    it('writes each grammar to grammars/', async () => {
      await buildGrammars(sourceDir);

      expect((await fs.readdir(path.join(sourceDir, 'grammars'))).sort()).toEqual([
        'liquid-injection.tmLanguage.json',
        'liquid.tmLanguage.json',
      ]);
    });

    it('rejects and writes nothing when a YAML source is invalid', async () => {
      await fs.appendFile(path.join(sourceDir, 'base-syntax.yml'), '\n  tag_for: [\n');

      await expect(buildGrammars(sourceDir)).rejects.toThrow(/Could not parse .*base-syntax\.yml/);
      await expect(fs.readdir(path.join(sourceDir, 'grammars'))).rejects.toThrow(/ENOENT/);
    });
  });
});
