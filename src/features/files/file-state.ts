import type { Component } from "svelte";
import Ellipsis from "@lucide/svelte/icons/ellipsis";
import FileX from "@lucide/svelte/icons/file-x";
import Minus from "@lucide/svelte/icons/minus";
import type { ListedFile } from "../../state/file-list.svelte";
import { m } from "../../paraglide/messages";
import { SEVERITIES } from "../findings/severities";

/** How far a file is, for the list. */
export interface FileState {
  /** A few words, such as `2 findings`. */
  readonly text: string;
  /** The icon in front of them. */
  readonly icon: Component;
  /** The colour of both. */
  readonly tone: "muted" | "danger" | "warning" | "info";
}

/**
 * Says how far a file is.
 *
 * @param file - The file.
 * @returns Its state. Without findings it has no colour, as the app never says that a file is safe.
 */
export function fileState({ outcome }: ListedFile): FileState {
  if (!outcome) return { text: m.stateChecking(), icon: Ellipsis, tone: "muted" };
  if (outcome.status === "failure") return { text: m.stateNotChecked(), icon: FileX, tone: "warning" };
  const { findings } = outcome.report;
  // The first finding matters most
  const [first] = findings;
  if (!first) return { text: m.stateNothingFound(), icon: Minus, tone: "muted" };
  return { text: m.countFindings({ count: findings.length }), ...SEVERITIES[first.severity] };
}
