import fs from 'node:fs/promises';
import path from 'node:path';
import { glob, type GlobOptionsWithFileTypesUnset } from 'glob';

export async function fileExists(path: string) {
  try {
    await fs.stat(path);
    return true;
  } catch (e) {
    return false;
  }
}

/**
 * Returns the paths that match a glob pattern, sorted, with "/" separators on every platform.
 *
 * glob 9 and later return Windows paths with "\" and do not sort them. The callers expect the
 * sorted "/" paths that glob 8 returned.
 */
export async function globPaths(
  pattern: string,
  options: GlobOptionsWithFileTypesUnset = {},
): Promise<string[]> {
  const paths = await glob(pattern, options);
  return paths
    .map((filePath) => (path.sep === '\\' ? filePath.replace(/\\/g, '/') : filePath))
    .sort((a, b) => a.localeCompare(b, 'en'));
}
