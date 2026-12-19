import { CSSProperties, PointerEvent as ReactPointerEvent, useCallback, useEffect, useRef, useState } from "react";
import { api, CalendarMonth, GanttDay, GanttWork } from "./api";
import {
  CALENDAR_DAYS,
  dayIndexAt,
  hiddenCounts,
  monthGridStart,
  placeSegments,
  WEEK_DAYS,
  WEEKS,
  workSegments,
} from "./calendarLayout";
import { today } from "./date";
import { DayOffForm } from "./DayOffForm";
import { addDays, daysBetween, snapEdge } from "./ganttLayout";
import { WorkForm } from "./WorkForm";

const WEEKDAYS = ["日", "一", "二", "三", "四", "五", "六"];

/** 每一層長條的高度（含間距）、日期列的高度、「+N」列的高度（px），跟 CSS 一致。 */
const LANE_HEIGHT = 28;
const DATE_HEIGHT = 30;
const MORE_HEIGHT = 22;

/** 拉邊緣改開始日期（start）或結束日期（end），或整條平移（move）。 */
type DragMode = "start" | "end" | "move";

interface Drag {
  work: GanttWork;
  mode: DragMode;
  /** 格子區的位置與大小。 */
  grid: { left: number; top: number; width: number; height: number };
  /** 按下時滑鼠所在的格子。 */
  grab: number;
  /** 按下時的格子；拖曳中資料重新整理也不影響計算。 */
  from: string;
  days: GanttDay[];
}

interface Range {
  startDate: string;
  endDate: string;
}

/** 本月 1 號。 */
function thisMonth(): string {
  return `${today().slice(0, 7)}-01`;
}

/** `month`（YYYY-MM-01）前後 `n` 個月的 1 號。 */
function addMonths(month: string, n: number): string {
  const [y, m] = month.split("-").map(Number);
  const index = y * 12 + (m - 1) + n;
  return `${String(Math.floor(index / 12)).padStart(4, "0")}-${String((index % 12) + 1).padStart(2, "0")}-01`;
}

