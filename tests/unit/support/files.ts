/**
 * Invented files and findings for the tests of the interface.
 *
 * @packageDocumentation
 */
import type { Cover } from "../../../src/backend/generated/Cover";
import type { Finding } from "../../../src/backend/generated/Finding";
import type { Outcome } from "../../../src/backend/generated/Outcome";
import type { Place } from "../../../src/backend/generated/Place";
import type { PropertyName } from "../../../src/backend/generated/PropertyName";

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
 * Returns a comment on page 1.
 *
 * @param text - What it says.
 * @param author - Who wrote it.
 * @returns The finding.
 */
export function comment(text: string, author: string): Finding {
  return { kind: "comment", text, author, severity: "medium", place: coveredText(text, "image", 1).place };
}

/**
 * Returns a file that is attached to the document as a whole.
 *
 * @param name - Its name, or `null` when it has none.
 * @returns The finding.
 */
export function attachedFile(name: string | null): Finding {
  return { kind: "attachedFile", name, severity: "medium", place: { kind: "document" } };
}

/**
 * Returns a property of the document.
 *
 * @param name - What it tells. An author matters more than the others.
 * @param value - Its value.
 * @returns The finding.
 */
export function property(name: PropertyName, value: string): Finding {
  return {
    kind: "property",
    name,
    value,
    severity: name === "author" ? "medium" : "low",
    place: { kind: "document" },
  };
}

/**
 * Returns a password in a log. It is there once more than there are lines for it.
 *
 * @param name - How the log calls it.
 * @param number - Its number among the secrets of the file.
 * @param lines - The lines it is in. It starts at the fifth letter of each.
 * @returns The finding.
 */
export function secret(name: string, number: number, lines: readonly number[]): Extract<Finding, { kind: "secret" }> {
  const [first = 1, ...others] = lines;
  const placeOf = (line: number): Place => ({ kind: "line", line, column: 5 });
  return {
    kind: "secret",
    secret: "password",
    name,
    masked: "••••••••",
    number,
    severity: "high",
    place: placeOf(first),
    furtherPlaces: others.map(placeOf),
    count: lines.length + 1,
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

/**
 * Returns the outcome of a check of a log without findings.
 *
 * @returns The outcome.
 */
export function logReport(): Outcome {
  return {
    status: "report",
    report: { fileKind: "text", pageCount: null, findings: [], checked: ["secrets"], notChecked: ["contactData"] },
  };
}
