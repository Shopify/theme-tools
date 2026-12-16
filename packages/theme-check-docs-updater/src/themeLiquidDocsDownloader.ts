import { Mode } from '@shopify/theme-check-common';
import envPaths from 'env-paths';
import fs from 'node:fs/promises';
import http from 'node:http';
import https from 'node:https';
import path from 'node:path';
import zlib from 'node:zlib';
import { Logger, noop, tap } from './utils';

const MAX_REDIRECTS = 20;
const REDIRECT_STATUSES = new Set([301, 302, 303, 307, 308]);

const paths = envPaths('theme-liquid-docs');
export const root = paths.cache;

export const ThemeLiquidDocsRoot =
  'https://raw.githubusercontent.com/Shopify/theme-liquid-docs/main';
export const ThemeLiquidDocsSchemaRoot = `${ThemeLiquidDocsRoot}/schemas`;

export type Resource = (typeof Resources)[number];
export const Resources = [
  'filters',
  'objects',
  'tags',
  'shopify_system_translations',
  'manifest_theme',
  'manifest_theme_app_extension',
] as const;

export const Manifests = {
  app: 'manifest_theme_app_extension',
  theme: 'manifest_theme',
} as const satisfies Record<Mode, Resource>;

const THEME_LIQUID_DOCS: Record<Resource | 'latest', string> = {
  filters: 'data/filters.json',
  objects: 'data/objects.json',
  tags: 'data/tags.json',
  latest: 'data/latest.json',
  shopify_system_translations: 'data/shopify_system_translations.json',
  manifest_theme: 'schemas/manifest_theme.json',
  manifest_theme_app_extension: 'schemas/manifest_theme_app_extension.json',
};

export async function downloadSchema(
  relativeUri: string,
  destination: string = root,
  log: Logger = noop,
) {
  const remotePath = schemaUrl(relativeUri);
  const localPath = schemaPath(relativeUri, destination);
  const text = await download(remotePath, log);
  await fs.writeFile(localPath, text, 'utf8');
  return text;
}

export async function downloadResource(
  resource: Resource | 'latest',
  destination: string = root,
  log: Logger = noop,
) {
  const remotePath = resourceUrl(resource);
  const localPath = resourcePath(resource, destination);
  const text = await download(remotePath, log);
  await fs.writeFile(localPath, text, 'utf8');
  return text;
}

export async function download(path: string, log: Logger) {
  if (path.startsWith('file:')) {
    return await fs
      .readFile(path.replace(/^file:/, ''), 'utf8')
      .then(tap(() => log(`Using local file: ${path}`)))
      .catch((error) => {
        log(`Failed to read local file: ${path}`);
        throw error;
      });
  } else {
    return await downloadHttp(path);
  }
}

function decodeBodyStream(res: http.IncomingMessage): NodeJS.ReadableStream {
  const encoding = res.headers['content-encoding']?.trim().toLowerCase();
  if (encoding === 'gzip' || encoding === 'x-gzip') {
    const gunzip = zlib.createGunzip();
    res.on('error', (error) => gunzip.destroy(error));
    return res.pipe(gunzip);
  }
  if (encoding === 'deflate') {
    const inflate = zlib.createInflate();
    res.on('error', (error) => inflate.destroy(error));
    return res.pipe(inflate);
  }
  if (encoding === 'br') {
    const brotli = zlib.createBrotliDecompress();
    res.on('error', (error) => brotli.destroy(error));
    return res.pipe(brotli);
  }
  return res;
}

/**
 * Downloads `url` via Node's `node:http` / `node:https` modules so that callers'
 * `http.globalAgent` / `https.globalAgent` proxy configuration (such as `global-agent`)
 * continues to apply.
 */
function downloadHttp(url: string, redirectsRemaining = MAX_REDIRECTS): Promise<string> {
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch (error) {
    return Promise.reject(error);
  }
  if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') {
    return Promise.reject(new Error(`Unsupported protocol ${parsed.protocol}: ${url}`));
  }

  const transport = parsed.protocol === 'http:' ? http : https;

  return new Promise((resolve, reject) => {
    const req = transport.request(
      parsed.href,
      {
        method: 'GET',
        headers: {
          Accept: '*/*',
          'Accept-Encoding': 'gzip,deflate',
        },
      },
      (res) => {
        const status = res.statusCode ?? 0;
        const location = res.headers.location;
        if (REDIRECT_STATUSES.has(status) && location) {
          res.resume();
          if (redirectsRemaining <= 0) {
            reject(new Error(`Too many redirects: ${url}`));
            return;
          }
          try {
            const nextUrl = new URL(location, parsed).href;
            downloadHttp(nextUrl, redirectsRemaining - 1).then(resolve, reject);
          } catch (error) {
            reject(error);
          }
          return;
        }

        if (status < 200 || status >= 300) {
          res.resume();
          reject(new Error(`${status} ${res.statusMessage ?? ''}: ${url}`));
          return;
        }

        res.on('close', () => {
          if (!res.complete) {
            reject(new Error(`Response closed prematurely: ${url}`));
          }
        });

        const stream = decodeBodyStream(res);
        const chunks: Buffer[] = [];
        stream.on('data', (chunk) => {
          chunks.push(Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk));
        });
        stream.on('end', () => resolve(Buffer.concat(chunks).toString('utf8')));
        stream.on('error', reject);
      },
    );

    req.on('error', reject);
    req.end();
  });
}

