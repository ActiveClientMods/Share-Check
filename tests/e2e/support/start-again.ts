import { execFileSync } from "node:child_process";
import { PROGRAM } from "./paths";

/** How long a second start may take, in milliseconds. */
const LONGEST_START = 15_000;

/**
 * Starts the app once more while it is open, as the entry in the Explorer menu does.
 *
 * @param paths - The full paths of the files it gets.
 * @throws When the second start doesn't end by itself.
 */
export function startAgain(...paths: readonly string[]): void {
  execFileSync(PROGRAM, paths, { stdio: "pipe", timeout: LONGEST_START });
}
