import { resolve } from "node:path";

/** The folder of the repository. */
const ROOT = resolve(import.meta.dirname, "../../..");

/** The app that `bun run build:e2e` builds. */
export const PROGRAM = resolve(ROOT, "target/debug/share-check.exe");

/** Where the tests write files, screenshots and logs. Git ignores it. */
export const OUTPUT = resolve(ROOT, "tests/out");

/** The folder where Windows keeps the data of the apps of this user. */
const APP_DATA = process.env["LOCALAPPDATA"] ?? "";

/** The log file of the app that the tests start. */
export const LOG = resolve(APP_DATA, "io.github.activeclientmods.sharecheck.e2e/logs/share-check.log");
