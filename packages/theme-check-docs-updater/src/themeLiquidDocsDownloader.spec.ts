import fs from 'node:fs/promises';
import http from 'node:http';
import { AddressInfo } from 'node:net';
import os from 'node:os';
import path from 'node:path';
import zlib from 'node:zlib';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { download, replaceThemeLiquidDocs } from './themeLiquidDocsDownloader';

describe('Unit: replaceThemeLiquidDocs', () => {
  let dir: string;
  let source: string;
  let cache: string;

  beforeEach(async () => {
    dir = await fs.mkdtemp(path.join(os.tmpdir(), 'theme-liquid-docs-'));
    source = path.join(dir, 'source');
    cache = path.join(dir, 'cache');
    vi.stubEnv('SHOPIFY_TLD_ROOT', source);
    const manifest = '{"schemas":[{"uri":"theme/section.json"}]}';
    await write(source, {
      'data/latest.json': '{"revision":"2"}',
      'data/filters.json': '[]',
      'data/objects.json': '[]',
      'data/tags.json': '[]',
      'data/shopify_system_translations.json': '{}',
      'schemas/manifest_theme.json': manifest,
      'schemas/manifest_theme_app_extension.json': manifest,
      'schemas/theme/section.json': '{}',
    });
    await write(cache, { 'latest.json': '{"revision":"1"}', 'removed.json': '{}' });
  });

  afterEach(async () => {
    vi.unstubAllEnvs();
    await fs.rm(dir, { recursive: true, force: true });
  });

  it('replaces the docs with the complete new set', async () => {
    await replaceThemeLiquidDocs(cache, () => {});

    expect((await fs.readdir(cache)).sort()).toEqual([
      'filters.json',
      'latest.json',
      'manifest_theme.json',
      'manifest_theme_app_extension.json',
      'objects.json',
      'section.json',
      'shopify_system_translations.json',
      'tags.json',
    ]);
    expect(await fs.readFile(path.join(cache, 'latest.json'), 'utf8')).toBe('{"revision":"2"}');
    expect((await fs.readdir(dir)).sort()).toEqual(['cache', 'source']);
  });

  it('leaves the docs as they were when a download fails', async () => {
    await fs.rm(path.join(source, 'data/tags.json'));

    await expect(replaceThemeLiquidDocs(cache, () => {})).rejects.toThrow();

    expect((await fs.readdir(cache)).sort()).toEqual(['latest.json', 'removed.json']);
    expect(await fs.readFile(path.join(cache, 'latest.json'), 'utf8')).toBe('{"revision":"1"}');
    expect((await fs.readdir(dir)).sort()).toEqual(['cache', 'source']);
  });
});

describe('Unit: download', () => {
  let server: http.Server;
  let port: number;
  let baseUrl: string;

  beforeEach(async () => {
    server = http.createServer((req, res) => {
      if (req.url === '/ok.json') {
        res.writeHead(200, { 'Content-Type': 'application/json' }).end('{"ok":true}');
      } else if (req.url === '/redirect') {
        res.writeHead(302, { Location: '/ok.json' }).end();
      } else if (req.url === '/loop') {
        res.writeHead(302, { Location: '/loop' }).end();
      } else if (req.url === '/gzip.json') {
        res
          .writeHead(200, { 'Content-Type': 'application/json', 'Content-Encoding': 'gzip' })
          .end(zlib.gzipSync('{"compressed":true}'));
      } else {
        res.writeHead(404, 'Not Found').end();
      }
    });
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
    port = (server.address() as AddressInfo).port;
    baseUrl = `http://127.0.0.1:${port}`;
  });

  afterEach(async () => {
    server.closeAllConnections();
    await new Promise((resolve) => server.close(resolve));
  });

  it('downloads text over HTTP', async () => {
    expect(await download(`${baseUrl}/ok.json`, () => {})).toBe('{"ok":true}');
  });

  it('follows HTTP redirects', async () => {
    expect(await download(`${baseUrl}/redirect`, () => {})).toBe('{"ok":true}');
  });

  it('decompresses gzip responses', async () => {
    expect(await download(`${baseUrl}/gzip.json`, () => {})).toBe('{"compressed":true}');
  });

  it('throws on a non-ok HTTP response', async () => {
    const url = `${baseUrl}/missing.json`;
    await expect(download(url, () => {})).rejects.toThrow(`404 Not Found: ${url}`);
  });

  it('throws when redirects exceed the maximum', async () => {
    await expect(download(`${baseUrl}/loop`, () => {})).rejects.toThrow('Too many redirects');
  });

  it('routes requests through http.globalAgent', async () => {
    const originalGlobalAgent = http.globalAgent;
    const lookedUpHosts: string[] = [];
    const customAgent = new http.Agent({
      keepAlive: false,
      lookup: (hostname, options, callback) => {
        lookedUpHosts.push(hostname);
        options.all
          ? callback(null, [{ address: '127.0.0.1', family: 4 }])
          : callback(null, '127.0.0.1', 4);
      },
    });
    http.globalAgent = customAgent;
    try {
      expect(await download(`http://docs.example.test:${port}/ok.json`, () => {})).toBe(
        '{"ok":true}',
      );
      expect(lookedUpHosts).toEqual(['docs.example.test']);
    } finally {
      http.globalAgent = originalGlobalAgent;
    }
  });
});

async function write(root: string, files: Record<string, string>) {
  for (const [file, text] of Object.entries(files)) {
    await fs.mkdir(path.dirname(path.join(root, file)), { recursive: true });
    await fs.writeFile(path.join(root, file), text);
  }
}
