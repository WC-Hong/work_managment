// 預估工時的文字格式。資料庫只存小時數；這裡負責解析與顯示。
// 1d = 8h、1w = 5d、1m = 4w、1y = 12m。

const HOURS: Record<string, number> = {
  h: 1,
  d: 8,
  w: 40,
  m: 160,
  y: 1920,
};

const UNITS_DESC = ["y", "m", "w", "d"] as const;

const TOKEN = /^(\d+(?:\.\d+)?)([hdwmy]?)$/;

/** 解析 `1d 1h`、`1.5d`、`12`（沒寫單位就當小時）。不合法時回傳 null。 */
export function parseEstimate(text: string): number | null {
  const tokens = text.trim().split(/\s+/).filter(Boolean);
  if (tokens.length === 0) return null;
  let hours = 0;
  for (const token of tokens) {
    const m = TOKEN.exec(token);
    if (!m) return null;
    hours += Number(m[1]) * HOURS[m[2] || "h"];
  }
  return round(hours);
}

/** 從最大單位開始拆，值為 0 的單位不顯示；小數的小時照原樣保留。 */
export function formatEstimate(hours: number): string {
  let rest = round(hours);
  const parts: string[] = [];
  for (const unit of UNITS_DESC) {
    const n = Math.floor(rest / HOURS[unit]);
    if (n > 0) {
      parts.push(`${n}${unit}`);
      rest = round(rest - n * HOURS[unit]);
    }
  }
  if (rest > 0 || parts.length === 0) parts.push(`${rest}h`);
  return parts.join(" ");
}

// 避免 0.1 + 0.2 之類的浮點誤差出現在畫面上。
function round(n: number): number {
  return Math.round(n * 10000) / 10000;
}
