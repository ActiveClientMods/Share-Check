/**
 * Starts the interface in the window.
 *
 * @packageDocumentation
 */
import { mount } from "svelte";
import App from "./App.svelte";
import { TauriBackend } from "./backend/tauri-backend";
import { FileList } from "./state/file-list.svelte";
import "./styles/base.css";

const target = document.getElementById("app");
if (!target) throw new Error("The page has no element for the app.");

const backend = new TauriBackend();
const fileList = new FileList();
await backend.onFilesAdded((files) => {
  fileList.add(files);
});
await backend.onFileChecked(({ number, outcome }) => {
  fileList.finish(number, outcome);
});
mount(App, { target, props: { fileList } });
await backend.windowReady();
