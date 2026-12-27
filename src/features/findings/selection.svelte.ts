import type { Finding } from "../../backend/generated/Finding";

/** Which page of a file and which finding are shown. */
export class Selection {
  #page = $state(1);
  #finding = $state.raw<Finding>();

  /** Whether the page is shown when there is only room for either the findings or the page. */
  isPageOpen = $state(false);

  /**
   * Starts at the page of the finding that matters most.
   *
   * @param findings - The findings of the file, with what matters most first.
   */
  constructor(findings: readonly Finding[]) {
    this.#page = findings[0]?.place.page ?? 1;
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
   * Shows the page of a finding, on which the finding stands out.
   *
   * @param finding - The finding.
   */
  showFinding(finding: Finding): void {
    this.showPage(finding.place.page);
    this.#finding = finding;
  }
}
