import type { FailureKind } from "../../backend/generated/FailureKind";

/** What happened when a file could not be checked, and what to do. */
export const FAILURES: Readonly<Record<FailureKind, string>> = {
  notFound: "This file is no longer there. Check where it is and add it again.",
  noAccess: "You may not open this file. Ask its owner for access, or copy it to a folder of your own.",
  inUse: "Another program uses this file. Close it there and add the file again.",
  unreadable: "Windows could not read this file. Copy it to this computer and add the copy.",
  folder: "This is a folder. Open it and add the files in it.",
  tooLarge: "This file is larger than 500 MB, so it was not checked.",
  unsupported: "Share Check can't check files of this kind.",
  encrypted: "This file needs a password. Remove the password and add the file again.",
  damaged: "This file is damaged, so nothing in it was checked. Ask for a new copy.",
  timedOut: "The check took longer than a minute and was stopped, so this file is not checked.",
  stopped: "The check stopped before its end, so this file is not checked. It may be damaged or need too much memory.",
  internal: "Share Check made a mistake with this file, so its check is not complete.",
};
