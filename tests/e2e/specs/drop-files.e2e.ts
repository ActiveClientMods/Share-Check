import { $, $$, expect } from "@wdio/globals";
import { dropFiles } from "../support/drop-files";
import { writeTestFile } from "../support/test-files";

describe("Given the open app without files", () => {
  describe("When two files are dropped on the window", () => {
    it("Then the window lists both by name", async () => {
      const offer = writeTestFile("offer.txt", "Invented offer");
      const overview = writeTestFile("Übersicht für März.txt", "Invented overview");
      await expect($("h1")).toHaveText("Share Check");

      dropFiles(offer, overview);

      await expect($$("[aria-label=Files] li")).toBeElementsArrayOfSize(2);
      const names = await $$("[aria-label=Files] li").map((item) => item.getText());
      expect(names).toEqual(["offer.txt", "Übersicht für März.txt"]);
    });
  });
});
