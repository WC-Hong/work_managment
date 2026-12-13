import { FormEvent, useEffect, useState } from "react";
import { confirm } from "@tauri-apps/plugin-dialog";
import { api, STATUS_LABELS, Status, URGENCY_LABELS, Urgency, WorkInput } from "./api";
import { EstimateInput } from "./EstimateInput";
import { Modal } from "./Modal";
import { FormItem, fromSaved, toInput, WorkItemTree } from "./WorkItemTree";

type FormState = Omit<WorkInput, "items"> & { items: FormItem[] };

const EMPTY: FormState = {
  name: "",
  startDate: "",
  endDate: "",
  urgency: 2,
  status: 0,
  estimateHours: null,
  progress: 0,
  note: null,
  items: [],
};

interface Props {
  /** 有值時是修改視窗，沒有值時是新增視窗。 */
  workId?: number;
  onClose: () => void;
  onSaved: () => void;
}

export function WorkForm({ workId, onClose, onSaved }: Props) {
  const editing = workId !== undefined;
  const [form, setForm] = useState<FormState>(EMPTY);
  const [initial, setInitial] = useState<FormState>(EMPTY);
  const [loading, setLoading] = useState(editing);
  const [error, setError] = useState<string | null>(null);
  // 使用者在最後一次改日期之後是否手動改過預估工時。沒改過時送 null，由後端計算。
  // 修改視窗一開始沿用已存的值，所以視為手動。
  const [estimateManual, setEstimateManual] = useState(editing);
  const [autoEstimate, setAutoEstimate] = useState<number | null>(null);

  useEffect(() => {
    if (workId === undefined) return;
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
  }, [workId]);

  const dirty = JSON.stringify(form) !== JSON.stringify(initial);

  const set = <K extends keyof FormState>(key: K, value: FormState[K]) =>
    setForm((f) => ({ ...f, [key]: value }));

  async function setDate(key: "startDate" | "endDate", value: string) {
    const next = { ...form, [key]: value };
    setForm(next);
    setEstimateManual(false);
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
    const status: Status = progress === 0 ? 0 : progress === 100 ? 2 : 1;
    setForm((f) => ({ ...f, progress, status }));
  }

  function setStatus(status: Status) {
    setForm((f) => ({ ...f, status, progress: status === 2 ? 100 : f.progress }));
  }

  const rangeInvalid = form.startDate !== "" && form.endDate !== "" && form.endDate < form.startDate;

  async function save(e: FormEvent) {
    e.preventDefault();
    if (rangeInvalid) return;
    const input: WorkInput = {
      ...form,
      estimateHours: estimateManual ? form.estimateHours : null,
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

  async function back() {
    if (dirty && !(await confirm("尚未儲存，確定要離開嗎？", { title: "放棄修改", kind: "warning" }))) return;
    onClose();
  }

  async function remove() {
    if (workId === undefined) return;
    if (!(await confirm(`確定要刪除「${initial.name}」嗎？`, { title: "刪除工作", kind: "warning" }))) return;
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
              />
            </label>
          </div>
          {rangeInvalid && <p className="field-error">結束日期不能早於起始日期</p>}
          <div className="row">
            <label>
              緊急程度
              <select value={form.urgency} onChange={(e) => set("urgency", Number(e.target.value) as Urgency)}>
                {Object.entries(URGENCY_LABELS).map(([v, l]) => (
                  <option key={v} value={v}>
                    {l}
                  </option>
                ))}
              </select>
            </label>
            <label>
              目前狀態
              <select value={form.status} onChange={(e) => setStatus(Number(e.target.value) as Status)}>
                {Object.entries(STATUS_LABELS).map(([v, l]) => (
                  <option key={v} value={v}>
                    {l}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <label>
            預估工時
            <EstimateInput
              hours={form.estimateHours ?? 0}
              onCommit={(hours) => {
                if (hours !== form.estimateHours) {
                  set("estimateHours", hours);
                  setEstimateManual(true);
                }
              }}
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
            <button type="button" className="danger left" onClick={remove} disabled={loading}>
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
    </Modal>
  );
}
