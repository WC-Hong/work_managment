// 甘特圖的日期計算。日期一律是 YYYY-MM-DD 字串，用 UTC 計算避免時區與日光節約時間的影響。

/** 甘特圖一次顯示的天數（上週＋本週＋下週）。 */
export const GANTT_DAYS = 21;

const WEEKDAYS = ["日", "一", "二", "三", "四", "五", "六"];

function toUtc(date: string): Date {
  const [y, m, d] = date.split("-").map(Number);
  return new Date(Date.UTC(y, m - 1, d));
}

export function addDays(date: string, days: number): string {
  const d = toUtc(date);
  d.setUTCDate(d.getUTCDate() + days);
  return d.toISOString().slice(0, 10);
}

/** 兩個日期相差幾天（b − a）。 */
export function daysBetween(a: string, b: string): number {
  return Math.round((toUtc(b).getTime() - toUtc(a).getTime()) / 86_400_000);
}

/** 視窗的第一天：`base` 所在週的前一週的週一（每週從週一開始）。 */
export function windowStart(base: string): string {
  const sinceMonday = (toUtc(base).getUTCDay() + 6) % 7;
  return addDays(base, -sinceMonday - 7);
}

/** 表頭的日期，例如 `12/18(五)`。 */
export function dayHeader(date: string): string {
  return `${date.slice(5, 7)}/${date.slice(8, 10)}(${WEEKDAYS[toUtc(date).getUTCDay()]})`;
}

/** 相同原因的連續日子只在最左邊看得到的那一格寫原因；被 null 或不同的原因隔開時重新寫。 */
export function visibleLabels(days: { label: string | null }[]): (string | null)[] {
  return days.map((d, i) => (d.label !== null && (i === 0 || days[i - 1].label !== d.label) ? d.label : null));
}

/** 從第 `index` 天起，原因相同的連續天數。 */
export function labelRun(days: { label: string | null }[], index: number): number {
  let n = 1;
  while (index + n < days.length && days[index + n].label === days[index].label) n++;
  return n;
}

export interface EdgeDrag {
  /** 拉的是開始日期還是結束日期。 */
  edge: "start" | "end";
  /** 滑鼠所在的格子，已限制在畫面內。 */
  index: number;
  /** 拉之前這一端所在的格子，用來判斷拖曳方向。 */
  origin: number;
  /** 另一端所在的格子，可以在畫面外。 */
  other: number;
}

/**
 * 拉色塊邊緣時這一端要落在哪一格：開始日期最多到結束日期、結束日期最少到開始日期；
 * 落在假日時沿拖曳方向找下一個工作天，那個方向在畫面內（及另一端之前）找不到時往反方向找。
 */
export function snapEdge(days: { off: boolean }[], { edge, index, origin, other }: EdgeDrag): number {
  const [lo, hi] = edge === "start" ? [0, Math.min(other, days.length - 1)] : [Math.max(other, 0), days.length - 1];
  const target = Math.min(Math.max(index, lo), hi);
  if (!days[target]?.off || target === origin) return target;
  const direction = target > origin ? 1 : -1;
  for (const step of [direction, -direction]) {
    for (let i = target + step; i >= lo && i <= hi; i += step) {
      if (!days[i].off) return i;
    }
  }
  return target;
}
