import { describe, expect, it } from "vitest";
import { dayIndexAt, hiddenCounts, monthGridStart, placeSegments, Segment, workSegments } from "./calendarLayout";
import { addDays } from "./ganttLayout";

describe("monthGridStart", () => {
  it("該月 1 號所在那週的週日", () => {
    // 2026-01-01 是週四。
    expect(monthGridStart("2026-01-20")).toBe("2025-12-28");
    // 2026-12-01 是週二。
    expect(monthGridStart("2026-12-31")).toBe("2026-11-29");
  });

  it("1 號是週日時就從 1 號開始", () => {
    expect(monthGridStart("2026-02-14")).toBe("2026-02-01");
  });

  it("1 號是週六時從前一個週日開始", () => {
    // 2026-08-01 是週六。
    expect(monthGridStart("2026-08-01")).toBe("2026-07-26");
  });
});

/** 2026-01 的格子：2025-12-28（日）起 42 天，週末放假，另外 2026-01-07（三）放假。 */
const FROM = "2025-12-28";
const days = Array.from({ length: 42 }, (_, i) => {
  const date = addDays(FROM, i);
  return { date, off: i % 7 === 0 || i % 7 === 6 || date === "2026-01-07" };
});

describe("workSegments", () => {
  it("跨週時在週末斷開，每週各一段", () => {
    // 2026-01-01（四）到 01-06（二）：第 0 週的四、五，第 1 週的一、二。
    expect(workSegments(days, { startDate: "2026-01-01", endDate: "2026-01-06" })).toEqual([
      { week: 0, start: 4, end: 5, isStart: true, isEnd: false },
      { week: 1, start: 1, end: 2, isStart: false, isEnd: true },
    ]);
  });

  it("遇到週中的放假也斷開", () => {
    expect(workSegments(days, { startDate: "2026-01-05", endDate: "2026-01-09" })).toEqual([
      { week: 1, start: 1, end: 2, isStart: true, isEnd: false },
      { week: 1, start: 4, end: 5, isStart: false, isEnd: true },
    ]);
  });

  it("開始、結束日期在 42 天外時沒有把手", () => {
    expect(workSegments(days, { startDate: "2025-12-01", endDate: "2026-03-01" })[0]).toEqual({
      week: 0,
      start: 1,
      end: 5,
      isStart: false,
      isEnd: false,
    });
    expect(workSegments(days, { startDate: "2025-12-01", endDate: "2026-03-01" })).toHaveLength(7); // 6 週，第 1 週被 01-07 切成兩段
  });

  it("整段都在放假的日子時沒有任何段", () => {
    expect(workSegments(days, { startDate: "2026-01-10", endDate: "2026-01-11" })).toEqual([]);
    expect(workSegments(days, { startDate: "2026-01-07", endDate: "2026-01-07" })).toEqual([]);
  });

  it("完全在 42 天外時沒有任何段", () => {
    expect(workSegments(days, { startDate: "2026-03-02", endDate: "2026-03-03" })).toEqual([]);
  });
});

describe("placeSegments", () => {
  const seg = (week: number, start: number, end: number): Segment => ({ week, start, end, isStart: true, isEnd: true });
  const lanes = (works: Segment[][]) => placeSegments(works).map((p) => [p.work, p.week, p.start, p.lane]);

  it("不重疊時共用最上面那一層", () => {
    expect(lanes([[seg(0, 1, 2)], [seg(0, 3, 5)]])).toEqual([
      [0, 0, 1, 0],
      [1, 0, 3, 0],
    ]);
  });

  it("重疊時往下一層，之後的工作放到最上面還空著的那一層", () => {
    expect(lanes([[seg(0, 1, 3)], [seg(0, 3, 4)], [seg(0, 4, 5)]])).toEqual([
      [0, 0, 1, 0],
      [1, 0, 3, 1],
      [2, 0, 4, 0],
    ]);
  });

  it("同一件工作在同一週被切開的幾段放在同一層", () => {
    // 工作 1 的第一段可以放第 0 層，但第二段跟工作 0 重疊，所以整組放第 1 層。
    expect(lanes([[seg(0, 4, 5)], [seg(0, 1, 2), seg(0, 4, 5)]])).toEqual([
      [0, 0, 4, 0],
      [1, 0, 1, 1],
      [1, 0, 4, 1],
    ]);
  });

  it("每週各自分配", () => {
    expect(lanes([[seg(0, 1, 5), seg(1, 1, 5)], [seg(0, 1, 5)], [seg(1, 1, 2)]])).toEqual([
      [0, 0, 1, 0],
      [0, 1, 1, 0],
      [1, 0, 1, 1],
      [2, 1, 1, 1],
    ]);
  });
});

describe("hiddenCounts", () => {
  const at = (work: number, week: number, start: number, end: number, lane: number) => ({
    work,
    week,
    start,
    end,
    lane,
    isStart: true,
    isEnd: true,
  });

  it("每天被藏起來（層數超過可顯示層數）的工作數", () => {
    const placed = [at(0, 0, 1, 3, 0), at(1, 0, 2, 4, 1), at(2, 0, 3, 3, 2), at(3, 1, 0, 0, 5)];
    const counts = hiddenCounts(placed, 1);
    expect(counts).toHaveLength(42);
    expect(counts.slice(0, 7)).toEqual([0, 0, 1, 2, 1, 0, 0]);
    expect(counts[7]).toBe(1);
    expect(hiddenCounts(placed, 3).slice(0, 7)).toEqual([0, 0, 0, 0, 0, 0, 0]);
  });
});

describe("dayIndexAt", () => {
  // 格子區左上角在 (100, 50)，每格 100 × 80。
  const grid = { left: 100, top: 50, width: 700, height: 480 };

  it("列、欄換算成第幾天", () => {
    expect(dayIndexAt(150, 60, grid)).toBe(0);
    expect(dayIndexAt(799, 529, grid)).toBe(41);
    // 第 2 列、第 3 欄。
    expect(dayIndexAt(450, 50 + 80 * 2 + 1, grid)).toBe(17);
  });

  it("超出格子區時限制在範圍內", () => {
    expect(dayIndexAt(0, 0, grid)).toBe(0);
    expect(dayIndexAt(9999, 9999, grid)).toBe(41);
    expect(dayIndexAt(9999, 60, grid)).toBe(6);
    expect(dayIndexAt(0, 9999, grid)).toBe(35);
  });
});
