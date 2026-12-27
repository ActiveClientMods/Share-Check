import { $, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given the open app without files", () => {
  describe("When an Excel workbook is checked", () => {
    it("Then each problem in it is shown with its sheet and cells", async () => {
      startAgain(builtFile("prices.xlsx"));

      await expect(fileRow("prices.xlsx")).toHaveText(/6 findings/);
      await expect($("section[aria-label='Sheets that Excel keeps secret']")).toHaveText(
        /Margin \| 42\s+Sheet “Margin”/,
      );
      await expect($("section[aria-label='Hidden rows']")).toHaveText(/Discount for Muster GmbH\s+Sheet “Offer”\s+2:2/);
      await expect($("section[aria-label='Hidden columns']")).toHaveText(/0\.12\s+Sheet “Offer”\s+C:C/);
      await expect($("section[aria-label=Comments]")).toHaveText(/Too cheap\?\s+By Erika Muster\s+Sheet “Offer”\s+A1/);
      await expect($("section[aria-label='Links to other files']")).toHaveText(/Purchase\.xlsx/);
    });
  });
});
