import { $, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given the open app without files", () => {
  describe("When a file that says who made it is checked", () => {
    it("Then its properties are shown, with the author first", async () => {
      startAgain(builtFile("properties.pdf"));

      await expect(fileRow("properties.pdf")).toHaveText(/6 findings/);
      const properties = $("section[aria-label='Document properties']");
      await expect(properties.$("li:first-child")).toHaveText(/Erika Muster\s+Author/);
      await expect(properties).toHaveText(/2026-12-27 10:03 \+01:00\s+Created/);
      await expect(properties).toHaveText(/Bluebird\s+Project/);
    });
  });
});
