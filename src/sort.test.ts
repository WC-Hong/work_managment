import { describe, expect, it } from "vitest";
import { applySort, nextSort, NO_SORT, sortArrow } from "./sort";
import type { WorkSummary } from "./api";

describe("nextSort", () => {
  it("cycles ascending → descending → default on the same column", () => {
    const asc = nextSort(NO_SORT, "name");
    expect(asc).toEqual({ column: "name", direction: "asc" });
    const desc = nextSort(asc, "name");
    expect(desc).toEqual({ column: "name", direction: "desc" });
    expect(nextSort(desc, "name")).toEqual(NO_SORT);
  });

  it("starts a different column from ascending", () => {
    const desc = nextSort(nextSort(NO_SORT, "name"), "name");
    expect(nextSort(desc, "startDate")).toEqual({ column: "startDate", direction: "asc" });
  });
});

describe("sortArrow", () => {
  it("shows ↓ ascending, ↑ descending and nothing elsewhere", () => {
    expect(sortArrow({ column: "name", direction: "asc" }, "name")).toBe("↓");
    expect(sortArrow({ column: "name", direction: "desc" }, "name")).toBe("↑");
    expect(sortArrow({ column: "name", direction: "asc" }, "note")).toBe("");
    expect(sortArrow(NO_SORT, "name")).toBe("");
  });
});

const row = (workId: number, patch: Partial<WorkSummary>): WorkSummary => ({
  workId,
  name: "",
  startDate: "2026-01-01",
  endDate: "2026-01-01",
  urgency: 2,
  status: 0,
  estimateHours: 0,
  progress: 0,
  note: null,
  ...patch,
});

describe("applySort", () => {
  const works = [
    row(1, { urgency: 3, estimateHours: 9, note: "b" }),
    row(3, { urgency: 0, estimateHours: 170, note: null }),
    row(2, { urgency: 2, estimateHours: 40, note: "a" }),
  ];
  const ids = (ws: WorkSummary[]) => ws.map((w) => w.workId);

  it("defaults to work_id descending", () => {
    expect(ids(applySort(works, NO_SORT))).toEqual([3, 2, 1]);
  });

  it("sorts urgency by its stored number", () => {
    expect(ids(applySort(works, { column: "urgency", direction: "asc" }))).toEqual([3, 2, 1]);
    expect(ids(applySort(works, { column: "urgency", direction: "desc" }))).toEqual([1, 2, 3]);
  });

  it("sorts estimate by hours, not by its text", () => {
    expect(ids(applySort(works, { column: "estimateHours", direction: "asc" }))).toEqual([1, 2, 3]);
  });

  it("puts empty notes first when ascending", () => {
    expect(ids(applySort(works, { column: "note", direction: "asc" }))).toEqual([3, 2, 1]);
  });

  it("does not mutate its input", () => {
    applySort(works, { column: "urgency", direction: "asc" });
    expect(ids(works)).toEqual([1, 3, 2]);
  });
});
