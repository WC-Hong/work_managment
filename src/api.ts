import { invoke } from "@tauri-apps/api/core";

export type Urgency = 0 | 1 | 2 | 3;
export type Status = 0 | 1 | 2;

export const URGENCY_LABELS: Record<Urgency, string> = {
  0: "Urgent",
  1: "High",
  2: "Normal",
  3: "Low",
};

export const STATUS_LABELS: Record<Status, string> = {
  0: "TODO",
  1: "In Process",
  2: "Done",
};

/** 跟後端相同的連動規則：只改狀態時由狀態決定進度。 */
export function progressForStatus(status: Status, progress: number): number {
  if (status === 0) return 0;
  if (status === 2) return 100;
  return Math.min(Math.max(progress, 1), 99);
}

/** 跟後端相同的連動規則：改進度時由進度決定狀態。 */
export function statusForProgress(progress: number): Status {
  return progress === 0 ? 0 : progress === 100 ? 2 : 1;
}

export interface WorkItemInput {
  content: string;
  done: boolean;
  children: WorkItemInput[];
}

export interface WorkInput {
  name: string;
  startDate: string;
  endDate: string;
  urgency: Urgency;
  status: Status;
  /** 日期改變時由前端重新計算（computeEstimate），使用者可以再手動修改。 */
  estimateHours: number;
  progress: number;
  note: string | null;
  items: WorkItemInput[];
}

export interface WorkSummary {
  workId: number;
  name: string;
  startDate: string;
  endDate: string;
  urgency: Urgency;
  status: Status;
  estimateHours: number;
  progress: number;
  note: string | null;
}

/** 工作板：依目前狀態分成三個群組，已依結束日期、緊急程度排序。 */
export interface Board {
  todo: WorkSummary[];
  inProcess: WorkSummary[];
  done: WorkSummary[];
}

/** 甘特圖的一天。`off` 為 true 時是週末或被放假涵蓋。 */
export interface GanttDay {
  date: string;
  off: boolean;
  /** 放假原因：國定假日寫節日名稱，平日的自己的放假寫原因，其他為 null。 */
  label: string | null;
}

/** `overdue`：目前狀態不是 Done，而且結束日期早於今天。 */
export type GanttWork = WorkSummary & { overdue: boolean };

export interface OverdueWork {
  workId: number;
  endDate: string;
}

/** 甘特圖：視窗內的每一天，以及跟視窗重疊的所有工作（已依起始日期、緊急程度、名稱排序）。 */
export interface Gantt {
  days: GanttDay[];
  works: GanttWork[];
  /** 全部超時的工作（包含視窗外的），依結束日期由近到遠排序。 */
  overdue: OverdueWork[];
}

export interface WorkItem {
  itemId: number;
  content: string;
  done: boolean;
  children: WorkItem[];
}

export interface WorkDetail extends WorkSummary {
  items: WorkItem[];
}

export type WorkPatch =
  | { field: "dates"; value: { startDate: string; endDate: string; estimateHours: number } }
  | { field: "urgency"; value: Urgency }
  | { field: "status"; value: Status }
  | { field: "estimate"; value: number }
  | { field: "progress"; value: number };

export interface SearchQuery {
  name: string;
  content: string;
  note: string;
  urgency: Urgency | null;
  status: Status | null;
  startDate: string | null;
  endDate: string | null;
}

export interface DayOffInput {
  startDate: string;
  endDate: string;
  reason: string;
}

export const api = {
  listWorks: () => invoke<WorkSummary[]>("list_works"),
  searchWorks: (query: SearchQuery) => invoke<WorkSummary[]>("search_works", { query }),
  board: () => invoke<Board>("board"),
  gantt: (from: string) => invoke<Gantt>("gantt", { from }),
  /** 整段平移，工作天數不變，回傳 [start, end]。 */
  shiftDates: (start: string, end: string, deltaDays: number) =>
    invoke<[string, string]>("shift_dates", { start, end, deltaDays }),
  computeEstimate: (start: string, end: string) => invoke<number>("compute_estimate", { start, end }),
  getWork: (workId: number) => invoke<WorkDetail>("get_work", { workId }),
  createWork: (input: WorkInput) => invoke<number>("create_work", { input }),
  updateWork: (workId: number, input: WorkInput) => invoke<void>("update_work", { workId, input }),
  patchWork: (workId: number, patch: WorkPatch) => invoke<void>("patch_work", { workId, patch }),
  addDayOff: (input: DayOffInput) => invoke<number>("add_day_off", { input }),
  syncPublicHolidays: () => invoke<void>("sync_public_holidays"),
  exportDb: (path: string) => invoke<void>("export_db", { path }),
  checkImport: (path: string) => invoke<void>("check_import", { path }),
  importDb: (path: string) => invoke<string>("import_db", { path }),
  deleteWork: (workId: number) => invoke<void>("delete_work", { workId }),
};
