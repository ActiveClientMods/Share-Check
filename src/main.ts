/**
 * Starts the interface in the window.
 *
 * @packageDocumentation
 */
import { mount } from "svelte";
import App from "./App.svelte";
import { TauriBackend } from "./backend/tauri-backend";
import { logUncaughtErrors, startLogging } from "./log/logging";
import { overwriteGetLocale } from "./paraglide/runtime";
import { connect } from "./state/connect.svelte";
import { Language } from "./state/language.svelte";
import { PersonalDataSearch } from "./state/personal-data-search.svelte";
import "./styles/tokens.css";
import "./styles/base.css";

const backend = new TauriBackend();
await startLogging(backend);
logUncaughtErrors(window);

const language = new Language(localStorage);
overwriteGetLocale(() => language.locale);
const target = document.getElementById("app");
if (!target) throw new Error("The page has no element for the app.");

mount(App, { target, props: await connect(backend, language, new PersonalDataSearch(localStorage)) });
await backend.windowReady();
