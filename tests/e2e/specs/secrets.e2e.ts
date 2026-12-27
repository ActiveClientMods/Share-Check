import { readFileSync, statSync } from "node:fs";
import { $, expect } from "@wdio/globals";
import { LOG } from "../support/paths";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given the open app without files", () => {
  describe("When a log with a password and a token is checked", () => {
    it("Then both are masked with their places, and only what is asked for is shown", async () => {
      const start = statSync(LOG).size;
      startAgain(builtFile("server.log"));

      await expect(fileRow("server.log")).toHaveText(/2 findings/);
      const passwords = $("section[aria-label=Passwords]");
      await expect(passwords).toHaveText(/•{8}\s+password\s+Line 2\s+Column 51\s+1 further place/);
      await expect($("section[aria-label='Tokens and keys for services']")).toHaveText(/ghp_•{8}\s+GitHub\s+Line 3/);
      await expect($("body")).not.toHaveText(/Sommer-2026/);

      await passwords.$("button[aria-label='Show secret']").click();
      await expect(passwords.$("q")).toHaveText("Sommer-2026");
      await passwords.$("button[aria-label='Hide secret']").click();
      await expect(passwords.$("q")).toHaveText("••••••••");

      expect(readFileSync(LOG).subarray(start).toString()).not.toMatch(/Sommer|ghp_|server\.log/);
    });
  });

  describe("When recorded web requests are checked", () => {
    it("Then each secret says in which request it is, without the secret in its address", async () => {
      startAgain(builtFile("session.har"));

      await expect(fileRow("session.har")).toHaveText(/3 findings/);
      await fileRow("session.har").click();
      await expect($("section[aria-label='Authorization headers']")).toHaveText(
        /Bearer\s+Request 1, sent headers\s+GET shop\.example\/api\/orders/,
      );
      await expect($("section[aria-label=Cookies]")).toHaveText(/session\s+Request 1, sent headers/);
      await expect($("section[aria-label=Passwords]")).toHaveText(
        /Request 2, sent content\s+POST shop\.example\/login/,
      );
      await expect($("section[aria-label=Cookies]")).not.toHaveText(/page=2/);
    });
  });
});
