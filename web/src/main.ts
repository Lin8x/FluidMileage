import "@fontsource-variable/overpass/index.css";
import "./app.css";
import { mount } from "svelte";
import { android, shell } from "./lib/core";
import App from "./App.svelte";
import { toast } from "./lib/state.svelte";

// A button whose action fails says so instead of doing nothing.
addEventListener("unhandledrejection", (e) => toast(String(e.reason?.message ?? e.reason)));
// Everything is sized from this one number, so bigger text in the phone's settings makes the whole app bigger.
const size = Number(new URLSearchParams(location.search).get("text")) || (android ? await shell<number>("text_scale").catch(() => 1) : 1);
const app = document.getElementById("app")!;
app.style.fontSize = `${16 * Math.min(Math.max(size, 0.85), 2)}px`;
app.classList.add("on");
mount(App, { target: app });
