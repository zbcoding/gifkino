// What decodes a video for the import: the browser's own decoder
// (`webcodecs.ts`) or ffmpeg.wasm (`ffmpeg.ts`), each in a worker of its own.

import type { ImportPlan } from "./plan";

/** Takes one frame's raw RGBA, `width * height * 4` bytes of the plan's size. */
export type FrameSink = (rgba: Uint8Array<ArrayBuffer>) => void;

export interface VideoReader {
  /** Decode exactly `plan`; resolves to the frames walked, the dropped ones included. */
  decode(file: File, plan: ImportPlan, onFrame: FrameSink): Promise<number>;
  /** `count` frames spread across what the plan takes, at its output size. */
  sample(file: File, plan: ImportPlan, count: number, onFrame: FrameSink): Promise<void>;
  /** Stop whatever is running; its promise rejects with `Cancelled`. */
  cancel(): void;
}

/** Thrown out of a decode the user cancelled. */
export class Cancelled extends Error {}

/** The worker could not read or decode the file. */
export class DecodeError extends Error {}

/** What a decoding worker answers a job with: any number of frames, then one of the others. */
export type DecodeReply =
  | { id: number; kind: "frame"; rgba: Uint8Array<ArrayBuffer> }
  | { id: number; kind: "result"; value: unknown }
  | { id: number; kind: "error"; message: string };

interface Pending {
  resolve(value: unknown): void;
  reject(error: Error): void;
  onFrame?: FrameSink;
}

/** The page's side of a decoding worker, started on its first job. */
export class DecodeWorker<Job extends object> {
  private readonly start: () => Worker;
  private worker: Worker | null = null;
  private readonly pending = new Map<number, Pending>();
  private nextId = 1;

  constructor(start: () => Worker) {
    this.start = start;
  }

  run<T>(job: Job, onFrame?: FrameSink): Promise<T> {
    const id = this.nextId++;
    const { promise, resolve, reject } = Promise.withResolvers<T>();
    this.pending.set(id, { resolve: resolve as Pending["resolve"], reject, onFrame });
    this.worker ??= this.listen(this.start());
    this.worker.postMessage({ ...job, id });
    return promise;
  }

  /** A decode cannot be interrupted, so the worker goes; the next job starts a fresh one. */
  cancel(): void {
    this.stop(new Cancelled());
  }

  private listen(worker: Worker): Worker {
    worker.addEventListener("message", ({ data: reply }: MessageEvent<DecodeReply>) => {
      const job = this.pending.get(reply.id);
      if (!job) return;
      if (reply.kind === "frame") return job.onFrame?.(reply.rgba);
      this.pending.delete(reply.id);
      if (reply.kind === "error") job.reject(new DecodeError(reply.message));
      else job.resolve(reply.value);
    });
    worker.addEventListener("error", (event) => {
      this.stop(new DecodeError(event.message || "The video decoder crashed"));
    });
    return worker;
  }

  private stop(reason: Error): void {
    this.worker?.terminate();
    this.worker = null;
    for (const job of this.pending.values()) job.reject(reason);
    this.pending.clear();
  }
}
