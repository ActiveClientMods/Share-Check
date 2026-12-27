import { $, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given the open app without files", () => {
  describe("When a Word document with a photo and a workbook inside is checked", () => {
    it("Then the findings in both are shown with the file and the paragraph they are in", async () => {
      startAgain(builtFile("trip.docx"));

      await expect(fileRow("trip.docx")).toHaveText(/9 findings/);
      await expect($("section[aria-label='Place where it was taken']")).toHaveText(
        /54\.50000, 7\.25000\s+Coordinates\s+In image1\.jpeg, Paragraph 1/,
      );
      await expect($("section[aria-label='Sheets that Excel keeps secret']")).toHaveText(
        /Sheet “Margin”\s+In Costs\.xlsx, Paragraph 2/,
      );
      await expect($("section[aria-label='Files inside']")).toHaveText(/Costs\.xlsx\s+Paragraph 2/);
    });
  });
});
