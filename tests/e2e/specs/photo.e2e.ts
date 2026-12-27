import { $, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given the open app without files", () => {
  describe("When a photo is checked", () => {
    it("Then the place where it was taken comes first, and then what the camera wrote", async () => {
      startAgain(builtFile("photo.jpg"));

      await expect(fileRow("photo.jpg")).toHaveText(/4 findings/);
      await expect($("section[aria-label='Place where it was taken']")).toHaveText(/54\.50000, 7\.25000\s+Coordinates/);
      const properties = $("section[aria-label=Properties]");
      await expect(properties).toHaveText(/SN-000123\s+Serial number of camera or lens/);
      await expect(properties).toHaveText(/Invented Phone 9\s+Camera/);
      await expect(properties).toHaveText(/2026-12-27 10:03\s+Taken/);
    });
  });

  describe("When a photo in the format of newer phones is checked", () => {
    it("Then the place where it was taken is shown too", async () => {
      startAgain(builtFile("phone.heic"));

      await expect(fileRow("phone.heic")).toHaveText(/2 findings/);
      await expect($("section[aria-label='Place where it was taken']")).toHaveText(/54\.50000, 7\.25000\s+Coordinates/);
    });
  });
});
