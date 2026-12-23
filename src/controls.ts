// Xtractor's settings as controls: the Hotkey, what happens after a Capture, where opened text
// goes, and start at login. Settings shows them, and so does Setup's last step.
import { invoke } from "@tauri-apps/api/core";
import { hotkeyButton, pretty } from "./keys";

type Destination = "copy" | "open" | "both";
export type View = {
  hotkey: string;
  hotkey_taken: boolean;
  destination: Destination;
  reader_name: string;
  reader_is_default: boolean;
  default_reader_name: string;
  text_folder: string;
  text_folder_is_temporary: boolean;
  start_at_login: boolean;
  check_updates: boolean;
  unread: { names: string[]; newer_macos_reads: boolean };
};

const TAKEN = "Another app already uses these keys, so they may not start a Capture. Choose different keys.";
const DOES: Record<Destination, string> = {
  copy: "The text goes to the clipboard, ready to paste.",
  open: "The text opens as a new file in an app.",
  both: "The text goes to the clipboard, and also opens as a new file in an app.",
};

/** Says which of the user's languages this Mac does not read, or nothing when it reads them all. */
function unreadSays({ names, newer_macos_reads }: View["unread"]) {
  if (!names.length) return "";
  const list = new Intl.ListFormat("en").format(names);
  const says = `This Mac can't fully read ${list}: some letters may come out wrong.`;
  return newer_macos_reads ? `${says} macOS 26 fixes that.` : says;
}

const MARKUP = `
  <p class="note unread" id="c-unread"></p>
  <div class="row">
    <span class="name" id="c-hotkey-name">Hotkey<small id="c-hotkey-hint">Click the keys to change them</small></span>
    <button class="keys" id="c-hotkey" aria-labelledby="c-hotkey-name"></button>
  </div>
  <p class="note" id="c-hotkey-note" role="status"></p>
  <div class="row stack">
    <span class="name" id="c-destination-name">After a Capture</span>
    <div class="segments" role="radiogroup" aria-labelledby="c-destination-name">
      <button role="radio" data-destination="copy">Copy</button>
      <button role="radio" data-destination="open">Open</button>
      <button role="radio" data-destination="both">Both</button>
    </div>
    <p class="hint" id="c-destination-does"></p>
  </div>
  <div class="group" id="c-open">
    <div class="row">
      <label class="name" for="c-reader">Open text with</label>
      <span class="pop"><select id="c-reader"></select></span>
    </div>
    <div class="row">
      <label class="name" for="c-folder">Save files in</label>
      <span class="pop"><select id="c-folder"></select></span>
    </div>
    <p class="hint folder-says"><span id="c-folder-does"></span> <button class="link" id="c-show-folder">Show in Finder</button></p>
  </div>
  <label class="row">
    <span class="name">Start at login</span>
    <input type="checkbox" class="switch" role="switch" id="c-login" />
  </label>
  <p class="note" id="c-login-note" role="status"></p>
  <label class="row last">
    <span class="name">Check for updates<small>Asks GitHub once a day for the newest version</small></span>
    <input type="checkbox" class="switch" role="switch" id="c-updates" />
  </label>`;

/** Fills a menu with `[value, label]` items, an empty pair being a separator, and picks `chosen`. */
function fill(menu: HTMLSelectElement, items: string[][], chosen: string) {
  menu.replaceChildren(
    ...items.map(([value, label]) => {
      if (!value) return document.createElement("hr");
      const item = new Option(label, value);
      return item;
    }),
  );
  menu.value = chosen;
}

/**
 * Fills `root` with the controls. With `deferLogin`, the start-at-login switch begins on and
 * changes nothing until the caller reads it with `startAtLogin()`: Setup applies it when it ends.
 * `shown` hears each view of the settings the controls show, for the page around them.
 */
export async function mountControls(root: HTMLElement, deferLogin = false, shown?: (view: View) => void) {
  root.innerHTML = MARKUP;
  const $ = <T extends HTMLElement>(id: string) => root.querySelector<T>(`#c-${id}`)!;
  const hotkey = $<HTMLButtonElement>("hotkey");
  const hotkeyNote = $("hotkey-note");
  const segments = [...root.querySelectorAll<HTMLButtonElement>("[data-destination]")];
  const login = $<HTMLInputElement>("login");
  const updates = $<HTMLInputElement>("updates");
  const reader = $<HTMLSelectElement>("reader");
  const folder = $<HTMLSelectElement>("folder");

  function render(view: View) {
    hotkey.textContent = pretty(view.hotkey);
    hotkeyNote.textContent = view.hotkey_taken ? TAKEN : "";
    for (const segment of segments) segment.setAttribute("aria-checked", String(segment.dataset.destination === view.destination));
    $("destination-does").textContent = DOES[view.destination];
    const opens = view.destination !== "copy";
    $("open").classList.toggle("off", !opens);
    reader.disabled = folder.disabled = !opens;
    fill(reader, [
      ["default", `Default app (${view.default_reader_name})`],
      ...(view.reader_is_default ? [] : [["chosen", view.reader_name]]),
      ["", ""],
      ["choose", "Choose an app…"],
    ], view.reader_is_default ? "default" : "chosen");
    fill(folder, [
      ["temporary", "Temporary folder"],
      ...(view.text_folder_is_temporary ? [] : [["chosen", view.text_folder]]),
      ["", ""],
      ["choose", "Choose a folder…"],
    ], view.text_folder_is_temporary ? "temporary" : "chosen");
    $("folder-does").textContent = view.text_folder_is_temporary
      ? "macOS deletes files here 3 days after they were last opened. Choose a folder to keep them."
      : "Each Capture is kept here as a text file until you delete it.";
    if (!deferLogin) login.checked = view.start_at_login;
    updates.checked = view.check_updates;
    $("unread").textContent = unreadSays(view.unread);
    shown?.(view);
  }

  const reload = async () => render(await invoke<View>("get_settings"));
  const run = (command: string, args?: Record<string, unknown>) => async () => render(await invoke<View>(command, args));

  hotkeyButton(hotkey, async (says) => {
    await reload();
    if (says) hotkeyNote.textContent = says;
  });
  for (const segment of segments) segment.addEventListener("click", run("set_destination", { destination: segment.dataset.destination }));
  // Each menu: its first item goes back to the default, its last opens a chooser.
  reader.addEventListener("change", () => {
    if (reader.value === "default") run("reset_reader_app")();
    else if (reader.value === "choose") run("choose_reader_app")();
  });
  folder.addEventListener("change", () => {
    if (folder.value === "temporary") run("reset_text_folder")();
    else if (folder.value === "choose") run("choose_text_folder")();
  });
  updates.addEventListener("change", () => run("set_check_updates", { on: updates.checked })());
  $("show-folder").addEventListener("click", () => invoke("show_text_folder"));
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
