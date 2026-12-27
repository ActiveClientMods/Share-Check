import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import { $, browser } from "@wdio/globals";
import { PROGRAM } from "./paths";

/** The script that uses the mouse and the keyboard. */
const CLICK_SCRIPT = resolve(import.meta.dirname, "real-click.ps1");

/** How to click. */
export interface RealClick {
  /** The button of the mouse. */
  readonly button: "left" | "right";
  /** A key that is pressed afterwards, such as `F5`. */
  readonly key?: string;
}

/**
 * Clicks an element with the real mouse.
 *
 * @param element - The element.
 * @param click - How to click.
 * @throws When the window doesn't come to the front.
 */
export async function realClick(element: ReturnType<typeof $>, { button, key }: RealClick): Promise<void> {
  const { x, y } = await element.getLocation();
  const { width, height } = await element.getSize();
  const scale = await browser.execute(() => devicePixelRatio);
  const [left, top] = [x + width / 2, y + height / 2].map((distance) => Math.round(distance * scale).toString());
  const place = ["-Left", left ?? "", "-Top", top ?? "", "-Button", button, ...(key ? ["-Key", key] : [])];
  const args = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", CLICK_SCRIPT, "-Program", PROGRAM, ...place];
  execFileSync("powershell.exe", args, { stdio: "pipe" });
}
