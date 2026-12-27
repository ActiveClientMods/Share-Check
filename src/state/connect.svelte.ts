import type { Backend } from "../backend/backend";
import { FileList, type ListedFile } from "./file-list.svelte";
import type { Language } from "./language.svelte";
import type { PersonalDataSearch } from "./personal-data-search.svelte";
import type { FileActions, WindowState } from "./window-state";

/**
 * Connects the window to the Rust part. What the window shows changes by itself from now on.
 *
 * @param backend - The Rust part.
 * @param language - The language of the texts.
 * @param personalDataSearch - Whether logs are searched for data about people.
 * @returns A promise of what the window needs.
 */
export async function connect(
  backend: Backend,
  language: Language,
  personalDataSearch: PersonalDataSearch,
): Promise<WindowState> {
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
    personalDataSearch,
    searchPersonalData: (isOn: boolean) => {
      personalDataSearch.choose(isOn);
      void backend.searchPersonalData(isOn).then(() => {
        const logs = fileList.files.filter(canHoldPersonalData).map((file) => file.number);
        if (logs.length > 0) actions.checkAgain(logs);
      });
    },
    openLog: () => backend.openLog(),
  });
  await backend.searchPersonalData(personalDataSearch.isOn);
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

/**
 * Says whether the search for data about people can change the outcome of a file.
 *
 * @param file - The file.
 * @returns Whether it is a log or another text, or its check still runs.
 */
function canHoldPersonalData({ outcome }: ListedFile): boolean {
  if (!outcome) return true;
  return "report" in outcome && ["text", "webRequests"].includes(outcome.report.fileKind);
}
