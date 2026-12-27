/**
 * Invented files and findings for the tests of the interface.
 *
 * @packageDocumentation
 */
import type { Cover } from "../../../src/backend/generated/Cover";
import type { Finding } from "../../../src/backend/generated/Finding";
import type { Outcome } from "../../../src/backend/generated/Outcome";

/**
 * Returns a finding on page 2.
 *
 * @param text - The covered text.
 * @param cover - What covers it. A dark bar matters much, everything else less.
 * @returns The finding.
 */
export function coveredText(text: string, cover: Cover = "darkShape"): Finding {
  return {
    kind: "coveredText",
    text,
    cover,
    severity: cover === "darkShape" ? "high" : "medium",
    place: { kind: "page", page: 2, area: { left: 49.4, top: 45.6, width: 24, height: 3 } },
  };
}

/**
 * Returns the outcome of a check that ran to its end.
 *
 * @param findings - What it found.
 * @returns The outcome.
 */
export function reportOf(...findings: Finding[]): Outcome {
  return { status: "report", report: { fileKind: "pdf", findings, checked: ["coveredText"], notChecked: [] } };
}
