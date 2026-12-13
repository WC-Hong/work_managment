import { useState } from "react";
import { confirm } from "@tauri-apps/plugin-dialog";
import { api, STATUS_LABELS, Status, URGENCY_LABELS, Urgency, WorkPatch, WorkSummary } from "./api";
import { formatEstimate } from "./estimate";
import { EstimateInput } from "./EstimateInput";

type Editing = "startDate" | "endDate" | "urgency" | "status" | "estimate" | null;

interface Props {
  work: WorkSummary;
  onOpen: () => void;
  /** 每次修改後（不論成功或失敗）重新整理表格。 */
  onChanged: () => void;
  onError: (message: string) => void;
}

/** 工作清單的一列：日期用日曆、緊急程度與狀態用下拉選單、預估工時用文字輸入直接修改。 */
export function WorkRow({ work: w, onOpen, onChanged, onError }: Props) {
  const [editing, setEditing] = useState<Editing>(null);

  async function patch(p: WorkPatch) {
    setEditing(null);
    try {
      await api.patchWork(w.workId, p);
    } catch (err) {
      onError(String(err));
    }
    onChanged();
  }

  function commitDate(field: "startDate" | "endDate", value: string) {
    // 用鍵盤輸入年份時會先出現 0002-… 這種中間值，等到是合理的年份才存檔。
    if (!value || value === w[field] || Number(value.slice(0, 4)) < 1900) return;
    const start = field === "startDate" ? value : w.startDate;
    const end = field === "endDate" ? value : w.endDate;
    if (end < start) {
      setEditing(null);
      onError("結束日期不能早於起始日期，已還原");
      return;
    }
    patch({ field, value });
  }

  async function remove() {
    if (!(await confirm(`確定要刪除「${w.name}」嗎？`, { title: "刪除工作", kind: "warning" }))) return;
    try {
      await api.deleteWork(w.workId);
    } catch (err) {
      onError(String(err));
    }
    onChanged();
  }

  const dateCell = (field: "startDate" | "endDate") =>
    editing === field ? (
      <td>
        <input
          type="date"
          autoFocus
          defaultValue={w[field]}
          ref={(el) => {
            try {
              el?.showPicker();
            } catch {
              // showPicker 需要使用者手勢；失敗時仍可用輸入框。
            }
          }}
          onChange={(e) => commitDate(field, e.target.value)}
          onBlur={() => setEditing(null)}
        />
      </td>
    ) : (
      <td className="editable edit-date" title="點擊用日曆修改" onClick={() => setEditing(field)}>
        {w[field]}
      </td>
    );

  return (
    <tr>
      <td className="editable cell-name" title="開啟修改視窗" onClick={onOpen}>
        {w.name}
      </td>
      {dateCell("startDate")}
      {dateCell("endDate")}
      {editing === "urgency" ? (
        <td>
          <select
            autoFocus
            defaultValue={w.urgency}
            onChange={(e) => patch({ field: "urgency", value: Number(e.target.value) as Urgency })}
            onBlur={() => setEditing(null)}
          >
            {Object.entries(URGENCY_LABELS).map(([v, l]) => (
              <option key={v} value={v}>
                {l}
              </option>
            ))}
          </select>
        </td>
      ) : (
        <td className="editable edit-select" title="點擊用下拉選單修改" onClick={() => setEditing("urgency")}>
          {URGENCY_LABELS[w.urgency]}
        </td>
      )}
      {editing === "status" ? (
        <td>
          <select
            autoFocus
            defaultValue={w.status}
            onChange={(e) => patch({ field: "status", value: Number(e.target.value) as Status })}
            onBlur={() => setEditing(null)}
          >
            {Object.entries(STATUS_LABELS).map(([v, l]) => (
              <option key={v} value={v}>
                {l}
              </option>
            ))}
          </select>
        </td>
      ) : (
        <td className="editable edit-select" title="點擊用下拉選單修改" onClick={() => setEditing("status")}>
          {STATUS_LABELS[w.status]}
        </td>
      )}
      {editing === "estimate" ? (
        <td>
          <EstimateInput
            hours={w.estimateHours}
            autoFocus
            onCommit={(hours) =>
              hours === w.estimateHours ? setEditing(null) : patch({ field: "estimate", value: hours })
            }
            onCancel={() => setEditing(null)}
          />
        </td>
      ) : (
        <td className="editable edit-text" title="點擊用文字修改（例：1d 1h、1.5d、12）" onClick={() => setEditing("estimate")}>
          {formatEstimate(w.estimateHours)}
        </td>
      )}
      <td>{w.progress}%</td>
      <td title={w.note ?? ""}>{w.note}</td>
      <td>
        <button className="danger row-delete" title="刪除工作" onClick={remove}>
          刪除
        </button>
      </td>
    </tr>
  );
}
