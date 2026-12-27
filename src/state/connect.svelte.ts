import type { Backend } from "../backend/backend";
import { FileList } from "./file-list.svelte";
import type { WindowState } from "./window-state";

/**
 * Connects the window to the Rust part. What the window shows changes by itself from now on.
 *
 * @param backend - The Rust part.
 * @returns A promise of what the window needs.
 */
export async function connect(backend: Backend): Promise<WindowState> {
  const props = $state({
    fileList: new FileList(),
    isDropTarget: false,
    chooseFiles: () => {
      void backend.chooseFiles();
    },
    openLog: () => backend.openLog(),
  });
  await backend.onFilesAdded((files) => {
    props.fileList.add(files);
  });
  await backend.onFileChecked(({ number, outcome }) => {
    props.fileList.finish(number, outcome);
  });
  await backend.onFilesOverWindow((isOver) => {
    props.isDropTarget = isOver;
  });
  return props;
}
