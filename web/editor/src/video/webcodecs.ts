// The browser's own video decoder (WebCodecs), tried before ffmpeg: nothing
// to download, and hardware-accelerated where the machine can.

import { frameTimes, sampleTimes } from "./plan";
import type { VideoInfo } from "./plan";
import { DecodeWorker } from "./reader";
import type { VideoReader } from "./reader";
import type { WebCodecsJob } from "./webcodecs.worker";

const worker = new DecodeWorker<WebCodecsJob>(
  () => new Worker(new URL("./webcodecs.worker.ts", import.meta.url), { type: "module" }),
);

/** What `file` is; `null` when this browser cannot read or decode it. */
export async function probeInBrowser(file: File): Promise<VideoInfo | null> {
  if (!("VideoDecoder" in globalThis)) return null;
  return worker.run<VideoInfo | null>({ type: "probe", file });
}

export const browserReader: VideoReader = {
  async decode(file, plan, onFrame) {
    const { times, decoded } = frameTimes(plan);
    const { width, height } = plan;
    await worker.run<void>({ type: "decode", file, times, width, height }, onFrame);
    return decoded;
  },
  async sample(file, plan, count, onFrame) {
    const times = sampleTimes(plan, count);
    const { width, height } = plan;
    await worker.run<void>({ type: "decode", file, times, width, height }, onFrame);
  },
  cancel: () => worker.cancel(),
};
