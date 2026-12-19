import { CSSProperties, useState } from "react";
import { api, STATUS_LABELS, Status, URGENCY_LABELS, Urgency, WorkPatch, WorkSummary } from "./api";
import { ConfirmModal } from "./ConfirmModal";
import { clampEnd, isCompleteDate } from "./date";
import { EnumOptions } from "./EnumOptions";
import { formatEstimate } from "./estimate";
import { EstimateInput } from "./EstimateInput";

type Editing = "startDate" | "endDate" | "estimate" | null;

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
  const [confirmDelete, setConfirmDelete] = useState(false);
  /** 拖曳中的進度；放開後才存檔。 */
  const [draftProgress, setDraftProgress] = useState<number | null>(null);
  const progress = draftProgress ?? w.progress;

  async function patch(p: WorkPatch) {
    setEditing(null);
    try {
      await api.patchWork(w.workId, p);
    } catch (err) {
      onError(String(err));
    }
    onChanged();
  }

  /** 改日期時先重新計算預估工時，再跟日期一起存檔。 */
  async function commitDate(field: "startDate" | "endDate", value: string) {
    if (value === w[field] || !isCompleteDate(value)) return;
    const start = field === "startDate" ? value : w.startDate;
    const end = clampEnd(start, field === "endDate" ? value : w.endDate);
    setEditing(null);
    let estimateHours: number;
    try {
      estimateHours = await api.computeEstimate(start, end);
    } catch (err) {
      onError(String(err));
      onChanged();
      return;
    }
    patch({ field: "dates", value: { startDate: start, endDate: end, estimateHours } });
  }

  async function commitProgress() {
    if (draftProgress === null) return;
    if (draftProgress !== w.progress) await patch({ field: "progress", value: draftProgress });
    setDraftProgress(null);
  }

  async function remove() {
    setConfirmDelete(false);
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

  const selectCell = (
    field: "urgency" | "status",
    value: number,
    labels: Record<number, string>,
    onSelect: (value: number) => void,
  ) => (
    <td className={`editable edit-select ${field}-${value}`} title="點擊用下拉選單修改">
      <span className="select-wrap">
        <select aria-label={field} value={value} onChange={(e) => onSelect(Number(e.target.value))}>
          <EnumOptions labels={labels} />
        </select>
      </span>
    </td>
  );

  return (
    <tr>
      <td className="editable" title="開啟修改視窗" onClick={onOpen}>
        {w.name}
      </td>
      {dateCell("startDate")}
      {dateCell("endDate")}
      {selectCell("urgency", w.urgency, URGENCY_LABELS, (v) => patch({ field: "urgency", value: v as Urgency }))}
      {selectCell("status", w.status, STATUS_LABELS, (v) => patch({ field: "status", value: v as Status }))}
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
      <td>
        <div className="progress" title="拖曳修改進度">
          <input
            type="range"
            aria-label="progress"
            min={0}
            max={100}
            value={progress}
            style={{ "--value": `${progress}%` } as CSSProperties}
            onChange={(e) => setDraftProgress(Number(e.target.value))}
            onPointerUp={commitProgress}
            onKeyUp={commitProgress}
            onBlur={commitProgress}
          />
          <span className="progress-text">{progress}%</span>
        </div>
      </td>
      <td title={w.note ?? ""}>{w.note}</td>
      <td className="actions-col">
        <button className="danger row-delete" title="刪除工作" onClick={() => setConfirmDelete(true)}>
          刪除
        </button>
        {confirmDelete && (
          <ConfirmModal
            title="刪除工作"
            message={`確定要刪除「${w.name}」嗎？`}
            confirmLabel="刪除"
            onConfirm={remove}
            onCancel={() => setConfirmDelete(false)}
          />
        )}
      </td>
    </tr>
  );
}
