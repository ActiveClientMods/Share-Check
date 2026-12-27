/**
 * Invented files and findings for the tests of the interface.
 *
 * @packageDocumentation
 */
import type { Cover } from "../../../src/backend/generated/Cover";
import type { Finding } from "../../../src/backend/generated/Finding";
import type { Outcome } from "../../../src/backend/generated/Outcome";

/**
 * Returns a finding on a page of 200 by 300 mm.
 *
 * @param text - The covered text.
 * @param cover - What covers it. A dark bar matters much, everything else less.
 * @param page - The number of the page.
 * @returns The finding.
 */
export function coveredText(text: string, cover: Cover = "darkShape", page = 2): Finding {
  return {
    kind: "coveredText",
    text,
    cover,
    severity: cover === "darkShape" ? "high" : "medium",
    place: {
      kind: "page",
      page,
      area: { left: 49.4, top: 45.6, width: 24, height: 3 },
      pageSize: { width: 200, height: 300 },
    },
  };
}

/**
 * Returns the outcome of a check that ran to its end.
 *
 * @param findings - What it found.
 * @returns The outcome.
 */
export function reportOf(...findings: Finding[]): Outcome {
  return {
    status: "report",
    report: { fileKind: "pdf", pageCount: 2, findings, checked: ["coveredText"], notChecked: [] },
  };
}
