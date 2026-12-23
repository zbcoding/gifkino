// Video import (desktop `pipeline/video.rs` and `ui/window/imports.rs`):
// probe, the import dialog, then a decode straight to RGBA frames, by the
// browser's own decoder when it can and by ffmpeg when it cannot.

import type { App } from "../app";
import { importBudget } from "../frameops/budget";
import { t } from "../i18n";
import type { FrameSource } from "../worker/protocol";
import { importDialog } from "./dialog";
import { ffmpegReader, loadFfmpeg, probeWithFfmpeg } from "./ffmpeg";
import type { ImportPlan, VideoInfo } from "./plan";
import {
  defaultOptions,
  keptRate,
  needsVideoReader,
  planFor,
  planFrames,
  playbackFps,
} from "./plan";
import { Cancelled, DecodeError } from "./reader";
import type { VideoReader } from "./reader";
import { decodeStill } from "./still";
import { browserReader, probeInBrowser } from "./webcodecs";

/** gifkino-core `ESTIMATE_SAMPLES`: frames a size estimate encodes. */
const ESTIMATE_SAMPLES = 8;

export function install(app: App): void {
  app.registerImporter({
    accept: "video/*",
    matches: (file) => needsVideoReader(file.name),
    load: async (file) => (await decodeStill(file)) ?? importVideo(app, file),
  });
}

/** `null`: cancelled anywhere. */
async function importVideo(app: App, file: File): Promise<FrameSource | null> {
  try {
    const source = await probeInBrowser(file);
    if (source) return await importWith(app, browserReader, file, source);
  } catch (error) {
    // Damaged and unusual files stop the browser's decoder; ffmpeg reads on.
    if (!(error instanceof DecodeError)) throw error;
  }
  if (!(await loadFfmpeg(app))) return null;
  return importWith(app, ffmpegReader, file, await probeWithFfmpeg(file));
}

/** Desktop `plan_import` → `confirm_oversize` → `load`. `null`: cancelled anywhere. */
async function importWith(
  app: App,
  reader: VideoReader,
  file: File,
  source: VideoInfo,
): Promise<FrameSource | null> {
  const budget = importBudget(false);
  const choice = await importDialog({
    name: file.name,
    plan: planFor(source, defaultOptions(budget)),
    budget,
    liftedBudget: importBudget(true),
    measure: (chosen) => measureGif(app, reader, file, chosen),
  });
  if (!choice) return null;
  try {
    return await decodePlan(app, reader, file, choice.plan);
  } catch (error) {
    if (error instanceof Cancelled) return null;
    throw error;
  }
}

/** Desktop `import_planned`: exactly this plan, under a cancellable busy bar. */
async function decodePlan(
  app: App,
  reader: VideoReader,
  file: File,
  plan: ImportPlan,
): Promise<FrameSource> {
  const expected = planFrames(plan);
  const label =
    expected === null ? t("Importing… {done} frames") : t("Importing… {done} / {total} frames");
  const frames: Uint8Array<ArrayBuffer>[] = [];
  const decoded = await app.withBusy(
    label,
    (report) => {
      report(0, expected);
      return reader.decode(file, plan, (rgba) => {
        frames.push(rgba);
        report(frames.length, expected);
      });
    },
    () => reader.cancel(),
  );
  if (frames.length === 0) throw new Error(`${file.name} decoded to zero frames`);
  // The drop leaves fewer frames covering the same time: delays from the kept rate.
  const fps = keptRate(plan.fps, plan.dropNth, [decoded, frames.length]);
  const delays = await app.compute("delaysForFps", fps, frames.length);
  return {
    kind: "rgba",
    width: plan.width,
    height: plan.height,
    frames: frames.map((rgba, i) => ({ rgba, delayCs: delays[i] })),
  };
}

/** Desktop `estimate_gif_size`: a spread of sampled frames, encoded and extrapolated. */
async function measureGif(
  app: App,
  reader: VideoReader,
  file: File,
  plan: ImportPlan,
): Promise<number> {
  const frameBytes = plan.width * plan.height * 4;
  const samples: Uint8Array[] = [];
  await reader.sample(file, plan, ESTIMATE_SAMPLES, (rgba) => samples.push(rgba));
  if (samples.length === 0) throw new Error(`could not read any frames from ${file.name}`);
  const joined = new Uint8Array(samples.length * frameBytes);
  samples.forEach((sample, i) => joined.set(sample, i * frameBytes));
  const delay = Math.min(Math.max(Math.round(100 / Math.max(playbackFps(plan), 1)), 1), 65535);
  const total = planFrames(plan) ?? plan.cap;
  return app.compute("estimateGifSize", plan.width, plan.height, joined, delay, total);
}
