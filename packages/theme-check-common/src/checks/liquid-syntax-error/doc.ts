import type { LiquidRawTag } from '@shopify/liquid-html-parser';
import type { Context } from '.';
import {
  hasLiquidTagNamed,
  hasRubyAcceptedRawTagCloserWithMarkup,
  liquidTagBodies,
  liquidTagMarkup,
  resolveErrorLocation,
} from './utils';

const UNCLOSED_DOC_PARSER_ERROR = "Attempting to end parsing before LiquidRawTag 'doc' was closed";
const UNOPENED_DOC_PARSER_ERROR =
  "Attempting to close LiquidTag 'doc' before it was opened without a matching 'doc'";

export function checkDocTag(node: LiquidRawTag, context: Context): void {
  if (node.markup !== '') {
    context.report({
      message: `Syntax error in 'doc' tag`,
      startIndex: node.blockStartPosition.start,
      endIndex: node.blockStartPosition.end,
    });
    return;
  }

  if (hasNestedDocTag(node.body.value)) {
    context.report({
      message: 'Nested doc tags are not allowed',
      startIndex: node.body.position.start,
      endIndex: node.body.position.end,
    });
  }
}

function hasNestedDocTag(body: string): boolean {
  for (const tag of liquidTagBodies(body)) {
    const markup = liquidTagMarkup(tag.body);
    if (
      markup?.tagName === 'enddoc' &&
      markup.remainingTokens.length > 0 &&
      !markup.hasSkippedCharacters
    ) {
      return false;
    }

    if (markup?.tagName === 'doc' && !markup.hasSkippedCharacters) {
      return true;
    }
  }

  return false;
}

export function checkDocParserError(error: Error, context: Context, source: string): boolean {
  if (!isDocParserError(error, source)) return false;

  const [startIndex, endIndex] = resolveErrorLocation(error, source);

  // A doc tag that fails to close because it wraps another doc tag is a
  // nesting error, not a generic unclosed-tag error. `hasNestedDocTag`
  // ignores an `enddoc` that carries markup (a Ruby-accepted closer), so a
  // genuinely-later-unclosed doc still falls through to the raw passthrough.
  if (
    error.message === UNCLOSED_DOC_PARSER_ERROR &&
    hasNestedDocTag(docTagBody(source, startIndex))
  ) {
    context.report({
      message: 'Nested doc tags are not allowed',
      startIndex,
      endIndex,
    });
    return true;
  }

  if (
    error.message === UNCLOSED_DOC_PARSER_ERROR &&
    hasRubyAcceptedRawTagCloserWithMarkup(source, 'doc', startIndex)
  ) {
    return true;
  }

  context.report({ message: error.message, startIndex, endIndex });
  return true;
}

// The body of a raw tag is everything after its opening `{% ... %}`. For an
// unclosed tag that runs to end-of-source, that is the remainder of the file.
function docTagBody(source: string, startIndex: number): string {
  const openTagEnd = source.indexOf('%}', startIndex);
  return openTagEnd === -1 ? '' : source.slice(openTagEnd + 2);
}

export function isDocParserError(error: Error, source: string): boolean {
  if (!hasLiquidTagNamed(source, 'doc') && !hasLiquidTagNamed(source, 'enddoc')) return false;

  return error.message === UNCLOSED_DOC_PARSER_ERROR || error.message === UNOPENED_DOC_PARSER_ERROR;
}
