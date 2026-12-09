import { expect, it, describe, afterEach, afterAll, vi } from 'vitest';
import { readFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { flow, getRepoRoot, memoize, run } from './utils';

vi.stubGlobal('console', {
  error: vi.fn(),
});

describe('flow', () => {
  afterEach(() => {
    vi.clearAllMocks();
  });

  afterAll(() => {
    vi.unstubAllGlobals();
  });

  it('should call each function in array with the result of the previous function', async () => {
    const fn1 = vi.fn().mockResolvedValueOnce('result1');
    const fn2 = vi.fn().mockResolvedValueOnce('result2');
    const fn3 = vi.fn().mockResolvedValueOnce('result3');

    const result = await flow([fn1, fn2, fn3])();

    expect(fn1).toHaveBeenCalledWith(undefined);
    expect(fn2).toHaveBeenCalledWith('result1');
    expect(fn3).toHaveBeenCalledWith('result2');
    expect(result).toBe('result3');
  });

  it('should throw error if any function in the array throws an error', async () => {
    const fn1 = vi.fn().mockResolvedValueOnce('result1');
    const fn2 = vi.fn().mockRejectedValueOnce(new Error('test error'));
    const fn3 = vi.fn();

    await expect(flow([fn1, fn2, fn3])()).rejects.toThrow('test error');
    expect(fn1).toHaveBeenCalledWith(undefined);
    expect(fn2).toHaveBeenCalledWith('result1');
    expect(fn3).not.toHaveBeenCalled();
  });
});

describe('workspace root', () => {
  it('finds theme-tools and runs commands there from outside the checkout', async () => {
    const cwd = process.cwd();
    process.chdir(tmpdir());
    try {
      const root = await getRepoRoot();
      const manifest = JSON.parse(await readFile(join(root, 'package.json'), 'utf8'));
      expect(manifest.name).toBe('theme-tools');
      expect(await run(`node -p "require('./package.json').name"`)).toBe('theme-tools');
    } finally {
      process.chdir(cwd);
    }
  });
});

describe('memoize', () => {
  afterEach(() => {
    vi.clearAllMocks();
  });

  it('should return the same result as the original function', () => {
    const add = (a: number, b: number) => a + b;
    const memoizedAdd = memoize(add);

    expect(memoizedAdd(1, 2)).toBe(3);
    expect(memoizedAdd(3, 4)).toBe(7);
  });

  it('should cache the result of function calls', () => {
    const add = vi.fn((a: number, b: number) => a + b);
    const memoizedAdd = memoize(add);

    expect(memoizedAdd(1, 2)).toBe(3);
    expect(memoizedAdd(1, 2)).toBe(3);
    expect(add).toHaveBeenCalledTimes(1); // The original function is called only once
  });

  it('should reuse the cached result when the same inputs occur again', () => {
    const add = vi.fn((a: number, b: number) => a + b);
    const memoizedAdd = memoize(add);

    expect(memoizedAdd(1, 2)).toBe(3);
    expect(memoizedAdd(3, 4)).toBe(7);
    expect(memoizedAdd(1, 2)).toBe(3);
    expect(memoizedAdd(3, 4)).toBe(7);
    expect(add).toHaveBeenCalledTimes(2); // The original function is called twice
  });
});
