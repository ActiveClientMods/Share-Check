import { execFileSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { OUTPUT } from "./paths";

/** Where the test files are. */
const FOLDER = resolve(OUTPUT, "files");

/** Writes the files that `crates/test-files` builds, over those of an earlier run. */
export function writeBuiltFiles(): void {
  execFileSync("cargo", ["run", "--quiet", "--locked", "--package", "test-files", "--", FOLDER], { stdio: "inherit" });
}

/**
 * Returns where a file from `crates/test-files` is.
 *
 * @param name - The name of the file.
 * @returns Its full path.
 */
export function builtFile(name: string): string {
  return resolve(FOLDER, name);
}

/**
 * Writes a text file for a test, over the one of an earlier run.
 *
 * @param name - The name of the file.
 * @param text - What it holds.
 * @returns Its full path.
 */
export function writeTestFile(name: string, text: string): string {
  const path = resolve(FOLDER, name);
  writeFileSync(path, text);
  return path;
}
