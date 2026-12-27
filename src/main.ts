/**
 * Starts the interface in the window.
 *
 * @packageDocumentation
 */
import { mount } from "svelte";
import App from "./App.svelte";
import { TauriBackend } from "./backend/tauri-backend";
import { logUncaughtErrors, startLogging } from "./log/logging";
import { getLocale } from "./paraglide/runtime";
import { FileList } from "./state/file-list.svelte";
import "./styles/tokens.css";
import "./styles/base.css";

const backend = new TauriBackend();
await startLogging(backend);
logUncaughtErrors(window);

document.documentElement.lang = getLocale();
const target = document.getElementById("app");
if (!target) throw new Error("The page has no element for the app.");

const fileList = new FileList();
await backend.onFilesAdded((files) => {
  fileList.add(files);
});
await backend.onFileChecked(({ number, outcome }) => {
  fileList.finish(number, outcome);
});
mount(App, { target, props: { fileList, openLog: () => backend.openLog() } });
await backend.windowReady();
