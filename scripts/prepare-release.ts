/**
 * Prepares a release: sets the version in `Cargo.toml` and starts the notes in
 * `docs/releases/<version>.md` with the pull requests that were merged since the last release.
 *
 * @remarks
 * It only writes these files and `Cargo.lock`. Merging them into `main` makes GitHub build and publish the
 * release, see `docs/releases.md`. Notes that exist are kept. Run it on an up-to-date `main` with
 * `bun run release 1.1.0`.
 *
 * @packageDocumentation
 */
import { existsSync, mkdirSync } from "node:fs";
import { run } from "./run";

const REPOSITORY = "https://github.com/ActiveClientMods/Share-Check";
const NOTES_DIR = "docs/releases";
/** The file that holds the version of the app and all its crates. */
const MANIFEST = "Cargo.toml";
/** The line with the version. Those of the libraries are inside braces. */
const VERSION_LINE = /^version = "(\d+\.\d+\.\d+)"$/m;
/** The first line of a merge commit, with the number of its pull request. */
const MERGE = /^Merge pull request #(\d+) /;

/**
 * Runs git.
 *
 * @param args - Its arguments.
 * @returns The lines it prints.
 * @throws When git fails.
 */
function git(...args: string[]): string[] {
  return run("git", ...args)
    .split("\n")
    .filter(Boolean);
}

/**
 * Lists merged pull requests, oldest first.
 *
 * @param range - The commits to look at, as git names them.
 * @returns The list in Markdown.
 */
function changesIn(range: string): string {
  return git("rev-list", "--first-parent", "--merges", "--reverse", range)
    .map((merge) => {
      const [subject = "", title = subject] = git("show", "--no-patch", "--format=%s%n%b", merge);
      const number = MERGE.exec(subject)?.[1];
      return `- ${title}${number ? ` (#${number})` : ""}`;
    })
    .join("\n");
}

/**
 * Writes the notes to fill in.
 *
 * @param version - The new version.
 * @param previous - The tag of the last release, if there is one.
 * @returns The notes in Markdown.
 */
function notes(version: string, previous: string | undefined): string {
  const changes = previous
    ? `## All changes since ${previous.slice(1)}

${changesIn(`${previous}..HEAD`)}

**Full diff:** ${REPOSITORY}/compare/${previous}...v${version}`
    : `## All changes\n\n${changesIn("HEAD")}`;
  return `TODO: one or two sentences about this version.

## New

- TODO

## Fixes

- TODO

## Install

Download \`ShareCheck-${version}-setup.exe\` and open it. The app isn't signed, so Windows can warn about it. [Install Share Check](${REPOSITORY}/blob/main/docs/install.md) says what to do then, and how to check that the file comes from this repository.

${changes}
`;
}

const version = process.argv[2] ?? "";
const manifest = await Bun.file(MANIFEST).text();
const current = VERSION_LINE.exec(manifest)?.[1];
if (!current) throw new Error(`${MANIFEST} has no version.`);
if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error("Name the new version, such as: bun run release 1.1.0");
if (Bun.semver.order(version, current) <= 0) throw new Error(`${version} is not newer than ${current}.`);

const notesFile = `${NOTES_DIR}/${version}.md`;
if (!existsSync(notesFile)) {
  mkdirSync(NOTES_DIR, { recursive: true });
  await Bun.write(notesFile, notes(version, git("tag", "--list", "v*", "--sort=-version:refname")[0]));
}
await Bun.write(MANIFEST, manifest.replace(VERSION_LINE, `version = "${version}"`));
// Cargo.lock has the version of each crate too
run("cargo", "update", "--workspace", "--offline");
console.log(
  `Set the version to ${version}. Fill in ${notesFile}, then open a pull request named "Release ${version}".`,
);
