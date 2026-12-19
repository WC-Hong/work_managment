import { describe, expect, it } from "vitest";
import { snapEdge, visibleLabels, windowStart } from "./ganttLayout";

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

describe("snapEdge", () => {
  // 從週一開始的 21 天，週末放假：5、6、12、13、19、20 是假日。
  const days = Array.from({ length: 21 }, (_, i) => ({ off: i % 7 >= 5 }));

  it("落在假日時沿拖曳方向找下一個工作天", () => {
    // 開始日期從 0 往右拉到週六（5），跳到週一（7）。
    expect(snapEdge(days, { edge: "start", index: 5, origin: 0, other: 10 })).toBe(7);
    // 結束日期從 10 往左拉到週日（6），跳到週五（4）。
    expect(snapEdge(days, { edge: "end", index: 6, origin: 10, other: 0 })).toBe(4);
  });

  it("不是假日時照原樣", () => {
    expect(snapEdge(days, { edge: "end", index: 9, origin: 3, other: 0 })).toBe(9);
  });

  it("下一個工作天在畫面外時，往反方向找畫面內最近的工作天", () => {
    expect(snapEdge(days, { edge: "end", index: 20, origin: 15, other: 14 })).toBe(18);
    // 畫面從週六開始，開始日期往左拉到第一格。
    const fromSaturday = Array.from({ length: 21 }, (_, i) => ({ off: i % 7 <= 1 }));
    expect(snapEdge(fromSaturday, { edge: "start", index: 0, origin: 3, other: 10 })).toBe(2);
  });

  it("開始日期最多拉到結束日期，結束日期最少拉到開始日期", () => {
    expect(snapEdge(days, { edge: "start", index: 15, origin: 1, other: 9 })).toBe(9);
    expect(snapEdge(days, { edge: "end", index: 1, origin: 9, other: 3 })).toBe(3);
    // 另一端在畫面外時不受影響。
    expect(snapEdge(days, { edge: "start", index: 16, origin: 1, other: 30 })).toBe(16);
  });

  it("往右拉到假日但結束日期就在那段假日裡時，往回找工作天", () => {
    // 結束日期是週日（13）；開始日期拉到週六（12），右邊到結束日期為止都沒有工作天，退回週五（11）。
    expect(snapEdge(days, { edge: "start", index: 12, origin: 8, other: 13 })).toBe(11);
  });
});
