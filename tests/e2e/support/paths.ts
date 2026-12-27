import { resolve } from "node:path";

/** The folder of the repository. */
const ROOT = resolve(import.meta.dirname, "../../..");

/** The app that `bun run build:e2e` builds. */
export const PROGRAM = resolve(ROOT, "target/debug/share-check.exe");

/** Where the tests write files, screenshots and logs. Git ignores it. */
export const OUTPUT = resolve(ROOT, "tests/out");
