import { describe, expect, it } from "vitest";
import { windowStart } from "./ganttLayout";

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
