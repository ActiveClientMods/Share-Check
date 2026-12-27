import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { OUTPUT } from "./paths";

/**
 * Writes a text file for a test, over the one of an earlier run.
 *
 * @param name - The name of the file.
 * @param text - What it holds.
 * @returns Its full path.
 */
export function writeTestFile(name: string, text: string): string {
  const folder = resolve(OUTPUT, "files");
  mkdirSync(folder, { recursive: true });
  const path = resolve(folder, name);
  writeFileSync(path, text);
  return path;
}
