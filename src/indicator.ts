// The Indicator: says that an Extraction is running, then how it ended.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { markGlass } from "./keys";

type Ended = "copied" | "opened" | "copied_and_opened" | "copied_instead" | "no_text" | "failed";
type Show = { state: "working" } | { state: "ended"; how: Ended; preview: string | null };

const SAYS: Record<Ended, string> = {
  copied: "Copied",
  opened: "Opened",
  copied_and_opened: "Copied and opened",
  copied_instead: "Couldn't open it. Copied instead",
  no_text: "No text found",
  failed: "Couldn't read that",
};

const capsule = document.getElementById("capsule")!;
const label = document.getElementById("label")!;
const preview = document.getElementById("preview")!;

/** Tells the core where the capsule is, so the glass behind it takes the same shape. */
function shaped(working: boolean) {
  const { x, y, width, height } = capsule.getBoundingClientRect();
  invoke("indicator_shaped", { shape: { x, y, width, height }, working });
}

listen<Show>("indicator", ({ payload }) => {
  capsule.dataset.state = payload.state;
  if (payload.state === "working") {
    delete capsule.dataset.how;
    label.textContent = "Reading…";
    preview.textContent = "";
  } else {
    capsule.dataset.how = payload.how;
    label.textContent = SAYS[payload.how];
    preview.textContent = payload.preview ?? "";
  }
  shaped(payload.state === "working");
});

markGlass();
// The page starts as "Reading…", so the core knows that shape before the first Capture.
document.fonts.ready.then(() => shaped(true));
