import { getLiquidOnlyAST } from '../../to-source-code';
import { Severity, SourceCodeType, type LiquidCheckDefinition } from '../../types';
import { visit } from '../../visitor';

const message =
  "Use only one {% content_for 'blocks' %} tag per file, even across conditional branches.";

export const ContentForBlocksOncePerFile: LiquidCheckDefinition = {
  meta: {
    code: 'ContentForBlocksOncePerFile',
    name: 'Prevent duplicate dynamic block tags',
    docs: {
      description: message,
      recommended: true,
      url: 'https://shopify.dev/docs/storefronts/themes/tools/theme-check/checks/content-for-blocks-once-per-file',
    },
    type: SourceCodeType.LiquidHtml,
    severity: Severity.ERROR,
    schema: {},
    targets: [],
  },
  create(context) {
    if (context.mode !== 'theme' || !context.file.source.includes('content_for')) return {};

    const relativePath = context.toRelativePath(context.file.uri);
    if (!relativePath.startsWith('sections/') && !relativePath.startsWith('blocks/')) return {};

    return {
      async onCodePathStart(file) {
        const ast = getLiquidOnlyAST(file);
        if (ast instanceof Error) return;

        const tags = visit<SourceCodeType.LiquidHtml, { start: number; end: number }>(ast, {
          LiquidTag(node) {
            if (
              node.name === 'content_for' &&
              typeof node.markup !== 'string' &&
              node.markup.contentForType.value === 'blocks'
            ) {
              return node.position;
            }
          },
        });

        tags.sort((a, b) => a.start - b.start);
        for (const tag of tags.slice(1)) {
          context.report({ message, startIndex: tag.start, endIndex: tag.end });
        }
      },
    };
  },
};
