import { Severity, SourceCodeType, type LiquidCheckDefinition } from '../../types';
import type {
  LiquidHTMLASTParsingError,
  LiquidRawTag,
  LiquidTag,
} from '@shopify/liquid-html-parser';
import { getLiquidOnlyAST } from '../../to-source-code';
import { visit } from '../../visitor';
import { checkAssignTag } from './assign';
import { checkBaseTag } from './base';
import { checkBranchTag, checkMisplacedBranchTag } from './branch';
import { checkBlockParserError, checkBlockTag } from './block';
import { checkCaptureTag } from './capture';
import { checkCaseTag } from './case';
import { checkCommentRawTag, checkCommentTag } from './comment';
import { checkContentForTag } from './content-for';
import { checkCycleTag } from './cycle';
import { checkDecrementTag } from './decrement';
import { checkDocParserError, checkDocTag } from './doc';
import { checkEchoTag } from './echo';
import { checkFormTag } from './form';
import { checkForTag } from './for';
import { checkIfTag } from './if';
import { checkIncludeTag } from './include';
import { checkIncrementTag } from './increment';
import { checkInlineCommentTag } from './inline_comment';
import { checkJavascriptParserError, checkJavascriptTag } from './javascript';
import { checkLayoutTag } from './layout';
import { checkPaginateTag } from './paginate';
import { checkPartialParserError, checkPartialTag } from './partial';
import { checkRawParserError, checkRawTag } from './raw';
import { checkRenderTag } from './render';
import { checkSchemaTag } from './schema';
import { checkSectionsTag } from './sections';
import { checkSectionTag } from './section';
import { checkStyleTag } from './style';
import { checkStylesheetTag } from './stylesheet';
import { checkTablerowTag } from './tablerow';
import { checkUnlessTag } from './unless';
import { hasClosingTagAfter, liquidLineTagLocation, resolveErrorLocation } from './utils';
import { checkVariableOutput } from './variable';

export type Context = Parameters<LiquidCheckDefinition['create']>[0];

type TagChecker = (node: LiquidTag, context: Context) => void;
type RawTagChecker = (node: LiquidRawTag, context: Context) => void;

const noop = (_n: LiquidTag, _c: Context) => {};

const tagCheckers: Record<string, TagChecker> = {
  '#': checkInlineCommentTag,
  assign: checkAssignTag,
  block: checkBlockTag,
  break: noop,
  capture: checkCaptureTag,
  case: checkCaseTag,
  continue: noop,
  content_for: checkContentForTag,
  cycle: checkCycleTag,
  decrement: checkDecrementTag,
  echo: checkEchoTag,
  form: checkFormTag,
  for: checkForTag,
  tablerow: checkTablerowTag,
  if: checkIfTag,
  ifchanged: noop,
  include: checkIncludeTag,
  increment: checkIncrementTag,
  layout: checkLayoutTag,
  paginate: checkPaginateTag,
  partial: checkPartialTag,
  render: checkRenderTag,
  section: checkSectionTag,
  sections: checkSectionsTag,
  unless: checkUnlessTag,
};

const misplacedTagCheckers: Record<string, TagChecker> = {
  // Branch keywords reach this path only when they are out of context.
  else: checkMisplacedBranchTag,
  elsif: checkMisplacedBranchTag,
  when: checkMisplacedBranchTag,
};

const rawTagCheckers: Record<string, RawTagChecker> = {
  comment: checkCommentRawTag,
  doc: checkDocTag,
  javascript: checkJavascriptTag,
  schema: checkSchemaTag,
  style: checkStyleTag,
  stylesheet: checkStylesheetTag,
  raw: checkRawTag,
};

export const LiquidSyntaxError: LiquidCheckDefinition = {
  meta: {
    code: 'LiquidSyntaxError',
    name: 'LiquidSyntaxError',
    docs: {
      description: 'Reports Liquid syntax errors.',
      recommended: true,
      url: 'https://shopify.dev/docs/storefronts/themes/tools/theme-check/checks/liquid-syntax-error',
    },
    type: SourceCodeType.LiquidHtml,
    severity: Severity.ERROR,
    schema: {},
    targets: [],
  },
  create(context) {
    return {
      async onCodePathStart(file) {
        const liquidAst = getLiquidOnlyAST(file);

        if (liquidAst instanceof Error) {
          const handled =
            checkCommentTag(liquidAst, context, file.source) ||
            checkBlockParserError(liquidAst, context, file.source) ||
            checkDocParserError(liquidAst, context, file.source) ||
            checkPartialParserError(liquidAst, context, file.source) ||
            checkRawParserError(liquidAst, context, file.source) ||
            checkJavascriptParserError(liquidAst, context, file.source);
          if (!handled) {
            reportGeneralParserError(liquidAst, context, file.source);
          }
          return;
        }

        const baseTags: LiquidTag[] = [];
        visit<SourceCodeType.LiquidHtml, void>(liquidAst, {
          LiquidRawTag(node) {
            rawTagCheckers[node.name]?.(node, context);
          },
          LiquidTag(node) {
            const tagCheck = tagCheckers[node.name] ?? misplacedTagCheckers[node.name];
            if (tagCheck) {
              tagCheck(node, context);
            } else {
              baseTags.push(node);
            }
          },
          LiquidBranch(node) {
            checkBranchTag(node, context);
          },
          LiquidVariableOutput(node) {
            checkVariableOutput(node, context);
          },
        });
        for (const tag of baseTags) {
          await checkBaseTag(tag, context);
        }
      },
    };
  },
};

const UNCLOSED_RAW_TAG_RE = /^Attempting to end parsing before LiquidRawTag '([^']+)' was closed$/;
const UNCLOSED_LIQUID_LINE_RE = /^Unclosed (?:block|raw) tag '([^']+)' in \{% liquid %\} block$/;
const CLOSING_MARKUP_RAW_TAGS = new Set(['schema', 'stylesheet', 'style']);

function resolveUnclosedOrErrorLocation(error: Error, source: string): [number, number] {
  const parsingError = error as Partial<LiquidHTMLASTParsingError>;
  if (parsingError.unclosed?.blockStartPosition) {
    return [
      parsingError.unclosed.blockStartPosition.start,
      parsingError.unclosed.blockStartPosition.end,
    ];
  }
  return resolveErrorLocation(error, source);
}

function reportGeneralParserError(error: Error, context: Context, source: string): void {
  const msg = error.message;

  const liquidLineMatch = UNCLOSED_LIQUID_LINE_RE.exec(msg);
  if (liquidLineMatch) {
    const tag = liquidLineMatch[1];
    const [startIndex, endIndex] =
      liquidLineTagLocation(source, tag) ?? resolveErrorLocation(error, source);
    context.report({
      message: msg,
      startIndex,
      endIndex,
    });
    return;
  }

  const [startIndex, rawEnd] = resolveUnclosedOrErrorLocation(error, source);
  const unclosedRawMatch = UNCLOSED_RAW_TAG_RE.exec(msg);
  if (
    unclosedRawMatch &&
    CLOSING_MARKUP_RAW_TAGS.has(unclosedRawMatch[1]) &&
    hasClosingTagAfter(source, `end${unclosedRawMatch[1]}`, startIndex)
  ) {
    return;
  }

  const endIndex = startIndex === rawEnd && rawEnd < source.length ? rawEnd + 1 : rawEnd;
  context.report({
    message: msg,
    startIndex,
    endIndex,
  });
}
