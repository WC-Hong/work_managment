import { FormEvent, useState } from "react";
import { api, DayOffInput } from "./api";
import { clampEnd, isCompleteDate, today } from "./date";
import { ConfirmModal } from "./ConfirmModal";
import { Modal } from "./Modal";

interface Props {
  onClose: () => void;
  onSaved?: () => void;
}

/** 新增放假。以整天為單位，起訖日期都算在內；不會重算既有工作的預估工時。 */
export function DayOffForm({ onClose, onSaved }: Props) {
  const [initial] = useState<DayOffInput>(() => ({ startDate: today(), endDate: today(), reason: "" }));
  const [form, setForm] = useState<DayOffInput>(initial);
  const [error, setError] = useState<string | null>(null);
  const [confirmLeave, setConfirmLeave] = useState(false);
  const set = <K extends keyof DayOffInput>(key: K, value: DayOffInput[K]) => setForm((f) => ({ ...f, [key]: value }));
  const setStart = (startDate: string) =>
    setForm((f) => ({ ...f, startDate, endDate: isCompleteDate(startDate) ? clampEnd(startDate, f.endDate) : f.endDate }));

  const rangeInvalid = form.startDate !== "" && form.endDate !== "" && form.endDate < form.startDate;
  const dirty = JSON.stringify(form) !== JSON.stringify(initial);

  async function save(e: FormEvent) {
    e.preventDefault();
    if (rangeInvalid) return;
    try {
      await api.addDayOff(form);
      onSaved?.();
      onClose();
    } catch (err) {
      setError(String(err));
    }
  }

  function back() {
    if (dirty) setConfirmLeave(true);
    else onClose();
  }

  return (
    <Modal title="新增假日">
      <form className="form" onSubmit={save}>
        <div className="row">
          <label>
            起始日期 *
            <input type="date" required value={form.startDate} onChange={(e) => setStart(e.target.value)} />
          </label>
          <label>
            結束日期 *
            <input
              type="date"
              required
              value={form.endDate}
              onChange={(e) => set("endDate", e.target.value)}
              // 鍵盤逐段輸入時中途的值可能比較早，離開欄位才校正，避免打到一半被改掉。
              onBlur={() => set("endDate", clampEnd(form.startDate, form.endDate))}
            />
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
