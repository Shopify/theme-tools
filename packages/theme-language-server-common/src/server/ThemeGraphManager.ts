import {
  AbstractFileSystem,
  path,
  recursiveReadDirectory,
  SectionSchema,
  SourceCodeType,
  ThemeBlockSchema,
  Mode,
} from '@shopify/theme-check-common';
import {
  buildThemeGraph,
  getWebComponentMap,
  IDependencies as GraphDependencies,
  Location,
  toSourceCode,
  WebComponentMap,
} from '@shopify/theme-graph';
import { Range } from 'vscode-json-languageservice';
import { Connection } from 'vscode-languageserver';
import { TextDocument } from 'vscode-languageserver-textdocument';
import { DocumentManager } from '../documents';
import {
  AugmentedLocation,
  AugmentedLocationWithExistence,
  AugmentedReference,
  ThemeGraphDidUpdateNotification,
} from '../types';
import { debounce } from '../utils';
import { FindThemeRootURI } from '../internal-types';

export class ThemeGraphManager {
  graphs: Map<string, ReturnType<typeof buildThemeGraph>> = new Map();

  constructor(
    private connection: Connection,
    private documentManager: DocumentManager,
    private fs: AbstractFileSystem,
    private findThemeRootURI: FindThemeRootURI,
    private getModeForURI: (uri: string) => Promise<Mode> = async () => 'theme',
  ) {}

  async getThemeGraphForURI(uri: string) {
    const rootUri = await this.findThemeRootURI(uri);
    if (!rootUri) {
      return undefined;
    }

    if (!this.graphs.has(rootUri)) {
      this.graphs.set(rootUri, this.buildThemeGraph(rootUri));
    }

    return this.graphs.get(rootUri);
  }

  async getReferences(
    uri: string,
    offset?: number,
    { includeIndirect = true, includePreset = true } = {},
  ) {
    const graph = await this.getThemeGraphForURI(uri);
    if (!graph) return [];

    const module = graph.modules[uri] ?? graph.modules[path.canonicalizeExtension(uri)];
    if (!module) return [];

    const includedTypes: (AugmentedReference['type'] | undefined)[] = [
      'direct',
      includeIndirect ? 'indirect' : undefined,
      includePreset ? 'preset' : undefined,
    ];

    const refs = module.references.filter((dep) => includedTypes.includes(dep.type));

    return Promise.all(
      refs.map(async (ref) => {
        const [source, target] = await Promise.all([
          this.augmentedLocation(ref.source),
          this.augmentedLocation(ref.target),
        ]);
        return {
          ...ref,
          source: source,
          target: target,
        } as AugmentedReference;
      }),
    );
  }

  async getDependencies(
    uri: string,
    offset?: number,
    { includeIndirect = true, includePreset = true } = {},
  ) {
    const graph = await this.getThemeGraphForURI(uri);
    if (!graph) return [];

    let module = graph.modules[uri] ?? graph.modules[path.canonicalizeExtension(uri)];
    if (!module) {
      // If the module is not found, we might be dealing with dead code.
      // dead code doesn't show up in the graph, but it might still have dependencies.
      // So we're building a smaller graph with that file as entry point to figure
      // out what it depends on.
      const deadCodeGraph = await this.buildThemeGraph(graph.rootUri, [uri]);
      module = deadCodeGraph.modules[uri] ?? deadCodeGraph.modules[path.canonicalizeExtension(uri)];
    }

    // If the module is still not found, we return an empty array.
    if (!module) return [];

    const includedTypes: (AugmentedReference['type'] | undefined)[] = [
      'direct',
      includeIndirect ? 'indirect' : undefined,
      includePreset ? 'preset' : undefined,
    ];

    const deps = module.dependencies.filter((dep) => includedTypes.includes(dep.type)) ?? [];

    return Promise.all(
      deps.map(async (dep) => {
        const [source, target] = await Promise.all([
          this.augmentedLocation(dep.source),
          this.augmentedLocation(dep.target),
        ]);
        return {
          ...dep,
          source: source,
          target: target,
        } as AugmentedReference;
      }),
    );
  }

  async augmentedLocation(loc: Location): Promise<AugmentedLocation> {
    const sourceCode = await this.getSourceCode(loc.uri).catch(() => undefined);
    const { uri, range } = loc;
    if (!sourceCode || !range)
      return { exists: !!sourceCode, ...loc } as AugmentedLocationWithExistence;

    let doc = this.documentManager.get(loc.uri)?.textDocument;
    if (!doc) {
      doc = TextDocument.create(sourceCode.uri, sourceCode.type, 0, sourceCode.source);
    }

    return {
      uri: uri,
      range: range,
      excerpt: sourceCode.source.slice(range[0], range[1]),
      position: Range.create(doc.positionAt(range[0]), doc.positionAt(range[0])),
      exists: true, // implicit since sourceCode exists
    };
  }

