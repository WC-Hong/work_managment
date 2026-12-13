import { useCallback, useEffect, useState } from "react";
import { api, STATUS_LABELS, URGENCY_LABELS, WorkSummary } from "./api";
import { formatEstimate } from "./estimate";
import { WorkForm } from "./WorkForm";

export function WorkList() {
  const [works, setWorks] = useState<WorkSummary[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [editingId, setEditingId] = useState<number | null>(null);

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
            <th>工作名稱</th>
            <th>起始日期</th>
            <th>結束日期</th>
            <th>緊急程度</th>
            <th>目前狀態</th>
            <th>預估工時</th>
            <th>進度百分比</th>
            <th>備註</th>
          </tr>
        </thead>
        <tbody>
          {works.map((w) => (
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
