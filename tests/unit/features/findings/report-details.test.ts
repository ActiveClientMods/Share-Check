import { describe, expect, test } from "bun:test";
import { render, within } from "@testing-library/svelte";
import ReportDetails from "../../../../src/features/findings/ReportDetails.svelte";
import { coveredText } from "../../support/files";

describe("Given the report of a file", () => {
  describe("When it has findings with two problems", () => {
    test("Then they are in two groups, each with its texts and places", () => {
      const { getByRole, getAllByRole } = render(ReportDetails, {
        report: {
          fileKind: "pdf",
          findings: [
            coveredText("Erika Muster"),
            coveredText("Invented Street 1"),
            coveredText("Invented price", "image"),
          ],
          checked: ["coveredText"],
          notChecked: [],
        },
      });

      expect(getAllByRole("region").map((group) => group.getAttribute("aria-label"))).toEqual([
        "Text under a dark bar",
        "Text under an image",
      ]);
      const bars = within(getByRole("region", { name: "Text under a dark bar" }));
      expect(bars.getAllByRole("listitem").map((item) => item.querySelector("q")?.textContent)).toEqual([
        "Erika Muster",
        "Invented Street 1",
      ]);
      expect(bars.getAllByRole("listitem")[0]?.textContent).toContain("Page 2");
      expect(bars.getAllByRole("listitem")[0]?.textContent).toContain("49 mm from the left, 46 mm from the top");
    });
  });

  describe("When it has no finding", () => {
    test("Then it says so without calling the file safe", () => {
      const { container } = render(ReportDetails, {
        report: { fileKind: "pdf", findings: [], checked: ["coveredText"], notChecked: [] },
      });

      expect(container.textContent).toContain("Nothing found in what was checked.");
      expect(container.textContent).not.toMatch(/safe/i);
    });
  });
});
