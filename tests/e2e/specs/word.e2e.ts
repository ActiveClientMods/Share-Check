import { $, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given the open app without files", () => {
  describe("When a Word document is checked", () => {
    it("Then each problem in it is shown with its paragraph, and no page", async () => {
      startAgain(builtFile("offer.docx"));

      await expect(fileRow("offer.docx")).toHaveText(/7 findings/);
      await expect($("section[aria-label='Deleted text that is still there']")).toHaveText(
        /900\s+By Erika Muster\s+Paragraph 2\s+Below “Prices”/,
      );
      await expect($("section[aria-label='Added text']")).toHaveText(/1200/);
      await expect($("section[aria-label='Hidden text']")).toHaveText(/We would also take 800\s+Paragraph 3/);
      await expect($("section[aria-label=Comments]")).toHaveText(/They pay this\s+By Max Muster\s+Paragraph 2/);
      await expect($("section[aria-label='Document properties']")).toHaveText(/Muster GmbH\s+Company/);
      await expect($("main img")).not.toExist();
    });
  });
});
