import type { AddedFile } from "../backend/generated/AddedFile";
import type { Outcome } from "../backend/generated/Outcome";

/** A file in the list. */
export interface ListedFile extends AddedFile {
  /** How its check ended, or `undefined` while it runs. */
  readonly outcome?: Outcome;
}

/**
 * How long after others a file still belongs to them, in milliseconds. Explorer hands over the files
 * of one selection one by one.
 */
const LONGEST_GAP = 2000;

/** The files the user added, oldest first, and which of them is shown. */
export class FileList {
  #files = $state.raw<readonly ListedFile[]>([]);
  #selected = $state<number>();
  #lastAdded = Number.NEGATIVE_INFINITY;

  /**
   * The files, oldest first.
   *
   * @returns The files.
   */
  get files(): readonly ListedFile[] {
    return this.#files;
  }

  /**
   * The file that is shown.
   *
   * @returns The file, or `undefined` when the list is empty.
   */
  get selected(): ListedFile | undefined {
    return this.#files.find((file) => file.number === this.#selected);
  }

  /**
   * Adds files at the end and shows the first of them. Their checks still run. When files came just
   * before, they belong together, and what is shown stays.
   *
   * @param files - The files.
   * @param now - The time in milliseconds.
   */
  add(files: readonly AddedFile[], now = performance.now()): void {
    const isNewBatch = now - this.#lastAdded > LONGEST_GAP;
    this.#lastAdded = now;
    this.#files = [...this.#files, ...files];
    if (isNewBatch || !this.selected) this.#selected = files[0]?.number ?? this.#selected;
  }

  /**
   * Shows a file.
   *
   * @param number - The number of the file.
   */
  select(number: number): void {
    this.#selected = number;
  }

  /**
   * Notes that files are checked once more. Their old outcome no longer counts.
   *
   * @param numbers - The numbers of the files.
   */
  restart(numbers: readonly number[]): void {
    this.#files = this.#files.map(({ number, name, ...rest }) =>
      numbers.includes(number) ? { number, name } : { number, name, ...rest },
    );
  }

  /**
   * Takes files off the list. When the shown one is among them, the next one that stays is shown, or
   * the last one.
   *
   * @param numbers - The numbers of the files.
   */
  remove(numbers: readonly number[]): void {
    const isKept = ({ number }: ListedFile): boolean => !numbers.includes(number);
    const shown = this.#files.findIndex((file) => file.number === this.#selected);
    const next = this.#files.slice(shown).find(isKept) ?? this.#files.findLast(isKept);
    this.#selected = next?.number;
    this.#files = this.#files.filter(isKept);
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
