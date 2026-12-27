/** How the lines of a stack start that name a place in the code. */
const PLACE = /^\s+at /;

/**
 * Describes an error for the log by its name and where in the code it happened. Its message is
 * left out, as it can quote a file.
 *
 * @param error - What was thrown.
 * @returns For example `TypeError at finish (http://tauri.localhost/assets/index.js:12:5)`.
 */
export function describeError(error: unknown): string {
  if (!(error instanceof Error)) return typeof error;
  // Without its message, only the places are left of the stack
  const places = (error.stack ?? "")
    .replace(error.message, "")
    .split("\n")
    .filter((line) => PLACE.test(line));
  return [error.name, ...places.map((line) => line.trim())].join(" ");
}
