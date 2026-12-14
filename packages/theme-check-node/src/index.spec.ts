import { afterEach, assert, beforeEach, describe, expect, it } from 'vitest';
import fs from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { path as pathUtils } from '@shopify/theme-check-common';
import {
  Config,
  Offense,
  SourceCodeType,
  getTheme,
  getThemeFilesPathPattern,
  themeCheckRun,
} from './index';
import { Workspace, makeTempWorkspace } from './test/test-helpers';
import { fileURLToPath, pathToFileURL } from 'node:url';

describe('Unit: getTheme', () => {
  let workspace: Workspace;

  beforeEach(async () => {
    workspace = await makeTempWorkspace({
      locales: {
        'en.default.json': '{}',
      },
      snippets: {
        'header.liquid': '',
      },
    });
  });

  afterEach(async () => {
    await workspace.clean();
  });

  it('should correctly get theme on all platforms', async () => {
    const config: Config = {
      context: 'theme',
      checks: [],
      rootUri: workspace.rootUri,
      settings: {},
    };

    const theme = await getTheme(config);
    expect(theme).to.have.lengthOf(2);
    const jsonFile = theme.find((sc) => sc.type === SourceCodeType.JSON);
    assert(jsonFile);

    // internally we expect the path to be normalized
    expect(jsonFile.uri).to.equal(workspace.uri('locales/en.default.json').replace(/\\/g, '/'));
  });

  it('finds nested files, sorted, under a root path with spaces and braces', async () => {
    const parent = await fs.mkdtemp(path.join(os.tmpdir(), 'theme-check-glob-'));
    try {
      const root = path.join(parent, 'my theme {a,b} [1]');
      const files = [
        'blocks/group/inner.liquid',
        'locales/en.default.json',
        'sections/header.liquid',
        'snippets/deep/nested/card.liquid',
        'templates/customers/account.json',
      ];
      for (const file of [...files, 'assets/theme.js', 'node_modules/pkg/ignored.liquid']) {
        await fs.mkdir(path.dirname(path.join(root, file)), { recursive: true });
        await fs.writeFile(path.join(root, file), file.endsWith('.json') ? '{}' : '');
      }

      const rootUri = pathUtils.normalize(pathToFileURL(root).toString());
      const theme = await getTheme({
        context: 'theme',
        checks: [],
        rootUri,
        settings: {},
        ignore: ['node_modules/*'],
      });

      expect(theme.map((sc) => pathUtils.relative(sc.uri, rootUri))).toEqual(files);
    } finally {
      await fs.rm(parent, { recursive: true, force: true });
    }
  });

  it('does not load files from case-distinct sibling root directories', async () => {
    const parent = await fs.mkdtemp(path.join(os.tmpdir(), 'theme-check-sibling-'));
    try {
      const lowerRoot = path.join(parent, 'shop');
      const upperRoot = path.join(parent, 'Shop');
      await fs.mkdir(path.join(lowerRoot, 'snippets'), { recursive: true });
      await fs.mkdir(path.join(upperRoot, 'snippets'), { recursive: true });
      await fs.writeFile(path.join(lowerRoot, 'snippets', 'card.LIQUID'), 'hello');
      await fs.writeFile(path.join(lowerRoot, 'snippets', 'meta.Json'), '{}');
      await fs.writeFile(path.join(upperRoot, 'snippets', 'sibling.liquid'), '{% assign = 1 %}');

      const entries = await fs.readdir(parent);
      if (!entries.includes('shop') || !entries.includes('Shop')) {
        // Case-insensitive filesystem cannot distinguish sibling roots
        return;
      }

      const lowerUri = pathUtils.normalize(pathToFileURL(lowerRoot).toString());
      const theme = await getTheme({
        context: 'theme',
        checks: [],
        rootUri: lowerUri,
        settings: {},
      });
      expect(theme.map((f) => pathUtils.relative(f.uri, lowerUri)).sort()).toEqual([
        'snippets/card.LIQUID',
        'snippets/meta.Json',
      ]);

      const { offenses } = await themeCheckRun(lowerRoot);
      expect(offenses.filter((o) => o.uri.includes('/Shop/'))).toEqual([]);
    } finally {
      await fs.rm(parent, { recursive: true, force: true });
    }
  });
});

describe('Unit: getThemeFilesPathPattern', () => {
  // This is mostly just to catch edge cases in Windows paths. We want
  // to ensure that paths do not start with a leading slash on Windows.
  it('should correctly format the glob pattern', () => {
    const rootUri = pathToFileURL(__dirname);
    const normalizedGlob = getThemeFilesPathPattern(rootUri.toString());

    expect(normalizedGlob).to.equal(__dirname.replace(/\\/g, '/') + '/**/*.{liquid,json}');
  });
});

