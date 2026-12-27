import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Backend, Unsubscribe } from "./backend";
import type { AddedFile } from "./generated/AddedFile";
import type { FileChecked } from "./generated/FileChecked";
import type { WindowEntry } from "./generated/WindowEntry";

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
   * Calls a function each time files are held over the window or no longer are.
   *
   * @param listener - Gets whether files are over the window.
   * @returns A promise of the function that ends the subscription.
   */
  onFilesOverWindow(listener: (isOver: boolean) => void): Promise<Unsubscribe> {
    return listen<boolean>("files-over-window", ({ payload }) => {
      listener(payload);
    });
  }

  /**
   * Opens the dialog of Windows to choose files.
   *
   * @returns A promise that is done when the dialog opens.
   */
  chooseFiles(): Promise<void> {
    return invoke("choose_files");
  }

  /**
   * Reads files from the disk and checks them once more.
   *
   * @param numbers - The numbers of the files.
   * @returns A promise that is done when the checks are started.
   */
  checkAgain(numbers: readonly number[]): Promise<void> {
    return invoke("check_again", { numbers });
  }

  /**
   * Sets whether checks from now on search logs for data about people.
   *
   * @param isOn - Whether to search.
   * @returns A promise that is done when the Rust part knows.
   */
  searchPersonalData(isOn: boolean): Promise<void> {
    return invoke("search_personal_data", { isOn });
  }

  /**
   * Draws a page of a file as viewers show it.
   *
   * @param number - The number of the file.
   * @param page - The number of the page, starting at 1.
   * @returns A promise of the picture, or of nothing when it could not be drawn or was stopped.
   */
  async drawPage(number: number, page: number): Promise<Blob | undefined> {
    const picture = await invoke<ArrayBuffer>("draw_page", { number, page });
    return picture.byteLength > 0 ? new Blob([picture], { type: "image/png" }) : undefined;
  }

  /**
   * Gets a secret that was found in a file.
   *
   * @param number - The number of the file.
   * @param secret - The number of the secret, as its finding has it.
   * @returns A promise of the secret, or of nothing when it is not known any more.
   */
  async revealSecret(number: number, secret: number): Promise<string | undefined> {
    return (await invoke<string | null>("reveal_secret", { number, secret })) ?? undefined;
  }

  /**
   * Forgets files and stops their checks.
   *
   * @param numbers - The numbers of the files.
   * @returns A promise that is done when they are forgotten.
   */
  removeFiles(numbers: readonly number[]): Promise<void> {
    return invoke("remove_files", { numbers });
  }

  /**
   * Says that the window listens now.
   *
   * @returns A promise that is done when the Rust part knows.
   */
  windowReady(): Promise<void> {
    return invoke("window_ready");
  }

  /**
   * Writes an entry to the log file.
   *
   * @param entry - The entry.
   * @returns A promise that is done when it is written.
   */
  writeLog(entry: WindowEntry): Promise<void> {
    return invoke("write_log", { entry });
  }

  /**
   * Opens the log file in the program that Windows uses for it.
   *
   * @returns A promise of whether that worked.
   */
  openLog(): Promise<boolean> {
    return invoke("open_log");
  }
}
