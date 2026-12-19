import { FormEvent, useEffect, useState } from "react";
import { api, DayOffInput } from "./api";
import { clampEnd, isCompleteDate, today } from "./date";
import { ConfirmModal } from "./ConfirmModal";
import { Modal } from "./Modal";

interface Props {
  /** 有值時是修改這筆自訂放假的視窗，沒有值時是新增視窗。 */
  dayOffId?: number;
  onClose: () => void;
  onSaved?: () => void;
}

/** 新增或修改放假。以整天為單位，起訖日期都算在內；不會重算既有工作的預估工時。 */
export function DayOffForm({ dayOffId, onClose, onSaved }: Props) {
  const editing = dayOffId !== undefined;
  const [blank] = useState<DayOffInput>(() => ({ startDate: today(), endDate: today(), reason: "" }));
  const [initial, setInitial] = useState<DayOffInput>(blank);
  const [form, setForm] = useState<DayOffInput>(blank);
  const [loading, setLoading] = useState(editing);
  const [error, setError] = useState<string | null>(null);
  const [confirmLeave, setConfirmLeave] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const set = <K extends keyof DayOffInput>(key: K, value: DayOffInput[K]) => setForm((f) => ({ ...f, [key]: value }));
  const setStart = (startDate: string) =>
    setForm((f) => ({ ...f, startDate, endDate: isCompleteDate(startDate) ? clampEnd(startDate, f.endDate) : f.endDate }));

  useEffect(() => {
    if (dayOffId === undefined) return;
    api
      .listDayOffs()
      .then((offs) => {
        const off = offs.find((o) => o.dayoffId === dayOffId);
        if (!off) throw `找不到放假 ${dayOffId}`;
        const loaded = { startDate: off.startDate, endDate: off.endDate, reason: off.reason };
        setInitial(loaded);
        setForm(loaded);
      })
      .catch((err) => setError(String(err)))
      .finally(() => setLoading(false));
  }, [dayOffId]);

  const rangeInvalid = form.startDate !== "" && form.endDate !== "" && form.endDate < form.startDate;
  const dirty = JSON.stringify(form) !== JSON.stringify(initial);

  async function save(e: FormEvent) {
    e.preventDefault();
    if (rangeInvalid) return;
    try {
      if (editing) await api.updateDayOff(dayOffId, form);
      else await api.addDayOff(form);
      onSaved?.();
      onClose();
    } catch (err) {
      setError(String(err));
    }
  }

  async function remove() {
    setConfirmDelete(false);
    if (!editing) return;
    try {
      await api.deleteDayOff(dayOffId);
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
    <Modal title={editing ? "修改假日" : "新增假日"}>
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
        <p className="hint">{editing ? "修改或刪除" : "新增"}假日不會改動既有工作的預估工時。</p>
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
          title="刪除假日"
          message={`確定要刪除「${initial.reason}」嗎？`}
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
