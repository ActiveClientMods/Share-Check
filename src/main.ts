/**
 * Starts the interface in the window.
 *
 * @packageDocumentation
 */
import { mount } from "svelte";
import App from "./App.svelte";
import "./styles/base.css";

const target = document.getElementById("app");
if (!target) throw new Error("The page has no element for the app.");

mount(App, { target });
