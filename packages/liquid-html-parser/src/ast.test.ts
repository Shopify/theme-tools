import { expect, it, describe } from 'vitest';
import { toLiquidAST, toLiquidHtmlAST } from './ast';
import type { LiquidHtmlNode } from './ast';
import { NodeTypes } from './types';
import { deepGet } from './utils';

describe('Unit: Stage 2 (AST)', () => {
  let ast: any;

  describe('toLiquidHTML(test, mode: completion)', () => {
    const toAST = (source: string) =>
      toLiquidHtmlAST(source, { mode: 'completion', allowUnclosedDocumentNode: true });
    const expectPath = makeExpectPath('toLiquidHTML(test, mode: completion)');

    it.skip('should not freak out when parsing dangling closing nodes outside of the normally accepted context', () => {
      ast = toAST(`<h1></h█>`);
      expectPath(ast, 'children.0.type').to.equal('HtmlElement');
      expectPath(ast, 'children.0.children.0.type').to.equal('HtmlDanglingMarkerClose');
      expectPath(ast, 'children.0.children.0.name.0.value').to.equal('h█');
    });

    it('should not freak out when parsing dangling open node outside of the normally accepted context', () => {
      ast = toAST(`<h█>`);
      expectPath(ast, 'children.0.type').to.equal('HtmlElement');
      expectPath(ast, 'children.0.name.0.value').to.equal('h█');
    });

    it.skip('should not freak out when parsing incomplete named arguments for content_for tags', () => {
      ast = toAST(`{% content_for "blocks", id: 1, cl█ %}`);

      expectPath(ast, 'children.0.type').to.equal('LiquidTag');
      expectPath(ast, 'children.0.markup.args.0.type').to.equal('NamedArgument');
      expectPath(ast, 'children.0.markup.args.1.type').to.equal('VariableLookup');
      expectPath(ast, 'children.0.markup.args').to.have.lengthOf(2);
    });

    it.skip('should not freak out when parsing dangling liquid tags', () => {
      ast = toAST(`<h {% if cond %}attr{% end█ %}>`);
      expectPath(ast, 'children.0.type').to.equal('HtmlElement');
      expectPath(ast, 'children.0.attributes.0.type').to.equal('LiquidTag');
      expectPath(ast, 'children.0.attributes.0.children.0.type').to.equal('LiquidBranch');
      expectPath(ast, 'children.0.attributes.0.children.0.children.1.type').to.equal('LiquidTag');
    });

    it.skip('should not freak out when completing doc tags', () => {
      ast = toAST(`
        {% doc %}
        @description This is a description
        @example This is an example
        @param {String} paramWithDescription - param with description
        @p█
      `);
      expectPath(ast, 'children.0.body.nodes.0.type').to.eql('LiquidDocDescriptionNode');
      expectPath(ast, 'children.0.body.nodes.0.content.value').to.eql('This is a description');

      expectPath(ast, 'children.0.body.nodes.1.type').to.eql('LiquidDocExampleNode');
      expectPath(ast, 'children.0.body.nodes.1.name').to.eql('example');
      expectPath(ast, 'children.0.body.nodes.1.content.value').to.eql('This is an example');

      expectPath(ast, 'children.0.body.nodes.2.type').to.eql('LiquidDocParamNode');
      expectPath(ast, 'children.0.body.nodes.2.name').to.eql('param');
      expectPath(ast, 'children.0.body.nodes.2.paramName.value').to.eql('paramWithDescription');

      expectPath(ast, 'children.0.body.nodes.3.type').to.eql('TextNode');
      expectPath(ast, 'children.0.body.nodes.3.value').to.eql('@p█');
    });
  });

  describe('toLiquidHtmlAST(source, { opaqueHtmlComments: true })', () => {
    const options = {
      mode: 'strict',
      allowUnclosedDocumentNode: false,
      opaqueHtmlComments: true,
    } as const;
    const expectPath = makeExpectPath('opaqueHtmlComments');

    it('should keep an HTML comment body opaque', () => {
      ast = toLiquidHtmlAST('<p>a</p><!-- {% endif %} {% raw %} {{ b }} -->', options);
      expectPath(ast, 'children.1.type').to.eql('HtmlComment');
      expectPath(ast, 'children.1.children').to.eql([]);
      expectPath(ast, 'children.1.body').to.eql('{% endif %} {% raw %} {{ b }}');
    });

    it('should reject an unclosed HTML comment', () => {
      expect(() => toLiquidHtmlAST('<!-- {{ b }}', options)).to.throw(
        /Attempting to end parsing before HtmlComment '<!--' was closed/,
      );
    });
  });

  describe('toLiquidAST(source, { allowUnclosedDocumentNode: false, mode: "tolerant" })', () => {
    const parseLiquidStrict = (source: string) =>
      toLiquidAST(source, { allowUnclosedDocumentNode: false, mode: 'tolerant' });
    const expectPath = makeExpectPath('toLiquidAST strict');

    it('keeps malformed HTML as text while parsing Liquid tags', () => {
      ast = parseLiquidStrict('<div>{% if a %}</div>{% endif %}');
      expect(ast.children).toHaveLength(2);
      expectPath(ast, 'children.0.type').to.eql(NodeTypes.TextNode);
      expectPath(ast, 'children.1.type').to.eql(NodeTypes.LiquidTag);
      expectPath(ast, 'children.1.name').to.eql('if');
    });

    it('exposes malformed Liquid tags even after unclosed HTML', () => {
      ast = parseLiquidStrict('<div>{% assign = 1 %}');
      expect(ast.children).toHaveLength(2);
      expectPath(ast, 'children.1.type').to.eql(NodeTypes.LiquidTag);
      expectPath(ast, 'children.1.name').to.eql('assign');
      expectPath(ast, 'children.1.markup').to.eql('= 1');
    });

    it('rejects unclosed Liquid blocks, raw tags, delimiters, and mismatched tags', () => {
      expect(() => parseLiquidStrict('<div>{% if a %}</div>')).to.throw(
        /Attempting to end parsing before LiquidTag 'if' was closed/,
      );
      expect(() => parseLiquidStrict('{% raw %}hello')).to.throw(
        /Attempting to end parsing before LiquidRawTag 'raw' was closed/,
      );
      expect(() => parseLiquidStrict('{{ x')).to.throw();
      expect(() => parseLiquidStrict('{% if a')).to.throw();
      expect(() => parseLiquidStrict('{% if a %}{% endfor %}')).to.throw();
      expect(() => parseLiquidStrict('{% endif %}')).to.throw();
      expect(() => parseLiquidStrict('{% capture x %}{% else %}{% endcapture %}')).to.throw();

      ast = parseLiquidStrict('{% liquid\n  if a\n%}');
      expectPath(ast, 'children.0.type').to.eql(NodeTypes.LiquidTag);
      expectPath(ast, 'children.0.name').to.eql('liquid');
      expectPath(ast, 'children.0.reason').to.eql("Unclosed block tag 'if' in {% liquid %} block");
    });

    it('treats javascript and stylesheet bodies as literal text by default across parse modes', () => {
      const jsSource = `{% javascript %}const a = '{% endif %}'; const b = '{{';{% endjavascript %}`;
      for (const parseFn of [toLiquidHtmlAST, toLiquidAST, parseLiquidStrict]) {
        ast = parseFn(jsSource);
        expectPath(ast, 'children.0.type').to.eql(NodeTypes.LiquidRawTag);
        expectPath(ast, 'children.0.name').to.eql('javascript');
        expectPath(ast, 'children.0.body.value').to.eql(`const a = '{% endif %}'; const b = '{{';`);
        expectPath(ast, 'children.0.body.nodes').to.have.lengthOf(1);
        expectPath(ast, 'children.0.body.nodes.0.type').to.eql(NodeTypes.TextNode);
      }

      const cssSource = `{% stylesheet %}/* {% endif %} {{ */{% endstylesheet %}`;
      for (const parseFn of [toLiquidHtmlAST, toLiquidAST, parseLiquidStrict]) {
        ast = parseFn(cssSource);
        expectPath(ast, 'children.0.type').to.eql(NodeTypes.LiquidRawTag);
        expectPath(ast, 'children.0.name').to.eql('stylesheet');
        expectPath(ast, 'children.0.body.value').to.eql('/* {% endif %} {{ */');
        expectPath(ast, 'children.0.body.nodes').to.have.lengthOf(1);
        expectPath(ast, 'children.0.body.nodes.0.type').to.eql(NodeTypes.TextNode);
      }

      // Leading text exercises the non-prefix tokenizer path too.
      ast = parseLiquidStrict(`hello ${jsSource}`);
      expectPath(ast, 'children.1.type').to.eql(NodeTypes.LiquidRawTag);
      expectPath(ast, 'children.1.body.nodes.0.type').to.eql(NodeTypes.TextNode);

      // Standalone closing tags after literal raw tags or comments still fail.
      expect(() =>
        parseLiquidStrict(`{% javascript %}const b = '{{';{% endjavascript %}{% endif %}`),
      ).to.throw(/Attempting to close LiquidTag 'if' before it was opened/);
      expect(() =>
        parseLiquidStrict(
          `{% comment %}{% javascript %}{% endcomment %}{% endif %}{% endjavascript %}`,
        ),
      ).to.throw(/Attempting to close LiquidTag 'if' before it was opened/);

      // {% style %} still parses Liquid inside its body.
      expect(() => parseLiquidStrict(`{% style %}{% endif %}{% endstyle %}`)).to.throw(
        /Attempting to close LiquidTag 'if' before it was opened/,
      );

      // Unclosed javascript / stylesheet raw tags still fail.
      expect(() => parseLiquidStrict(`{% javascript %}const a = 1;`)).to.throw(
        /Attempting to end parsing before LiquidRawTag 'javascript' was closed/,
      );
      expect(() => parseLiquidStrict(`{% stylesheet %}.a {}`)).to.throw(
        /Attempting to end parsing before LiquidRawTag 'stylesheet' was closed/,
      );
    });
  });

  function makeExpectPath(message: string) {
    return function expectPath(ast: LiquidHtmlNode, path: string) {
      return expect(deepGet(path.split('.'), ast), message);
    };
  }
});
