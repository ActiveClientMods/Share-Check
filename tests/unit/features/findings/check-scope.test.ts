import { describe, expect, test } from "bun:test";
import { render } from "@testing-library/svelte";
import CheckScope from "../../../../src/features/findings/CheckScope.svelte";

describe("Given the report of a file", () => {
  describe("When something was not checked", () => {
    test("Then this is said next to what was checked", () => {
      const { getByText } = render(CheckScope, {
        report: {
          fileKind: "pdf",
          pageCount: 1,
          findings: [],
          checked: ["coveredText"],
          notChecked: ["textInImages", "preview"],
        },
      });

      expect(getByText("Checked: Covered text")).toBeTruthy();
      expect(getByText("Not checked: Text in images, The small preview picture in the file")).toBeTruthy();
    });
  });

  describe("When everything was checked", () => {
    test("Then nothing is said about gaps", () => {
      const { container } = render(CheckScope, {
        report: { fileKind: "pdf", pageCount: 1, findings: [], checked: ["coveredText"], notChecked: [] },
      });

      expect(container.textContent).not.toContain("Not checked");
    });
  });
});
