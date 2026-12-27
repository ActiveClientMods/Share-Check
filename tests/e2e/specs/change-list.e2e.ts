import { $, $$, browser, expect } from "@wdio/globals";
import { realClick } from "../support/real-click";
import { startAgain } from "../support/start-again";
import { builtFile, copyBuiltFile } from "../support/test-files";
import { chooseInMenu, fileRow } from "../support/window";

/** Says that the list has the two files of this test, and nothing was found in them. */
const NOTHING_FOUND = "2 files, 0 with findings";

describe("Given two checked files without findings", () => {
  beforeEach(async () => {
    if (await $("nav").isExisting()) await chooseInMenu("changing.pdf", "Remove all from list");
    startAgain(copyBuiltFile("clean.pdf", "changing.pdf"), builtFile("clean.pdf"));
    await expect($("nav [role=status]")).toHaveText(NOTHING_FOUND);
  });

  describe("When one changes on the disk and is checked again from its menu", () => {
    it("Then the window shows what is in it now", async () => {
      copyBuiltFile("covered-name.pdf", "changing.pdf");

      await chooseInMenu("changing.pdf", "Check again");

      await expect($("nav [role=status]")).toHaveText("2 files, 1 with findings");
      await expect(fileRow("changing.pdf")).toHaveText(/1 finding/);
    });
  });

  describe("When one changes on the disk and F5 is pressed", () => {
    it("Then all files stay in the list and are read again", async () => {
      copyBuiltFile("covered-name.pdf", "changing.pdf");

      await realClick(fileRow("changing.pdf"), { button: "left", key: "F5" });

      await expect($("nav [role=status]")).toHaveText("2 files, 1 with findings");
    });
  });

  describe("When both are removed, one with its button and one with the keyboard", () => {
    it("Then the window is empty again, and the main button has the focus", async () => {
      await fileRow("changing.pdf").click();
      await $("aria/Remove changing.pdf from list").click();
      await expect($("nav [role=status]")).toHaveText("1 file, 0 with findings");
      await expect(fileRow("clean.pdf")).toBeFocused();

      await browser.keys("Delete");

      await expect($("h1")).toHaveText(/Shows what a file would reveal/);
      await expect($("main button")).toBeFocused();
    });
  });

  describe("When the menu of one file is open and another file is clicked with the right button", () => {
    it("Then the menu is about the other file, and a click next to it closes it", async () => {
      // The menu of the lower file doesn't cover the upper one
      await realClick(fileRow("clean.pdf"), { button: "right" });
      await realClick(fileRow("changing.pdf"), { button: "right" });
      await expect($("[role=menu]")).toBeDisplayed();
      await expect($("h1")).toHaveText("changing.pdf");

      await realClick($("h1"), { button: "left" });

      await expect($("[role=menu]")).not.toBeExisting();
      await expect($("nav [role=status]")).toHaveText(NOTHING_FOUND);
    });
  });

  describe("When a menu opens and Escape is pressed", () => {
    it("Then it closes, and the file has the focus again", async () => {
      await fileRow("changing.pdf").click();

      await realClick(fileRow("changing.pdf"), { button: "right", key: "Escape" });

      await expect($("[role=menu]")).not.toBeExisting();
      await expect(fileRow("changing.pdf")).toBeFocused();
    });
  });

  describe("When the mouse moves over anything that can be clicked", () => {
    it("Then it is a hand", async () => {
      await realClick(fileRow("changing.pdf"), { button: "right" });

      const cursors = await $$("button:not([aria-disabled=true])").map(
        async (button) => (await button.getCSSProperty("cursor")).value,
      );

      expect(cursors.length).toBeGreaterThan(8);
      expect(new Set(cursors)).toEqual(new Set(["pointer"]));
    });
  });
});
