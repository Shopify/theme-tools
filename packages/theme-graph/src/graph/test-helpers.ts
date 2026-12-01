import {
  AbstractFileSystem,
  FileType,
  LiquidSourceCode,
  memoize,
  path as pathUtils,
  SectionSchema,
  ThemeBlockSchema,
  toSchema,
} from '@shopify/theme-check-common';
import fs from 'node:fs/promises';
import { vi } from 'vitest';
import { URI } from 'vscode-uri';
import { getWebComponentMap } from '../getWebComponentMap';
import { toSourceCode } from '../toSourceCode';
import { identity } from '../utils';

export function makeGetSourceCode(fs: AbstractFileSystem) {
  return memoize(async function getSourceCode(uri: string) {
    const source = await fs.readFile(uri);
    return toSourceCode(URI.file(uri).toString(), source);
  }, identity);
}

export const fixturesRoot = pathUtils.join(URI.file(__dirname), ...'../../fixtures'.split('/'));
export const skeleton = pathUtils.join(fixturesRoot, 'skeleton');

export async function getDependencies(
  rootUri: string,
  fileSystem: AbstractFileSystem = NodeFileSystem,
) {
  const getSourceCode = makeGetSourceCode(fileSystem);
  const deps = {
    fs: fileSystem,
    getSectionSchema: memoize(async (name: string) => {
      const uri = pathUtils.join(rootUri, 'sections', `${name}.liquid`);
      const sourceCode = (await getSourceCode(uri)) as LiquidSourceCode;
      return (await toSchema('theme', uri, sourceCode, async () => true)) as SectionSchema;
    }, identity),
    getBlockSchema: memoize(async (name: string) => {
      const uri = pathUtils.join(rootUri, 'blocks', `${name}.liquid`);
      const sourceCode = (await getSourceCode(uri)) as LiquidSourceCode;
      return (await toSchema('theme', uri, sourceCode, async () => true)) as ThemeBlockSchema;
    }, identity),
    getSourceCode,
    getWebComponentDefinitionReference: (customElementName: string) =>
      webComponentDefs.get(customElementName),
  };

  const webComponentDefs = await getWebComponentMap(rootUri, deps);

  return deps;
}

// This thing is way too hard to type.
export function mockImpl(obj: any, method: any, callback: any) {
  const original = obj[method].bind(obj);
  return vi.spyOn(obj, method).mockImplementation(function () {
    return callback(original, ...arguments);
  });
}

// A copy of @shopify/theme-check-node's NodeFileSystem. Importing that package here would make
// it a dependency of theme-graph, which it depends on, and pnpm refuses to order a cycle.
const NodeFileSystem: AbstractFileSystem = {
  async readFile(uri) {
    return fs.readFile(pathUtils.fsPath(uri), 'utf8');
  },

  async readDirectory(uri) {
    const files = await fs.readdir(pathUtils.fsPath(uri), { withFileTypes: true });
    return files.map((file) => [
      pathUtils.join(uri, file.name),
      file.isDirectory() ? FileType.Directory : FileType.File,
    ]);
  },

  async stat(uri) {
    const stats = await fs.stat(pathUtils.fsPath(uri));
    return {
      type: stats.isDirectory() ? FileType.Directory : FileType.File,
      size: stats.size,
    };
  },
};
