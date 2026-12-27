import { $, $$, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";

describe("Given the open app without files", () => {
  describe("When it is started again with a file", () => {
    it("Then the open window shows the result", async () => {
      await expect($("h1")).toHaveText("Share Check");

      startAgain(builtFile("covered-name.pdf"));

      await expect($$("article")).toBeElementsArrayOfSize(1);
      await expect($("article[aria-label='covered-name.pdf'] q")).toHaveText("Erika Muster");
    });
  });
});
