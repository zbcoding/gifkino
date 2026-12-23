// Still AVIF images, which the core's decoders do not read and the browser does.

import type { FrameSource } from "../worker/protocol";

/** gifkino-wasm `STILL_DELAY_CS`. */
const STILL_DELAY_CS = 10;

/** `file` as one frame when it is a still AVIF, else `null`. */
export async function decodeStill(file: File): Promise<FrameSource | null> {
  if (!/\.avif$/i.test(file.name)) return null;
  if (isSequence(new Uint8Array(await file.slice(0, 12).arrayBuffer()))) return null;
  const bitmap = await createImageBitmap(file);
  const { width, height } = bitmap;
  const context = new OffscreenCanvas(width, height).getContext("2d")!;
  context.drawImage(bitmap, 0, 0);
  bitmap.close();
  const rgba = new Uint8Array(context.getImageData(0, 0, width, height).data.buffer);
  return { kind: "rgba", width, height, frames: [{ rgba, delayCs: STILL_DELAY_CS }] };
}

/** Whether an AVIF's opening bytes say it moves: its major brand is then "avis". */
export function isSequence(header: Uint8Array): boolean {
  return String.fromCharCode(...header.subarray(4, 12)) === "ftypavis";
}
