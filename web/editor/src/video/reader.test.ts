// How a decoding job ends. The import tries ffmpeg after a `DecodeError` and
// stops quietly after `Cancelled`, so taking one for the other either downloads
// ffmpeg for someone who pressed Cancel or gives up on a file it could read.

import { describe, expect, test } from "vite-plus/test";
import { Cancelled, DecodeError, DecodeWorker } from "./reader";
import type { DecodeReply } from "./reader";

class FakeWorker extends EventTarget {
  readonly ids: number[] = [];
  terminated = false;
  postMessage(job: { id: number }): void {
    this.ids.push(job.id);
  }
  terminate(): void {
    this.terminated = true;
  }
  reply(data: DecodeReply): void {
    this.dispatchEvent(new MessageEvent("message", { data }));
  }
}

function decodeWorker() {
  const started: FakeWorker[] = [];
  const worker = new DecodeWorker<{ file: string }>(() => {
    started.push(new FakeWorker());
    return started.at(-1) as unknown as Worker;
  });
  return { worker, started };
}

describe("DecodeWorker", () => {
  test("a size estimate's frames stay out of the import running beside it", async () => {
    const { worker, started } = decodeWorker();
    const frames: Record<string, number[]> = { estimate: [], import: [] };
    const estimate = worker.run({ file: "a" }, (rgba) => frames.estimate.push(rgba[0]));
    const whole = worker.run({ file: "a" }, (rgba) => frames.import.push(rgba[0]));
    const [first, second] = started[0].ids;
    started[0].reply({ id: second, kind: "frame", rgba: Uint8Array.of(2) });
    started[0].reply({ id: first, kind: "frame", rgba: Uint8Array.of(1) });
    started[0].reply({ id: second, kind: "result", value: "import" });
    started[0].reply({ id: first, kind: "result", value: "estimate" });
    expect(await Promise.all([estimate, whole])).toEqual(["estimate", "import"]);
    expect(frames).toEqual({ estimate: [1], import: [2] });
    expect(started).toHaveLength(1);
  });

  test("a failed job and a crashed worker are both a DecodeError", async () => {
    const { worker, started } = decodeWorker();
    const failed = worker.run({ file: "damaged" });
    started[0].reply({ id: started[0].ids[0], kind: "error", message: "bad chunk" });
    await expect(failed).rejects.toBeInstanceOf(DecodeError);

    const crashed = worker.run({ file: "damaged" });
    started[0].dispatchEvent(new Event("error"));
    await expect(crashed).rejects.toBeInstanceOf(DecodeError);
  });

  test("cancelling ends the worker, and the next job gets a fresh one", async () => {
    const { worker, started } = decodeWorker();
    const cancelled = worker.run({ file: "a" });
    worker.cancel();
    await expect(cancelled).rejects.toBeInstanceOf(Cancelled);
    expect(started[0].terminated).toBe(true);

    const next = worker.run({ file: "b" });
    started[1].reply({ id: started[1].ids[0], kind: "result", value: "done" });
    expect(await next).toBe("done");
  });
});
