import type { MenuGroup } from "../../components/menu";
import { m } from "../../paraglide/messages";
import type { FileList } from "../../state/file-list.svelte";
import type { FileActions } from "../../state/window-state";
import { resultText } from "./result-text";

/** What the user clicked with the right button. */
export interface MenuTarget {
  /** Whether it belongs to the selected file. */
  readonly isFile: boolean;
  /** The text that is selected there, or an empty text. */
  readonly text: string;
}

/**
 * Returns what can be done with what was clicked.
 *
 * @param target - What was clicked.
 * @param fileList - All files.
 * @param actions - What the user can do with files.
 * @returns The groups of the menu. There is none when nothing can be done.
 */
export function fileMenu(
  { isFile, text }: MenuTarget,
  { files, selected }: Pick<FileList, "files" | "selected">,
  actions: FileActions,
): MenuGroup[] {
  const all = files.map((file) => file.number);
  const groups: MenuGroup[] = [
    text ? [{ text: m.copy(), action: () => void navigator.clipboard.writeText(text) }] : [],
    isFile && selected
      ? [
          ...(selected.outcome
            ? [{ text: m.copyResult(), action: () => void navigator.clipboard.writeText(resultText(selected)) }]
            : []),
          {
            text: m.checkAgain(),
            action: () => {
              actions.checkAgain([selected.number]);
            },
          },
          {
            text: m.removeFile(),
            key: m.keyDelete(),
            action: () => {
              actions.remove([selected.number]);
            },
          },
        ]
      : [],
    all.length > 0
      ? [
          {
            text: m.checkAllAgain(),
            key: "F5",
            action: () => {
              actions.checkAgain(all);
            },
          },
          {
            text: m.removeAllFiles(),
            action: () => {
              actions.remove(all);
            },
          },
        ]
      : [],
  ];
  return groups.filter((group) => group.length > 0);
}
