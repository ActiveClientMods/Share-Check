import { $, browser, expect } from "@wdio/globals";
import { realClick } from "../support/real-click";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

/**
 * Chooses a language with the real mouse and keyboard, as the driver can't use lists of Windows.
 *
 * @param key - The key that marks it in the open list.
 */
async function chooseLanguage(key: "D" | "Home"): Promise<void> {
  await realClick($("footer select"), { button: "left", key });
  // A click next to the list takes what is marked
  await realClick($("h1"), { button: "left" });
}

describe("Given a checked file in an English window", () => {
  // The app keeps the choice, and the other tests expect English texts
  after(() => chooseLanguage("Home"));

  describe("When German is chosen", () => {
    it("Then all texts change at once, the file stays, and the choice is kept", async () => {
      startAgain(builtFile("comment.pdf"));
      await expect(fileRow("comment.pdf")).toHaveText(/2 findings/);

      await chooseLanguage("D");

      await expect(fileRow("comment.pdf")).toHaveText(/2 Funde/);
      await expect($("section[aria-label=Kommentare]")).toHaveText(/Von Erika Muster/);
      await expect($("html")).toHaveAttribute("lang", "de");

      await browser.refresh();
      await expect($("h1")).toHaveText(/Zeigt, was eine Datei verraten würde/);
    });
  });
});
