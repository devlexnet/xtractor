// The Settings window.
import { mountControls } from "./controls";
import { markGlass } from "./keys";

markGlass();
const controls = await mountControls(document.getElementById("controls")!);
// Setup can change the same settings while this window is open behind it.
window.addEventListener("focus", controls.reload);
