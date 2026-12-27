import { $, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given the open app without files", () => {
  describe("When a PDF with a layer that is switched off is checked", () => {
    it("Then its text is shown with the name of the layer and the page", async () => {
      startAgain(builtFile("layers.pdf"));

      await expect(fileRow("layers.pdf")).toHaveText(/1 finding/);
      await expect($("section[aria-label='Hidden layers']")).toHaveText(/Lowest price: 700\s+Layer: Internal\s+Page 1/);
    });
  });
});
