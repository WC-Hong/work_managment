/** 本地時區的今天，格式 YYYY-MM-DD（toISOString 是 UTC，台灣早上 8 點前會差一天）。 */
export function today(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

/** 用鍵盤輸入年份時會先出現 0002-… 這種中間值，年份合理才算輸入完成。 */
export function isCompleteDate(value: string): boolean {
  return value !== "" && Number(value.slice(0, 4)) >= 1900;
}

/** 結束日期早於起始日期時，結束日期改成起始日期。 */
export function clampEnd(start: string, end: string): string {
  return end !== "" && end < start ? start : end;
}
