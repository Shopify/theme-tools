import {
  recursiveReadDirectory as findAllFiles,
  path,
  UriString,
} from '@shopify/theme-check-common';
import { IDependencies, ThemeGraph, ThemeModule } from '../types';
import { augmentDependencies } from './augment';
import { getModule, registerActualUris } from './module';
import { traverseModule } from './traverse';

export async function buildThemeGraph(
  rootUri: UriString,
  ideps: IDependencies,
  entryPoints?: UriString[],
): Promise<ThemeGraph> {
  const deps = augmentDependencies(rootUri, ideps);
  const actualUris: UriString[] = [];

  if (entryPoints === undefined) {
    entryPoints = await findAllFiles(deps.fs, rootUri, ([uri]) => {
      const lowerUri = uri.toLowerCase();
      if (lowerUri.endsWith('.liquid') || lowerUri.endsWith('.json')) {
        actualUris.push(uri);
      }
      // Templates are entry points in the theme graph.
      const isTemplateFile = uri.startsWith(path.join(rootUri, 'templates'));

      // Liquid templates use layout/theme.liquid implicitly, and can select
      // other layouts at runtime, so layouts are independently reachable.
      const isLayoutFile =
        uri.startsWith(path.join(rootUri, 'layout')) && lowerUri.endsWith('.liquid');

      // Since any section file can be rendered directly by the Section Rendering API,
      // we consider all section files as entry points.
      const isSectionFile =
        uri.startsWith(path.join(rootUri, 'sections')) && lowerUri.endsWith('.liquid');

      // Shopify renders a contextual section group (`*.context.<name>.json`) in place of its
      // parent in the contexts it names, while `{% sections %}` only names the parent.
      const isContextualSectionGroupFile =
        uri.startsWith(path.join(rootUri, 'sections')) && CONTEXTUAL_JSON.test(uri);

      // Theme app extension app blocks and app embed blocks are independently
      // renderable by Shopify, so treat them as graph entry points too.
      const isThemeAppExtensionBlockFile =
        deps.mode === 'app' &&
        uri.startsWith(path.join(rootUri, 'blocks')) &&
        lowerUri.endsWith('.liquid');

      return (
        isTemplateFile ||
        isLayoutFile ||
        isSectionFile ||
        isContextualSectionGroupFile ||
        isThemeAppExtensionBlockFile
      );
    });
  } else {
    actualUris.push(...entryPoints);
  }

  const graph: ThemeGraph = {
    entryPoints: [],
    modules: {},
    rootUri,
  };

  registerActualUris(graph, actualUris);

  graph.entryPoints = entryPoints
    .map((uri) => getModule(graph, uri))
    .filter((x): x is ThemeModule => x !== undefined);

  await Promise.all(graph.entryPoints.map((entry) => traverseModule(entry, graph, deps)));

  return graph;
}

/** How Shopify names a contextual template or section group. */
const CONTEXTUAL_JSON = /\.context\.[^./]+\.json$/i;
