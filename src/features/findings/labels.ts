import type { CheckId } from "../../backend/generated/CheckId";
import type { Cover } from "../../backend/generated/Cover";
import type { Finding } from "../../backend/generated/Finding";
import type { Gap } from "../../backend/generated/Gap";
import { m } from "../../paraglide/messages";

/** Says what each check looks for. */
export const CHECKS: Readonly<Record<CheckId, () => string>> = {
  coveredText: m.checkCoveredText,
};

/** Says what was not checked. */
export const GAPS: Readonly<Record<Gap, () => string>> = {
  textInImages: m.gapTextInImages,
  hiddenLayers: m.gapHiddenLayers,
  unreadableFonts: m.gapUnreadableFonts,
  furtherFindings: m.gapFurtherFindings,
};

/** Says what hides text from people who look at the page. */
const COVERS: Readonly<Record<Cover, () => string>> = {
  darkShape: m.coverDarkShape,
  lightShape: m.coverLightShape,
  image: m.coverImage,
  sameColor: m.coverSameColor,
  redactionMark: m.coverRedactionMark,
};

/**
 * Says what kind of problem a finding is and where it is.
 *
 * @param finding - The finding.
 * @returns A short text, for example `Text under a dark bar, page 2, 49 mm from the left, 46 mm from the top`.
 */
export function describeFinding({ cover, place }: Finding): string {
  return m.findingOnPage({
    problem: COVERS[cover](),
    page: place.page,
    left: Math.round(place.area.left),
    top: Math.round(place.area.top),
  });
}
