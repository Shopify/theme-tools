import {
  LiquidDocParamNode,
  LiquidHtmlNode,
  LiquidTag,
  LiquidTagAssign,
  LiquidTagCapture,
  LiquidTagDecrement,
  LiquidTagFor,
  LiquidTagIncrement,
  LiquidTagTablerow,
  LiquidVariableLookup,
  NamedTags,
  NodeTypes,
  Position,
} from '@shopify/liquid-html-parser';
import { BLOCK_CONTENT_PARAMETER } from '../../block-parameters';
import * as path from '../../path';
import { isBlock } from '../../to-schema';
import {
  Context,
  LiquidCheckDefinition,
  Mode,
  Severity,
  SourceCodeType,
  ThemeDocset,
} from '../../types';
import { isError, last } from '../../utils';
import { hasLiquidDoc } from '../../liquid-doc/liquidDoc';
import { getAncestorUris } from '../../utils/traversal';
import { isWithinRawTagThatDoesNotParseItsContents } from '../utils';

type Scope = { start?: number; end?: number };

export const UndefinedObject: LiquidCheckDefinition = {
  meta: {
    code: 'UndefinedObject',
    name: 'Undefined Object',
    docs: {
      description: 'This check exists to identify references to undefined Liquid objects.',
      recommended: true,
      url: 'https://shopify.dev/docs/storefronts/themes/tools/theme-check/checks/undefined-object',
    },
    type: SourceCodeType.LiquidHtml,
    severity: Severity.WARNING,
    schema: {},
    targets: [],
  },

  create(context) {
    const relativePath = context.toRelativePath(context.file.uri);
    const ast = context.file.ast;

    if (isError(ast)) return {};

    /**
     * Skip this check when a snippet does not have the presence of doc tags.
     */
    if (relativePath.startsWith('snippets/') && !hasLiquidDoc(ast)) return {};

    /**
     * Skip this check when definitions for global objects are unavailable.
     */
    if (!context.themeDocset) {
      return {};
    }

    const themeDocset = context.themeDocset;
    const scopedVariables: Map<string, Scope[]> = new Map();
    const fileScopedVariables: Set<string> = new Set(builtInVariables(relativePath));
    const variables: LiquidVariableLookup[] = [];

    function indexVariableScope(variableName: string | null, scope: Scope) {
      if (!variableName) return;

      const indexedScope = scopedVariables.get(variableName) ?? [];
      scopedVariables.set(variableName, indexedScope.concat(scope));
    }

    return {
      async LiquidDocParamNode(node: LiquidDocParamNode) {
        const paramName = node.paramName?.value;
        if (paramName) {
          fileScopedVariables.add(paramName);
        }
      },

      async LiquidTag(node, ancestors) {
        if (isWithinRawTagThatDoesNotParseItsContents(ancestors)) return;

        if (isLiquidTagAssign(node)) {
          indexVariableScope(node.markup.name, {
            start: node.blockStartPosition.end,
          });
        }

        if (isLiquidTagCapture(node)) {
          indexVariableScope(node.markup.name, {
            start: node.blockEndPosition?.end,
          });
        }

        /**
         * {% form 'cart', cart %}
         *   {{ form }}
         * {% endform %}
         */
        if (['form', 'paginate'].includes(node.name)) {
          indexVariableScope(node.name, {
            start: node.blockStartPosition.end,
            end: node.blockEndPosition?.start,
          });
        }

        /* {% layout none %} */
        if (node.name === 'layout') {
          indexVariableScope('none', {
            start: node.position.start,
            end: node.position.end,
          });
        }

        /* {% increment var %} */
        if (
          (isLiquidTagIncrement(node) || isLiquidTagDecrement(node)) &&
          node.markup.name !== null
        ) {
          indexVariableScope(node.markup.name, {
            start: node.position.start,
          });
        }

        /**
         * {% for x in y %}
         *   {{ forloop }}
         *   {{ x }}
         * {% endfor %}
         */
        if (isLiquidForTag(node) || isLiquidTableRowTag(node)) {
          indexVariableScope(node.markup.variableName, {
            start: node.blockStartPosition.end,
            end: node.blockEndPosition?.start,
          });
          indexVariableScope(node.name === 'for' ? 'forloop' : 'tablerowloop', {
            start: node.blockStartPosition.end,
            end: node.blockEndPosition?.start,
          });
        }
      },

      async VariableLookup(node, ancestors) {
        if (isWithinRawTagThatDoesNotParseItsContents(ancestors)) return;

        const parent = last(ancestors);
        if (isLiquidTag(parent) && isLiquidTagCapture(parent)) return;
        if (isForOffsetContinue(node, ancestors)) return;

        variables.push(node);
      },

      async onCodePathEnd() {
        const objects = await globalObjects(themeDocset, context);

        objects.forEach((obj) => fileScopedVariables.add(obj.name));
        (await themeBlockParameterNames(context)).forEach((name) => fileScopedVariables.add(name));

        variables.forEach((variable) => {
          if (!variable.name) return;

          const isVariableDefined = isDefined(
            variable.name,
            variable.position,
            fileScopedVariables,
            scopedVariables,
          );
          if (isVariableDefined) return;

          context.report({
            message: `Unknown object '${variable.name}' used.`,
            startIndex: variable.position.start,
            endIndex: variable.position.end,
          });
        });
      },
    };
  },
};

