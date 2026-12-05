// The transport row: play/pause and the clock, then the `transport` slot.

import type { App } from "../app";
import { RANGE_LABEL_CHARS, fps, frameRuns, timecode } from "../format";
import { fill, t, tn } from "../i18n";
import { elapsedCs } from "../state";
import type { Scope } from "../state";
import { commandButton, h, icon, tip } from "./dom";
import { PAUSE, PLAY } from "./icons";

export function createTransport(app: App, slot: HTMLElement): HTMLElement {
  const playIcon = icon(PLAY);
  const play = commandButton(app, "play-pause", playIcon, "icon-button");
  const time = h("span", { class: "time" });
  const frame = h(
    "button",
    {
      class: "flat frame-readout",
      type: "button",
      onclick: () => void app.runCommand("reveal-frame"),
    },
    "",
  );

  const sync = () => {
    const { doc, playing } = app.state;
    playIcon.querySelector("path")!.setAttribute("d", playing ? PAUSE : PLAY);
    frame.title = tip(app, t("Show this frame in the timeline"), "reveal-frame");
    time.textContent = fill(t("{elapsed} / {total} · {fps} fps"), {
      elapsed: timecode(elapsedCs(app.state)),
      total: timecode(doc?.durationCs ?? 0),
      fps: fps(doc?.frameCount ?? 0, doc?.durationCs ?? 0),
    });
    const count = doc?.frameCount ?? 0;
    frame.textContent = fill(t("{frame} / {total}"), {
      frame: String(Math.min(app.state.playhead + 1, count)),
      total: String(count),
    });
    frame.disabled = count === 0;
  };
  sync();
  app.store.subscribe(sync);
  return h("div", { class: "transport" }, play, time, frame, slot);
}

/** The scope toggle: which frames an edit in "this scope" reaches. */
export function createScopeButtons(app: App): HTMLElement {
  const choices: [Scope, string][] = [
    ["frame", t("This frame")],
    ["all", t("All frames")],
    ["range", t("Range")],
  ];
  const buttons = choices.map(([scope, label]) =>
    h("button", { onclick: () => app.update({ scope }) }, label),
  );
  // The scope buttons are where multi-frame selection is discoverable at all.
  buttons[1].title = [
    t("Every frame in the document"),
    t("Shift+click the strip for a run of frames, Ctrl+click to add a frame, Ctrl+Shift+click to add a run"),
  ].join("\n");
  const sync = () => {
    const { scope, selection } = app.state;
    choices.forEach(([choice], i) => buttons[i].classList.toggle("active", choice === scope));
    // Range only exists while there is a selection to bind it to.
    buttons[2].hidden = selection.length === 0 && scope !== "range";
    buttons[2].textContent =
      selection.length === 0 ? t("Range") : frameRuns(selection, RANGE_LABEL_CHARS);
    // The label may end in `…`, so the count is what says how much the scope reaches.
    buttons[2].title =
      selection.length === 0
        ? ""
        : fill(tn("{count} frame", "{count} frames", selection.length), {
            count: selection.length,
          });
  };
  sync();
  app.store.subscribe(sync);
  return h("div", { class: "linked scope" }, ...buttons);
}
