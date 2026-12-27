import { describe, expect, spyOn, test } from "bun:test";
import { fileMenu, type MenuTarget } from "../../../../src/features/files/file-menu";
import { fakeActions } from "../../support/actions";
import { reportOf } from "../../support/files";

const OFFER = { number: 3, name: "offer.pdf" };
const FILES = { files: [OFFER, { number: 4, name: "price.pdf" }], selected: OFFER };

/**
 * Returns the texts of the menu.
 *
 * @param target - What was clicked.
 * @param files - All files.
 * @returns The texts of each group.
 */
function texts(target: MenuTarget, files: Parameters<typeof fileMenu>[1]): string[][] {
  return fileMenu(target, files, fakeActions()).map((group) => group.map((item) => item.text));
}

describe("Given a window with two files", () => {
  describe("When the menu of a file opens", () => {
    test("Then it has what can be done with this file and with all", () => {
      expect(texts({ isFile: true, text: "" }, FILES)).toEqual([
        ["Check again", "Remove from list"],
        ["Check all again", "Remove all from list"],
      ]);
    });

    test("Then each item is about the right files", () => {
      const actions = fakeActions();

      for (const item of fileMenu({ isFile: true, text: "" }, FILES, actions).flat()) item.action();

      expect(actions.checkAgain.mock.calls).toEqual([[[3]], [[3, 4]]]);
      expect(actions.remove.mock.calls).toEqual([[[3]], [[3, 4]]]);
    });
  });

  describe("When the menu of a checked file opens", () => {
    test("Then its result can be copied", () => {
      const write = spyOn(navigator.clipboard, "writeText").mockResolvedValue();
      const checked = { ...OFFER, outcome: reportOf() };

      const [copy] = fileMenu({ isFile: true, text: "" }, { ...FILES, selected: checked }, fakeActions()).flat();
      copy?.action();

      expect(copy?.text).toBe("Copy result");
      expect(write.mock.calls[0]?.[0]).toStartWith("offer.pdf\n");
      write.mockRestore();
    });
  });

  describe("When the menu opens on selected text", () => {
    test("Then the text can be copied", () => {
      expect(texts({ isFile: true, text: "Erika Muster" }, FILES)[0]).toEqual(["Copy"]);
    });
  });

  describe("When the menu opens next to the files", () => {
    test("Then it is only about all files", () => {
      expect(texts({ isFile: false, text: "" }, FILES)).toEqual([["Check all again", "Remove all from list"]]);
    });
  });
});

describe("Given a window without files", () => {
  describe("When it is clicked with the right button", () => {
    test("Then there is no menu", () => {
      expect(texts({ isFile: false, text: "" }, { files: [], selected: undefined })).toEqual([]);
    });
  });
});
