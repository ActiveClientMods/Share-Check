import { $, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given the open app without files", () => {
  describe("When a file with a comment and an attached file is checked", () => {
    it("Then both are shown, and only the comment has a frame on the page", async () => {
      startAgain(builtFile("comment.pdf"));

      await expect(fileRow("comment.pdf")).toHaveText(/2 findings/);
      await expect($("section[aria-label=Comments]")).toHaveText(/Zu teuer\?\s+Bitte prüfen\s+By Erika Muster/);
      await expect($("section[aria-label='Attached files']")).toHaveText(/prices\.xlsx\s+Whole document/);
      await expect($("main img ~ button")).toHaveAttribute("title", /Zu teuer/);
    });
  });
});
