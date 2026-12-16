import { afterEach, describe, expect, it, vi } from 'vitest';
import { headContentLength } from './head-request.browser';

const SIZE = 123456;

describe('Function: headContentLength (browser)', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('returns the Content-Length from a 200 HEAD response', async () => {
    const fetchSpy = vi
      .spyOn(globalThis, 'fetch')
      .mockResolvedValue(
        new Response(null, { status: 200, headers: { 'Content-Length': `${SIZE}` } }),
      );

    expect(await headContentLength('https://cdn.example.com/asset.css')).toBe(SIZE);
    expect(fetchSpy).toHaveBeenCalledWith('https://cdn.example.com/asset.css', {
      method: 'HEAD',
      redirect: 'manual',
    });
  });

  it('returns 0 for a redirect or non-ok status', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValueOnce(new Response(null, { status: 302 }));
    expect(await headContentLength('https://cdn.example.com/redirect')).toBe(0);

    vi.spyOn(globalThis, 'fetch').mockResolvedValueOnce(new Response(null, { status: 404 }));
    expect(await headContentLength('https://cdn.example.com/missing.css')).toBe(0);
  });

  it('returns 0 when Content-Length is missing or fetch rejects', async () => {
    vi.spyOn(globalThis, 'fetch').mockResolvedValueOnce(new Response(null, { status: 200 }));
    expect(await headContentLength('https://cdn.example.com/no-length')).toBe(0);

    vi.spyOn(globalThis, 'fetch').mockRejectedValueOnce(new Error('network error'));
    expect(await headContentLength('https://cdn.example.com/error')).toBe(0);
  });

  it('fails closed without calling fetch when an agent option is supplied', async () => {
    const fetchSpy = vi.spyOn(globalThis, 'fetch');

    expect(await headContentLength('https://cdn.example.com/asset.css', () => ({}))).toBe(0);
    expect(fetchSpy).not.toHaveBeenCalled();
  });
});
