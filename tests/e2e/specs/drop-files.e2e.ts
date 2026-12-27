import { $, $$, expect } from "@wdio/globals";
import { dropFiles } from "../support/drop-files";
import { builtFile, writeTestFile } from "../support/test-files";

describe("Given the open app without files", () => {
  describe("When a file with a covered name is dropped together with files that can't be checked", () => {
    it("Then each file has its own result", async () => {
      const covered = builtFile("covered-name.pdf");
      const damaged = builtFile("damaged.pdf");
      const text = writeTestFile("Übersicht für März.txt", "Invented overview");
      await expect($("h1")).toHaveText("Share Check");

      dropFiles(covered, damaged, text, builtFile("clean.pdf"));

      await expect($$("article[aria-busy=false]")).toBeElementsArrayOfSize(4);
      const finding = $("article[aria-label='covered-name.pdf'] [aria-label=Findings] li");
      await expect(finding.$("q")).toHaveText("Erika Muster");
      await expect(finding.$("p")).toHaveText("Text under a dark bar, page 2, 50 mm from the left, 47 mm from the top");
      await expect($("article[aria-label='damaged.pdf']")).toHaveText(/This file is damaged/);
      await expect($("article[aria-label='Übersicht für März.txt']")).toHaveText(/can't check files of this kind/);
      await expect($("article[aria-label='clean.pdf']")).toHaveText(/Nothing found in what was checked/);
    });
  });
});
