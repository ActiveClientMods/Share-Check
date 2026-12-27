/**
 * Prepares each test file: a page to draw on, and imports of Svelte files.
 *
 * @packageDocumentation
 */
import { GlobalRegistrator } from "@happy-dom/global-registrator";
import { svelteLoader } from "./support/svelte-loader";

GlobalRegistrator.register();
await Bun.plugin(svelteLoader);
