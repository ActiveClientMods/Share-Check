import { execFileSync } from "node:child_process";
import { resolve } from "node:path";
import { PROGRAM } from "./paths";

/** The script that moves the mouse. */
const DRAG_SCRIPT = resolve(import.meta.dirname, "drag-files.ps1");

/**
 * Drags files onto the window with the real mouse.
 *
 * @param paths - The full paths of the files.
 * @throws When the window didn't take them.
 */
export function dropFiles(...paths: readonly string[]): void {
  const args = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-STA", "-File", DRAG_SCRIPT];
  execFileSync("powershell.exe", [...args, "-Program", PROGRAM, "-Files", paths.join("|")], { stdio: "pipe" });
}
