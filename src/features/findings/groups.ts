import type { FileKind } from "../../backend/generated/FileKind";
import type { Finding } from "../../backend/generated/Finding";
import type { Report } from "../../backend/generated/Report";
import type { Severity } from "../../backend/generated/Severity";
import { m } from "../../paraglide/messages";
import { CHANGES, COVERS, PERSONAL_DATA, PROPERTY_ADVICE, propertyLabel, SECRETS } from "./labels";

/** Findings with the same problem. */
export interface FindingGroup {
  /** What the problem is. */
  readonly title: string;
  /** Why it matters and what to do about it. */
  readonly advice: string;
  /** How much it matters. */
  readonly severity: Severity;
  /** The findings, in the order of the report. */
  readonly findings: readonly Finding[];
}

/**
 * Says what the problem of a finding is and what to do about it.
 *
 * @param finding - The finding.
 * @param fileKind - The kind of the file it is in.
 * @returns A few words, and one or two sentences.
 */
function describe(finding: Finding, fileKind: FileKind): Pick<FindingGroup, "title" | "advice"> {
  const isInside = finding.place.kind === "inside";
  switch (finding.kind) {
    case "coveredText":
      return {
        title: COVERS[finding.cover](),
        advice: finding.cover === "redactionMark" ? m.adviceRedactionMark() : m.adviceCoveredText(),
      };
    case "trackedChange":
      return { title: CHANGES[finding.change].title(), advice: CHANGES[finding.change].advice() };
    case "hiddenText":
      return { title: m.titleHiddenText(), advice: m.adviceHiddenText() };
    case "hiddenLayer":
      return { title: m.titleHiddenLayers(), advice: m.adviceHiddenLayers() };
    case "hiddenSheet":
      return finding.isVeryHidden
        ? { title: m.titleVeryHiddenSheets(), advice: m.adviceVeryHiddenSheets() }
        : { title: m.titleHiddenSheets(), advice: m.adviceHiddenSheets() };
    case "hiddenCells":
      return {
        title: finding.direction === "rows" ? m.titleHiddenRows() : m.titleHiddenColumns(),
        advice: m.adviceHiddenCells(),
      };
    case "hiddenSlide":
      return { title: m.titleHiddenSlides(), advice: m.adviceHiddenSlides() };
    case "hiddenObject":
      return finding.reason === "hidden"
        ? { title: m.titleHiddenObjects(), advice: m.adviceHiddenObjects() }
        : { title: m.titleObjectsBesideSlide(), advice: m.adviceObjectsBesideSlide() };
    case "speakerNotes":
      return { title: m.titleSpeakerNotes(), advice: m.adviceSpeakerNotes() };
    case "location":
      return { title: m.titleLocation(), advice: isInside ? m.adviceLocationInside() : m.adviceLocation() };
    case "externalLink":
      return {
        title: m.titleExternalLinks(),
        advice: fileKind === "powerPoint" ? m.adviceExternalLinksOnSlides() : m.adviceExternalLinks(),
      };
    case "comment":
      return { title: m.titleComments(), advice: m.adviceComments() };
    case "attachedFile":
      return fileKind === "pdf"
        ? { title: m.titleAttachedFiles(), advice: m.adviceAttachedFiles() }
        : { title: m.titleFilesInside(), advice: m.adviceFilesInside() };
    case "secret":
      return SECRETS[finding.secret]();
    case "personalData":
      return { title: PERSONAL_DATA[finding.data](), advice: m.advicePersonalData() };
    case "property":
      return isInside
        ? { title: m.titlePropertiesInside(), advice: m.advicePropertiesInside() }
        : { title: m.titleProperties(), advice: PROPERTY_ADVICE[fileKind]() };
  }
}

/**
 * Returns what the file would reveal.
 *
 * @param finding - The finding.
 * @returns A text from the file, or a few words when it has none. Secrets are masked.
 */
export function revealedText(finding: Finding): string {
  switch (finding.kind) {
    case "attachedFile":
      return finding.name ?? m.unnamedFile();
    case "property":
      return finding.value;
    case "secret":
      return finding.masked;
    case "hiddenLayer":
      return finding.text ?? m.layerWithoutText();
    case "hiddenSheet":
      return finding.text ?? m.emptySheet();
    case "hiddenSlide":
      return finding.text ?? m.slideWithoutText();
    case "hiddenObject":
      return finding.text ?? m.objectWithoutText();
    case "externalLink":
      return finding.target;
    case "location":
      // Five digits are about one metre, and maps understand this form
      return `${finding.latitude.toFixed(5)}, ${finding.longitude.toFixed(5)}`;
    default:
      return finding.text;
  }
}

/**
 * Says what else is known about a finding.
 *
 * @param finding - The finding.
 * @returns Who wrote it or on which layer it is, or nothing.
 */
export function remark(finding: Finding): string | undefined {
  if ("author" in finding && finding.author) return m.commentBy({ author: finding.author });
  if (finding.kind === "hiddenLayer" && finding.names.length > 0) {
    return m.hiddenLayer({ name: finding.names.join(", ") });
  }
  return undefined;
}

/**
 * Says where a finding is that belongs to the document as a whole.
 *
 * @param finding - The finding.
 * @returns A few words. Properties and coordinates say what they are instead.
 */
export function documentPlace(finding: Finding): string {
  switch (finding.kind) {
    case "property":
      return propertyLabel(finding.name);
    case "location":
      return m.coordinates();
    default:
      return m.placeDocument();
  }
}

/**
 * Puts findings with the same problem together.
 *
 * @param report - The report of a file, with the findings that matter most first.
 * @returns The groups, in the order of their first finding.
 */
export function groupFindings({ findings, fileKind }: Pick<Report, "findings" | "fileKind">): FindingGroup[] {
  const groups = Map.groupBy(findings, (finding) => describe(finding, fileKind).title);
  return Array.from(groups, ([title, [first, ...rest]]) =>
    first
      ? [{ title, advice: describe(first, fileKind).advice, severity: first.severity, findings: [first, ...rest] }]
      : [],
  ).flat();
}
