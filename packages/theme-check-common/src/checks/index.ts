import { ConfigTarget, JSONCheckDefinition, LiquidCheckDefinition } from '../types';

import { AppBlockValidTags } from './app-block-valid-tags';
import { AssetPreload } from './asset-preload';
import { AssetSizeAppBlockCSS } from './asset-size-app-block-css';
import { AssetSizeAppBlockJavaScript } from './asset-size-app-block-javascript';
import { AssetSizeCSS } from './asset-size-css';
import { AssetSizeJavaScript } from './asset-size-javascript';
import { BlockIdUsage } from './block-id-usage';
import { CdnPreconnect } from './cdn-preconnect';
import { ContentForBlocksOncePerFile } from './content-for-blocks-once-per-file';
import { ContentForHeaderModification } from './content-for-header-modification';
import { DeprecateBgsizes } from './deprecate-bgsizes';
import { DeprecateLazysizes } from './deprecate-lazysizes';
import { DeprecatedFilter } from './deprecated-filter';
import { DeprecatedFontsOnSectionsAndBlocks } from './deprecated-fonts-on-sections-and-blocks';
import { DeprecatedFontsOnSettingsData } from './deprecated-fonts-on-settings-data';
import { DeprecatedFontsOnSettingsSchema } from './deprecated-fonts-on-settings-schema';
import { DeprecatedTag } from './deprecated-tag';
import { DuplicateRenderSnippetArguments } from './duplicate-render-snippet-arguments';
import { DuplicateContentForArguments } from './duplicate-content-for-arguments';
import { EmptyBlockContent } from './empty-block-content';
import { HardcodedRoutes } from './hardcoded-routes';
import { ImgWidthAndHeight } from './img-width-and-height';
import { JSONMissingBlock } from './json-missing-block';
import { JSONMissingSection } from './json-missing-section';
import { JSONSyntaxError } from './json-syntax-error';
import { LiquidFreeSettings } from './liquid-free-settings';
import { LiquidHTMLSyntaxError } from './liquid-html-syntax-error';
import { MatchingTranslations } from './matching-translations';
import { MissingAsset } from './missing-asset';
import { MissingContentForArguments } from './missing-content-for-arguments';
import { MissingRenderSnippetArguments } from './missing-render-snippet-arguments';
import { MissingTemplate } from './missing-template';
import { OrphanedSnippet } from './orphaned-snippet';
import { PaginationSize } from './pagination-size';
import { ParserBlockingScript } from './parser-blocking-script';
import { SchemaPresetsBlockOrder } from './schema-presets-block-order';
import { SchemaPresetsStaticBlocks } from './schema-presets-static-blocks';
import { RemoteAsset } from './remote-asset';
import { RequiredLayoutThemeObject } from './required-layout-theme-object';
import { ReservedDocParamNames } from './reserved-doc-param-names';
import { StaticStylesheetAndJavascriptTags } from './static-stylesheet-and-javascript-tags';
import { TranslationKeyExists } from './translation-key-exists';
import { UnclosedHTMLElement } from './unclosed-html-element';
import { UndefinedObject } from './undefined-object';
import { UniqueDocParamNames } from './unique-doc-param-names';
import { UniqueStaticBlockId } from './unique-static-block-id';
import { UnknownFilter } from './unknown-filter';
import { UnrecognizedContentForArguments } from './unrecognized-content-for-arguments';
import { UnrecognizedRenderSnippetArguments } from './unrecognized-render-snippet-arguments';
import { UnusedAssign } from './unused-assign';
import { UnsupportedDocTag } from './unsupported-doc-tag';
import { UnsupportedFilterArguments } from './unsupported-filter-arguments';
import { UnusedDocParam } from './unused-doc-param';
import { ValidContentForArguments } from './valid-content-for-arguments';
import { ValidContentForArgumentTypes } from './valid-content-for-argument-types';
import { ValidBlockTarget } from './valid-block-target';
import { ValidScopedCSSClass } from './valid-scoped-css-class';
import { ValidHTMLTranslation } from './valid-html-translation';
import { ValidJSON } from './valid-json';
import { ValidDocParamTypes } from './valid-doc-param-types';
import { ValidLocalBlocks } from './valid-local-blocks';
import { ValidRenderSnippetArgumentTypes } from './valid-render-snippet-argument-types';
import { ValidRangeDefault, ValidRangeDefaultSettingsSchema } from './valid-range-default';
import { ValidRangeStepCount, ValidRangeStepCountSettingsSchema } from './valid-range-step-count';
import { ValidSchema } from './valid-schema';
import { ValidSchemaName } from './valid-schema-name';
import { ValidSchemaTranslations } from './valid-schema-translations';
import { ValidSelectDefault, ValidSelectDefaultSettingsSchema } from './valid-select-default';
import { ValidSettingsKey, ValidSettingsKeyJSON } from './valid-settings-key';
import { ValidStandardEventData } from './valid-standard-event-data';
import { ValidStaticBlockType } from './valid-static-block-type';
import { ValidVisibleIf, ValidVisibleIfSettingsSchema } from './valid-visible-if';
import { VariableName } from './variable-name';
import { AppBlockMissingSchema } from './app-block-missing-schema';
import { UniqueSettingIds } from './unique-settings-id';
import {
  JavascriptOncePerFile,
  JavascriptTagInWrongFile,
  SchemaOncePerFile,
  SchemaSectionOrBlockOnly,
  StylesheetOncePerFile,
  StylesheetTagInWrongFile,
} from './raw-tags';
import { BlockContentUsage } from './block-content-usage';
import { DuplicateBlockArguments } from './duplicate-block-arguments';
import { ExcessiveSettingsCount } from './excessive-settings-count';
import { LiquidComplexity } from './liquid-complexity';
import { LiquidNestingDepth } from './liquid-nesting-depth';
import { LiquidSyntaxError } from './liquid-syntax-error';
import { MaxFileSize, MaxFileSizeJSON } from './max-file-size';
import { MissingBlockArguments } from './missing-block-arguments';
import { UnrecognizedBlockArguments } from './unrecognized-block-arguments';
import { ValidBlockArgumentTypes } from './valid-block-argument-types';
import { ValidBlockContentSettingType } from './valid-block-content-setting-type';
import { ValidBlockTagPlacement } from './valid-block-tag-placement';

