import type { CheckId } from "../../backend/generated/CheckId";
import type { Cover } from "../../backend/generated/Cover";
import type { FileKind } from "../../backend/generated/FileKind";
import type { Gap } from "../../backend/generated/Gap";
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
};

/** Says what was not checked. */
export const GAPS: Readonly<Record<Gap, () => string>> = {
  textInImages: m.gapTextInImages,
  hiddenLayers: m.gapHiddenLayers,
  unreadableFonts: m.gapUnreadableFonts,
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
