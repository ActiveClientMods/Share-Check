import { describe, expect, test } from "bun:test";
import type { Backend } from "../../../src/backend/backend";
import type { AddedFile } from "../../../src/backend/generated/AddedFile";
import type { FileChecked } from "../../../src/backend/generated/FileChecked";
import { connect } from "../../../src/state/connect.svelte";
import { reportOf } from "../support/files";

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
      const props = await connect(backend);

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
});
