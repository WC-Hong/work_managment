// 日曆的版面計算。日期一律是 YYYY-MM-DD 字串，沿用甘特圖以 UTC 計算的日期函式。

import { addDays } from "./ganttLayout";

/** 日曆固定顯示 6 週，一週 7 天、從週日開始。 */
export const WEEKS = 6;
export const WEEK_DAYS = 7;
export const CALENDAR_DAYS = WEEKS * WEEK_DAYS;

/** 格子的第一天：`month`（該月任一天）1 號所在那週的週日。 */
export function monthGridStart(month: string): string {
  const first = `${month.slice(0, 7)}-01`;
  const [y, m] = first.split("-").map(Number);
  return addDays(first, -new Date(Date.UTC(y, m - 1, 1)).getUTCDay());
}

/** 一件工作在某一週裡連續、不放假的一段。`start`、`end` 是星期幾（0 = 週日），兩端都算。 */
export interface Segment {
  week: number;
  start: number;
  end: number;
  /** 這一段的第一格是工作的開始日期，要畫拉開始日期的把手。 */
  isStart: boolean;
  /** 這一段的最後一格是工作的結束日期，要畫拉結束日期的把手。 */
  isEnd: boolean;
}

/** 把工作切成每週的長條段：遇到週的邊界或放假的日子（`off`）就斷開。 */
export function workSegments(
  days: { date: string; off: boolean }[],
  range: { startDate: string; endDate: string },
): Segment[] {
  const segments: Segment[] = [];
  let current: Segment | null = null;
  days.forEach((d, i) => {
    const week = Math.floor(i / WEEK_DAYS);
    const col = i % WEEK_DAYS;
    const painted = !d.off && range.startDate <= d.date && d.date <= range.endDate;
    if (!painted || current?.week !== week) current = null;
    if (!painted) return;
    if (current) {
      current.end = col;
    } else {
      current = { week, start: col, end: col, isStart: d.date === range.startDate, isEnd: false };
      segments.push(current);
    }
    current.isEnd = d.date === range.endDate;
  });
  return segments;
}

/** 放到某一層的長條段；`work` 是工作在輸入陣列中的位置。 */
export type Placed = Segment & { work: number; lane: number };

/**
 * 依工作的順序，每週各自把每件工作的段放到最上面、跟同層已有的段不重疊的那一層；
 * 同一件工作在同一週的幾段放在同一層。
 */
export function placeSegments(works: Segment[][]): Placed[] {
  // 每週每一層已被佔用的格子。
  const taken: boolean[][][] = Array.from({ length: WEEKS }, () => []);
  const placed: Placed[] = [];
  works.forEach((segments, work) => {
    for (let week = 0; week < WEEKS; week++) {
      const group = segments.filter((s) => s.week === week);
      if (group.length === 0) continue;
      const lanes = taken[week];
      const fits = (lane: number) => group.every((s) => !lanes[lane]?.slice(s.start, s.end + 1).some(Boolean));
      let lane = 0;
      while (!fits(lane)) lane++;
      lanes[lane] ??= Array(WEEK_DAYS).fill(false);
      for (const s of group) {
        lanes[lane].fill(true, s.start, s.end + 1);
        placed.push({ ...s, work, lane });
      }
    }
  });
  return placed;
}

/** 每天有幾件工作放在第 `visibleLanes` 層以下、格子裡畫不下。 */
export function hiddenCounts(placed: Placed[], visibleLanes: number): number[] {
  const counts = Array(CALENDAR_DAYS).fill(0);
  for (const p of placed) {
    if (p.lane < visibleLanes) continue;
    for (let col = p.start; col <= p.end; col++) counts[p.week * WEEK_DAYS + col]++;
  }
  return counts;
}

/** 游標所在的格子是 42 天中的第幾天；超出格子區時限制在範圍內。 */
export function dayIndexAt(
  x: number,
  y: number,
  grid: { left: number; top: number; width: number; height: number },
): number {
  const clamp = (n: number, max: number) => Math.min(Math.max(n, 0), max);
  const col = clamp(Math.floor(((x - grid.left) / grid.width) * WEEK_DAYS), WEEK_DAYS - 1);
  const row = clamp(Math.floor(((y - grid.top) / grid.height) * WEEKS), WEEKS - 1);
  return row * WEEK_DAYS + col;
}
