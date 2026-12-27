/**
 * Collects the licences of all libraries in the app in `target/licenses.txt`. The installer puts the file
 * next to the app, as most licences ask for that. `bun run build` runs this first.
 *
 * @packageDocumentation
 */
import { mkdirSync, readdirSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import packageJson from "../package.json";
import { run } from "./run";

const OUTPUT = "target/licenses.txt";
/** The kind of Windows the app is built for. Libraries for other systems are left out. */
const PLATFORM = "x86_64-pc-windows-msvc";
/** Packages that leave a part of themselves in the window, although they are only needed for the build. */
const COMPILED_IN = ["svelte", "@inlang/paraglide-js"];
/** The names of files with a licence. */
const LICENSE_FILE = /^(licen[cs]e|copying|notice|copyright|unlicense)|_licen[cs]e/i;

/** A library that is part of the app. */
interface Library {
  /** Its name and version. */
  readonly name: string;
  /** The short names of its licences, if it has them. */
  readonly license?: string | null;
  /** Where its source code is, if it says so. */
  readonly source?: string | null;
  /** The folder it was unpacked to. */
  readonly folder: string;
}

/** What cargo knows about the app and its libraries. */
interface CargoMetadata {
  /** The app and all libraries. */
  readonly packages: readonly {
    readonly id: string;
    readonly name: string;
    readonly version: string;
    readonly license: string | null;
    readonly repository: string | null;
    /** Where it comes from. The crates of this project have none. */
    readonly source: string | null;
    readonly manifest_path: string;
  }[];
  /** Which library uses which others. */
  readonly resolve: {
    readonly nodes: readonly {
      readonly id: string;
      /** The used libraries. Those that are only needed for tests or the build have a `kind`. */
      readonly deps: readonly {
        readonly pkg: string;
        readonly dep_kinds: readonly { readonly kind: string | null }[];
      }[];
    }[];
  };
}

/**
 * Follows links between things until all are known.
 *
 * @param start - Where to start.
 * @param next - Returns what one of them leads to.
 * @returns All that can be reached, also the start.
 */
function reach(start: readonly string[], next: (item: string) => readonly string[]): Set<string> {
  const known = new Set(start);
  // A set also visits what is added on the way
  for (const item of known) for (const other of next(item)) known.add(other);
  return known;
}

/**
 * Lists the Rust libraries in the app.
 *
 * @returns The libraries.
 * @throws When cargo fails.
 */
function rustLibraries(): Library[] {
  const output = run("cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", PLATFORM);
  const { packages, resolve } = JSON.parse(output) as CargoMetadata;
  const nodes = new Map(resolve.nodes.map((node) => [node.id, node.deps]));
  const app = packages.filter(({ name }) => name === "share-check").map(({ id }) => id);
  const used = reach(app, (id) =>
    (nodes.get(id) ?? []).filter((dep) => dep.dep_kinds.some(({ kind }) => kind === null)).map((dep) => dep.pkg),
  );
  return packages
    .filter(({ id, source }) => used.has(id) && source !== null)
    .map(({ name, version, license, repository, manifest_path }) => ({
      name: `${name} ${version}`,
      license,
      source: repository,
      folder: dirname(manifest_path),
    }));
}

/**
 * Lists the packages in the window.
 *
 * @returns The packages.
 */
function windowLibraries(): Promise<Library[]> {
  const names = [...Object.keys(packageJson.dependencies), ...COMPILED_IN];
  return Promise.all(
    names.map(async (name) => {
      const folder = join("node_modules", name);
      const { version, license } = (await Bun.file(join(folder, "package.json")).json()) as Record<string, string>;
      return {
        name: `${name} ${version ?? ""}`,
        license,
        source: `https://www.npmjs.com/package/${name}`,
        folder,
      };
    }),
  );
}

/**
 * Finds the licences of a library, also those of fonts and other data in its folders.
 *
 * @param library - The library.
 * @returns The texts of the licences.
 */
async function licenseTexts({ folder }: Library): Promise<string[]> {
  const files = readdirSync(folder, { recursive: true, encoding: "utf8" })
    .filter((file) => LICENSE_FILE.test(basename(file)) && !/node_modules|\.(rs|js|ts)$/.test(file))
    .sort();
  const texts = await Promise.all(files.map((file) => readText(join(folder, file))));
  return texts.filter((text) => text.length > 0);
}

/**
 * Reads a text file. Some libraries have folders that are named like a licence.
 *
 * @param path - The path of the file.
 * @returns Its text with the line ends of Windows removed, or nothing for a folder.
 */
async function readText(path: string): Promise<string> {
  const file = Bun.file(path);
  return (await file.exists()) ? (await file.text()).replaceAll("\r\n", "\n").trim() : "";
}

const libraries = [...rustLibraries(), ...(await windowLibraries())].sort((a, b) => a.name.localeCompare(b.name));
/** The libraries that have each text. Many share the same one. */
const users = new Map<string, string[]>();
for (const library of libraries) {
  for (const text of await licenseTexts(library)) users.set(text, [...(users.get(text) ?? []), library.name]);
}

const list = libraries.map(
  ({ name, license, source }) => `${name}: ${license ?? "see below"}, ${source ?? "no address"}`,
);
const texts = Array.from(users, ([text, names]) => `${"=".repeat(80)}\n${names.join(", ")}\n\n${text}`);
const intro = `Share Check contains these libraries. Their licences follow below the list. Where several are joined with OR, any
of them can be chosen. The source code of each library is at its address.`;
mkdirSync(dirname(OUTPUT), { recursive: true });
await Bun.write(OUTPUT, [intro, list.join("\n"), ...texts].join("\n\n") + "\n");
console.log(`Wrote ${users.size} licences of ${libraries.length} libraries to ${OUTPUT}`);