export const allChecks: (LiquidCheckDefinition | JSONCheckDefinition)[] = [
  AppBlockValidTags,
  AssetPreload,
  AssetSizeAppBlockCSS,
  AssetSizeAppBlockJavaScript,
  AssetSizeCSS,
  AssetSizeJavaScript,
  BlockIdUsage,
  CdnPreconnect,
  ContentForBlocksOncePerFile,
  ContentForHeaderModification,
  DeprecateBgsizes,
  DeprecateLazysizes,
  DeprecatedFilter,
  DeprecatedFontsOnSectionsAndBlocks,
  DeprecatedFontsOnSettingsData,
  DeprecatedFontsOnSettingsSchema,
  DeprecatedTag,
  DuplicateContentForArguments,
  DuplicateRenderSnippetArguments,
  EmptyBlockContent,
  HardcodedRoutes,
  ImgWidthAndHeight,
  JSONMissingBlock,
  JSONMissingSection,
  JSONSyntaxError,
  LiquidFreeSettings,
  LiquidHTMLSyntaxError,
  MatchingTranslations,
  MissingAsset,
  MissingContentForArguments,
  MissingRenderSnippetArguments,
  MissingTemplate,
  UnsupportedFilterArguments,
  AppBlockMissingSchema,
  OrphanedSnippet,
  PaginationSize,
  ParserBlockingScript,
  SchemaPresetsBlockOrder,
  SchemaPresetsStaticBlocks,
  RemoteAsset,
  RequiredLayoutThemeObject,
  ReservedDocParamNames,
  StaticStylesheetAndJavascriptTags,
  TranslationKeyExists,
  UnclosedHTMLElement,
  UndefinedObject,
  UniqueDocParamNames,
  UniqueSettingIds,
  UniqueStaticBlockId,
  UnknownFilter,
  UnrecognizedContentForArguments,
  UnrecognizedRenderSnippetArguments,
  UnsupportedDocTag,
  UnusedAssign,
  UnusedDocParam,
  ValidBlockTarget,
  ValidHTMLTranslation,
  ValidContentForArguments,
  ValidContentForArgumentTypes,
  ValidScopedCSSClass,
  ValidJSON,
  ValidDocParamTypes,
  ValidLocalBlocks,
  ValidRangeDefault,
  ValidRangeDefaultSettingsSchema,
  ValidRangeStepCount,
  ValidRangeStepCountSettingsSchema,
  ValidRenderSnippetArgumentTypes,
  ValidSchema,
  ValidSelectDefault,
  ValidSelectDefaultSettingsSchema,
  ValidSettingsKey,
  ValidSettingsKeyJSON,
  ValidStandardEventData,
  ValidStaticBlockType,
  ValidVisibleIf,
  ValidVisibleIfSettingsSchema,
  VariableName,
  ValidSchemaName,
  ValidSchemaTranslations,
  JavascriptOncePerFile,
  JavascriptTagInWrongFile,
  SchemaOncePerFile,
  SchemaSectionOrBlockOnly,
  StylesheetOncePerFile,
  StylesheetTagInWrongFile,
  BlockContentUsage,
  DuplicateBlockArguments,
  ExcessiveSettingsCount,
  LiquidComplexity,
  LiquidNestingDepth,
  LiquidSyntaxError,
  MaxFileSize,
  MaxFileSizeJSON,
  MissingBlockArguments,
  UnrecognizedBlockArguments,
  ValidBlockArgumentTypes,
  ValidBlockContentSettingType,
  ValidBlockTagPlacement,
];

/**
 * The recommended checks is populated by all checks with the following conditions:
 * - meta.docs.recommended: true
 * - Either no meta.targets list exist or if it does exist then Recommended is a target
 */
export const recommended = allChecks.filter((check) => {
  const isRecommended = check.meta.docs.recommended;
  const isValidTarget =
    !check.meta.targets ||
    !check.meta.targets.length ||
    check.meta.targets.includes(ConfigTarget.Recommended);

  return isRecommended && isValidTarget;
});
