import { describe, expect, it } from "vitest";
import { clampEnd, isCompleteDate } from "./date";

describe("clampEnd", () => {
  it("結束日期早於起始日期時改成起始日期", () => {
    expect(clampEnd("2026-12-13", "2026-12-01")).toBe("2026-12-13");
  });

  it("結束日期不早於起始日期時不變", () => {
    expect(clampEnd("2026-12-13", "2026-12-13")).toBe("2026-12-13");
    expect(clampEnd("2026-12-13", "2026-12-20")).toBe("2026-12-20");
  });

  it("結束日期空白時不變", () => {
    expect(clampEnd("2026-12-13", "")).toBe("");
  });
});

describe("isCompleteDate", () => {
  it("年份輸入到一半或空白時不算完成", () => {
    expect(isCompleteDate("0002-12-13")).toBe(false);
    expect(isCompleteDate("")).toBe(false);
    expect(isCompleteDate("2026-12-13")).toBe(true);
  });
});
