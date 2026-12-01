import { AbstractFileSystem, FileType } from '@shopify/theme-check-common';
import { beforeEach, describe, expect, it } from 'vitest';
import { DocumentManager } from '../documents';
import { ThemeGraphManager } from '../server/ThemeGraphManager';
import { mockConnection } from '../test/MockConnection';
import { DocumentLinksProvider } from './DocumentLinksProvider';

describe('DocumentLinksProvider', () => {
  let documentManager: DocumentManager;
  let documentLinksProvider: DocumentLinksProvider;
  let rootUri: string;
  let uriString: string;
  let files: Set<string>;
  let fileContents: Map<string, string>;

  beforeEach(() => {
    rootUri = 'file:///path/to/project';
    files = new Set();
    fileContents = new Map();
    const fs: AbstractFileSystem = {
      readFile: async (uri) => {
        if (fileContents.has(uri)) return fileContents.get(uri)!;
        const doc = documentManager.get(uri);
        if (doc) return doc.textDocument.getText();
        if (files.has(uri)) return '';
        throw new Error(`File not found: ${uri}`);
      },
      readDirectory: async (uri) => {
        const prefix = uri.endsWith('/') ? uri : `${uri}/`;
        const entries = new Map<string, FileType>();
        const allUris = new Set([
          ...files,
          ...fileContents.keys(),
          ...documentManager.openDocuments.map((d) => d.uri),
        ]);
        for (const fileUri of allUris) {
          if (!fileUri.startsWith(prefix)) continue;
          const rest = fileUri.slice(prefix.length);
          const slashIdx = rest.indexOf('/');
          if (slashIdx === -1) {
            entries.set(fileUri, FileType.File);
          } else {
            entries.set(`${prefix}${rest.slice(0, slashIdx)}`, FileType.Directory);
          }
        }
        return [...entries.entries()];
      },
      stat: async (uri) => {
        const isFile = files.has(uri) || fileContents.has(uri) || !!documentManager.get(uri);
        if (isFile) {
          return { type: FileType.File, size: 1 };
        }
        const prefix = uri.endsWith('/') ? uri : `${uri}/`;
        const allUris = new Set([
          ...files,
          ...fileContents.keys(),
          ...documentManager.openDocuments.map((d) => d.uri),
        ]);
        for (const fileUri of allUris) {
          if (fileUri.startsWith(prefix) || uri === rootUri) {
            return { type: FileType.Directory, size: 0 };
          }
        }
        throw new Error(`File not found: ${uri}`);
      },
    };
    documentManager = new DocumentManager(
      fs,
      undefined,
      undefined,
      async () => 'theme',
      async () => true,
    );
    const themeGraphManager = new ThemeGraphManager(
      mockConnection(rootUri),
      documentManager,
      fs,
      async () => rootUri,
    );
    documentLinksProvider = new DocumentLinksProvider(documentManager, themeGraphManager);
  });

  it('should return an empty array for non-LiquidHtml documents', async () => {
    uriString = 'file:///path/to/non-liquid-html-document.txt';
    rootUri = 'file:///path/to/project';

    documentManager.open(uriString, 'Sample plain text content', 1);

    const result = await documentLinksProvider.documentLinks(uriString);
    expect(result).toEqual([]);
  });

  it('should return an empty array for non-existent documents', async () => {
    uriString = 'file:///path/to/non-existent-document.txt';
    rootUri = 'file:///path/to/project';

    const result = await documentLinksProvider.documentLinks(uriString);
    expect(result).toEqual([]);
  });

  it('should return a list of document links with correct URLs for a LiquidHtml document', async () => {
    rootUri = 'file:///path/to/project';
    uriString = `${rootUri}/sections/liquid-html-document.liquid`;

    const liquidHtmlContent = `
      {% render 'snippet1' %}
      {% include 'snippet2' %}
      {% section 'header' %}
      {% echo 'echo.js' | asset_url %}
      {% assign x = 'assign.css' | asset_url %}
      {{ 'asset.js' | asset_url }}
      {% content_for 'block', type: 'block_name' %}
      {% block 'container' %}{% endblock %}
      {% block '_private' %}{% endblock %}
      {% block 'with_args', block.settings.alignment: 'center' %}{% endblock %}
    `;

    documentManager.open(uriString, liquidHtmlContent, 1);

    const result = await documentLinksProvider.documentLinks(uriString);
    const expectedUrls = [
      'file:///path/to/project/snippets/snippet1.liquid',
      'file:///path/to/project/snippets/snippet2.liquid',
      'file:///path/to/project/sections/header.liquid',
      'file:///path/to/project/assets/echo.js',
      'file:///path/to/project/assets/assign.css',
      'file:///path/to/project/assets/asset.js',
      'file:///path/to/project/blocks/block_name.liquid',
      'file:///path/to/project/blocks/container.liquid',
      'file:///path/to/project/blocks/_private.liquid',
      'file:///path/to/project/blocks/with_args.liquid',
    ];

    expect(result.length).toBe(expectedUrls.length);
    for (let i = 0; i < expectedUrls.length; i++) {
      expect(result[i].target).toBe(expectedUrls[i]);
    }
  });

  it('links an asset to the file Shopify serves it from', async () => {
    rootUri = 'file:///path/to/project';
    uriString = `${rootUri}/layout/theme.liquid`;
    files = new Set(
      [
        'theme.css',
        'theme.css.liquid',
        'theme.js.liquid',
        'theme.scss.liquid',
        'plain.scss',
        'logo.png',
      ].map((file) => `${rootUri}/assets/${file}`),
    );

    documentManager.open(
      uriString,
      `
      {{ 'theme.css' | asset_url }}
      {{ 'theme.js' | asset_url }}
      {{ 'theme.scss.css' | asset_url }}
      {{ 'plain.scss.css' | asset_url }}
      {{ 'logo.png' | asset_url }}
      {{ 'missing.css' | asset_url }}
    `,
      1,
    );

    const result = await documentLinksProvider.documentLinks(uriString);
    expect(result.map((link) => link.target)).toEqual([
      `${rootUri}/assets/theme.css.liquid`,
      `${rootUri}/assets/theme.js.liquid`,
      `${rootUri}/assets/theme.scss.liquid`,
      `${rootUri}/assets/plain.scss`,
      `${rootUri}/assets/logo.png`,
      `${rootUri}/assets/missing.css`,
    ]);
  });

  it.each([
    "{% block 'shopify://apps/example_app/blocks/example-block/00000000-0000-4000-8000-000000000000' %}{% endblock %}",
    "{% liquid\n block 'shopify://apps/example_app/blocks/example-block/00000000-0000-4000-8000-000000000000'\n endblock\n %}",
    "{% block 'shopify://apps/example_app/blocks/example-block/00000000-0000-4000-8000-000000000000', heading: 'Hi', items: [1, true] %}{% endblock %}",
    "{% liquid\n block 'shopify://apps/example_app/blocks/example-block/00000000-0000-4000-8000-000000000000', heading: 'Hi', items: [1, true]\n endblock\n %}",
  ])('should skip app block links while preserving theme block links: %s', async (appBlock) => {
    rootUri = 'file:///path/to/project';
    uriString = `${rootUri}/templates/index.liquid`;
    documentManager.open(uriString, `${appBlock}{% block 'container' %}{% endblock %}`, 1);

    const result = await documentLinksProvider.documentLinks(uriString);
    expect(result.map((link) => link.target)).toEqual([`${rootUri}/blocks/container.liquid`]);
  });

  it('should not create a link for the {% partial %} tag', async () => {
    rootUri = 'file:///path/to/project';
    uriString = `${rootUri}/sections/liquid-html-document.liquid`;

    documentManager.open(uriString, `{% partial 'x' %}{% endpartial %}`, 1);

    const result = await documentLinksProvider.documentLinks(uriString);
    expect(result).toEqual([]);
  });

  it('should create links for schema block and preset references while skipping @theme/@app', async () => {
    rootUri = 'file:///path/to/project';
    uriString = `${rootUri}/sections/hero.liquid`;
    files.add(`${rootUri}/blocks/custom-block.liquid`);
    files.add(`${rootUri}/blocks/preset-block.liquid`);
    files.add(`${rootUri}/blocks/public-block.liquid`);

    documentManager.open(
      uriString,
      `
      {% schema %}
      {
        "name": "Hero",
        "blocks": [
          { "type": "@theme" },
          { "type": "@app" },
          { "type": "custom-block" }
        ],
        "presets": [
          {
            "name": "Hero",
            "blocks": [{ "type": "preset-block" }]
          }
        ]
      }
      {% endschema %}
    `,
      1,
    );

    const result = await documentLinksProvider.documentLinks(uriString);
    expect(result).toHaveLength(2);
    expect(result.map((link) => link.target)).toEqual(
      expect.arrayContaining([
        `${rootUri}/blocks/custom-block.liquid`,
        `${rootUri}/blocks/preset-block.liquid`,
      ]),
    );
  });

  it('should create links from web components to their JavaScript asset', async () => {
    rootUri = 'file:///path/to/project';
    uriString = `${rootUri}/sections/product.liquid`;
    fileContents.set(
      `${rootUri}/assets/custom-element.js`,
      `
      class CustomElement extends HTMLElement {}
      customElements.define('custom-element', CustomElement);
    `,
    );

    documentManager.open(uriString, `<custom-element></custom-element>`, 1);

    const result = await documentLinksProvider.documentLinks(uriString);
    expect(result.map((link) => link.target)).toEqual([`${rootUri}/assets/custom-element.js`]);
  });
});
