import type { Finding } from "../../backend/generated/Finding";
import type { Place } from "../../backend/generated/Place";
import type { Report } from "../../backend/generated/Report";
import { m } from "../../paraglide/messages";
import type { ListedFile } from "../../state/file-list.svelte";
import { documentPlace, groupFindings, remark, revealedText } from "../findings/groups";
import { CHECKS, FILE_KINDS, GAPS } from "../findings/labels";
import { describePlace } from "../findings/place";
import { FAILURES } from "./failures";
import { fileState } from "./file-state";

/**
 * Writes the result of a file as text, for a message or a note. Secrets stay masked, also when the window
 * shows them.
 *
 * @param file - The file. Its check has ended.
 * @returns The text, with a line for each fact.
 */
export function resultText(file: ListedFile): string {
  const { outcome } = file;
  if (outcome?.status !== "report") {
    return outcome ? `${file.name}\n${FAILURES[outcome.failure]()}` : file.name;
  }
  const { report } = outcome;
  const head = [file.name, `${FILE_KINDS[report.fileKind]()}, ${fileState(file).text}`, ...scope(report)];
  const groups = groupFindings(report).map(({ title, advice, findings }) =>
    [title, advice, ...findings.map(findingText)].join("\n"),
  );
  return [head.join("\n"), ...groups].join("\n\n");
}

/**
 * Says what was checked and what was not.
 *
 * @param report - The report of the file.
 * @returns One line, or two.
 */
function scope({ checked, notChecked }: Report): string[] {
  const checks = checked.map((check) => CHECKS[check]()).join(", ");
  const gaps = notChecked.map((gap) => GAPS[gap]()).join(", ");
  return [m.checked({ checks }), ...(gaps ? [m.notChecked({ gaps })] : [])];
}

/**
 * Writes one finding with its places.
 *
 * @param finding - The finding.
 * @returns An entry of a list. Its further lines are moved in.
 */
function findingText(finding: Finding): string {
  const text = revealedText(finding);
  const extra = finding.kind === "secret" ? finding.name : remark(finding);
  const isRepeated = finding.kind === "secret" || finding.kind === "personalData";
  const further = isRepeated ? finding.furtherPlaces : [];
  const uncounted = isRepeated ? finding.count - 1 - further.length : 0;
  const lines = [
    text,
    ...(extra ? [extra] : []),
    ...[finding.place, ...further].map((place) => placeText(place, documentPlace(finding), text)),
    ...(uncounted > 0 ? [m.uncountedPlaces({ count: uncounted })] : []),
  ];
  return `- ${lines.join("\n").replaceAll("\n", "\n  ")}`;
}

/**
 * Writes where something is.
 *
 * @param place - The place.
 * @param documentLabel - What is said about something that belongs to the document as a whole.
 * @param text - The text that was found.
 * @returns One line.
 */
function placeText(place: Place, documentLabel: string, text: string): string {
  const { main, details } = describePlace(place, { documentLabel, text });
  const position =
    place.kind === "page"
      ? [m.placeOnPage({ left: Math.round(place.area.left), top: Math.round(place.area.top) })]
      : [];
  return [main, ...position, ...details.map((detail) => detail.text)].join(", ");
}
