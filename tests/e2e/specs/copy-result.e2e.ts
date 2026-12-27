import { $, browser, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given a checked log whose password is shown", () => {
  describe("When its result is copied", () => {
    it("Then the text has all findings with their places, and the password stays masked", async () => {
      startAgain(builtFile("server.log"));
      await expect(fileRow("server.log")).toHaveText(/2 findings/);
      await $("section[aria-label=Passwords] button[aria-label='Show secret']").click();
      await expect($("section[aria-label=Passwords] q")).toHaveText("Sommer-2026");
      // The real clipboard belongs to whoever runs the tests
      await browser.execute(() => {
        navigator.clipboard.writeText = (text) => {
          document.body.setAttribute("data-copied", text);
          return Promise.resolve();
        };
      });

      await $("button[aria-label='Copy result']").click();

      await expect($("article [role=status]")).toHaveText("Copied");
      const text = await $("body").getAttribute("data-copied");
      expect(text).toMatch(/^server\.log\n[^]*- •{8}\n {2}password\n {2}Line 2, Column 51\n {2}Line 5, Column 51/);
      expect(text).not.toMatch(/Sommer/);
      await browser.refresh();
    });
  });
});
