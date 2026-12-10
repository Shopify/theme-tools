import { DocumentNode, toLiquidAST, toLiquidHtmlAST } from '@shopify/liquid-html-parser';

import { toJSONNode } from './jsonc/parse';
import * as path from './path';
import { JSONNode, JSONSourceCode, LiquidSourceCode, SourceCodeType } from './types';
import { asError } from './utils/error';

const liquidOnlyAstCache = new WeakMap<LiquidSourceCode, DocumentNode | Error>();

export function toLiquidHTMLAST(source: string) {
  try {
    return toLiquidHtmlAST(source);
  } catch (error) {
    return asError(error);
  }
}

export function toLiquidOnlyAST(source: string): DocumentNode | Error {
  try {
    return toLiquidAST(source, {
      allowUnclosedDocumentNode: false,
      mode: 'tolerant',
    });
  } catch (error) {
    return asError(error);
  }
}

export function getLiquidOnlyAST(file: LiquidSourceCode): DocumentNode | Error {
  let cached = liquidOnlyAstCache.get(file);
  if (cached === undefined) {
    cached = toLiquidOnlyAST(file.source);
    liquidOnlyAstCache.set(file, cached);
  }
  return cached;
}

export function toJSONAST(source: string): JSONNode | Error {
  try {
    return toJSONNode(source);
  } catch (error) {
    return asError(error);
  }
}

export function toSourceCode(
  uri: string,
  source: string,
  version?: number,
): LiquidSourceCode | JSONSourceCode {
  const isLiquid = uri.toLowerCase().endsWith('.liquid');

  if (isLiquid) {
    return {
      uri: path.normalize(uri),
      source,
      type: SourceCodeType.LiquidHtml,
      ast: toLiquidHTMLAST(source),
      version,
    };
  } else {
    return {
      uri: path.normalize(uri),
      source,
      type: SourceCodeType.JSON,
      ast: toJSONAST(source),
      version,
    };
  }
}
