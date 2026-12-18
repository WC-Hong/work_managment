import { describe, expect, it } from "vitest";
import { visibleLabels, windowStart } from "./ganttLayout";

describe("windowStart", () => {
  it("任一天都對應到上週一", () => {
    // 2026-12-14（一）– 12-20（日）這一週的每一天，視窗都從 12-07（一）開始。
    for (const day of ["14", "15", "16", "17", "18", "19", "20"]) {
      expect(windowStart(`2026-12-${day}`)).toBe("2026-12-07");
    }
  });

  it("跨月、跨年", () => {
    expect(windowStart("2026-01-01")).toBe("2025-12-22");
    expect(windowStart("2026-03-02")).toBe("2026-02-23");
  });
});

describe("visibleLabels", () => {
  const days = (...labels: (string | null)[]) => labels.map((label) => ({ label }));

  it("連續相同的原因只寫在最左格", () => {
    expect(visibleLabels(days("請假", "請假", "請假"))).toEqual(["請假", null, null]);
  });

  it("被 null 或不同的原因隔開時重新寫一次", () => {
    expect(visibleLabels(days("請假", null, "請假", "勞動節", "請假"))).toEqual([
      "請假",
      null,
      "請假",
      "勞動節",
      "請假",
    ]);
  });

  it("被左邊界切掉的一段寫在畫面上第一格", () => {
    // 視窗外的前一天也是「請假」，但畫面上看不到，所以第一格照寫。
    expect(visibleLabels(days("請假", "請假", null))).toEqual(["請假", null, null]);
  });
});
