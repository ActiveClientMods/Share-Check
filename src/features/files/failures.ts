import type { FailureKind } from "../../backend/generated/FailureKind";

/** What happened when a file could not be checked, and what to do. */
export const FAILURES: Readonly<Record<FailureKind, string>> = {
  unreadable: "Windows could not read this file. Check that it still exists and that you may open it.",
  unsupported: "Share Check can't check files of this kind.",
  encrypted: "This file needs a password. Remove the password and add the file again.",
  damaged: "This file is damaged, so nothing in it was checked. Ask for a new copy.",
  internal: "Share Check made a mistake with this file, so its check is not complete.",
};
