// The Hotkey: how its keys are shown, and recording a new one. Shared by Settings and Setup.
import { invoke } from "@tauri-apps/api/core";

const MOD_SYMBOLS: Record<string, string> = { control: "⌃", alt: "⌥", shift: "⇧", super: "⌘" };
const MOD_ORDER = ["control", "alt", "shift", "super"];

/** "control+alt+KeyW" → "⌃⌥W" */
export function pretty(accelerator: string): string {
  const parts = accelerator.split("+");
  const key = parts.pop() ?? "";
  const mods = parts.map((m) => m.toLowerCase()).sort((a, b) => MOD_ORDER.indexOf(a) - MOD_ORDER.indexOf(b));
  return mods.map((m) => MOD_SYMBOLS[m] ?? m).join("") + key.replace(/^(Key|Digit|Arrow)/, "");
}

/** The Hotkey as key caps: one element per modifier, then the key. */
export function caps(root: HTMLElement, accelerator: string) {
  const shown = pretty(accelerator);
  const mods = [...shown].filter((c) => "⌃⌥⇧⌘".includes(c));
  root.replaceChildren(
    ...[...mods, shown.slice(mods.length)].map((text) => {
      const cap = document.createElement("kbd");
      cap.textContent = text;
      return cap;
    }),
  );
}

/** The accelerator for a key press, or null while only modifiers are down. */
function accelerator(e: KeyboardEvent): string | null {
  if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return null;
  const mods = [e.ctrlKey && "Control", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(Boolean);
  return [...mods, e.code].join("+");
}

/** The modifiers held during `e`, as symbols, e.g. "⌃⌥". */
function heldMods(e: KeyboardEvent): string {
  return [e.ctrlKey && "⌃", e.altKey && "⌥", e.shiftKey && "⇧", e.metaKey && "⌘"].filter(Boolean).join("");
}

/** The next key combination the user presses, or null when they press Esc or click elsewhere. */
function nextKeys(show: (keys: string) => void): Promise<string | null> {
  return new Promise((resolve) => {
    const onKey = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.type === "keydown" && e.key === "Escape" && !heldMods(e)) return finish(null);
      const keys = e.type === "keydown" ? accelerator(e) : null;
      if (keys) return finish(keys);
      show(heldMods(e) ? `${heldMods(e)}…` : "Press keys…");
    };
    const onLeave = () => finish(null);
    const finish = (keys: string | null) => {
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("keyup", onKey, true);
      window.removeEventListener("blur", onLeave);
      window.removeEventListener("mousedown", onLeave, true);
      resolve(keys);
    };
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("keyup", onKey, true);
    window.addEventListener("blur", onLeave);
    window.addEventListener("mousedown", onLeave, true);
    show("Press keys…");
  });
}

/**
 * Makes `button` show the Hotkey and re-record it when clicked. While it records, Xtractor lets go
 * of the current Hotkey, so pressing those keys is heard here and starts no Capture. `changed` is
 * called when recording ends, with what to tell the user (a warning or an error), or "".
 */
export function hotkeyButton(button: HTMLButtonElement, changed: (says: string) => void) {
  let recording = false;
  button.addEventListener("click", async () => {
    if (recording) return;
    recording = true;
    button.classList.add("recording");
    await invoke("record_hotkey", { on: true });
    const keys = await nextKeys((held) => (button.textContent = held));
    let says = "";
    if (keys) {
      try {
        says = (await invoke<string | null>("set_hotkey", { accelerator: keys })) ?? "";
      } catch (err) {
        says = String(err);
        await invoke("record_hotkey", { on: false });
      }
    } else {
      await invoke("record_hotkey", { on: false });
    }
    button.classList.remove("recording");
    recording = false;
    changed(says);
  });
}

/** Tells the page's styles whether real glass lies behind it. */
export function markGlass() {
  invoke<boolean>("has_glass").then((glass) => (document.documentElement.dataset.glass = String(glass)));
}
