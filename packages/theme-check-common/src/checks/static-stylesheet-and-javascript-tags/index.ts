import {
  DocumentNode,
  NodeTypes,
  Token,
  TokenType,
  toLiquidAST,
  tokenize,
} from '@shopify/liquid-html-parser';
import { LiquidCheckDefinition, Severity, SourceCodeType } from '../../types';

export const StaticStylesheetAndJavascriptTags: LiquidCheckDefinition = {
  meta: {
    code: 'StaticStylesheetAndJavascriptTags',
    name: 'Reports non static stylesheet and javascript tags',
    docs: {
      description:
        'Reports the usage of Liquid within {% stylesheet %} and {% javascript %} tags, which should only contain static content.',
      recommended: true,
      url: 'https://shopify.dev/docs/storefronts/themes/tools/theme-check/checks/static-stylesheet-and-javascript-tags',
    },
    type: SourceCodeType.LiquidHtml,
    severity: Severity.ERROR,
    schema: {},
    targets: [],
  },

  create(context) {
    return {
      async LiquidRawTag(node) {
        if (node.name !== 'stylesheet' && node.name !== 'javascript') {
          return;
        }

        const body = node.body.value;
        if (!body.includes('{{') && !body.includes('{%')) {
          return;
        }

        const bodyAst = parseRawBodyLiquid(body);
        if (!bodyAst) {
          return;
        }

        const liquidNodes = bodyAst.children.filter(
          (childNode) =>
            childNode.type === NodeTypes.LiquidVariableOutput ||
            childNode.type === NodeTypes.LiquidTag ||
            childNode.type === NodeTypes.LiquidRawTag,
        );

        const bodyOffset = node.body.position.start;
        const tagType = node.name === 'stylesheet' ? 'CSS' : 'JavaScript';

        for (const liquidNode of liquidNodes) {
          const liquidType =
            liquidNode.type === NodeTypes.LiquidVariableOutput ? 'variable' : 'tag';

          context.report({
            message: `Liquid ${liquidType} found in ${tagType} block. {% ${node.name} %} tags should only contain static ${tagType} code.`,
            startIndex: bodyOffset + liquidNode.position.start,
            endIndex: bodyOffset + liquidNode.position.end,
          });
        }
      },
    };
  },
};

function parseRawBodyLiquid(body: string): DocumentNode | null {
  try {
    return toLiquidAST(body);
  } catch {
    const open = findUnclosedDelimiterStart(tokenize(body, { parseHtml: false }));
    if (open === null || open === 0) {
      return null;
    }
    try {
      return toLiquidAST(body.slice(0, open));
    } catch {
      return null;
    }
  }
}

function findUnclosedDelimiterStart(tokens: readonly Token[]): number | null {
  for (let i = tokens.length - 1; i >= 0; i--) {
    const token = tokens[i];
    if (token.type === TokenType.EndOfInput || token.type === TokenType.Text) {
      continue;
    }
    if (
      token.type === TokenType.LiquidVariableOutputOpen ||
      token.type === TokenType.LiquidTagOpen
    ) {
      return token.start;
    }
    return null;
  }
  return null;
}
