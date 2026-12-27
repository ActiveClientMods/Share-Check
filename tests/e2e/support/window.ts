import { $ } from "@wdio/globals";

/**
 * Finds the row of a file in the list.
 *
 * @param name - The name of the file.
 * @returns The button that shows the file.
 */
export function fileRow(name: string): ReturnType<typeof $> {
  return $(`//nav//button[span="${name}"]`);
}

/** The first text that was found in the selected file. */
export const FIRST_FINDING = "article li q";
