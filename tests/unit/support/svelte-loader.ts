/**
 * Lets Bun import Svelte files, which Vite compiles in the app.
 *
 * @packageDocumentation
 */
import type { BunPlugin } from "bun";
import { compile, compileModule } from "svelte/compiler";

/** Removes the types from modules with runes, which the Svelte compiler only reads as JavaScript. */
const withoutTypes = new Bun.Transpiler({ loader: "ts", target: "browser" });

/** Compiles components (`.svelte`) and modules with runes (`.svelte.ts`, `.svelte.js`) for the browser. */
export const svelteLoader: BunPlugin = {
  name: "svelte",
  setup(build) {
    build.onLoad({ filter: /\.svelte$/ }, async ({ path }) => {
      const source = await Bun.file(path).text();
      const { js } = compile(source, { filename: path, generate: "client", runes: true, css: "injected", dev: true });
      return { contents: js.code, loader: "js" };
    });
    build.onLoad({ filter: /\.svelte\.(ts|js)$/ }, async ({ path }) => {
      const source = withoutTypes.transformSync(await Bun.file(path).text());
      const { js } = compileModule(source, { filename: path, generate: "client", dev: true });
      return { contents: js.code, loader: "js" };
    });
  },
};
