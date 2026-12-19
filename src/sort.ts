import type { WorkSummary } from "./api";

export type SortColumn = Exclude<keyof WorkSummary, "workId">;

/** 一次只依一個欄位排序；column 為 null 時是預設排序（work_id 由大到小）。 */
export type SortState = { column: null; direction: null } | { column: SortColumn; direction: "asc" | "desc" };

export const NO_SORT: SortState = { column: null, direction: null };

/** 同一欄位依序：遞增 → 遞減 → 預設；換欄位時從遞增開始。 */
export function nextSort(state: SortState, column: SortColumn): SortState {
  if (state.column !== column) return { column, direction: "asc" };
  return state.direction === "asc" ? { column, direction: "desc" } : NO_SORT;
}

export function sortArrow(state: SortState, column: SortColumn): string {
  if (state.column !== column) return "";
  return state.direction === "asc" ? "↓" : "↑";
}

function compare(a: WorkSummary[SortColumn], b: WorkSummary[SortColumn]): number {
  if (a === b) return 0;
  if (a === null) return -1;
  if (b === null) return 1;
  if (typeof a === "number" && typeof b === "number") return a - b;
  return String(a).localeCompare(String(b));
}

export function applySort(works: WorkSummary[], state: SortState): WorkSummary[] {
  const byDefault = (a: WorkSummary, b: WorkSummary) => b.workId - a.workId;
  const { column, direction } = state;
  if (column === null) return [...works].sort(byDefault);
  const sign = direction === "asc" ? 1 : -1;
  return [...works].sort((a, b) => sign * compare(a[column], b[column]) || byDefault(a, b));
}
