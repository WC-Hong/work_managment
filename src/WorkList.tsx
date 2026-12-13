import { useCallback, useEffect, useMemo, useState } from "react";
import { api, WorkSummary } from "./api";
import { applySort, nextSort, NO_SORT, SortColumn, sortArrow, SortState } from "./sort";
import { WorkForm } from "./WorkForm";
import { WorkRow } from "./WorkRow";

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
      {error && (
        <p className="field-error">
          {error}{" "}
          <button className="link" onClick={() => setError(null)}>
            ✕
          </button>
        </p>
      )}
      <table className="works">
        <thead>
          <tr>
            {COLUMNS.map(([column, label]) => (
              <th key={column} onClick={() => setSort((s) => nextSort(s, column))}>
                {label} {sortArrow(sort, column)}
              </th>
            ))}
            <th className="actions-col" />
          </tr>
        </thead>
        <tbody>
          {rows.map((w) => (
            <WorkRow
              key={w.workId}
              work={w}
              onOpen={() => setEditingId(w.workId)}
              onChanged={refresh}
              onError={setError}
            />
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
