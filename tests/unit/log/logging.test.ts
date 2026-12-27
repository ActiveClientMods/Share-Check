import { beforeEach, describe, expect, test } from "bun:test";
import { getLogger } from "@logtape/logtape";
import type { WindowEntry } from "../../../src/backend/generated/WindowEntry";
import { logUncaughtErrors, startLogging } from "../../../src/log/logging";

describe("Given a window that logs", () => {
  let entries: WindowEntry[];

  beforeEach(async () => {
    entries = [];
    await startLogging({
      writeLog: (entry) => {
        entries.push(entry);
        return Promise.resolve();
      },
    });
  });

  describe("When something is logged", () => {
    test("Then the log file gets it with its values", () => {
      getLogger(["window", "files"]).info("Shows {count} files", { count: 3 });

      expect(entries).toEqual([{ level: "info", category: "window.files", message: "Shows 3 files" }]);
    });
  });

  describe("When an error is not handled", () => {
    test("Then the log file gets it without its message", () => {
      const target = new EventTarget();
      logUncaughtErrors(target as Window);

      target.dispatchEvent(Object.assign(new Event("error"), { error: new RangeError("Erika Muster") }));
      target.dispatchEvent(Object.assign(new Event("unhandledrejection"), { reason: "Erika Muster" }));

      expect(entries.map(({ level }) => level)).toEqual(["error", "error"]);
      expect(entries[0]?.message).toContain("RangeError at ");
      expect(entries[1]?.message).toContain("Unhandled rejection");
      expect(JSON.stringify(entries)).not.toContain("Erika");
    });
  });
});
