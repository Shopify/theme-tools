import http from 'node:http';
import { AddressInfo } from 'node:net';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { getFileSize } from './file-utils';

const SIZE = 123456;
const COMPRESSED_SIZE = 5000;
const UNCOMPRESSED_SIZE = 20000;

/**
 * A server on 127.0.0.1 that answers `/redirect` with a redirect to `/asset.css` on itself,
 * `/not-found` with 404, `/no-length` with 200 and no `Content-Length`, `/negotiated.js` with
 * `COMPRESSED_SIZE` when `Accept-Encoding` includes `gzip` and `UNCOMPRESSED_SIZE` otherwise, and
 * any other path with a `Content-Length` of `SIZE`. It records the requests it receives.
 */
async function startServer() {
  const requests: Array<{ method: string | undefined; url: string }> = [];
  const server = http.createServer((req, res) => {
    requests.push({ method: req.method, url: req.url! });
    if (req.url === '/redirect') {
      res.writeHead(302, { Location: `http://127.0.0.1:${port()}/asset.css` }).end();
    } else if (req.url === '/not-found') {
      res.writeHead(404).end();
    } else if (req.url === '/no-length') {
      res.writeHead(200).end();
    } else if (req.url === '/negotiated.js') {
      const acceptEncoding = String(req.headers['accept-encoding'] ?? '');
      const size = /\bgzip\b/i.test(acceptEncoding) ? COMPRESSED_SIZE : UNCOMPRESSED_SIZE;
      res.writeHead(200, { 'Content-Length': size }).end();
    } else {
      res.writeHead(200, { 'Content-Length': SIZE }).end();
    }
  });
  const port = () => (server.address() as AddressInfo).port;
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
  return {
    requests,
    port: port(),
    closeAllConnections: () => server.closeAllConnections(),
    close: () => new Promise((resolve) => server.close(resolve)),
  };
}

function makeLoopbackAgent() {
  return new http.Agent({
    keepAlive: false,
    lookup: (_hostname, options, callback) =>
      options.all
        ? callback(null, [{ address: '127.0.0.1', family: 4 }])
        : callback(null, '127.0.0.1', 4),
  });
}

describe('Function: getFileSize', () => {
  let server: Awaited<ReturnType<typeof startServer>>;

  beforeEach(async () => {
    server = await startServer();
  });

  afterEach(async () => {
    server.closeAllConnections();
    await server.close();
  });

  it.each([
    ['a loopback address', (port: number) => `http://127.0.0.1:${port}/asset.css`],
    ['a loopback address in hexadecimal', (port: number) => `http://0x7f000001:${port}/asset.css`],
    ['localhost', (port: number) => `http://localhost:${port}/asset.css`],
    ['a loopback address that redirects', (port: number) => `http://127.0.0.1:${port}/redirect`],
  ])('sends no request to %s', async (_description, url) => {
    expect(await getFileSize(url(server.port))).toBe(0);
    expect(server.requests).toEqual([]);
  });

  describe('with default http.globalAgent in Node', () => {
    let originalGlobalAgent: http.Agent;

    beforeEach(() => {
      originalGlobalAgent = http.globalAgent;
      http.globalAgent = makeLoopbackAgent();
    });

    afterEach(() => {
      http.globalAgent = originalGlobalAgent;
    });

    it('routes requests through http.globalAgent when no agent option is passed', async () => {
      const url = `http://assets.example.test:${server.port}/asset.css`;

      expect(await getFileSize(url)).toBe(SIZE);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/asset.css' }]);
    });

    it('does not follow a redirect', async () => {
      const url = `http://assets.example.test:${server.port}/redirect`;

      expect(await getFileSize(url)).toBe(0);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/redirect' }]);
    });

    it('returns 0 for a non-ok status', async () => {
      const url = `http://assets.example.test:${server.port}/not-found`;

      expect(await getFileSize(url)).toBe(0);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/not-found' }]);
    });

    it('negotiates compressed size via Accept-Encoding', async () => {
      const url = `http://assets.example.test:${server.port}/negotiated.js`;

      expect(await getFileSize(url)).toBe(COMPRESSED_SIZE);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/negotiated.js' }]);
    });

    it('returns 0 when Content-Length is missing', async () => {
      const url = `http://assets.example.test:${server.port}/no-length`;

      expect(await getFileSize(url)).toBe(0);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/no-length' }]);
    });
  });

  describe('with an agent that resolves every name to 127.0.0.1', () => {
    const agent = makeLoopbackAgent();
    const options = { agent: () => agent };

    it('gives the Content-Length of a public URL', async () => {
      const url = `http://assets.example.test:${server.port}/asset.css`;

      expect(await getFileSize(url, options)).toBe(SIZE);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/asset.css' }]);
    });

    it('negotiates compressed size via Accept-Encoding', async () => {
      const url = `http://assets.example.test:${server.port}/negotiated.js`;

      expect(await getFileSize(url, options)).toBe(COMPRESSED_SIZE);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/negotiated.js' }]);
    });

    it('does not follow a redirect', async () => {
      const url = `http://assets.example.test:${server.port}/redirect`;

      expect(await getFileSize(url, options)).toBe(0);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/redirect' }]);
    });

    it('returns 0 for a non-ok status', async () => {
      const url = `http://assets.example.test:${server.port}/not-found`;

      expect(await getFileSize(url, options)).toBe(0);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/not-found' }]);
    });

    it('returns 0 when Content-Length is missing', async () => {
      const url = `http://assets.example.test:${server.port}/no-length`;

      expect(await getFileSize(url, options)).toBe(0);
      expect(server.requests).toEqual([{ method: 'HEAD', url: '/no-length' }]);
    });
  });
});
