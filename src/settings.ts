// The Settings window.
import { getVersion } from "@tauri-apps/api/app";
import { mountControls } from "./controls";
import { caps } from "./keys";

const brandHotkey = document.getElementById("brand-hotkey")!;
const controls = await mountControls(document.getElementById("controls")!, false, (view) => caps(brandHotkey, view.hotkey));
getVersion().then((version) => (document.getElementById("version")!.textContent = `Version ${version}`));
// Setup can change the same settings while this window is open behind it.
window.addEventListener("focus", controls.reload);