/** 日曆：從週日開始的 6 週月曆格子，每件工作畫成依目前狀態上色的長條，可以拖曳改日期。 */
export function Calendar() {
  const [month, setMonth] = useState(thisMonth);
  const [data, setData] = useState<CalendarMonth | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [addingDayOff, setAddingDayOff] = useState(false);
  const [editingDayOffId, setEditingDayOffId] = useState<number | null>(null);
  const [editingId, setEditingId] = useState<number | null>(null);
  // 點「+N」展開的那一天。
  const [more, setMore] = useState<number | null>(null);
  const [drag, setDrag] = useState<Drag | null>(null);
  // 拖曳中（以及放開後存檔完成前）長條顯示的日期。
  const [preview, setPreview] = useState<(Range & { workId: number }) | null>(null);
  const [visibleLanes, setVisibleLanes] = useState(0);
  const gridRef = useRef<HTMLDivElement>(null);
  // 連續換月份時只採用最後一次查詢的結果。
  const latest = useRef(0);

  const refresh = useCallback(async () => {
    const request = ++latest.current;
    try {
      const next = await api.calendar(month);
      if (request === latest.current) setData(next);
    } catch (err) {
      setError(String(err));
    }
  }, [month]);

  useEffect(() => {
    refresh();
    setMore(null);
  }, [refresh]);

  // 依格子的高度決定每天可以顯示幾層長條，最底下留一列給「+N」。
  useEffect(() => {
    const el = gridRef.current!;
    const observer = new ResizeObserver(() => {
      const rowHeight = el.clientHeight / WEEKS;
      setVisibleLanes(Math.max(Math.floor((rowHeight - DATE_HEIGHT - MORE_HEIGHT) / LANE_HEIGHT), 0));
    });
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const days = data?.days ?? [];
  const from = days[0]?.date ?? monthGridStart(month);
  const works = data?.works ?? [];
  const rangeOf = (w: GanttWork): Range => (preview?.workId === w.workId ? preview : w);
  const placed = days.length ? placeSegments(works.map((w) => workSegments(days, rangeOf(w)))) : [];
  const hidden = hiddenCounts(placed, visibleLanes);

  function beginDrag(e: ReactPointerEvent, work: GanttWork, mode: DragMode) {
    const el = gridRef.current;
    if (e.button !== 0 || !el || days.length !== CALENDAR_DAYS) return;
    e.preventDefault();
    e.stopPropagation();
    // 滑鼠移出視窗後放開也收得到 pointerup。捕捉在整個格子區上，長條隨預覽重新產生也不會遺失。
    el.setPointerCapture(e.pointerId);
    const { left, top, width, height } = el.getBoundingClientRect();
    const grid = { left, top, width, height };
    setDrag({ work, mode, grid, grab: dayIndexAt(e.clientX, e.clientY, grid), from, days });
    setPreview({ workId: work.workId, startDate: work.startDate, endDate: work.endDate });
  }

  // 拖曳中游標限制在 42 天的格子內，不會自動切換月份；放開時才存檔，日期沒變就當成點擊。
  useEffect(() => {
    if (!drag) return;
    const { work: w, mode, grid, grab, from, days } = drag;
    const original: Range = { startDate: w.startDate, endDate: w.endDate };
    let delta = 0;
    let edgeRange = original;
    let moveRequest = 0;

    const show = (r: Range) => setPreview({ workId: w.workId, ...r });

    function resize(index: number): Range {
      const startIndex = daysBetween(from, w.startDate);
      const endIndex = daysBetween(from, w.endDate);
      if (mode === "start") {
        const i = snapEdge(days, { edge: "start", index, origin: startIndex, other: endIndex });
        return { ...original, startDate: addDays(from, i) };
      }
      const i = snapEdge(days, { edge: "end", index, origin: endIndex, other: startIndex });
      return { ...original, endDate: addDays(from, i) };
    }

    function onMove(e: PointerEvent) {
      const index = dayIndexAt(e.clientX, e.clientY, grid);
      if (mode !== "move") {
        edgeRange = resize(index);
        show(edgeRange);
        return;
      }
      if (index - grab === delta) return;
      delta = index - grab;
      const request = ++moveRequest;
      if (delta === 0) return show(original);
      api
        .shiftDates(w.startDate, w.endDate, delta)
        .then(([startDate, endDate]) => request === moveRequest && show({ startDate, endDate }))
        .catch(() => {});
    }

    async function onUp() {
      setDrag(null);
      moveRequest++;
      const unchanged = (r: Range) => r.startDate === w.startDate && r.endDate === w.endDate;
      if (mode === "move" ? delta === 0 : unchanged(edgeRange)) {
        setPreview(null);
        setEditingId(w.workId);
        return;
      }
      try {
        let next = edgeRange;
        let estimateHours = w.estimateHours;
        if (mode === "move") {
          const [startDate, endDate] = await api.shiftDates(w.startDate, w.endDate, delta);
          next = { startDate, endDate };
        }
        if (unchanged(next)) return;
        show(next);
        // 拉邊緣依 ADR 0001 重算預估工時；平移保留原本（可能手動調整過）的值。
        if (mode !== "move") estimateHours = await api.computeEstimate(next.startDate, next.endDate);
        await api.patchWork(w.workId, { field: "dates", value: { ...next, estimateHours } });
      } catch (err) {
        setError(String(err));
      } finally {
        // 失敗時重新取得的資料就是原本的日期，長條回到原位。
        await refresh();
        setPreview(null);
      }
    }

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    return () => {
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
    };
    // 只在開始拖曳時訂閱；格子與資料在按下時記在 drag 裡，refresh 也只隨 month 改變。
  }, [drag]);

  const now = today();
  const [year, monthNumber] = month.split("-").map(Number);

  return (
    <div className={`calendar-view${drag ? ` dragging-${drag.mode}` : ""}`}>
      <div className="toolbar">
        <button type="button" title="上個月" onClick={() => setMonth(addMonths(month, -1))}>
          ‹
        </button>
        <span className="calendar-title">
          {year}年{monthNumber}月
        </span>
        <button type="button" title="下個月" onClick={() => setMonth(addMonths(month, 1))}>
          ›
        </button>
        {month !== thisMonth() && <button onClick={() => setMonth(thisMonth())}>回到本月</button>}
        <span className="spacer" />
        <button className="primary" onClick={() => setCreating(true)}>
          ＋ 新增工作
        </button>
        <button onClick={() => setAddingDayOff(true)}>新增假日</button>
      </div>
      {error && (
        <p className="field-error">
          {error}{" "}
          <button className="link" onClick={() => setError(null)}>
            ✕
          </button>
        </p>
      )}
      <div className="table-card calendar">
        <div className="calendar-weekdays">
          {WEEKDAYS.map((d) => (
            <div key={d}>{d}</div>
          ))}
        </div>
        <div className="calendar-grid" ref={gridRef}>
          {Array.from({ length: WEEKS }, (_, week) => (
            <div key={week} className="calendar-week">
              {days.slice(week * WEEK_DAYS, (week + 1) * WEEK_DAYS).map((d, col) => {
                const index = week * WEEK_DAYS + col;
                return (
                  <div key={d.date} className={dayClass(d, month, now)}>
                    <div className="calendar-date">
                      <span>{Number(d.date.slice(8))}</span>
                    </div>
                    {d.label && (
                      <div className="calendar-label">
                        {d.personalDayOffId !== null ? (
                          <span
                            className="editable"
                            title="點擊修改假日"
                            onClick={() => setEditingDayOffId(d.personalDayOffId)}
                          >
                            {d.label}
                          </span>
                        ) : (
                          <span>{d.label}</span>
                        )}
                      </div>
                    )}
                    {hidden[index] > 0 && (
                      <button type="button" className="link calendar-more" onClick={() => setMore(index)}>
                        +{hidden[index]}
                      </button>
                    )}
                    {more === index && (
                      <DayWorks
                        // 右半邊、下半部的格子往左、往上展開，避免超出畫面。
                        className={`${col >= 4 ? " left" : ""}${week >= 3 ? " up" : ""}`}
                        works={works.filter((w) => w.startDate <= d.date && d.date <= w.endDate)}
                        onOpen={(id) => {
                          setMore(null);
                          setEditingId(id);
                        }}
                        onClose={() => setMore(null)}
                      />
                    )}
                  </div>
                );
              })}
              {placed
                .filter((p) => p.week === week && p.lane < visibleLanes)
                .map((p) => {
                  const w = works[p.work];
                  const style = {
                    "--start": p.start,
                    "--span": p.end - p.start + 1,
                    "--lane": p.lane,
                  } as CSSProperties;
                  return (
                    <div
                      key={`${w.workId}-${p.start}`}
                      className={`calendar-bar status-${w.status}${w.overdue ? " overdue" : ""}`}
                      style={style}
                      title={w.name}
                      onPointerDown={(e) => beginDrag(e, w, "move")}
                    >
                      <span className="calendar-bar-name">{w.name}</span>
                      {p.isStart && (
                        <span className="gantt-handle start" onPointerDown={(e) => beginDrag(e, w, "start")} />
                      )}
                      {p.isEnd && <span className="gantt-handle end" onPointerDown={(e) => beginDrag(e, w, "end")} />}
                    </div>
                  );
                })}
            </div>
          ))}
        </div>
      </div>
      {addingDayOff && <DayOffForm onClose={() => setAddingDayOff(false)} onSaved={refresh} />}
      {editingDayOffId !== null && (
        <DayOffForm dayOffId={editingDayOffId} onClose={() => setEditingDayOffId(null)} onSaved={refresh} />
      )}
      {creating && <WorkForm onClose={() => setCreating(false)} onSaved={refresh} />}
      {editingId !== null && <WorkForm workId={editingId} onClose={() => setEditingId(null)} onSaved={refresh} />}
    </div>
  );
}

function dayClass(d: GanttDay, month: string, now: string): string {
  const outside = d.date.slice(0, 7) !== month.slice(0, 7);
  return `calendar-day${d.off ? " off" : ""}${outside ? " outside" : ""}${d.date === now ? " today" : ""}`;
}

/** 「+N」展開的浮層：當天所有工作，點一件開修改工作視窗；點浮層外面關閉。 */
function DayWorks({
  className,
  works,
  onOpen,
  onClose,
}: {
  className: string;
  works: GanttWork[];
  onOpen: (workId: number) => void;
  onClose: () => void;
}) {
  return (
    <>
      <div className="calendar-popover-backdrop" onClick={onClose} />
      <ul className={`calendar-popover${className}`}>
        {works.map((w) => (
          <li key={w.workId}>
            <button
              type="button"
              className={`calendar-bar status-${w.status}${w.overdue ? " overdue" : ""}`}
              title={w.name}
              onClick={() => onOpen(w.workId)}
            >
              <span className="calendar-bar-name">{w.name}</span>
            </button>
          </li>
        ))}
      </ul>
    </>
  );
}
