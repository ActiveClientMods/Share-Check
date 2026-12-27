import { $ } from "@wdio/globals";
import { realClick } from "./real-click";

/**
 * Finds the row of a file in the list.
 *
 * @param name - The name of the file.
 * @returns The button that shows the file.
 */
export function fileRow(name: string): ReturnType<typeof $> {
  return $(`//nav//button[span="${name}"]`);
}

/**
 * Opens the menu of a file with the right mouse button and chooses something.
 *
 * @param name - The name of the file.
 * @param item - The text of the item.
 */
export async function chooseInMenu(name: string, item: string): Promise<void> {
  await realClick(fileRow(name), { button: "right" });
  await $(`//button[@role="menuitem"][starts-with(normalize-space(), "${item}")]`).click();
}

/** The first text that was found in the selected file. */
export const FIRST_FINDING = "article li q";
