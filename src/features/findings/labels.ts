import type { CheckId } from "../../backend/generated/CheckId";
import type { Cover } from "../../backend/generated/Cover";
import type { FileKind } from "../../backend/generated/FileKind";
import type { Gap } from "../../backend/generated/Gap";
import type { PropertyName } from "../../backend/generated/PropertyName";
import { m } from "../../paraglide/messages";

/** Names each kind of file. */
export const FILE_KINDS: Readonly<Record<FileKind, () => string>> = {
  pdf: m.kindPdf,
};

/** Says what each check looks for. */
export const CHECKS: Readonly<Record<CheckId, () => string>> = {
  coveredText: m.checkCoveredText,
  comments: m.checkComments,
  attachedFiles: m.checkAttachedFiles,
  properties: m.checkProperties,
};

/** Says what was not checked. */
export const GAPS: Readonly<Record<Gap, () => string>> = {
  textInImages: m.gapTextInImages,
  hiddenLayers: m.gapHiddenLayers,
  unreadableFonts: m.gapUnreadableFonts,
  unreadableProperties: m.gapUnreadableProperties,
  furtherFindings: m.gapFurtherFindings,
};

/** Says what hides text from people who look at the page. */
export const COVERS: Readonly<Record<Cover, () => string>> = {
  darkShape: m.coverDarkShape,
  lightShape: m.coverLightShape,
  image: m.coverImage,
  sameColor: m.coverSameColor,
  redactionMark: m.coverRedactionMark,
};

/** Names the properties that have the same meaning in every document. */
const PROPERTIES: Readonly<Record<Extract<PropertyName, string>, () => string>> = {
  author: m.propertyAuthor,
  company: m.propertyCompany,
  manager: m.propertyManager,
  title: m.propertyTitle,
  subject: m.propertySubject,
  keywords: m.propertyKeywords,
  program: m.propertyProgram,
  created: m.propertyCreated,
  changed: m.propertyChanged,
};

/**
 * Names a property of a document.
 *
 * @param name - What the property tells.
 * @returns A word of the app, or the name that the file gives it.
 */
export function propertyLabel(name: PropertyName): string {
  return typeof name === "string" ? PROPERTIES[name]() : name.custom;
}
