import { expect, test } from "vite-plus/test";
import { RANGE_LABEL_CHARS, byteSize, fps, frameRuns, timecode } from "./format";
import { estimateText } from "./ui/sidebar";
import { initialState } from "./state";
import { docWith } from "./test-support";

test("the transport clock reads minutes, seconds and tenths", () => {
  expect(timecode(0)).toBe("00:00.0");
  expect(timecode(6789)).toBe("01:07.8");
});

test("fps is the document's average rate, rounded, with no rate for no duration", () => {
  expect(fps(4, 40)).toBe(10);
  expect(fps(3, 10)).toBe(30);
  expect(fps(0, 0)).toBe(0);
});

test("sizes switch unit at a binary megabyte", () => {
  expect(byteSize(1023 * 1024)).toBe("1023 KB");
  expect(byteSize(2 ** 20)).toBe("1 MB");
  expect(byteSize(3 * 2 ** 30)).toBe("3.0 GB");
});

test("the Range button lists 1-based runs and ends in an ellipsis instead of growing", () => {
  const runs = (...spans: [number, number][]) =>
    spans.flatMap(([a, b]) => Array.from({ length: b - a + 1 }, (_, k) => a - 1 + k));
  const max = RANGE_LABEL_CHARS;
  expect(frameRuns(runs([12, 63]), max)).toBe("12–63");
  expect(frameRuns([4], max)).toBe("5");
  expect(frameRuns(runs([124, 2421], [2450, 2642]), max)).toBe("124–2421,2450–2642");
  expect(frameRuns(runs([124, 2421], [2450, 2642], [2700, 2710]), max)).toBe(
    "124–2421,2450–2642,…",
  );
  expect(frameRuns(runs([1240, 2421], [2450, 2642], [2700, 2710]), max)).toBe("1240–2421,…");
  const label = frameRuns(Array.from({ length: 200 }, (_, k) => k * 2), max);
  expect(label.startsWith("1,3,5,") && label.endsWith(",…")).toBe(true);
  expect(label.length).toBeLessThanOrEqual(max);
});

test("an estimate from an older revision stays up, marked as updating", () => {
  const doc = docWith([10], { revision: 5 });
  const state = { ...initialState, doc, estimate: { revision: 4, bytes: 2048 } };
  expect(estimateText(state)).toBe("≈ 2 KB as a GIF (updating…)");
  expect(estimateText({ ...state, estimate: { revision: 5, bytes: 2048 } })).toBe(
    "≈ 2 KB as a GIF",
  );
  expect(estimateText({ ...state, estimate: null })).toBe("sizing…");
});
