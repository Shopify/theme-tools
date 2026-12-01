import fs from 'node:fs';
import path from 'node:path';
import { describe, expect, it } from 'vitest';
import { packageDir } from './build';
import { generateScopes } from './test-helpers';

const casesDir = path.join(packageDir, 'tests', 'cases');
const baselinesDir = path.join(packageDir, 'tests', 'baselines');

describe('Module: liquid-tm-grammar', () => {
  // Run `pnpm vitest packages/liquid-tm-grammar -u` to accept changed baselines.
  describe.each(fs.readdirSync(casesDir))('tests/cases/%s', (fileName) => {
    it('tokenizes as its baseline', async () => {
      const text = fs.readFileSync(path.join(casesDir, fileName), 'utf8');
      const baseline = path.join(baselinesDir, fileName.replace(/\.liquid$/, '.baseline.txt'));

      const scopes = await generateScopes(text);

      expect(scopes).not.toContain('INCORRECT_SCOPE_EXTENSION');
      await expect(scopes).toMatchFileSnapshot(baseline);
    });
  });
});
