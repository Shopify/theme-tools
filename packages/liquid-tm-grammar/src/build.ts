import fs from 'node:fs/promises';
import path from 'node:path';
import YAML from 'yaml';

/** The folder that holds the grammar's YAML sources and its built `grammars/`. */
export const packageDir = path.resolve(__dirname, '..');

/** The grammars, by the name of the YAML file that each one starts from. */
const GRAMMAR_NAMES = ['liquid', 'liquid-injection'];

/**
 * Builds `grammars/<name>.tmLanguage.json` from `<name>.yml` and `base-syntax.yml` for each
 * grammar. It rejects when a YAML source can't be read or parsed, and then writes nothing.
 */
export async function buildGrammars(sourceDir = packageDir): Promise<void> {
  const grammars = await renderGrammars(sourceDir);
  const outDir = path.join(sourceDir, 'grammars');
  await fs.mkdir(outDir, { recursive: true });
  for (const [fileName, json] of Object.entries(grammars)) {
    await fs.writeFile(path.join(outDir, fileName), json, 'utf8');
    console.error(`Built grammars/${fileName}`);
  }
}

/** Returns the JSON text of each grammar, by its file name in `grammars/`. */
export async function renderGrammars(sourceDir: string): Promise<Record<string, string>> {
  const placeholders = await loadPlaceholders(sourceDir);
  const baseSyntax = await loadGrammarYaml(path.join(sourceDir, 'base-syntax.yml'), placeholders);
  const grammars: Record<string, string> = {};
  for (const name of GRAMMAR_NAMES) {
    const syntax = await loadGrammarYaml(path.join(sourceDir, `${name}.yml`), placeholders);
    // The base syntax wins over a grammar's own keys.
    grammars[`${name}.tmLanguage.json`] = JSON.stringify({ ...syntax, ...baseSyntax }, null, 2);
  }
  return grammars;
}

// Whenever a rule is injected, the injected rule tries to match top-level rules before the
// child rules when it starts right after the begin match. With
// '{% raw %}{{ product.feature }}{% endraw %}', product.feature would match as an object even
// though the child rules of {% raw %} should take it. So the rules that open a tag or a variable
// look behind for the common prefixes of opening raw and comment tags, and don't match after them.
const ABSURD_COMMENT_RAW_BACKTRACK = [
  'comment %}',
  'comment -%}',
  'comment%}',
  'comment-%}',
  'raw %}',
  'raw -%}',
  'raw%}',
  'raw-%}',
]
  .map((prefix) => `(?<!${prefix})`)
  .join('');

type TagList = (string | Record<string, string>)[];

/** Returns the values of the `<%= NAME %>` placeholders in the grammar's YAML. */
async function loadPlaceholders(sourceDir: string): Promise<Record<string, string>> {
  const liquidDir = path.join(sourceDir, 'liquid');
  const tags: TagList = await loadYaml(path.join(liquidDir, 'tags.yml'));
  const objects: string[] = await loadYaml(path.join(liquidDir, 'objects.yml'));
  const operators: string[] = await loadYaml(path.join(liquidDir, 'operators.yml'));

  // A block tag is a { open: end } pair, such as { if: endif }.
  const blockTags = tags.filter(isBlockTag);
  const allTags = tags.flatMap((tag) => (isBlockTag(tag) ? Object.entries(tag)[0] : tag));

  return {
    ANY_TAG: allTags.join('|'),
    ANY_BLOCK_OPEN_TAG: blockTags.map((tag) => Object.keys(tag)[0]).join('|'),
    ANY_BLOCK_END_TAG: blockTags.map((tag) => Object.values(tag)[0]).join('|'),
    ANY_GLOBAL_OBJECT: objects.join('|'),
    ANY_OPERATOR: operators.map((operator) => operator.replace(/[><=]/g, '\\$&')).join('|'),
    ABSURD_COMMENT_RAW_BACKTRACK,
  };
}

function isBlockTag(tag: string | Record<string, string>): tag is Record<string, string> {
  return typeof tag === 'object' && !Array.isArray(tag);
}

async function loadGrammarYaml(file: string, placeholders: Record<string, string>) {
  const source = await fs.readFile(file, 'utf8');
  const withValues = source.replace(/<%= ([a-z_]+) %>/gi, (_, name: string) => placeholders[name]);
  return parseYaml(withValues, file);
}

async function loadYaml(file: string) {
  return parseYaml(await fs.readFile(file, 'utf8'), file);
}

function parseYaml(source: string, file: string) {
  try {
    // As with js-yaml, a later duplicate key replaces an earlier one, and `<<` merges a mapping.
    return YAML.parse(source, { uniqueKeys: false, merge: true });
  } catch (error) {
    throw new Error(`Could not parse ${file}`, { cause: error });
  }
}

if (require.main === module) {
  buildGrammars().catch((error) => {
    console.error(error);
    process.exitCode = 1;
  });
}
