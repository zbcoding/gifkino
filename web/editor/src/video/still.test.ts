// Which AVIF files the browser decodes as one frame. A moving one taken for a
// still would lose every frame but the first without a word.

import { expect, test } from "vite-plus/test";
import { isSequence } from "./still";

test("an AVIF sequence names itself in the major brand", () => {
  const header = (text: string) => new TextEncoder().encode(text);
  expect(isSequence(header("\0\0\0\x20ftypavis"))).toBe(true);
  expect(isSequence(header("\0\0\0\x20ftypavif"))).toBe(false);
  expect(isSequence(new Uint8Array(0))).toBe(false);
});
