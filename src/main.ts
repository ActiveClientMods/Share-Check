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
import { connect } from "./state/connect.svelte";
import "./styles/tokens.css";
import "./styles/base.css";

const backend = new TauriBackend();
await startLogging(backend);
logUncaughtErrors(window);

document.documentElement.lang = getLocale();
const target = document.getElementById("app");
if (!target) throw new Error("The page has no element for the app.");

mount(App, { target, props: await connect(backend) });
await backend.windowReady();
