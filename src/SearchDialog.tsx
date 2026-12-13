import { FormEvent, useState } from "react";
import { SearchQuery, STATUS_LABELS, Status, URGENCY_LABELS, Urgency } from "./api";
import { Modal } from "./Modal";

export const EMPTY_QUERY: SearchQuery = {
  name: "",
  content: "",
  note: "",
  urgency: null,
  status: null,
  startDate: null,
  endDate: null,
};

interface Props {
  initial: SearchQuery;
  onSearch: (query: SearchQuery) => void;
  onClose: () => void;
}

/** 搜尋視窗。只能用「返回」關閉，點外面不會關掉。 */
export function SearchDialog({ initial, onSearch, onClose }: Props) {
  const [q, setQ] = useState<SearchQuery>(initial);
  const set = <K extends keyof SearchQuery>(key: K, value: SearchQuery[K]) => setQ((s) => ({ ...s, [key]: value }));

  const rangeInvalid = q.startDate !== null && q.endDate !== null && q.endDate < q.startDate;

  function submit(e: FormEvent) {
    e.preventDefault();
    if (rangeInvalid) return;
    onSearch(q);
    onClose();
  }

  return (
    <Modal title="搜尋">
      <form className="form" onSubmit={submit}>
        <p className="hint">文字欄位可用空白分隔多個關鍵字，符合任一個就算；不同條件之間必須全部符合。</p>
        <label>
          工作名稱
          <input value={q.name} onChange={(e) => set("name", e.target.value)} />
        </label>
        <label>
          工作內容
          <input value={q.content} onChange={(e) => set("content", e.target.value)} />
        </label>
        <label>
          備註
          <input value={q.note} onChange={(e) => set("note", e.target.value)} />
        </label>
        <div className="row">
          <label>
            起始日期
            <input type="date" value={q.startDate ?? ""} onChange={(e) => set("startDate", e.target.value || null)} />
          </label>
          <label>
            結束日期
            <input type="date" value={q.endDate ?? ""} onChange={(e) => set("endDate", e.target.value || null)} />
          </label>
        </div>
        {rangeInvalid && <p className="field-error">結束日期不能早於起始日期</p>}
        <div className="row">
          <label>
            緊急程度
            <select
              value={q.urgency ?? ""}
              onChange={(e) => set("urgency", e.target.value === "" ? null : (Number(e.target.value) as Urgency))}
            >
              <option value="">（不限）</option>
              {Object.entries(URGENCY_LABELS).map(([v, l]) => (
                <option key={v} value={v}>
                  {l}
                </option>
              ))}
            </select>
          </label>
          <label>
            目前狀態
            <select
              value={q.status ?? ""}
              onChange={(e) => set("status", e.target.value === "" ? null : (Number(e.target.value) as Status))}
            >
              <option value="">（不限）</option>
              {Object.entries(STATUS_LABELS).map(([v, l]) => (
                <option key={v} value={v}>
                  {l}
                </option>
              ))}
            </select>
          </label>
        </div>
        <div className="actions">
          <button type="button" className="left" onClick={() => setQ(EMPTY_QUERY)}>
            清空條件
          </button>
          <button type="button" onClick={onClose}>
            返回
          </button>
          <button type="submit" className="primary" disabled={rangeInvalid}>
            查詢
          </button>
        </div>
      </form>
    </Modal>
  );
}
