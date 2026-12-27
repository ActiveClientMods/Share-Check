import { $, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { FIRST_FINDING } from "../support/window";

describe("Given the open app without files", () => {
  describe("When it is started again with a file", () => {
    it("Then the open window shows the result", async () => {
      await expect($("h1")).toHaveText(/Shows what a file would reveal/);

      startAgain(builtFile("covered-name.pdf"));

      await expect($("nav [role=status]")).toHaveText("1 file, 1 with findings");
      await expect($(FIRST_FINDING)).toHaveText("Erika Muster");
    });
  });
});
