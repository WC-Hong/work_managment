import { CSSProperties, useCallback, useEffect, useRef, useState } from "react";
import { api, Gantt as GanttData, GanttDay, GanttWork } from "./api";
import { today } from "./date";
import { dayHeader, labelRun, visibleLabels, windowStart } from "./ganttLayout";

/** 甘特圖：上週＋本週＋下週，每件工作畫成依目前狀態上色的色塊。 */
export function Gantt() {
  const [from] = useState(() => windowStart(today()));
  const [data, setData] = useState<GanttData | null>(null);
  const [error, setError] = useState<string | null>(null);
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

  const days = data?.days ?? [];
  const labels = visibleLabels(days);
  const now = today();

  return (
    <div className="gantt-view">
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
              <th className="gantt-name">工作名稱</th>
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
            {data?.works.map((w) => <GanttRow key={w.workId} work={w} days={days} now={now} />)}
            {data?.works.length === 0 && (
              <tr>
                <td className="empty" colSpan={days.length + 1}>
                  這段期間沒有工作
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}

function dayClass(d: GanttDay, now: string): string {
  return `gantt-day${d.off ? " off" : ""}${d.date === now ? " today" : ""}`;
}

/** 工作區間內不放假的格子塗上目前狀態的顏色；進度只寫在畫面上第一個塗色的格子。 */
function GanttRow({ work: w, days, now }: { work: GanttWork; days: GanttDay[]; now: string }) {
  const painted = days.map((d) => !d.off && w.startDate <= d.date && d.date <= w.endDate);
  const first = painted.indexOf(true);
  return (
    <tr>
      <td className="gantt-name" title={w.name}>
        {w.name}
      </td>
      {days.map((d, i) => (
        <td key={d.date} className={dayClass(d, now)}>
          {painted[i] && <div className={`gantt-bar status-${w.status}`}>{i === first && `${w.progress}%`}</div>}
        </td>
      ))}
    </tr>
  );
}
