import { describe, expect, test } from "bun:test";
import { fireEvent, render, within } from "@testing-library/svelte";
import ReportDetails from "../../../../src/features/findings/ReportDetails.svelte";
import { Selection } from "../../../../src/features/findings/selection.svelte";
import { coveredText } from "../../support/files";

describe("Given the report of a file", () => {
  describe("When it has findings with two problems", () => {
    test("Then they are in two groups, each with its texts and places", () => {
      const { getByRole, getAllByRole } = render(ReportDetails, {
        report: {
          fileKind: "pdf",
          pageCount: 2,
          findings: [
            coveredText("Erika Muster"),
            coveredText("Invented Street 1"),
            coveredText("Invented price", "image"),
          ],
          checked: ["coveredText"],
          notChecked: [],
        },
        selection: new Selection([]),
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
        report: { fileKind: "pdf", pageCount: 2, findings: [], checked: ["coveredText"], notChecked: [] },
        selection: new Selection([]),
      });

      expect(container.textContent).toContain("Nothing found in what was checked.");
      expect(container.textContent).not.toMatch(/safe/i);
    });
  });

  describe("When the place of a finding is clicked", () => {
    test("Then this finding stands out, and its page is shown", async () => {
      const [first, second] = [coveredText("Erika Muster"), coveredText("Invented price", "image", 5)];
      const selection = new Selection([first, second]);
      const { getByRole } = render(ReportDetails, {
        report: { fileKind: "pdf", pageCount: 9, findings: [first, second], checked: [], notChecked: [] },
        selection,
      });
      expect(selection.page).toBe(2);

      await fireEvent.click(getByRole("button", { name: /Page 5/ }));

      expect(selection.page).toBe(5);
      expect(selection.finding).toEqual(second);
      expect(getByRole("button", { name: /Page 5/ }).getAttribute("aria-pressed")).toBe("true");
      expect(getByRole("button", { name: /Page 2/ }).getAttribute("aria-pressed")).toBe("false");
    });
  });
});
