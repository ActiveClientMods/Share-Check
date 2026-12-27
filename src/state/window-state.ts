import type { FileList } from "./file-list.svelte";

/** What the window shows and can do. */
export interface WindowState {
  /** The files the user added. */
  readonly fileList: FileList;
  /** Whether files are held over the window. */
  readonly isDropTarget: boolean;
  /** Lets the user choose files. */
  readonly chooseFiles: () => void;
  /** Opens the log file and says whether that worked. */
  readonly openLog: () => Promise<boolean>;
}
