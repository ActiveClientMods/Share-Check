/**
 * Sends the log entries of the window to the log file.
 *
 * @packageDocumentation
 */
import { configure, getLogger, type LogRecord } from "@logtape/logtape";
import type { Backend } from "../backend/backend";
import type { WindowEntry } from "../backend/generated/WindowEntry";
import { describeError } from "./describe-error";

/** The first part of the category of every entry. */
const ROOT = "window";

/**
 * Turns a record of LogTape into an entry of the log file.
 *
 * @param record - The record.
 * @returns The entry.
 */
function toEntry({ level, category, message }: LogRecord): WindowEntry {
  const text = message.map((part) => (typeof part === "string" ? part : JSON.stringify(part))).join("");
  return { level, category: category.join("."), message: text };
}

/**
 * Starts to send all entries from the level `info` on to the log file.
 *
 * @param backend - Writes the log file.
 * @returns A promise that is done when entries can be written.
 */
export async function startLogging(backend: Pick<Backend, "writeLog">): Promise<void> {
  await configure({
    // Tests start it more than once
    reset: true,
    sinks: {
      file: (record) => {
        // The log is what failed here, so only the console is left
        backend.writeLog(toEntry(record)).catch((error: unknown) => {
          console.error("Could not write to the log", error);
        });
      },
    },
    loggers: [
      { category: ROOT, lowestLevel: "info", sinks: ["file"] },
      { category: ["logtape", "meta"], lowestLevel: "warning", sinks: ["file"] },
    ],
  });
}

/**
 * Logs errors that nothing in the window handles.
 *
 * @param target - The window.
 */
export function logUncaughtErrors(target: Pick<Window, "addEventListener">): void {
  const logger = getLogger([ROOT, "errors"]);
  target.addEventListener("error", ({ error }) => {
    logger.error("Uncaught error: {error}", { error: describeError(error) });
  });
  target.addEventListener("unhandledrejection", ({ reason }) => {
    logger.error("Unhandled rejection: {error}", { error: describeError(reason) });
  });
}
