import type { Finding } from "../../backend/generated/Finding";
import type { Severity } from "../../backend/generated/Severity";
import { m } from "../../paraglide/messages";
import { COVERS } from "./labels";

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
 * @returns A few words, and one or two sentences.
 */
function describe(finding: Finding): Pick<FindingGroup, "title" | "advice"> {
  switch (finding.kind) {
    case "coveredText":
      return {
        title: COVERS[finding.cover](),
        advice: finding.cover === "redactionMark" ? m.adviceRedactionMark() : m.adviceCoveredText(),
      };
    case "comment":
      return { title: m.titleComments(), advice: m.adviceComments() };
    case "attachedFile":
      return { title: m.titleAttachedFiles(), advice: m.adviceAttachedFiles() };
    case "property":
      return { title: m.titleProperties(), advice: m.adviceProperties() };
  }
}

/**
 * Returns what the file would reveal.
 *
 * @param finding - The finding.
 * @returns A text from the file, or a few words when it has none.
 */
export function revealedText(finding: Finding): string {
  switch (finding.kind) {
    case "coveredText":
    case "comment":
      return finding.text;
    case "attachedFile":
      return finding.name ?? m.unnamedFile();
    case "property":
      return finding.value;
  }
}

/**
 * Puts findings with the same problem together.
 *
 * @param findings - The findings, with what matters most first.
 * @returns The groups, in the order of their first finding.
 */
export function groupFindings(findings: readonly Finding[]): FindingGroup[] {
  const groups = Map.groupBy(findings, (finding) => describe(finding).title);
  return Array.from(groups, ([title, [first, ...rest]]) =>
    first ? [{ title, advice: describe(first).advice, severity: first.severity, findings: [first, ...rest] }] : [],
  ).flat();
}
