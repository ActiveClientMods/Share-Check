import { describe, expect, test } from "bun:test";
import { render } from "@testing-library/svelte";
import ReportDetails from "../../../../src/features/findings/ReportDetails.svelte";

describe("Given the report of a file", () => {
  describe("When it has a finding", () => {
    test("Then its text and its place are shown", () => {
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "pdf",
          findings: [
            {
              kind: "coveredText",
              text: "Erika Muster",
              cover: "darkShape",
              severity: "high",
              place: { kind: "page", page: 2, area: { left: 49.4, top: 45.6, width: 24, height: 3 } },
            },
          ],
          checked: ["coveredText"],
          notChecked: [],
        },
      });

      const item = getByRole("listitem");
      expect(item.querySelector("q")?.textContent).toBe("Erika Muster");
      expect(item.querySelector("p")?.textContent).toBe(
        "Text under a dark bar, page 2, 49 mm from the left, 46 mm from the top",
      );
    });
  });

  describe("When it has no finding", () => {
    test("Then it says what was checked and what was not, but never that the file is safe", () => {
      const { container } = render(ReportDetails, {
        report: { fileKind: "pdf", findings: [], checked: ["coveredText"], notChecked: ["textInImages"] },
      });

      expect(container.textContent).toContain("Nothing found in what was checked.");
      expect(container.textContent).toContain("Checked: Covered text");
      expect(container.textContent).toContain("Not checked: Text in images");
      expect(container.textContent).not.toMatch(/safe/i);
    });
  });
});
