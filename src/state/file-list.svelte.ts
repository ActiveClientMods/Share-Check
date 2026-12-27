import type { AddedFile } from "../backend/generated/AddedFile";

/** The files the user added, oldest first. */
export class FileList {
  #files = $state.raw<readonly AddedFile[]>([]);

  /**
   * The files, oldest first.
   *
   * @returns The files.
   */
  get files(): readonly AddedFile[] {
    return this.#files;
  }

  /**
   * Adds files at the end.
   *
   * @param files - The files.
   */
  add(files: readonly AddedFile[]): void {
    this.#files = [...this.#files, ...files];
  }
}
