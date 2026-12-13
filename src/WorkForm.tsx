import { FormEvent, useState } from "react";
import { api, STATUS_LABELS, Status, URGENCY_LABELS, Urgency, WorkInput } from "./api";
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

  const set = <K extends keyof WorkInput>(key: K, value: WorkInput[K]) =>
    setForm((f) => ({ ...f, [key]: value }));

  const rangeInvalid = form.startDate !== "" && form.endDate !== "" && form.endDate < form.startDate;

  async function save(e: FormEvent) {
    e.preventDefault();
    if (rangeInvalid) return;
    try {
      await api.createWork(form);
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
            <input type="date" required value={form.startDate} onChange={(e) => set("startDate", e.target.value)} />
          </label>
          <label>
            結束日期 *
            <input type="date" required value={form.endDate} onChange={(e) => set("endDate", e.target.value)} />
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
            <select value={form.status} onChange={(e) => set("status", Number(e.target.value) as Status)}>
              {Object.entries(STATUS_LABELS).map(([v, l]) => (
                <option key={v} value={v}>
                  {l}
                </option>
              ))}
            </select>
          </label>
        </div>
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
