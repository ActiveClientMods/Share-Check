import type { CheckId } from "../../backend/generated/CheckId";
import type { Cover } from "../../backend/generated/Cover";
import type { Finding } from "../../backend/generated/Finding";
import type { Gap } from "../../backend/generated/Gap";

/** What each check looks for. */
export const CHECKS: Readonly<Record<CheckId, string>> = {
  coveredText: "Covered text",
};

/** What was not checked. */
export const GAPS: Readonly<Record<Gap, string>> = {
  textInImages: "Text in images",
  hiddenLayers: "Hidden layers",
  unreadableFonts: "Text in a font that can't be read",
  furtherFindings: "More findings than the 1000 that are shown",
};

/** What hides text from people who look at the page. */
const COVERS: Readonly<Record<Cover, string>> = {
  darkShape: "Text under a dark bar",
  lightShape: "Text under a light shape",
  image: "Text under an image",
  sameColor: "Text in the colour of its background",
  redactionMark: "Text that is marked for removal but still there",
};

/**
 * Says what kind of problem a finding is and where it is.
 *
 * @param finding - The finding.
 * @returns A short text, for example `Text under a dark bar, page 2, 49 mm from the left, 46 mm from the top`.
 */
export function describeFinding({ cover, place }: Finding): string {
  const left = String(Math.round(place.area.left));
  const top = String(Math.round(place.area.top));
  return `${COVERS[cover]}, page ${String(place.page)}, ${left} mm from the left, ${top} mm from the top`;
}
