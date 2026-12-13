import { describe, expect, it } from "vitest";
import { formatEstimate, parseEstimate } from "./estimate";

describe("parseEstimate", () => {
  it.each([
    ["1d 1h", 9],
    ["1.5d", 12],
    ["12", 12],
    ["2.5", 2.5],
    ["1w", 40],
    ["1m", 160],
    ["1y", 1920],
    ["1m 1d 2h", 170],
    ["  3h  ", 3],
    ["0", 0],
  ])("%s → %d hours", (text, hours) => {
    expect(parseEstimate(text)).toBe(hours);
  });

  it.each(["", "   ", "abc", "1x", "-1", "1d -2h", "1..5d", "d", "1d2"])("rejects %j", (text) => {
    expect(parseEstimate(text)).toBeNull();
  });
});

describe("formatEstimate", () => {
  it.each([
    [9, "1d 1h"],
    [170, "1m 1d 2h"],
    [0, "0h"],
    [8, "1d"],
    [40, "1w"],
    [1920, "1y"],
    [2.5, "2.5h"],
    [12.5, "1d 4.5h"],
    [1920 + 160 + 40 + 8 + 1, "1y 1m 1w 1d 1h"],
  ])("%d hours → %s", (hours, text) => {
    expect(formatEstimate(hours)).toBe(text);
  });

  it("round-trips through parseEstimate", () => {
    expect(parseEstimate(formatEstimate(170))).toBe(170);
  });
});
