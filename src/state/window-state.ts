import type { FileList } from "./file-list.svelte";
import type { Language } from "./language.svelte";
import type { PersonalDataSearch } from "./personal-data-search.svelte";

/** Gets the secret with this number in a file. There is none when the file was checked again meanwhile. */
export type RevealSecret = (secret: number) => Promise<string | undefined>;

/** What the user can do with files. */
export interface FileActions {
  /** Lets the user choose files. */
  readonly chooseFiles: () => void;
  /** Reads the files with these numbers from the disk and checks them once more. */
  readonly checkAgain: (numbers: readonly number[]) => void;
  /** Draws a page of the file with this number. There is no picture when that didn't work. */
  readonly drawPage: (number: number, page: number) => Promise<Blob | undefined>;
  /** Gets one secret of the file with this number. There is none when the file was checked again meanwhile. */
  readonly revealSecret: (number: number, secret: number) => Promise<string | undefined>;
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
  /** The language of the texts. */
  readonly language: Language;
  /** Whether logs are searched for data about people. */
  readonly personalDataSearch: PersonalDataSearch;
  /** Switches that search on or off and checks the logs in the list again. */
  readonly searchPersonalData: (isOn: boolean) => void;
  /** Opens the log file and says whether that worked. */
  readonly openLog: () => Promise<boolean>;
}