describe('Integration: themeCheckRun', () => {
  const theme = {
    sections: {
      'main.liquid': "{% render 'card' %}",
    },
    snippets: {
      'card.liquid': `
        {% doc %}
          @param {string} title - The card title
        {% enddoc %}
      `,
    },
  };

  const missingArguments = (offenses: Offense[]) =>
    offenses.filter(({ check }) => check === 'MissingRenderSnippetArguments');

  it('reports cross-file LiquidDoc errors when the root path has a space', async () => {
    const workspace = await makeTempWorkspace(theme, path.join(os.tmpdir(), 'theme check.XXXXX'));
    try {
      const { offenses } = await themeCheckRun(fileURLToPath(workspace.rootUri));
      expect(missingArguments(offenses)).toHaveLength(1);
    } finally {
      await workspace.clean();
    }
  });

  it('reports cross-file LiquidDoc errors under the root set in the config', async () => {
    const workspace = await makeTempWorkspace({
      '.theme-check.yml': 'root: ./dist',
      dist: theme,
    });
    try {
      const { offenses } = await themeCheckRun(fileURLToPath(workspace.rootUri));
      expect(missingArguments(offenses)).toHaveLength(1);
    } finally {
      await workspace.clean();
    }
  });

  it('reports the same orphaned snippets with a file in templates that is not a template', async () => {
    const orphanedSnippets = async (templates: Record<string, any>) => {
      const workspace = await makeTempWorkspace({
        layout: { 'theme.liquid': '{{ content_for_layout }}' },
        sections: { 'main.liquid': "{% render 'greeting' %}" },
        snippets: { 'greeting.liquid': 'Hello', 'orphan.liquid': 'Orphan' },
        templates: {
          'index.json': '{ "sections": { "main": { "type": "main" } }, "order": ["main"] }',
          ...templates,
        },
      });
      try {
        const { offenses } = await themeCheckRun(fileURLToPath(workspace.rootUri));
        const rootUri = pathUtils.normalize(workspace.rootUri);
        return offenses
          .filter(({ check }) => check === 'OrphanedSnippet')
          .map(({ uri }) => pathUtils.relative(uri, rootUri));
      } finally {
        await workspace.clean();
      }
    };

    expect(await orphanedSnippets({})).toEqual(['snippets/orphan.liquid']);
    expect(await orphanedSnippets({ '.DS_Store': '', customers: { '.keep': '' } })).toEqual([
      'snippets/orphan.liquid',
    ]);
  });

  it('reads and checks files with uppercase or mixed-case .liquid and .json extensions', async () => {
    const workspace = await makeTempWorkspace({
      snippets: { 'card.LIQUID': '{% assign = 1 %}' },
      sections: {
        'top-group.JSON': '{"type": "header", "name": "Top", "sections": {',
        'hero.LIQUID':
          '<div>Hello</div>{% schema %}{"name":"Hero","settings":[{"type":"text","id":"heading","label":"Heading"}]}{% endschema %}',
      },
      templates: {
        'index.Json': '{"sections":{"main":{"type":"missing"}},"order":["main"]}',
        'page.JSON':
          '{"sections":{"main":{"type":"hero","settings":{"unknown_key":"x"}}},"order":["main"]}',
      },
    });
    try {
      const { theme, offenses } = await themeCheckRun(fileURLToPath(workspace.rootUri));
      const rootUri = pathUtils.normalize(workspace.rootUri);
      const uris = theme.map((f) => pathUtils.relative(f.uri, rootUri)).sort();
      expect(uris).toEqual([
        'sections/hero.LIQUID',
        'sections/top-group.JSON',
        'snippets/card.LIQUID',
        'templates/index.Json',
        'templates/page.JSON',
      ]);
      const reported = offenses
        .map((o) => `${o.check}:${pathUtils.relative(o.uri, rootUri)}`)
        .sort();
      expect(reported).toContain('LiquidSyntaxError:snippets/card.LIQUID');
      expect(reported).toContain('ValidJSON:sections/top-group.JSON');
      expect(reported).toContain('JSONMissingSection:templates/index.Json');
      expect(reported).toContain('ValidSettingsKey:templates/page.JSON');
    } finally {
      await workspace.clean();
    }
  });

  it('resolves graph references to uppercase .LIQUID snippets without reporting OrphanedSnippet', async () => {
    const workspace = await makeTempWorkspace({
      sections: {
        'hero.liquid': "{% render 'card' %}",
      },
      snippets: {
        'card.LIQUID': "{% render 'inner' %}",
        'inner.LIQUID': '<p>Inner</p>',
        'unused.LIQUID': '<p>Unused</p>',
      },
    });
    try {
      const { offenses } = await themeCheckRun(fileURLToPath(workspace.rootUri));
      const rootUri = pathUtils.normalize(workspace.rootUri);
      const orphans = offenses
        .filter(({ check }) => check === 'OrphanedSnippet')
        .map(({ uri }) => pathUtils.relative(uri, rootUri));
      expect(orphans).toEqual(['snippets/unused.LIQUID']);
    } finally {
      await workspace.clean();
    }
  });

  it('resolves document definitions and block parameters for uppercase .LIQUID blocks', async () => {
    const workspace = await makeTempWorkspace({
      blocks: {
        'card.LIQUID': [
          '{{ heading }}',
          '{{ missing_var }}',
          '{% schema %}',
          '{',
          '  "name": "Card",',
          '  "settings": [{ "type": "text", "id": "heading", "label": "Heading" }]',
          '}',
          '{% endschema %}',
        ].join('\n'),
      },
    });
    try {
      const { offenses } = await themeCheckRun(fileURLToPath(workspace.rootUri));
      const rootUri = pathUtils.normalize(workspace.rootUri);
      const undef = offenses
        .filter(({ check }) => check === 'UndefinedObject')
        .map(({ uri, message }) => `${pathUtils.relative(uri, rootUri)}:${message}`);
      expect(undef).toEqual(["blocks/card.LIQUID:Unknown object 'missing_var' used."]);
    } finally {
      await workspace.clean();
    }
  });
});
