import { $, browser, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

/** The switch at the lower edge of the window. */
const SWITCH = "footer input[type=checkbox]";

describe("Given a checked log with a password and an email address", () => {
  // The app keeps the choice, and the other tests expect that it is off
  after(async () => {
    if (await $(SWITCH).isSelected()) await $(SWITCH).click();
  });

  describe("When the search for personal data is switched on", () => {
    it("Then the log is checked again, the address is shown, and the choice is kept", async () => {
      startAgain(builtFile("server.log"));
      await expect(fileRow("server.log")).toHaveText(/2 findings/);
      await expect($("main")).toHaveText(/Not checked: .*Email addresses/);

      await $(SWITCH).click();

      await expect(fileRow("server.log")).toHaveText(/3 findings/);
      await expect($("section[aria-label='Email addresses']")).toHaveText(/erika@muster\.example\s+Line 6/);

      await browser.refresh();
      await expect($(SWITCH)).toBeSelected();
    });
  });
});
