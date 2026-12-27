import type { Backend } from "../backend/backend";
import { FileList } from "./file-list.svelte";
import type { Language } from "./language.svelte";
import type { FileActions, WindowState } from "./window-state";

/**
 * Connects the window to the Rust part. What the window shows changes by itself from now on.
 *
 * @param backend - The Rust part.
 * @param language - The language of the texts.
 * @returns A promise of what the window needs.
 */
export async function connect(backend: Backend, language: Language): Promise<WindowState> {
  const fileList = new FileList();
  const actions: FileActions = {
    chooseFiles: () => {
      void backend.chooseFiles();
    },
    checkAgain: (numbers) => {
      fileList.restart(numbers);
      void backend.checkAgain(numbers);
    },
    drawPage: (number, page) => backend.drawPage(number, page),
    revealSecret: (number, secret) => backend.revealSecret(number, secret),
    remove: (numbers) => {
      fileList.remove(numbers);
      void backend.removeFiles(numbers);
    },
  };
  const props = $state({
    fileList,
    isDropTarget: false,
    actions,
    language,
    openLog: () => backend.openLog(),
  });
  await backend.onFilesAdded((files) => {
    fileList.add(files);
  });
  await backend.onFileChecked(({ number, outcome }) => {
    fileList.finish(number, outcome);
  });
  await backend.onFilesOverWindow((isOver) => {
    props.isDropTarget = isOver;
  });
  return props;
}