export function resourcePath(resource: Resource | 'latest', destination: string = root) {
  return path.join(destination, `${resource}.json`);
}

export function resourceUrl(resource: Resource | 'latest') {
  const relativePath = THEME_LIQUID_DOCS[resource];
  const resourceRoot = process.env.SHOPIFY_TLD_ROOT
    ? `file:${process.env.SHOPIFY_TLD_ROOT}`
    : ThemeLiquidDocsRoot;
  return `${resourceRoot}/${relativePath}`;
}

export function schemaPath(relativeUri: string, destination: string = root) {
  return path.resolve(destination, path.basename(relativeUri));
}

export function schemaUrl(relativeUri: string) {
  const schemaRoot = process.env.SHOPIFY_TLD_ROOT
    ? `file:${process.env.SHOPIFY_TLD_ROOT}`
    : ThemeLiquidDocsRoot;
  return `${schemaRoot}/schemas/${relativeUri}`;
}

export async function exists(path: string) {
  try {
    await fs.stat(path);
    return true;
  } catch (e) {
    return false;
  }
}

export async function downloadThemeLiquidDocs(destination: string, log: Logger) {
  if (!(await exists(destination))) {
    await fs.mkdir(destination);
  }

  const resources = ['latest'].concat(Resources) as (Resource | 'latest')[];
  const resourceContents = await Promise.all(
    resources.map((file) => {
      return downloadResource(file, destination, log)
        .then(
          tap(() =>
            log(
              `Successfully downloaded latest resource:\n\t${resourceUrl(file)}\n\t> ${resourcePath(
                file,
                destination,
              )}`,
            ),
          ),
        )
        .catch((error) => {
          log(
            `Failed to download latest resource:\n\t${resourceUrl(file)} to\n\t${resourcePath(
              file,
              destination,
            )}\n${error}`,
          );
          throw error;
        });
    }),
  );

  const manifests = Object.values(Manifests)
    .map((resource) => resources.indexOf(resource))
    .map((index) => resourceContents[index])
    .map((manifest) => JSON.parse(manifest));

  const relativeUris = manifests.flatMap((manifest) =>
    manifest.schemas.map((schema: { uri: string }) => schema.uri),
  );

  await Promise.all(
    unique(relativeUris).map((uri) =>
      downloadSchema(uri, destination, log)
        .then(
          tap(() =>
            log(
              `Successfully downloaded schema:\n\t${schemaUrl(uri)}\n\t> ${schemaPath(
                uri,
                destination,
              )}`,
            ),
          ),
        )
        .catch((error) => {
          log(`Failed to download schema: ${uri}, ${error}`);
          throw error;
        }),
    ),
  );
}

/**
 * Downloads the docs into a new folder, then swaps it in for destination. So
 * destination always holds one complete set: a failed download leaves it as it
 * was, and files removed upstream don't linger.
 */
export async function replaceThemeLiquidDocs(destination: string, log: Logger) {
  const tmp = `${destination}.${process.pid}.${Math.random().toString(36).slice(2)}`;
  const staged = `${tmp}.tmp`;
  const old = `${tmp}.old`;
  try {
    await downloadThemeLiquidDocs(staged, log);
    // ponytail: two renames, not one atomic swap. Readers in between fall back to the bundled docs.
    await fs.rename(destination, old).catch((error) => {
      if (error.code !== 'ENOENT') throw error;
    });
    await fs.rename(staged, destination);
  } finally {
    // Downloads still in flight after a failure may write into staged while it's removed.
    await fs.rm(staged, { recursive: true, force: true, maxRetries: 3 });
    await fs.rm(old, { recursive: true, force: true, maxRetries: 3 });
  }
}

function unique<T>(array: T[]): T[] {
  return [...new Set(array).values()];
}
