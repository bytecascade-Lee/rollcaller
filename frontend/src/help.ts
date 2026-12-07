import {mount} from "svelte";
import {installConsoleBridge} from "$commands/console";
import Help from "./Help.svelte";

installConsoleBridge();

const help = mount(Help, {
  target: document.getElementById("help") ?? document.body,
});

export default help;
