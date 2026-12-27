/**
 * Prepares each test file: a page to draw on that is empty for each test, and imports of Svelte files.
 *
 * @packageDocumentation
 */
import { afterEach } from "bun:test";
import { GlobalRegistrator } from "@happy-dom/global-registrator";
import { svelteLoader } from "./support/svelte-loader";

GlobalRegistrator.register();
await Bun.plugin(svelteLoader);

// The library needs the page when it loads
const { cleanup } = await import("@testing-library/svelte");
afterEach(cleanup);
