import {mount} from "svelte";
import {installConsoleBridge} from "$commands/console";
import App from "./App.svelte";

installConsoleBridge();

const app = mount(App, {
  target: document.getElementById("app") ?? document.body,
});

export default app;
