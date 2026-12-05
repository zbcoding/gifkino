// Readouts shared with the desktop (src/ui/window/view.rs, imports.rs).

import { fill, t } from "./i18n";

/** `MM:SS.d`, the transport's clock. */
export function timecode(cs: number): string {
  const minutes = Math.floor(cs / 6000);
  const seconds = Math.floor(cs / 100) % 60;
  const tenths = Math.floor((cs % 100) / 10);
  return `${String(minutes).padStart(2, "0")}:${String(seconds).padStart(2, "0")}.${tenths}`;
}

/** Frames per second over the whole document, rounded; 0 without a duration. */
export function fps(frameCount: number, durationCs: number): number {
  return durationCs === 0 ? 0 : Math.round((frameCount * 100) / durationCs);
}

/**
 * The longest frame list the Range button shows: two runs of four-digit
 * frames, `124–2421,2450–2642`, fit with room for the `,…` of a third.
 */
export const RANGE_LABEL_CHARS = 20;

/**
 * `picked` (sorted, 0-based) as 1-based inclusive runs, `12–63,70,81–90`,
 * in at most `max` characters: the runs that don't fit become one trailing
 * `…`. The first run always shows.
 */
export function frameRuns(picked: readonly number[], max: number): string {
  let out = "";
  let i = 0;
  while (i < picked.length) {
    const first = picked[i];
    let end = i + 1;
    while (end < picked.length && picked[end] === first + (end - i)) end++;
    const last = picked[end - 1];
    const run = last === first ? String(first + 1) : `${first + 1}–${last + 1}`;
    // A run with more after it must leave room for the `,…` that stands in
    // for them, so adding it can never push the label past `max`.
    const tail = end < picked.length ? 2 : 0;
    if (out !== "" && out.length + 1 + run.length + tail > max) return `${out},…`;
    out = out === "" ? run : `${out},${run}`;
    i = end;
  }
  return out;
}

/** Binary units: whole KB and MB, GB to one decimal. */
export function byteSize(bytes: number): string {
  if (bytes >= 2 ** 30) return fill(t("{n} GB"), { n: (bytes / 2 ** 30).toFixed(1) });
  if (bytes >= 2 ** 20) return fill(t("{n} MB"), { n: (bytes / 2 ** 20).toFixed(0) });
  return fill(t("{n} KB"), { n: (bytes / 1024).toFixed(0) });
}
