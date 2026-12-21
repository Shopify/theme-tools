import path from 'node:path';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { thisNodeModuleRoot } from './installation-location';

describe('Unit: thisNodeModuleRoot', () => {
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  it('returns the package root when WEBPACK_MODE is not set', () => {
    vi.stubEnv('WEBPACK_MODE', undefined);
    expect(thisNodeModuleRoot()).toEqual(path.resolve(__dirname, '..', '..'));
  });

  it('returns undefined when WEBPACK_MODE is set', () => {
    vi.stubEnv('WEBPACK_MODE', 'true');
    expect(thisNodeModuleRoot()).toBeUndefined();
  });
});
