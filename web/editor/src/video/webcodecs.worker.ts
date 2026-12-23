// WebCodecs in its own worker: Mediabunny reads the container and drives the
// browser's decoder, a canvas scales each frame and turns it into RGBA.

import { BlobSource, Input, MATROSKA, MP4, QTFF, VideoSampleSink, WEBM } from "mediabunny";
import type { InputVideoTrack } from "mediabunny";
import mediabunnyWorkerUrl from "../../node_modules/mediabunny/dist/bundles/mediabunny.worker.js?url";
import type { VideoInfo } from "./plan";
import type { DecodeReply } from "./reader";

export type WebCodecsJob =
  | { type: "probe"; file: File }
  | {
      type: "decode";
      file: File;
      /** Seconds into the video, ascending: one frame comes back for each. */
      times: number[];
      width: number;
      height: number;
    };

// Mediabunny merges a transparent video's colour and alpha in a worker of its
// own, started from a blob: URL that the site's CSP refuses unless told of a file.
Object.assign(globalThis, { [Symbol.for("mediabunny:workerUrl")]: mediabunnyWorkerUrl });

const post = (reply: DecodeReply, transfer: Transferable[] = []) =>
  self.postMessage(reply, { transfer });

/** Run `job` on the file's video track; `null` when it has none this browser decodes. */
async function withTrack<T>(
  file: File,
  job: (track: InputVideoTrack, startS: number) => Promise<T>,
): Promise<T | null> {
  const input = new Input({
    source: new BlobSource(file),
    formats: [MP4, QTFF, WEBM, MATROSKA],
  });
  try {
    if (!(await input.canRead())) return null;
    const track = await input.getPrimaryVideoTrack();
    if (!track || !(await track.canDecode())) return null;
    // Frames before zero are cut by the file's own edit list, never shown.
    return await job(track, Math.max(await track.getFirstTimestamp(), 0));
  } finally {
    input.dispose();
  }
}

/** Decodes the first frame too: a browser may claim a codec it then fails on. */
function probe(file: File): Promise<VideoInfo | null> {
  return withTrack(file, async (track, startS) => {
    const first = await new VideoSampleSink(track).getSample(startS);
    if (!first) return null;
    first.close();
    const { bestGuessFrameRate } = await track.computeFrameRateMetrics();
    return {
      width: await track.getDisplayWidth(),
      height: await track.getDisplayHeight(),
      // A lone frame has no rate: the same stand-in as `parseProbe`.
      fps: Number.isFinite(bestGuessFrameRate) && bestGuessFrameRate > 0 ? bestGuessFrameRate : 25,
      durationS: (await track.computeDuration()) - startS,
    };
  });
}

async function decode(id: number, job: Extract<WebCodecsJob, { type: "decode" }>): Promise<void> {
  const { file, times, width, height } = job;
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d", { willReadFrequently: true })!;
  context.imageSmoothingQuality = "high";
  await withTrack(file, async (track, startS) => {
    const samples = new VideoSampleSink(track).samplesAtTimestamps(times.map((t) => startS + t));
    for await (const sample of samples) {
      if (!sample) throw new Error(`${file.name} has a gap in its video`);
      context.clearRect(0, 0, width, height);
      sample.draw(context, 0, 0, width, height);
      sample.close();
      const rgba = new Uint8Array(context.getImageData(0, 0, width, height).data.buffer);
      post({ id, kind: "frame", rgba }, [rgba.buffer]);
    }
  });
}

self.addEventListener("message", ({ data }: MessageEvent<WebCodecsJob & { id: number }>) => {
  const { id } = data;
  const job = data.type === "probe" ? probe(data.file) : decode(id, data);
  job.then(
    (value) => post({ id, kind: "result", value }),
    (error: unknown) => post({ id, kind: "error", message: String(error) }),
  );
});
