import { $, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";
import { fileRow } from "../support/window";

describe("Given the open app without files", () => {
  describe("When a PowerPoint presentation is checked", () => {
    it("Then each problem in it is shown with its slide", async () => {
      startAgain(builtFile("talk.pptx"));

      await expect(fileRow("talk.pptx")).toHaveText(/7 findings/);
      await expect($("section[aria-label='Hidden slides']")).toHaveText(/It is 42 percent\s+Slide 2\s+“Margin”/);
      await expect($("section[aria-label='Hidden objects on slides']")).toHaveText(
        /It cost 900\s+Slide 1\s+“Offer”\s+Old price/,
      );
      await expect($("section[aria-label='Objects beside a slide']")).toHaveText(/Ask Erika first\s+Slide 1/);
      await expect($("section[aria-label='Speaker notes']")).toHaveText(/Never go below 800\s+Slide 1/);
      await expect($("section[aria-label=Comments]")).toHaveText(/Too cheap\?\s+By Erika Muster\s+Slide 1/);
      await expect($("section[aria-label='Links to other files']")).toHaveText(/Purchase\.xlsx\s+Slide 1/);
    });
  });
});
