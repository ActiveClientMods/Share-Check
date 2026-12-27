import { describe, expect, test } from "bun:test";
import type { Backend } from "../../../src/backend/backend";
import type { AddedFile } from "../../../src/backend/generated/AddedFile";
import type { FileChecked } from "../../../src/backend/generated/FileChecked";
import { connect } from "../../../src/state/connect.svelte";
import { Language } from "../../../src/state/language.svelte";
import { PersonalDataSearch } from "../../../src/state/personal-data-search.svelte";
import { logReport, reportOf } from "../support/files";

/** Gets what the Rust part sends. */
type Listener<T> = (value: T) => void;

/** Stands in for the Rust part and lets the test send its events. */
class FakeBackend implements Backend {
  /** Listens for added files. */
  add?: Listener<readonly AddedFile[]>;
  /** Listens for ended checks. */
  finish?: Listener<FileChecked>;
  /** Listens for files over the window. */
  hover?: Listener<boolean>;
  /** What was asked about files, oldest first. */
  readonly calls: unknown[] = [];

  /**
   * Keeps the listener for added files.
   *
   * @param listener - The listener.
   * @returns A promise of a function that does nothing.
   */
  onFilesAdded(listener: Listener<readonly AddedFile[]>): Promise<() => void> {
    this.add = listener;
    return Promise.resolve(() => undefined);
  }

  /**
   * Keeps the listener for ended checks.
   *
   * @param listener - The listener.
   * @returns A promise of a function that does nothing.
   */
  onFileChecked(listener: Listener<FileChecked>): Promise<() => void> {
    this.finish = listener;
    return Promise.resolve(() => undefined);
  }

  /**
   * Keeps the listener for files over the window.
   *
   * @param listener - The listener.
   * @returns A promise of a function that does nothing.
   */
  onFilesOverWindow(listener: Listener<boolean>): Promise<() => void> {
    this.hover = listener;
    return Promise.resolve(() => undefined);
  }

  /**
   * Does nothing.
   *
   * @returns A promise that is done.
   */
  chooseFiles(): Promise<void> {
    return Promise.resolve();
  }

  /**
   * Notes the call.
   *
   * @param numbers - The numbers of the files.
   * @returns A promise that is done.
   */
  checkAgain(numbers: readonly number[]): Promise<void> {
    this.calls.push(["check again", ...numbers]);
    return Promise.resolve();
  }

  /**
   * Notes the call.
   *
   * @param isOn - Whether to search.
   * @returns A promise that is done.
   */
  searchPersonalData(isOn: boolean): Promise<void> {
    this.calls.push(["search personal data", isOn]);
    return Promise.resolve();
  }

  /**
   * Draws nothing.
   *
   * @returns A promise of no picture.
   */
  drawPage(): Promise<undefined> {
    return Promise.resolve(undefined);
  }

  /**
   * Returns an invented secret that has both numbers.
   *
   * @param number - The number of the file.
   * @param secret - The number of the secret.
   * @returns A promise of the secret.
   */
  revealSecret(number: number, secret: number): Promise<string> {
    return Promise.resolve(`secret ${secret} of file ${number}`);
  }

  /**
   * Notes the call.
   *
   * @param numbers - The numbers of the files.
   * @returns A promise that is done.
   */
  removeFiles(numbers: readonly number[]): Promise<void> {
    this.calls.push(["remove", ...numbers]);
    return Promise.resolve();
  }

  /**
   * Does nothing.
   *
   * @returns A promise that is done.
   */
  windowReady(): Promise<void> {
    return Promise.resolve();
  }

  /**
   * Does nothing.
   *
   * @returns A promise that is done.
   */
  writeLog(): Promise<void> {
    return Promise.resolve();
  }

  /**
   * Opens nothing.
   *
   * @returns A promise of success.
   */
  openLog(): Promise<boolean> {
    return Promise.resolve(true);
  }
}

describe("Given a window that is connected to the Rust part", () => {
  describe("When a file is held over it, dropped and checked", () => {
    test("Then the window follows each step", async () => {
      const backend = new FakeBackend();
      const props = await connect(backend, new Language(localStorage), new PersonalDataSearch(localStorage));

      backend.hover?.(true);
      expect(props.isDropTarget).toBe(true);

      backend.hover?.(false);
      backend.add?.([{ number: 7, name: "offer.pdf" }]);
      expect(props.isDropTarget).toBe(false);
      expect(props.fileList.selected).toEqual({ number: 7, name: "offer.pdf" });

      backend.finish?.({ number: 7, outcome: reportOf() });
      expect(props.fileList.selected?.outcome).toEqual(reportOf());
    });
  });

  describe("When a secret is shown, two checked files are checked again and one of them is removed", () => {
    test("Then the Rust part hears of it, and the list forgets the old outcome and the file", async () => {
      const backend = new FakeBackend();
      const { actions, fileList } = await connect(
        backend,
        new Language(localStorage),
        new PersonalDataSearch(localStorage),
      );
      backend.add?.([
        { number: 3, name: "a.pdf" },
        { number: 4, name: "b.pdf" },
      ]);
      backend.finish?.({ number: 3, outcome: reportOf() });
      backend.finish?.({ number: 4, outcome: reportOf() });

      expect(await actions.revealSecret(3, 1)).toBe("secret 1 of file 3");
      actions.checkAgain([3, 4]);
      actions.remove([3]);

      expect(backend.calls).toEqual([
        ["search personal data", false],
        ["check again", 3, 4],
        ["remove", 3],
      ]);
      expect(fileList.files).toEqual([{ number: 4, name: "b.pdf" }]);
    });
  });

  describe("When the search for personal data is switched on", () => {
    test("Then only files that can hold such data are checked again, and it is on the next time too", async () => {
      const backend = new FakeBackend();
      const props = await connect(backend, new Language(localStorage), new PersonalDataSearch(localStorage));
      backend.add?.([
        { number: 1, name: "server.log" },
        { number: 2, name: "offer.pdf" },
        { number: 3, name: "large.log" },
      ]);
      backend.finish?.({ number: 1, outcome: logReport() });
      backend.finish?.({ number: 2, outcome: reportOf() });

      props.searchPersonalData(true);
      await Promise.resolve();

      expect(backend.calls).toEqual([
        ["search personal data", false],
        ["search personal data", true],
        ["check again", 1, 3],
      ]);
      expect(props.personalDataSearch.isOn).toBe(true);
      expect(new PersonalDataSearch(localStorage).isOn).toBe(true);

      props.searchPersonalData(false);
      expect(new PersonalDataSearch(localStorage).isOn).toBe(false);
    });
  });
});
