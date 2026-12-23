// Still WebP and AVIF images, which the core's decoders do not read and the
// browser does.

import type { FrameSource } from "../worker/protocol";

/** gifkino-wasm `STILL_DELAY_CS`. */
const STILL_DELAY_CS = 10;

/** `file` as one frame when it is a still WebP or AVIF, else `null`. */
export async function decodeStill(file: File): Promise<FrameSource | null> {
  if (!/\.(webp|avif)$/i.test(file.name)) return null;
  if (isAnimated(new Uint8Array(await file.slice(0, 32).arrayBuffer()))) return null;
  const bitmap = await createImageBitmap(file);
  const { width, height } = bitmap;
  const context = new OffscreenCanvas(width, height).getContext("2d")!;
  context.drawImage(bitmap, 0, 0);
  bitmap.close();
  const rgba = new Uint8Array(context.getImageData(0, 0, width, height).data.buffer);
  return { kind: "rgba", width, height, frames: [{ rgba, delayCs: STILL_DELAY_CS }] };
}

/** Whether a WebP's or AVIF's opening bytes say it moves. */
export function isAnimated(header: Uint8Array): boolean {
  const tag = (at: number) => String.fromCharCode(...header.subarray(at, at + 4));
  const ANIMATION_FLAG = 0x02;
  if (tag(8) === "WEBP") return tag(12) === "VP8X" && (header[20] & ANIMATION_FLAG) !== 0;
  // An ISO file's major brand; an image sequence's is "avis".
  return tag(4) === "ftyp" && tag(8) === "avis";
}
