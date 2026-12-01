import { SourceCodeType } from '@shopify/theme-check-common';
import { DocumentLink, Range } from 'vscode-languageserver';
import { DocumentManager } from '../documents';
import { ThemeGraphManager } from '../server/ThemeGraphManager';

export class DocumentLinksProvider {
  constructor(
    private documentManager: DocumentManager,
    private themeGraphManager: ThemeGraphManager,
  ) {}

  async documentLinks(uriString: string): Promise<DocumentLink[]> {
    const document = this.documentManager.get(uriString);
    if (!document || document.type !== SourceCodeType.LiquidHtml) {
      return [];
    }

    const dependencies = await this.themeGraphManager.getDependencies(uriString, undefined, {
      includeIndirect: false,
      includePreset: true,
    });

    const { textDocument } = document;

    return dependencies.flatMap((dep) => {
      if (!dep.source.range) {
        return [];
      }

      const [start, end] = dep.source.range;
      return [
        DocumentLink.create(
          Range.create(textDocument.positionAt(start), textDocument.positionAt(end)),
          dep.target.uri,
        ),
      ];
    });
  }
}