async function globalObjects(
  themeDocset: ThemeDocset,
  context: Context<SourceCodeType.LiquidHtml>,
) {
  const objects = await themeDocset.objects();
  const relativePath = context.toRelativePath(context.file.uri);
  const contextualObjects = new Set([
    ...getContextualObjects(relativePath, context.mode),
    ...(await callerContextualObjects(context, relativePath)),
  ]);

  return objects.filter(({ access, name }) => {
    return (
      contextualObjects.has(name) || !access || access.global === true || access.template.length > 0
    );
  });
}

/**
 * A snippet also sees the contextual objects of the files that render it,
 * directly or through other files. A file whose references can't be read,
 * such as when the theme graph fails to build, counts as rendered by nothing.
 */
async function callerContextualObjects(
  context: Context<SourceCodeType.LiquidHtml>,
  relativePath: string,
): Promise<string[]> {
  const { getReferences } = context;
  if (!relativePath.startsWith('snippets/') || !getReferences) return [];

  const ancestors = await getAncestorUris(context.file.uri, async (uri) => {
    try {
      return await getReferences(uri);
    } catch {
      return [];
    }
  });
  return ancestors.flatMap((uri) =>
    getContextualObjects(context.toRelativePath(uri), context.mode),
  );
}

/** Theme blocks always receive the built-in `content` parameter as a variable. */
function builtInVariables(relativePath: string): string[] {
  return relativePath.startsWith('blocks/') ? [BLOCK_CONTENT_PARAMETER] : [];
}

/**
 * A theme block's schema settings and LiquidDoc parameters are also plain
 * variables in the block file. Returns no names when the block's parameters
 * cannot be resolved, such as when its schema is invalid.
 */
async function themeBlockParameterNames(
  context: Context<SourceCodeType.LiquidHtml>,
): Promise<string[]> {
  if (!isBlock(context.file.uri)) return [];

  const parameters = await context.getBlockParameters(path.basename(context.file.uri, '.liquid'));
  return [...(parameters?.keys() ?? [])];
}

const BLOCK_CONTEXTUAL_OBJECTS = ['app', 'section', 'recommendations', 'block'];

