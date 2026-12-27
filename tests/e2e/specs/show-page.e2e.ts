import { $, browser, expect } from "@wdio/globals";
import { startAgain } from "../support/start-again";
import { builtFile } from "../support/test-files";

/**
 * Returns the colour in the middle of the frame around the first finding, as the picture has it.
 *
 * @returns A promise of its red, green and blue part, or of nothing while there is no picture.
 */
function colorInFrame(): Promise<number[] | null> {
  return browser.execute(() => {
    const picture = document.querySelector<HTMLImageElement>("main img");
    const frame = document.querySelector("main img ~ button")?.getBoundingClientRect();
    if (!picture?.naturalWidth || !frame) return null;
    const area = picture.getBoundingClientRect();
    const scale = picture.naturalWidth / area.width;
    const canvas = document.createElement("canvas");
    canvas.width = picture.naturalWidth;
    canvas.height = picture.naturalHeight;
    const context = canvas.getContext("2d");
    context?.drawImage(picture, 0, 0);
    const [left, top] = [frame.left + frame.width / 2 - area.left, frame.top + frame.height / 2 - area.top];
    return Array.from(context?.getImageData(left * scale, top * scale, 1, 1).data.slice(0, 3) ?? []);
  });
}

describe("Given the open app without files", () => {
  describe("When a file with a name under a black bar on its second page is checked", () => {
    it("Then this page is shown, and the frame is around the bar", async () => {
      startAgain(builtFile("covered-name.pdf"));

      await expect($("main header p[role=status]")).toHaveText("Page 2 of 2");
      await browser.waitUntil(async () => (await colorInFrame()) !== null);
      expect(await colorInFrame()).toEqual([0, 0, 0]);
    });
  });
});

describe("Given a small window with a checked file", () => {
  before(async () => {
    await browser.setWindowSize(520, 760);
  });

  after(async () => {
    await browser.setWindowSize(1240, 800);
  });

  describe("When the place of a finding is clicked", () => {
    it("Then the page takes the place of the findings, and they come back", async () => {
      await expect($("main section[aria-label=Pages]")).not.toBeDisplayed();

      await $("article li button").click();
      await expect($("main img")).toBeDisplayed();
      await expect($("article")).not.toBeDisplayed();

      await $("button=Findings").click();
      await expect($("article")).toBeDisplayed();
    });
  });
});
