/**
 * What the window can ask of the Rust part and hear from it. All calls go through here, so tests
 * can replace the Rust part.
 *
 * @packageDocumentation
 */
import type { AddedFile } from "./generated/AddedFile";
import type { FileChecked } from "./generated/FileChecked";
import type { WindowEntry } from "./generated/WindowEntry";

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

  /**
   * Calls a function each time the check of a file ended.
   *
   * @param listener - Gets the number of the file and how its check ended.
   * @returns A promise of the function that ends the subscription.
   */
  onFileChecked(listener: (file: FileChecked) => void): Promise<Unsubscribe>;

  /**
   * Calls a function each time files are held over the window or no longer are.
   *
   * @param listener - Gets whether files are over the window.
   * @returns A promise of the function that ends the subscription.
   */
  onFilesOverWindow(listener: (isOver: boolean) => void): Promise<Unsubscribe>;

  /**
   * Opens the dialog of Windows to choose files. They come like all others, see `onFilesAdded`.
   *
   * @returns A promise that is done when the dialog opens.
   */
  chooseFiles(): Promise<void>;

  /**
   * Reads files from the disk and checks them once more. The results come like all others, see
   * `onFileChecked`.
   *
   * @param numbers - The numbers of the files.
   * @returns A promise that is done when the checks are started.
   */
  checkAgain(numbers: readonly number[]): Promise<void>;

  /**
   * Sets whether checks from now on search logs for email addresses, phone numbers and account numbers.
   *
   * @param isOn - Whether to search.
   * @returns A promise that is done when the Rust part knows.
   */
  searchPersonalData(isOn: boolean): Promise<void>;

  /**
   * Draws a page of a file as viewers show it, from what is on the disk now. A call stops an earlier
   * one that still runs.
   *
   * @param number - The number of the file.
   * @param page - The number of the page, starting at 1.
   * @returns A promise of the picture, or of nothing when it could not be drawn or was stopped.
   */
  drawPage(number: number, page: number): Promise<Blob | undefined>;

  /**
   * Gets a secret that was found in a file. A report only has it masked.
   *
   * @param number - The number of the file.
   * @param secret - The number of the secret, as its finding has it.
   * @returns A promise of the secret, or of nothing when the file was checked again or removed meanwhile.
   */
  revealSecret(number: number, secret: number): Promise<string | undefined>;

  /**
   * Forgets files and stops their checks. The files on the disk stay as they are.
   *
   * @param numbers - The numbers of the files.
   * @returns A promise that is done when they are forgotten.
   */
  removeFiles(numbers: readonly number[]): Promise<void>;

  /**
   * Says that the window listens now. Only then the Rust part sends files, also those from before.
   *
   * @returns A promise that is done when the Rust part knows.
   */
  windowReady(): Promise<void>;

  /**
   * Writes an entry to the log file. It must not hold anything from a checked file.
   *
   * @param entry - The entry.
   * @returns A promise that is done when it is written.
   */
  writeLog(entry: WindowEntry): Promise<void>;

  /**
   * Opens the log file in the program that Windows uses for it.
   *
   * @returns A promise of whether that worked.
   */
  openLog(): Promise<boolean>;
}
