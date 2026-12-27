import { describe, expect, test } from "bun:test";
import { render } from "@testing-library/svelte";
import FileResult from "../../../../src/features/files/FileResult.svelte";

describe("Given a file that was added", () => {
  describe("When its check still runs", () => {
    test("Then this is shown and announced as busy", () => {
      const { getByRole, getByText } = render(FileResult, { file: { number: 0, name: "offer.pdf" } });

      expect(getByRole("article").getAttribute("aria-busy")).toBe("true");
      expect(getByText("Checking.")).toBeTruthy();
    });
  });

  describe("When it is damaged", () => {
    test("Then it says that nothing was checked", () => {
      const { getByText } = render(FileResult, {
        file: { number: 0, name: "offer.pdf", outcome: { status: "failure", failure: "damaged" } },
      });

      expect(getByText(/damaged, so nothing in it was checked/)).toBeTruthy();
    });
  });
});
