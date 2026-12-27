import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Backend, Unsubscribe } from "./backend";
import type { AddedFile } from "./generated/AddedFile";
import type { FileChecked } from "./generated/FileChecked";

/** Talks to the Rust part through Tauri. */
export class TauriBackend implements Backend {
  /**
   * Calls a function each time files are added.
   *
   * @param listener - Gets the added files.
   * @returns A promise of the function that ends the subscription.
   */
  onFilesAdded(listener: (files: readonly AddedFile[]) => void): Promise<Unsubscribe> {
    return listen<AddedFile[]>("files-added", ({ payload }) => {
      listener(payload);
    });
  }

  /**
   * Calls a function each time the check of a file ended.
   *
   * @param listener - Gets the number of the file and how its check ended.
   * @returns A promise of the function that ends the subscription.
   */
  onFileChecked(listener: (file: FileChecked) => void): Promise<Unsubscribe> {
    return listen<FileChecked>("file-checked", ({ payload }) => {
      listener(payload);
    });
  }

  /**
   * Says that the window listens now.
   *
   * @returns A promise that is done when the Rust part knows.
   */
  windowReady(): Promise<void> {
    return invoke("window_ready");
  }
}
