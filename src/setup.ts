// Setup: Screen Recording, a trial Capture, and the user's own choices.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { mountControls } from "./controls";
import { hotkeyButton, markGlass, pretty } from "./keys";

type State = { permission: boolean; hotkey: string; start_at_login: boolean };
type Ended = "copied" | "opened" | "copied_and_opened" | "copied_instead" | "no_text" | "failed";
type Captured = { how: Ended; text: string | null };

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const allow = $<HTMLButtonElement>("allow");
const reopen = $<HTMLButtonElement>("reopen");
const afterAllow = $("after-allow");
const trialHotkey = $<HTMLButtonElement>("trial-hotkey");
const trialNote = $("trial-note");
const sample = $("sample");
const waiting = $("waiting");
const asks = $("asks");
const said = $("said");
const text = $("text");
const tried = $<HTMLButtonElement>("tried");
const finishNote = $("finish-note");

let step = 0;
let watching: number | undefined;

markGlass();
// Start at login is on unless the user turns it off here; it is applied when Setup ends.
const controls = await mountControls($("controls"), true);

function show(next: number) {
  step = next;
  for (const section of document.querySelectorAll<HTMLElement>("section[data-step]")) {
    section.hidden = section.dataset.step !== String(next);
  }
  for (const item of document.querySelectorAll<HTMLElement>("[data-rail]")) {
    if (item.dataset.rail === String(next)) item.setAttribute("aria-current", "step");
    else item.removeAttribute("aria-current");
  }
  window.clearInterval(watching);
  // macOS may tell a running app about the grant, or only after it reopens: watch for the first.
  if (next === 1) watching = window.setInterval(refresh, 1000);
  if (next === 3) controls.reload();
}

async function refresh() {
  const state = await invoke<State>("setup_state");
  if (!trialHotkey.classList.contains("recording")) trialHotkey.textContent = pretty(state.hotkey);
  if (step === 0) show(state.permission ? 2 : 1);
  else if (step === 1 && state.permission) show(2);
}

allow.addEventListener("click", async () => {
  const granted = await invoke<boolean>("request_screen_recording");
  if (granted) return show(2);
  afterAllow.hidden = false;
  reopen.hidden = false;
  allow.textContent = "Open System Settings";
});
reopen.addEventListener("click", () => invoke("reopen"));

hotkeyButton(trialHotkey, async (says) => {
  await refresh();
  trialNote.textContent = says;
});

listen<Captured>("captured", ({ payload }) => {
  if (step !== 2) return;
  waiting.hidden = true;
  // A Capture has come through, so macOS has had its answer.
  asks.hidden = true;
  said.hidden = false;
  if (payload.text) {
    sample.classList.add("read-ok");
    said.textContent = payload.how === "opened" ? "Xtractor read this and opened it:" : "Xtractor read this, and it is on your clipboard:";
    text.textContent = payload.text;
    text.hidden = false;
    tried.disabled = false;
  } else {
    said.textContent = payload.how === "no_text" ? "No text was found there. Drag across the whole note and try again." : "That could not be read. Try again.";
    text.hidden = true;
  }
});
tried.addEventListener("click", () => show(3));
$("skip").addEventListener("click", () => show(3));

$("finish").addEventListener("click", async () => {
  try {
    await invoke("finish_setup", { startAtLogin: controls.startAtLogin() });
  } catch (err) {
    finishNote.textContent = String(err);
  }
});

// The Hotkey may have been changed in Settings while Setup waited behind it.
window.addEventListener("focus", refresh);
refresh();