function getContextualObjects(relativePath: string, mode: Mode = 'theme'): string[] {
  if (path.canonicalizeExtension(relativePath).startsWith('layout/checkout.liquid')) {
    return [
      'locale',
      'direction',
      'skip_to_content_link',
      'checkout_html_classes',
      'checkout_stylesheets',
      'checkout_scripts',
      'content_for_logo',
      'breadcrumb',
      'order_summary_toggle',
      'content_for_order_summary',
      'alternative_payment_methods',
      'content_for_footer',
      'tracking_code',
    ];
  }
  if (relativePath.startsWith('sections/')) {
    return ['section', 'predictive_search', 'recommendations', 'comment'];
  }

  if (relativePath.startsWith('blocks/')) {
    return BLOCK_CONTEXTUAL_OBJECTS;
  }

  if (relativePath.startsWith('snippets/')) {
    // In a theme app extension, snippets can only be rendered from blocks,
    // so they have access to the same contextual objects as blocks.
    if (mode === 'app') return BLOCK_CONTEXTUAL_OBJECTS;
    // In a theme, a snippet is commonly rendered from a section or block, which
    // pass `section` and `block` down into scope, so they should not be reported
    // as undefined here.
    return ['app', 'section', 'block'];
  }

  return [];
}

function isDefined(
  variableName: string,
  variablePosition: Position,
  fileScopedVariables: Set<string>,
  scopedVariables: Map<string, Scope[]>,
): boolean {
  /**
   * Check if the variable is defined in the file
   */
  if (fileScopedVariables.has(variableName)) {
    return true;
  }

  /**
   * Check if the variable is defined within a specific scope
   */
  const scopes = scopedVariables.get(variableName);

  /**
   * If no specific scopes exist (and it wasn't defined in the file), it's undefined
   */
  if (!scopes) {
    return false;
  }

  /**
   * Check if the variable's usage position falls within any of the defined scopes
   */
  return scopes.some((scope) => isDefinedInScope(variablePosition, scope));
}

function isDefinedInScope(variablePosition: Position, scope: Scope) {
  const start = variablePosition.start;
  const isVariableAfterScopeStart = !scope.start || start > scope.start;
  const isVariableBeforeScopeEnd = !scope.end || start < scope.end;

  return isVariableAfterScopeStart && isVariableBeforeScopeEnd;
}

/**
 * {% for x in y offset: continue %}
 *
 * `continue` is a keyword here, not a variable: it resumes the loop where the
 * last loop over the same collection stopped. Only `for` supports it, not
 * `tablerow`.
 */
function isForOffsetContinue(node: LiquidVariableLookup, ancestors: LiquidHtmlNode[]): boolean {
  if (node.name !== 'continue' || node.lookups.length > 0) return false;

  const [tag, markup, argument] = ancestors.slice(-3);
  return (
    argument?.type === NodeTypes.NamedArgument &&
    argument.name === 'offset' &&
    markup?.type === NodeTypes.ForMarkup &&
    isLiquidTag(tag) &&
    tag.name === NamedTags.for
  );
}

function isLiquidTag(node?: LiquidHtmlNode): node is LiquidTag {
  return node?.type === NodeTypes.LiquidTag;
}

function isLiquidTagCapture(node: LiquidTag): node is LiquidTagCapture {
  return node.name === NamedTags.capture;
}

function isLiquidTagAssign(node: LiquidTag): node is LiquidTagAssign {
  return node.name === NamedTags.assign && typeof node.markup !== 'string';
}

function isLiquidForTag(node: LiquidTag): node is LiquidTagFor {
  return node.name === NamedTags.for && typeof node.markup !== 'string';
}

function isLiquidTableRowTag(node: LiquidTag): node is LiquidTagTablerow {
  return node.name === NamedTags.tablerow && typeof node.markup !== 'string';
}

function isLiquidTagIncrement(node: LiquidTag): node is LiquidTagIncrement {
  return node.name === NamedTags.increment && typeof node.markup !== 'string';
}

function isLiquidTagDecrement(node: LiquidTag): node is LiquidTagDecrement {
  return node.name === NamedTags.decrement && typeof node.markup !== 'string';
}
