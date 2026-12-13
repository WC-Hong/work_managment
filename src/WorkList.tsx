import { useCallback, useEffect, useMemo, useState } from "react";
import { api, STATUS_LABELS, URGENCY_LABELS, WorkSummary } from "./api";
import { formatEstimate } from "./estimate";
import { applySort, nextSort, NO_SORT, SortColumn, sortArrow, SortState } from "./sort";
import { WorkForm } from "./WorkForm";

const COLUMNS: [SortColumn, string][] = [
  ["name", "工作名稱"],
  ["startDate", "起始日期"],
  ["endDate", "結束日期"],
  ["urgency", "緊急程度"],
  ["status", "目前狀態"],
  ["estimateHours", "預估工時"],
  ["progress", "進度百分比"],
  ["note", "備註"],
];

export function WorkList() {
  const [works, setWorks] = useState<WorkSummary[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [sort, setSort] = useState<SortState>(NO_SORT);

  const rows = useMemo(() => applySort(works, sort), [works, sort]);

  const refresh = useCallback(async () => {
    try {
      setWorks(await api.listWorks());
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return (
    <div className="work-list">
      <div className="toolbar">
        <button disabled>搜尋</button>
        <button onClick={() => setCreating(true)}>新增工作</button>
        <button disabled>新增假日</button>
        <button disabled>匯入資料</button>
        <button disabled>匯出資料</button>
      </div>
      {error && <p className="field-error">{error}</p>}
      <table className="works">
        <thead>
          <tr>
            {COLUMNS.map(([column, label]) => (
              <th key={column} onClick={() => setSort((s) => nextSort(s, column))}>
                {label} {sortArrow(sort, column)}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((w) => (
            <tr key={w.workId}>
              <td className="editable cell-name" title="開啟修改視窗" onClick={() => setEditingId(w.workId)}>
                {w.name}
              </td>
              <td>{w.startDate}</td>
              <td>{w.endDate}</td>
              <td>{URGENCY_LABELS[w.urgency]}</td>
              <td>{STATUS_LABELS[w.status]}</td>
              <td>{formatEstimate(w.estimateHours)}</td>
              <td>{w.progress}%</td>
              <td className="note" title={w.note ?? ""}>
                {w.note}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
      {creating && <WorkForm onClose={() => setCreating(false)} onSaved={refresh} />}
      {editingId !== null && (
        <WorkForm workId={editingId} onClose={() => setEditingId(null)} onSaved={refresh} />
      )}
    </div>
  );
}
