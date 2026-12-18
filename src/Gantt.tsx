import { CSSProperties, useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { api, Gantt as GanttData, GanttDay, GanttWork } from "./api";
import { today } from "./date";
import { DayOffForm } from "./DayOffForm";
import { addDays, dayHeader, daysBetween, GANTT_DAYS, labelRun, visibleLabels, windowStart } from "./ganttLayout";
import { WorkForm } from "./WorkForm";

/** 甘特圖：預設上週＋本週＋下週，可以左右捲動；每件工作畫成依目前狀態上色的色塊。 */
export function Gantt() {
  const [from, setFrom] = useState(() => windowStart(today()));
  const [data, setData] = useState<GanttData | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [addingDayOff, setAddingDayOff] = useState(false);
  const [editingId, setEditingId] = useState<number | null>(null);
  // 點紅色圓圈時跳到的超時工作在清單中的位置；null 表示還沒點過。
  const [overdueIndex, setOverdueIndex] = useState<number | null>(null);
  // 跳轉後等視窗換成 `from` 的資料，再讓那一列閃一下；`n` 讓連點同一件時也會再閃。
  const [jump, setJump] = useState<{ workId: number; from: string; n: number } | null>(null);
  // 連續換範圍時只採用最後一次查詢的結果。
  const latest = useRef(0);

  const refresh = useCallback(async () => {
    const request = ++latest.current;
    try {
      const next = await api.gantt(from);
      if (request === latest.current) setData(next);
    } catch (err) {
      setError(String(err));
    }
  }, [from]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  const overdue = data?.overdue ?? [];
  const overdueKey = JSON.stringify(overdue);
  useEffect(() => setOverdueIndex(null), [overdueKey]);

  function nextOverdue() {
    const index = overdueIndex === null ? 0 : (overdueIndex + 1) % overdue.length;
    const target = overdue[index];
    const nextFrom = windowStart(target.endDate);
    setOverdueIndex(index);
    setFrom(nextFrom);
    setJump((j) => ({ workId: target.workId, from: nextFrom, n: (j?.n ?? 0) + 1 }));
  }

  const days = data?.days ?? [];
  const labels = visibleLabels(days);
  const now = today();
  const offset = daysBetween(from, now);
  const showsToday = offset >= 0 && offset < GANTT_DAYS;

  return (
    <div className="gantt-view">
      <div className="toolbar">
        <span className="spacer" />
        {!showsToday && <button onClick={() => setFrom(windowStart(today()))}>回到當前日期</button>}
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
      <div className="table-card gantt-scroll">
        <table className="gantt">
          <colgroup>
            <col className="gantt-name-col" />
            {days.map((d) => (
              <col key={d.date} />
            ))}
          </colgroup>
          <thead>
            <tr>
              <th className="gantt-name">
                工作名稱
                {overdue.length > 0 && (
                  <button className="overdue-badge" title="超時工作，點擊依序跳到每一件" onClick={nextOverdue}>
                    {overdue.length}
                  </button>
                )}
              </th>
              {days.map((d, i) => (
                <th key={d.date} className={dayClass(d, now)}>
                  <div>{dayHeader(d.date)}</div>
                  <div className="gantt-label">
                    {labels[i] && (
                      // 原因可以延伸到同一段假日的其他格子。
                      <span title={labels[i]} style={{ "--run": labelRun(days, i) } as CSSProperties}>
                        {labels[i]}
                      </span>
                    )}
                  </div>
                </th>
              ))}
            </tr>
          </thead>
          <tbody>
            {data?.works.map((w) => (
              <GanttRow
                key={w.workId}
                work={w}
                days={days}
                now={now}
                flash={jump?.workId === w.workId && days[0]?.date === jump.from ? jump.n : 0}
                onFlashed={() => setJump(null)}
                onOpen={() => setEditingId(w.workId)}
              />
            ))}
            {data?.works.length === 0 && (
              <tr>
                <td className="empty" colSpan={days.length + 1}>
                  這段期間沒有工作
                </td>
              </tr>
            )}
          </tbody>
          <tfoot>
            <tr>
              <td className="gantt-name" />
              <td colSpan={GANTT_DAYS}>
                <DayScrollbar from={from} onChange={setFrom} />
              </td>
            </tr>
          </tfoot>
        </table>
      </div>
      {addingDayOff && <DayOffForm onClose={() => setAddingDayOff(false)} onSaved={refresh} />}
      {creating && <WorkForm onClose={() => setCreating(false)} onSaved={refresh} />}
      {editingId !== null && <WorkForm workId={editingId} onClose={() => setEditingId(null)} onSaved={refresh} />}
    </div>
  );
}

function dayClass(d: GanttDay, now: string): string {
  return `gantt-day${d.off ? " off" : ""}${d.date === now ? " today" : ""}`;
}

/** 工作區間內不放假的格子塗上目前狀態的顏色；進度只寫在畫面上第一個塗色的格子。 */
function GanttRow({
  work: w,
  days,
  now,
  flash,
  onFlashed,
  onOpen,
}: {
  work: GanttWork;
  days: GanttDay[];
  now: string;
  /** 不是 0 時捲到這一列並短暫閃一下強調色。 */
  flash: number;
  onFlashed: () => void;
  onOpen: () => void;
}) {
  const ref = useRef<HTMLTableRowElement>(null);
  useEffect(() => {
    const row = ref.current;
    if (!flash || !row) return;
    row.scrollIntoView({ block: "nearest" });
    const animation = row.animate(
      [{ backgroundColor: "transparent" }, { backgroundColor: "var(--accent-soft)" }, { backgroundColor: "transparent" }],
      { duration: 500, iterations: 2 },
    );
    animation.onfinish = onFlashed;
    return () => animation.cancel();
    // onFlashed 每次 render 都是新的函式，只在 flash 改變時閃。
  }, [flash]);

  const painted = days.map((d) => !d.off && w.startDate <= d.date && d.date <= w.endDate);
  const first = painted.indexOf(true);
  return (
    <tr ref={ref}>
      <td className="gantt-name editable" title={`${w.name}（點擊開啟修改視窗）`} onClick={onOpen}>
        {w.name}
      </td>
      {days.map((d, i) => (
        <td key={d.date} className={dayClass(d, now)}>
          {painted[i] && <div className={`gantt-bar status-${w.status}${w.overdue ? " overdue" : ""}`}>{i === first && `${w.progress}%`}</div>}
        </td>
      ))}
    </tr>
  );
}

/** 捲軸兩側各保留的天數。放開捲軸後會移回中間，所以實際上沒有上下限。 */
const SCROLL_RANGE_DAYS = 365;

/**
 * 日期區底下的左右捲軸，每捲動一格寬度移動一天，日期沒有上下限。
 * 原生捲軸的範圍有限：捲動停下來時，以目前的日期當新的基準，並把捲軸移回中間。
 */
function DayScrollbar({ from, onChange }: { from: string; onChange: (from: string) => void }) {
  const ref = useRef<HTMLDivElement>(null);
  const [cell, setCell] = useState(0);
  // 捲軸在中間時對應的日期，以及目前捲軸位置對應的日期。
  const anchor = useRef(from);
  const current = useRef(from);
  const center = SCROLL_RANGE_DAYS * cell;

  useEffect(() => {
    const el = ref.current!;
    const observer = new ResizeObserver(() => setCell(el.clientWidth / GANTT_DAYS));
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const recenter = useCallback(() => {
    anchor.current = current.current;
    if (ref.current) ref.current.scrollLeft = center;
  }, [center]);

  useLayoutEffect(recenter, [recenter]);

  // 從外面改變範圍（回到當前日期、跳到超時工作）時，以新的日期為基準。
  useLayoutEffect(() => {
    if (from === current.current) return;
    current.current = from;
    recenter();
  }, [from, recenter]);

  function scroll() {
    const el = ref.current;
    if (!el || cell === 0) return;
    current.current = addDays(anchor.current, Math.round((el.scrollLeft - center) / cell));
    if (current.current !== from) onChange(current.current);
  }

  return (
    <div className="gantt-hscroll" ref={ref} onScroll={scroll} onScrollEnd={recenter}>
      <div style={{ width: `calc(100% + ${2 * center}px)` }} />
    </div>
  );
}
