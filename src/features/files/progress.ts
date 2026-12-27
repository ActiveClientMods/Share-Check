import { m } from "../../paraglide/messages";
import type { ListedFile } from "../../state/file-list.svelte";

/**
 * Says how far all checks are. It only changes at the start and at the end, so a screen reader
 * doesn't read a sentence for each file.
 *
 * @param files - All files.
 * @returns A short text, such as `Checking 5 files` or `5 files, 2 with findings`.
 */
export function describeProgress(files: readonly ListedFile[]): string {
  const count = files.length;
  if (files.some((file) => !file.outcome)) return m.progressRunning({ count });
  const found = files.filter(({ outcome }) => outcome?.status === "report" && outcome.report.findings.length > 0);
  return m.progressDone({ files: m.countFiles({ count }), found: found.length });
}
