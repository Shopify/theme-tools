// Inspired by microsoft/TypeScript-TmLanguage/tests/build.ts
import fs from 'node:fs';
import path from 'node:path';
import * as oniguruma from 'vscode-oniguruma';
import * as vt from 'vscode-textmate';
import { packageDir } from './build';

const LIQUID_SCOPE = 'text.html.liquid';

/** The grammar file of each scope that a test case can reach. */
const grammarFiles: Record<string, string> = {
  [LIQUID_SCOPE]: path.join(packageDir, 'grammars', 'liquid.tmLanguage.json'),
  'liquid.injection': path.join(packageDir, 'grammars', 'liquid-injection.tmLanguage.json'),
  // The languages that Liquid embeds.
  'text.html.basic': path.join(packageDir, 'tests', 'syntaxes', 'html.tmLanguage.json'),
  'source.css': path.join(packageDir, 'tests', 'syntaxes', 'css.tmLanguage.json'),
  'source.js': path.join(packageDir, 'tests', 'syntaxes', 'javascript.tmLanguage.json'),
  'source.json': path.join(packageDir, 'tests', 'syntaxes', 'json.tmLanguage.json'),
};

const VALID_SCOPE_SUFFIXES = ['.liquid', '.html', '.css', '.js', '.json', 'ignored-vscode'];

let liquidGrammar: Promise<vt.IGrammar | null> | undefined;

/**
 * Tokenizes a Liquid file and returns its baseline: the file, then each line followed by its
 * tokens and their scopes. A scope without a known language suffix ends with
 * INCORRECT_SCOPE_EXTENSION.
 */
export async function generateScopes(text: string): Promise<string> {
  liquidGrammar ??= createRegistry().loadGrammar(LIQUID_SCOPE);
  const grammar = await liquidGrammar;
  if (!grammar) throw new Error(`No grammar for ${LIQUID_SCOPE}`);

  const lines = text.split(/\r\n|\r|\n/);
  const baselineLines: string[] = [];
  let ruleStack = vt.INITIAL;
  for (const line of lines) {
    const result = grammar.tokenizeLine(line, ruleStack);
    ruleStack = result.ruleStack;
    baselineLines.push('>' + line);
    for (const token of result.tokens) {
      const indent = ' '.repeat(token.startIndex + 1);
      const isValid = token.scopes.every((scope) =>
        VALID_SCOPE_SUFFIXES.some((suffix) => scope.endsWith(suffix)),
      );
      baselineLines.push(indent + '^'.repeat(token.endIndex - token.startIndex));
      baselineLines.push(
        indent + token.scopes.join(' ') + (isValid ? '' : ' INCORRECT_SCOPE_EXTENSION'),
      );
    }
  }

  const separator = '-----------------------------------';
  return [
    `original file\n${separator}\n${lines.join('\n')}\n${separator}\n\n`,
    `Grammar: liquid.tmLanguage.json\n${separator}\n`,
    baselineLines.join('\n'),
  ].join('');
}

function createRegistry() {
  const wasm = fs.readFileSync(require.resolve('vscode-oniguruma/release/onig.wasm'));
  const onigLib = oniguruma.loadWASM(wasm).then(() => ({
    createOnigScanner: (patterns: string[]) => new oniguruma.OnigScanner(patterns),
    createOnigString: (string: string) => new oniguruma.OnigString(string),
  }));

  return new vt.Registry({
    onigLib,
    async loadGrammar(scopeName) {
      const file = grammarFiles[scopeName];
      if (!file) return null;
      return vt.parseRawGrammar(await fs.promises.readFile(file, 'utf8'), file);
    },
    getInjections: (scopeName) => (scopeName === LIQUID_SCOPE ? ['liquid.injection'] : undefined),
  });
}
