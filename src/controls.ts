// Xtractor's settings as controls: the Hotkey, what happens after a Capture, where opened text
// goes, and start at login. Settings shows them, and so does Setup's last step.
import { invoke } from "@tauri-apps/api/core";
import { hotkeyButton, pretty } from "./keys";

type Destination = "copy" | "open" | "both";
type View = {
  hotkey: string;
  hotkey_taken: boolean;
  destination: Destination;
  reader_name: string;
  reader_is_default: boolean;
  text_folder: string;
  text_folder_is_temporary: boolean;
  start_at_login: boolean;
};

const TAKEN = "Another app already uses these keys, so they may not start a Capture. Choose different keys.";
const DOES: Record<Destination, string> = {
  copy: "The text goes to the clipboard, ready to paste.",
  open: "The text opens as a new file in an app.",
  both: "The text goes to the clipboard, and also opens as a new file in an app.",
};

const MARKUP = `
  <div class="card">
    <div class="line"><span class="name" id="c-hotkey-name">Hotkey</span><button class="keys" id="c-hotkey" aria-describedby="c-hotkey-hint"></button></div>
    <p class="hint" id="c-hotkey-hint">Starts a Capture from any app. Click the keys to change them.</p>
    <p class="note" id="c-hotkey-note" role="status"></p>
  </div>
  <div class="card">
    <div class="name" id="c-destination-name">After a Capture</div>
    <div class="segments" role="radiogroup" aria-labelledby="c-destination-name">
      <button role="radio" data-destination="copy">Copy</button>
      <button role="radio" data-destination="open">Open</button>
      <button role="radio" data-destination="both">Both</button>
    </div>
    <p class="hint" id="c-destination-does"></p>
  </div>
  <div class="card" id="c-open">
    <div class="line"><span class="name">Open with</span><span class="value" id="c-reader"></span><button class="pill" id="c-choose-reader">Choose…</button></div>
    <div class="line"><span class="name">Save files in</span><span class="value" id="c-folder"></span><button class="pill" id="c-choose-folder">Choose…</button></div>
    <p class="hint"><span id="c-folder-does"></span>
      <button class="link" id="c-reset-reader">Use the default app</button>
      <button class="link" id="c-reset-folder">Use a temporary folder</button></p>
  </div>
  <div class="card">
    <label class="line"><span class="name">Start at login</span><input type="checkbox" class="switch" role="switch" id="c-login" /></label>
    <p class="note" id="c-login-note" role="status"></p>
  </div>`;

/**
 * Fills `root` with the controls. With `deferLogin`, the start-at-login switch begins on and
 * changes nothing until the caller reads it with `startAtLogin()`: Setup applies it when it ends.
 */
export async function mountControls(root: HTMLElement, deferLogin = false) {
  root.innerHTML = MARKUP;
  const $ = <T extends HTMLElement>(id: string) => root.querySelector<T>(`#c-${id}`)!;
  const hotkey = $<HTMLButtonElement>("hotkey");
  const hotkeyNote = $("hotkey-note");
  const segments = [...root.querySelectorAll<HTMLButtonElement>("[data-destination]")];
  const login = $<HTMLInputElement>("login");

  function render(view: View) {
    hotkey.textContent = pretty(view.hotkey);
    hotkeyNote.textContent = view.hotkey_taken ? TAKEN : "";
    for (const segment of segments) segment.setAttribute("aria-checked", String(segment.dataset.destination === view.destination));
    $("destination-does").textContent = DOES[view.destination];
    const opens = view.destination !== "copy";
    $("open").classList.toggle("off", !opens);
    for (const id of ["choose-reader", "choose-folder"]) $<HTMLButtonElement>(id).disabled = !opens;
    $("reader").textContent = view.reader_name;
    $("folder").textContent = view.text_folder;
    $("folder-does").textContent = view.text_folder_is_temporary
      ? "macOS clears the temporary folder by itself. Choose a folder to keep the files."
      : "Each Capture is kept there as a new file.";
    $("reset-reader").hidden = view.reader_is_default || !opens;
    $("reset-folder").hidden = view.text_folder_is_temporary || !opens;
    if (!deferLogin) login.checked = view.start_at_login;
  }

  const reload = async () => render(await invoke<View>("get_settings"));
  const run = (command: string, args?: Record<string, unknown>) => async () => render(await invoke<View>(command, args));

  hotkeyButton(hotkey, async (says) => {
    await reload();
    if (says) hotkeyNote.textContent = says;
  });
  for (const segment of segments) segment.addEventListener("click", run("set_destination", { destination: segment.dataset.destination }));
  $("choose-reader").addEventListener("click", run("choose_reader_app"));
  $("reset-reader").addEventListener("click", run("reset_reader_app"));
  $("choose-folder").addEventListener("click", run("choose_text_folder"));
  $("reset-folder").addEventListener("click", run("reset_text_folder"));
  if (deferLogin) {
    login.checked = true;
  } else {
    login.addEventListener("change", async () => {
      try {
        render(await invoke<View>("set_start_at_login", { on: login.checked }));
      } catch (err) {
        await reload();
        $("login-note").textContent = String(err);
      }
    });
  }
  await reload();
  return { reload, startAtLogin: () => login.checked };
}
