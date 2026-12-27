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
 * Says what to do about a finding.
 *
 * @param finding - The finding.
 * @returns One or two sentences.
 */
function adviceFor({ cover }: Finding): string {
  return cover === "redactionMark" ? m.adviceRedactionMark() : m.adviceCoveredText();
}

/**
 * Puts findings with the same problem together.
 *
 * @param findings - The findings, with what matters most first.
 * @returns The groups, in the order of their first finding.
 */
export function groupFindings(findings: readonly Finding[]): FindingGroup[] {
  const groups = Map.groupBy(findings, (finding) => COVERS[finding.cover]());
  return Array.from(groups, ([title, [first, ...rest]]) =>
    first ? [{ title, advice: adviceFor(first), severity: first.severity, findings: [first, ...rest] }] : [],
  ).flat();
}
