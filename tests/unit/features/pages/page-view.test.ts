import { describe, expect, mock, test } from "bun:test";
import { fireEvent, render } from "@testing-library/svelte";
import { Selection } from "../../../../src/features/findings/selection.svelte";
import PageView from "../../../../src/features/pages/PageView.svelte";
import { attachedFile, coveredText } from "../../support/files";

/** Stands in for a picture. The tests never look at it. */
const PICTURE = new Blob(["picture"], { type: "image/png" });

describe("Given a file with three pages and findings on the second and third", () => {
  const findings = [
    attachedFile("price.xlsx"),
    coveredText("Erika Muster"),
    coveredText("Invented Street 1"),
    coveredText("Invented price", "image", 3),
  ];

  /**
   * Shows the pages.
   *
   * @param drawPage - Draws a page.
   * @returns The component and what is selected.
   */
  function show(drawPage: (page: number) => Promise<Blob | undefined>) {
    const selection = new Selection(findings);
    return { ...render(PageView, { findings, pageCount: 3, selection, drawPage }), selection };
  }

  describe("When it is shown", () => {
    test("Then the page of the first finding is drawn, with a frame around each finding on it", async () => {
      const drawPage = mock<(page: number) => Promise<Blob>>(() => Promise.resolve(PICTURE));
      const { findByRole, getByRole, queryByRole } = show(drawPage);

      expect(await findByRole("img", { name: "Picture of page 2" })).toBeTruthy();
      expect(drawPage.mock.calls).toEqual([[2]]);
      const { left, top, width, height } = getByRole("button", { name: "Erika Muster" }).style;
      expect([left, top, width, height].map(Number.parseFloat)).toEqual([24.7, 15.2, 12, 1]);
      expect(getByRole("button", { name: "Invented Street 1" })).toBeTruthy();
      expect(queryByRole("button", { name: "Invented price" })).toBeNull();
    });
  });

  describe("When the user goes past the last page", () => {
    test("Then it stays there", async () => {
      const drawPage = mock<(page: number) => Promise<Blob>>(() => Promise.resolve(PICTURE));
      const { findByRole, getByRole } = show(drawPage);

      await fireEvent.click(getByRole("button", { name: "Next page" }));
      await findByRole("button", { name: "Invented price" });
      await fireEvent.click(getByRole("button", { name: "Next page" }));

      expect(getByRole("status").textContent).toBe("Page 3 of 3");
      expect(drawPage.mock.calls).toEqual([[2], [3]]);
    });
  });

  describe("When a frame is clicked", () => {
    test("Then this finding stands out", async () => {
      const { findByRole, selection } = show(() => Promise.resolve(PICTURE));
      const frame = await findByRole("button", { name: "Invented Street 1" });

      await fireEvent.click(frame);

      expect(selection.finding).toEqual(findings[2]);
      expect(frame.getAttribute("aria-pressed")).toBe("true");
    });
  });

  describe("When a page can't be drawn", () => {
    test("Then it says so", async () => {
      const { findByText } = show(() => Promise.resolve(undefined));

      expect(await findByText(/could not draw this page/)).toBeTruthy();
    });
  });

  describe("When a slow page arrives after the user went on", () => {
    test("Then the newer page stays", async () => {
      const slow = Promise.withResolvers<Blob | undefined>();
      const drawPage = mock((page: number) => (page === 2 ? slow.promise : Promise.resolve(PICTURE)));
      const { findByRole, getByRole, queryByText } = show(drawPage);

      await fireEvent.click(getByRole("button", { name: "Next page" }));
      await findByRole("img", { name: "Picture of page 3" });
      slow.resolve(undefined);
      await slow.promise;
      await Promise.resolve();

      expect(queryByText(/could not draw this page/)).toBeNull();
      expect(getByRole("img", { name: "Picture of page 3" })).toBeTruthy();
    });
  });
});
