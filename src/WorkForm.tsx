import { FormEvent, useEffect, useState } from "react";
import {
  api,
  progressForStatus,
  STATUS_LABELS,
  Status,
  statusForProgress,
  URGENCY_LABELS,
  Urgency,
  WorkInput,
} from "./api";
import { EnumOptions } from "./EnumOptions";
import { EstimateInput } from "./EstimateInput";
import { clampEnd, isCompleteDate, today } from "./date";
import { ConfirmModal } from "./ConfirmModal";
import { Modal } from "./Modal";
import { FormItem, fromSaved, toInput, WorkItemTree } from "./WorkItemTree";

type FormState = Omit<WorkInput, "items"> & { items: FormItem[] };

const EMPTY: FormState = {
  name: "",
  startDate: "",
  endDate: "",
  urgency: 2,
  status: 0,
  estimateHours: 0,
  progress: 0,
  note: null,
  items: [],
};

interface Props {
  /** 有值時是修改視窗，沒有值時是新增視窗。 */
  workId?: number;
  /** 新增時預設的目前狀態（預設 TODO）；進度依狀態預設。 */
  initialStatus?: Status;
  onClose: () => void;
  onSaved: () => void;
}

export function WorkForm({ workId, initialStatus = 0, onClose, onSaved }: Props) {
  const editing = workId !== undefined;
  const [blank] = useState<FormState>(() => ({
    ...EMPTY,
    startDate: today(),
    endDate: today(),
    status: initialStatus,
    progress: progressForStatus(initialStatus, EMPTY.progress),
  }));
  const [form, setForm] = useState<FormState>(blank);
  const [initial, setInitial] = useState<FormState>(blank);
  const [loading, setLoading] = useState(editing);
  const [error, setError] = useState<string | null>(null);
  const [autoEstimate, setAutoEstimate] = useState<number | null>(null);
  const [confirmLeave, setConfirmLeave] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);

  useEffect(() => {
    if (workId === undefined) {
      // 新增時起訖都預設今天，預估工時跟著算；同步更新 initial，沒動過就不算未儲存。
      api
        .computeEstimate(blank.startDate, blank.endDate)
        .then((hours) => {
          setAutoEstimate(hours);
          setForm((f) =>
            f.startDate === blank.startDate && f.endDate === blank.endDate ? { ...f, estimateHours: hours } : f,
          );
          setInitial((i) => ({ ...i, estimateHours: hours }));
        })
        .catch((err) => setError(String(err)));
      return;
    }
    api
      .getWork(workId)
      .then((w) => {
        const loaded: FormState = {
          name: w.name,
          startDate: w.startDate,
          endDate: w.endDate,
          urgency: w.urgency,
          status: w.status,
          estimateHours: w.estimateHours,
          progress: w.progress,
          note: w.note,
          items: fromSaved(w.items),
        };
        setForm(loaded);
        setInitial(loaded);
      })
      .catch((err) => setError(String(err)))
      .finally(() => setLoading(false));
  }, [workId, blank]);

  const dirty = JSON.stringify(form) !== JSON.stringify(initial);

  const set = <K extends keyof FormState>(key: K, value: FormState[K]) =>
    setForm((f) => ({ ...f, [key]: value }));

  async function setDate(key: "startDate" | "endDate", value: string) {
    const next = { ...form, [key]: value };
    if (key === "startDate" && isCompleteDate(value)) next.endDate = clampEnd(value, next.endDate);
    setForm(next);
    setAutoEstimate(null);
    if (next.startDate && next.endDate && next.endDate >= next.startDate) {
      try {
        const hours = await api.computeEstimate(next.startDate, next.endDate);
        setAutoEstimate(hours);
        setForm((f) =>
          f.startDate === next.startDate && f.endDate === next.endDate ? { ...f, estimateHours: hours } : f,
        );
      } catch (err) {
        setError(String(err));
      }
    }
  }

  // 跟後端相同的連動規則，讓表單即時反映。
  function setProgress(progress: number) {
    setForm((f) => ({ ...f, progress, status: statusForProgress(progress) }));
  }

  function setStatus(status: Status) {
    setForm((f) => ({ ...f, status, progress: progressForStatus(status, f.progress) }));
  }

  const rangeInvalid = form.startDate !== "" && form.endDate !== "" && form.endDate < form.startDate;

  async function save(e: FormEvent) {
    e.preventDefault();
    if (rangeInvalid) return;
    const input: WorkInput = {
      ...form,
      items: toInput(form.items),
    };
    try {
      if (workId === undefined) await api.createWork(input);
      else await api.updateWork(workId, input);
      onSaved();
      onClose();
    } catch (err) {
      setError(String(err));
    }
  }

  function back() {
    if (dirty) setConfirmLeave(true);
    else onClose();
  }

  async function remove() {
    setConfirmDelete(false);
    if (workId === undefined) return;
    try {
      await api.deleteWork(workId);
      onSaved();
      onClose();
    } catch (err) {
      setError(String(err));
    }
  }

  return (
    <Modal title={editing ? "修改工作" : "新增工作"}>
      <form className="form" onSubmit={save}>
        <fieldset disabled={loading} style={{ display: "contents" }}>
          <label>
            工作名稱 *
            <input required maxLength={50} value={form.name} onChange={(e) => set("name", e.target.value)} />
          </label>
          <div className="row">
            <label>
              起始日期 *
              <input
                type="date"
                required
                value={form.startDate}
                onChange={(e) => setDate("startDate", e.target.value)}
              />
            </label>
            <label>
              結束日期 *
              <input
                type="date"
                required
                value={form.endDate}
                onChange={(e) => setDate("endDate", e.target.value)}
                onBlur={() => {
                  // 鍵盤逐段輸入時中途的值可能比較早，離開欄位才校正，避免打到一半被改掉。
                  const end = clampEnd(form.startDate, form.endDate);
                  if (end !== form.endDate) setDate("endDate", end);
                }}
              />
            </label>
          </div>
          {rangeInvalid && <p className="field-error">結束日期不能早於起始日期</p>}
          <div className="row">
            <label>
              緊急程度
              <select value={form.urgency} onChange={(e) => set("urgency", Number(e.target.value) as Urgency)}>
                <EnumOptions labels={URGENCY_LABELS} />
              </select>
            </label>
            <label>
              目前狀態
              <select value={form.status} onChange={(e) => setStatus(Number(e.target.value) as Status)}>
                <EnumOptions labels={STATUS_LABELS} />
              </select>
            </label>
          </div>
          <label>
            預估工時
            <EstimateInput
              hours={form.estimateHours}
              onCommit={(hours) => set("estimateHours", hours)}
            />
          </label>
          {autoEstimate === 0 && <p className="hint">此範圍沒有工作天</p>}
          <label>
            進度百分比：{form.progress}%
            <input
              type="range"
              min={0}
              max={100}
              value={form.progress}
              onChange={(e) => setProgress(Number(e.target.value))}
            />
          </label>
          <label>
            備註
            <textarea
              maxLength={255}
              value={form.note ?? ""}
              onChange={(e) => set("note", e.target.value || null)}
            />
          </label>
          <div>
            詳細工作內容
            <WorkItemTree items={form.items} onChange={(items) => set("items", items)} />
          </div>
        </fieldset>
        {error && <p className="field-error">{error}</p>}
        <div className="actions">
          {editing && (
            <button type="button" className="danger left" onClick={() => setConfirmDelete(true)} disabled={loading}>
              刪除
            </button>
          )}
          <button type="button" onClick={back}>
            返回
          </button>
          <button type="submit" className="primary" disabled={rangeInvalid || loading}>
            儲存
          </button>
        </div>
      </form>
      {confirmDelete && (
        <ConfirmModal
          title="刪除工作"
          message={`確定要刪除「${initial.name}」嗎？`}
          confirmLabel="刪除"
          onConfirm={remove}
          onCancel={() => setConfirmDelete(false)}
        />
      )}
      {confirmLeave && (
        <ConfirmModal
          title="放棄修改"
          message="尚未儲存，確定要離開嗎？"
          confirmLabel="離開"
          onConfirm={onClose}
          onCancel={() => setConfirmLeave(false)}
        />
      )}
    </Modal>
  );
}
