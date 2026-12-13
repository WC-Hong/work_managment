import { FormEvent, useState } from "react";
import { confirm } from "@tauri-apps/plugin-dialog";
import { api, DayOffInput } from "./api";
import { Modal } from "./Modal";

const EMPTY: DayOffInput = { startDate: "", endDate: "", reason: "" };

interface Props {
  onClose: () => void;
}

/** 新增放假。以整天為單位，起訖日期都算在內；不會重算既有工作的預估工時。 */
export function DayOffForm({ onClose }: Props) {
  const [form, setForm] = useState<DayOffInput>(EMPTY);
  const [error, setError] = useState<string | null>(null);
  const set = <K extends keyof DayOffInput>(key: K, value: DayOffInput[K]) => setForm((f) => ({ ...f, [key]: value }));

  const rangeInvalid = form.startDate !== "" && form.endDate !== "" && form.endDate < form.startDate;
  const dirty = JSON.stringify(form) !== JSON.stringify(EMPTY);

  async function save(e: FormEvent) {
    e.preventDefault();
    if (rangeInvalid) return;
    try {
      await api.addDayOff(form);
      onClose();
    } catch (err) {
      setError(String(err));
    }
  }

  async function back() {
    if (dirty && !(await confirm("尚未儲存，確定要離開嗎？", { title: "放棄修改", kind: "warning" }))) return;
    onClose();
  }

  return (
    <Modal title="新增假日">
      <form className="form" onSubmit={save}>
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
        <label>
          原因 *
          <input required maxLength={50} value={form.reason} onChange={(e) => set("reason", e.target.value)} />
        </label>
        <p className="hint">新增假日不會改動既有工作的預估工時。</p>
        {error && <p className="field-error">{error}</p>}
        <div className="actions">
          <button type="button" onClick={back}>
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
