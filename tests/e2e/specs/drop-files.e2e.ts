import { $, expect } from "@wdio/globals";
import { dropFiles } from "../support/drop-files";
import { builtFile, writeTestFile } from "../support/test-files";
import { fileRow, FIRST_FINDING } from "../support/window";

/** How long the file that unpacks to 4 GB may take, in milliseconds. */
const LONGEST_CHECK = 30_000;

/** Files that can't be checked, and what the window says about them. */
const FAILURES = [
  ["damaged.pdf", /This file is damaged/],
  ["bomb.pdf", /The check stopped before its end/],
  ["Übersicht für März.bin", /can't check files of this kind/],
] as const;

describe("Given the open app without files", () => {
  describe("When a file with a covered name is dropped together with files that can't be checked", () => {
    it("Then each file has its own result", async () => {
      const other = writeTestFile("Übersicht für März.bin", "\0Invented overview");
      await expect($("h1")).toHaveText(/Shows what a file would reveal/);

      dropFiles(
        builtFile("covered-name.pdf"),
        builtFile("damaged.pdf"),
        other,
        builtFile("bomb.pdf"),
        builtFile("clean.pdf"),
      );

      await expect($("nav [role=status]")).toHaveText("5 files, 1 with findings", { wait: LONGEST_CHECK });
      await expect(fileRow("covered-name.pdf")).toHaveText(/1 finding/);
      await expect($(FIRST_FINDING)).toHaveText("Erika Muster");
      await expect($("article li button")).toHaveText(/Page 2\s+50 mm from the left, 47 mm from the top/);

      for (const [name, message] of FAILURES) {
        await expect(fileRow(name)).toHaveText(/Not checked/);
        await fileRow(name).click();
        await expect($("article")).toHaveText(message);
      }

      await fileRow("clean.pdf").click();
      await expect($("article")).toHaveText(/Nothing found in what was checked/);
    });
  });
});
