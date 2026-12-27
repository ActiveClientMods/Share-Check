import type { FailureKind } from "../../backend/generated/FailureKind";
import { m } from "../../paraglide/messages";

/** Says what happened when a file could not be checked, and what to do. */
export const FAILURES: Readonly<Record<FailureKind, () => string>> = {
  notFound: m.failureNotFound,
  noAccess: m.failureNoAccess,
  inUse: m.failureInUse,
  unreadable: m.failureUnreadable,
  folder: m.failureFolder,
  tooLarge: m.failureTooLarge,
  unpacksTooLarge: m.failureUnpacksTooLarge,
  unsupported: m.failureUnsupported,
  encrypted: m.failureEncrypted,
  damaged: m.failureDamaged,
  timedOut: m.failureTimedOut,
  stopped: m.failureStopped,
  internal: m.failureInternal,
};
