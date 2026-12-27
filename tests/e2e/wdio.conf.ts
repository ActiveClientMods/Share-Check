/**
 * Runs the end-to-end tests against the real app, which `bun run build:e2e` builds with the test
 * driver inside.
 *
 * @packageDocumentation
 */
import { mkdirSync } from "node:fs";
import { resolve } from "node:path";
import { browser } from "@wdio/globals";
import { OUTPUT, PROGRAM } from "./support/paths";
import { writeBuiltFiles } from "./support/test-files";

mkdirSync(OUTPUT, { recursive: true });

/** The settings of the test runner. */
export const config: WebdriverIO.Config = {
  runner: "local",
  specs: ["./specs/**/*.e2e.ts"],
  // The tests move the real mouse, so only one app runs at a time
  maxInstances: 1,
  capabilities: [{ browserName: "tauri", "tauri:options": { application: PROGRAM } } as WebdriverIO.Capabilities],
  services: [["@wdio/tauri-service", { driverProvider: "embedded" }]],
  framework: "mocha",
  mochaOpts: { ui: "bdd", timeout: 60_000 },
  reporters: ["spec"],
  logLevel: "warn",
  outputDir: resolve(OUTPUT, "logs"),

  onPrepare: writeBuiltFiles,

  // Without a chosen window, the service asks a plugin the app doesn't have which one is in front,
  // and waits five seconds for it before each lookup of an element
  before: async () => {
    await browser.switchToWindow("main");
    // All test files share one app. Only the window shows them, so loading it again empties the list
    await browser.refresh();
  },

  // Keeps a screenshot of the window when a test fails
  afterTest: async (test, _context, { passed }) => {
    if (!passed) await browser.saveScreenshot(resolve(OUTPUT, `${test.title.replaceAll(/\W+/g, "-")}.png`));
  },
};
