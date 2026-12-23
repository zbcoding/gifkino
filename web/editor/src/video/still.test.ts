// Which WebP and AVIF files the browser decodes as one frame. A moving one
// taken for a still would lose every frame but the first without a word.

import { describe, expect, test } from "vite-plus/test";
import { isAnimated } from "./still";

/** `text` as bytes, with `flags` at a WebP's extended-header offset. */
const header = (text: string, flags = 0) => {
  const bytes = new Uint8Array(32);
  bytes.set(new TextEncoder().encode(text));
  bytes[20] = flags;
  return bytes;
};

describe("isAnimated", () => {
  test("WebP: only the extended header's animation flag counts", () => {
    expect(isAnimated(header("RIFF\0\0\0\0WEBPVP8X", 0x02))).toBe(true);
    expect(isAnimated(header("RIFF\0\0\0\0WEBPVP8X", 0x12))).toBe(true);
    expect(isAnimated(header("RIFF\0\0\0\0WEBPVP8X", 0x10))).toBe(false);
    // Without that header the same byte is image data.
    expect(isAnimated(header("RIFF\0\0\0\0WEBPVP8 ", 0x02))).toBe(false);
    expect(isAnimated(header("RIFF\0\0\0\0WEBPVP8L", 0x02))).toBe(false);
  });

  test("AVIF: a sequence names itself in the major brand", () => {
    expect(isAnimated(header("\0\0\0\x20ftypavis"))).toBe(true);
    expect(isAnimated(header("\0\0\0\x20ftypavif"))).toBe(false);
  });

  test("a file too short to say is not animated", () => {
    expect(isAnimated(new Uint8Array(0))).toBe(false);
  });
});