  async deadCode(rootUri: string): Promise<string[]> {
    const graph = await this.getThemeGraphForURI(rootUri);
    if (!graph) return [];

    const files = await recursiveReadDirectory(this.fs, rootUri, ([uri]) =>
      isDeadCodeCandidate(rootUri, uri),
    );

    const unusedFiles = new Set<string>();
    for (const file of files) {
      if (!graph.modules[file]) {
        unusedFiles.add(file);
      }
    }

    return Array.from(unusedFiles).sort();
  }

  public operationQueue: string[] = [];

  async rename(oldUri: string, newUri: string) {
    this.operationQueue.push(oldUri);
    this.operationQueue.push(newUri);
    this.processQueue();
  }

  async change(uri: string) {
    this.operationQueue.push(uri);
    this.processQueue();
  }

  async create(uri: string) {
    this.operationQueue.push(uri);
    this.processQueue();
  }

  async delete(uri: string) {
    this.operationQueue.push(uri);
    this.processQueue();
  }

  private processQueue = debounce(async () => {
    const operations = [...new Set(this.operationQueue.splice(0, this.operationQueue.length))];
    if (operations.length === 0) return;

    const anyUri = operations[0];
    const rootUri = await this.findThemeRootURI(anyUri);
    if (!rootUri) return;

    const graph = this.graphs.get(rootUri);
    if (!graph) return;
    // Let a build in progress finish first. A graph that failed to build is rebuilt too.
    await graph.catch(() => {});

    this.graphs.delete(rootUri);
    await this.getThemeGraphForURI(rootUri);
    this.connection.sendNotification(ThemeGraphDidUpdateNotification.type, { uri: rootUri });
  }, 500);

  private buildThemeGraph = async (rootUri: string, entryPoints?: string[]) => {
    const { documentManager } = this;
    await documentManager.preload(rootUri);

    const dependencies = await this.graphDependencies(rootUri);
    return buildThemeGraph(rootUri, dependencies, entryPoints);
  };

  private getSourceCode = async (uri: string) => {
    const doc = this.documentManager.get(uri);
    if (doc) return doc;

    const source = await this.fs.readFile(uri);
    return toSourceCode(uri, source);
  };

  private getWebComponentMap(rootUri: string): Promise<WebComponentMap> {
    const { fs, getSourceCode } = this;
    return getWebComponentMap(rootUri, { fs, getSourceCode });
  }

  private async graphDependencies(rootUri: string): Promise<GraphDependencies> {
    const { documentManager, fs, getSourceCode } = this;
    const [webComponentDefs, mode] = await Promise.all([
      this.getWebComponentMap(rootUri),
      this.getModeForURI(rootUri),
    ]);
    return {
      fs: fs,
      getSourceCode: getSourceCode,
      mode,
      async getBlockSchema(name: string) {
        const blockUri = path.join(rootUri, 'blocks', `${name}.liquid`);
        const doc = documentManager.get(blockUri);
        if (!doc || doc.type !== SourceCodeType.LiquidHtml) {
          return;
        }
        return (await doc.getSchema()) as ThemeBlockSchema;
      },
      async getSectionSchema(name) {
        const sectionUri = path.join(rootUri, 'sections', `${name}.liquid`);
        const doc = documentManager.get(sectionUri);
        if (!doc || doc.type !== SourceCodeType.LiquidHtml) {
          return;
        }
        return (await doc.getSchema()) as SectionSchema;
      },
      getWebComponentDefinitionReference(customElementName: string) {
        return webComponentDefs.get(customElementName);
      },
    };
  }
}

/**
 * Theme files the graph links to. Only these can be reported as orphaned.
 */
const THEME_FILES: Record<string, string[]> = {
  // The graph links `theme.css` to `theme.css.liquid`, but follows no other
  // Liquid asset such as `icon.svg.liquid`. Tooling files such as
  // `assets/package.json` aren't theme files.
  assets: ['.css', '.js', '.css.liquid', '.js.liquid', '.scss.liquid'],
  blocks: ['.liquid'],
  layout: ['.liquid'],
  sections: ['.liquid', '.json'],
  snippets: ['.liquid'],
  templates: ['.liquid', '.json'],
};

function isDeadCodeCandidate(rootUri: string, uri: string): boolean {
  return Object.entries(THEME_FILES).some(
    ([directory, extensions]) =>
      uri.startsWith(path.join(rootUri, directory) + '/') &&
      extensions.some((extension) => uri.endsWith(extension)),
  );
}
