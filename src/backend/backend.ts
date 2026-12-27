/**
 * What the window can ask of the Rust part and hear from it. All calls go through here, so tests
 * can replace the Rust part.
 *
 * @packageDocumentation
 */
import type { AddedFile } from "./generated/AddedFile";

/** Ends a subscription. */
export type Unsubscribe = () => void;

/** The Rust part of the app, as the window sees it. */
export interface Backend {
  /**
   * Calls a function each time files are added, for example by dropping them on the window.
   *
   * @param listener - Gets the added files.
   * @returns A promise of the function that ends the subscription.
   */
  onFilesAdded(listener: (files: readonly AddedFile[]) => void): Promise<Unsubscribe>;
}
