import { FormEvent, useState } from "react";
import { api, STATUS_LABELS, Status, URGENCY_LABELS, Urgency, WorkInput } from "./api";
import { EstimateInput } from "./EstimateInput";
import { Modal } from "./Modal";

const EMPTY: WorkInput = {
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
  onClose: () => void;
  onSaved: () => void;
}

export function WorkForm({ onClose, onSaved }: Props) {
  const [form, setForm] = useState<WorkInput>(EMPTY);
  const [error, setError] = useState<string | null>(null);
  // 使用者在最後一次改日期之後是否手動改過預估工時。沒改過時送 null，由後端計算。
  const [estimateManual, setEstimateManual] = useState(false);
  const [autoEstimate, setAutoEstimate] = useState<number | null>(null);

  const set = <K extends keyof WorkInput>(key: K, value: WorkInput[K]) =>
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
    try {
      await api.createWork({ ...form, estimateHours: estimateManual ? form.estimateHours : null });
      onSaved();
      onClose();
    } catch (err) {
      setError(String(err));
    }
  }

  return (
    <Modal title="新增工作">
      <form className="form" onSubmit={save}>
        <label>
          工作名稱 *
          <input required maxLength={50} value={form.name} onChange={(e) => set("name", e.target.value)} />
        </label>
        <div className="row">
          <label>
            起始日期 *
            <input type="date" required value={form.startDate} onChange={(e) => setDate("startDate", e.target.value)} />
          </label>
          <label>
            結束日期 *
            <input type="date" required value={form.endDate} onChange={(e) => setDate("endDate", e.target.value)} />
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
          <textarea maxLength={255} value={form.note ?? ""} onChange={(e) => set("note", e.target.value || null)} />
        </label>
        {error && <p className="field-error">{error}</p>}
        <div className="actions">
          <button type="button" onClick={onClose}>
            返回
          </button>
          <button type="submit" className="primary" disabled={rangeInvalid}>
            儲存
          </button>
        </div>
      </form>
    </Modal>
  );
}
