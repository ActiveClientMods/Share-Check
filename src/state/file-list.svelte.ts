import type { AddedFile } from "../backend/generated/AddedFile";
import type { Outcome } from "../backend/generated/Outcome";

/** A file in the list. */
export interface ListedFile extends AddedFile {
  /** How its check ended, or `undefined` while it runs. */
  readonly outcome?: Outcome;
}

/** The files the user added, oldest first. */
export class FileList {
  #files = $state.raw<readonly ListedFile[]>([]);

  /**
   * The files, oldest first.
   *
   * @returns The files.
   */
  get files(): readonly ListedFile[] {
    return this.#files;
  }

  /**
   * Adds files at the end. Their checks still run.
   *
   * @param files - The files.
   */
  add(files: readonly AddedFile[]): void {
    this.#files = [...this.#files, ...files];
  }

  /**
   * Notes how the check of a file ended.
   *
   * @param number - The number of the file.
   * @param outcome - How its check ended.
   */
  finish(number: number, outcome: Outcome): void {
    this.#files = this.#files.map((file) => (file.number === number ? { ...file, outcome } : file));
  }
}
