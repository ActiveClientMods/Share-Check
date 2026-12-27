import type { Finding } from "../../backend/generated/Finding";

/**
 * Returns the page of a finding.
 *
 * @param finding - The finding.
 * @returns The number of the page, or `undefined` when the finding belongs to the document as a whole.
 */
function pageOf({ place }: Finding): number | undefined {
  return place.kind === "page" ? place.page : undefined;
}

/** Which page of a file and which finding are shown. */
export class Selection {
  #page = $state(1);
  #finding = $state.raw<Finding>();

  /** Whether the page is shown when there is only room for either the findings or the page. */
  isPageOpen = $state(false);

  /**
   * Starts at the page of the finding that matters most and is on one.
   *
   * @param findings - The findings of the file, with what matters most first.
   */
  constructor(findings: readonly Finding[]) {
    this.#page = findings.map(pageOf).find((page) => page !== undefined) ?? 1;
  }

  /**
   * The number of the shown page.
   *
   * @returns The number, starting at 1.
   */
  get page(): number {
    return this.#page;
  }

  /**
   * The finding that stands out.
   *
   * @returns The finding, or `undefined` when none was chosen.
   */
  get finding(): Finding | undefined {
    return this.#finding;
  }

  /**
   * Shows a page. No finding stands out any more.
   *
   * @param page - The number of the page.
   */
  showPage(page: number): void {
    this.#page = page;
    this.#finding = undefined;
    this.isPageOpen = true;
  }

  /**
   * Makes a finding stand out and shows its page, if it is on one.
   *
   * @param finding - The finding.
   */
  showFinding(finding: Finding): void {
    this.showPage(pageOf(finding) ?? this.#page);
    this.#finding = finding;
  }
}
