import type { FileList } from "./file-list.svelte";

/** What the user can do with files. */
export interface FileActions {
  /** Lets the user choose files. */
  readonly chooseFiles: () => void;
  /** Reads the files with these numbers from the disk and checks them once more. */
  readonly checkAgain: (numbers: readonly number[]) => void;
  /** Draws a page of the file with this number. There is no picture when that didn't work. */
  readonly drawPage: (number: number, page: number) => Promise<Blob | undefined>;
  /** Takes the files with these numbers off the list. */
  readonly remove: (numbers: readonly number[]) => void;
}

/** What the window shows and can do. */
export interface WindowState {
  /** The files the user added. */
  readonly fileList: FileList;
  /** Whether files are held over the window. */
  readonly isDropTarget: boolean;
  /** What the user can do with the files. */
  readonly actions: FileActions;
  /** Opens the log file and says whether that worked. */
  readonly openLog: () => Promise<boolean>;
}
