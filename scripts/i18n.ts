/**
 * Compiles the texts in `messages` into typed functions in `src/paraglide`, with Paraglide JS. Run
 * it with `bun run i18n` after a change.
 *
 * @remarks
 * It runs on Node, as the inlang SDK reads the project in a worker thread that isn't reliable on
 * Bun. The result is committed, so the build needs no Node, and CI checks that it is up to date.
 *
 * @packageDocumentation
 */
import fs from "node:fs";
import { compileProject, writeOutput } from "@inlang/paraglide-js";
import messageFormat from "@inlang/plugin-message-format";
import { type InlangPlugin, loadProjectFromDirectory } from "@inlang/sdk";

const OUTPUT = "src/paraglide";

// The plugin comes from npm, so compiling needs no download. Its type knows more settings than the list
const plugins = [messageFormat as InlangPlugin];
const project = await loadProjectFromDirectory({ path: "./project.inlang", fs, providePlugins: plugins });
try {
  const errors = await project.errors.get();
  if (errors.length > 0) throw new AggregateError(errors, "The messages could not be read.");
  const output = await compileProject({
    project,
    compilerOptions: {
      // WebView2 prefers the language of Windows
      strategy: ["preferredLanguage", "baseLocale"],
      outputStructure: "locale-modules",
      emitTsDeclarations: true,
      emitGitIgnore: false,
      emitPrettierIgnore: false,
      emitReadme: false,
    },
  });
  await writeOutput({ directory: OUTPUT, output, fs: fs.promises });
  console.log(`Compiled the messages into ${OUTPUT}`);
} finally {
  // A worker that already stopped would hide the error that stopped it
  await project.close().catch(() => undefined);
}
