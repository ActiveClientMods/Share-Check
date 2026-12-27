/** The longest output that is read, in bytes. What cargo knows about all libraries has several megabytes. */
const LONGEST_OUTPUT = 256 * 1024 * 1024;

/**
 * Runs a program and waits for its end.
 *
 * @param program - The program.
 * @param args - Its arguments.
 * @returns What it prints.
 * @throws When it fails.
 */
export function run(program: string, ...args: string[]): string {
  const { success, stdout, stderr } = Bun.spawnSync([program, ...args], { maxBuffer: LONGEST_OUTPUT });
  if (!success) throw new Error(`${program} ${args.join(" ")} failed: ${stderr.toString()}`);
  return stdout.toString();
}
