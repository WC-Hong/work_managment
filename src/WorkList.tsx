import { useCallback, useEffect, useMemo, useState } from "react";
import { confirm, message, open, save } from "@tauri-apps/plugin-dialog";
import { api, SearchQuery, WorkSummary } from "./api";
import { DayOffForm } from "./DayOffForm";
import { EMPTY_QUERY, SearchDialog } from "./SearchDialog";
import { applySort, nextSort, NO_SORT, SortColumn, sortArrow, SortState } from "./sort";
import { WorkForm } from "./WorkForm";
import { WorkRow } from "./WorkRow";

const COLUMNS: [SortColumn, string][] = [
  ["name", "工作名稱"],
  ["startDate", "起始日期"],
  ["endDate", "結束日期"],
  ["urgency", "緊急程度"],
  ["status", "目前狀態"],
  ["estimateHours", "預估工時"],
  ["progress", "進度百分比"],
  ["note", "備註"],
];

export function WorkList() {
  const [works, setWorks] = useState<WorkSummary[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [creating, setCreating] = useState(false);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [sort, setSort] = useState<SortState>(NO_SORT);
  const [searching, setSearching] = useState(false);
  const [addingDayOff, setAddingDayOff] = useState(false);
  // 套用中的搜尋條件；null 表示沒有篩選。資料變動時依同樣的條件重新整理。
  const [filter, setFilter] = useState<SearchQuery | null>(null);

  const rows = useMemo(() => applySort(works, sort), [works, sort]);

  const refresh = useCallback(async () => {
    try {
      setWorks(filter ? await api.searchWorks(filter) : await api.listWorks());
    } catch (err) {
      setError(String(err));
    }
  }, [filter]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  async function exportDb() {
    const path = await save({
      title: "匯出資料",
      defaultPath: `work_managment-${new Date().toISOString().slice(0, 10)}.db`,
      filters: [{ name: "SQLite 資料庫", extensions: ["db"] }],
    });
    if (!path) return;
    try {
      await api.exportDb(path);
      await message(`已匯出到
${path}`, { title: "匯出資料", kind: "info" });
    } catch (err) {
      await message(String(err), { title: "匯出失敗", kind: "error" });
    }
  }

  async function importDb() {
    const path = await open({
      title: "匯入資料",
      multiple: false,
      directory: false,
      filters: [{ name: "SQLite 資料庫", extensions: ["db", "sqlite", "bak"] }],
    });
    if (!path) return;
    try {
      await api.checkImport(path);
    } catch (err) {
      await message(String(err), { title: "無法匯入", kind: "error" });
      return;
    }
    const ok = await confirm("匯入會整個取代目前的資料。目前的資料會先自動備份。確定要匯入嗎？", {
      title: "匯入資料",
      kind: "warning",
    });
    if (!ok) return;
    try {
      const backup = await api.importDb(path);
      await message(`匯入完成。原本的資料已備份到
${backup}`, { title: "匯入資料", kind: "info" });
    } catch (err) {
      await message(String(err), { title: "匯入失敗", kind: "error" });
    }
    refresh();
  }

  return (
    <div className="work-list">
      <div className="toolbar">
        {filter && (
          <>
            <span className="filter-badge">已篩選（{works.length} 筆）</span>
            <button onClick={() => setFilter(null)}>清除篩選</button>
          </>
        )}
        <span className="spacer" />
        <button onClick={() => setSearching(true)}>搜尋</button>
        <button className="primary" onClick={() => setCreating(true)}>
          ＋ 新增工作
        </button>
        <button onClick={() => setAddingDayOff(true)}>新增假日</button>
        <button onClick={importDb}>匯入資料</button>
        <button onClick={exportDb}>匯出資料</button>
      </div>
      {error && (
        <p className="field-error">
          {error}{" "}
          <button className="link" onClick={() => setError(null)}>
            ✕
          </button>
        </p>
      )}
      <div className="table-card">
        <table className="works">
          <thead>
            <tr>
              {COLUMNS.map(([column, label]) => (
                <th key={column} onClick={() => setSort((s) => nextSort(s, column))}>
                  {label} {sortArrow(sort, column)}
                </th>
              ))}
              <th className="actions-col" />
            </tr>
          </thead>
          <tbody>
            {rows.map((w) => (
              <WorkRow
                key={w.workId}
                work={w}
                onOpen={() => setEditingId(w.workId)}
                onChanged={refresh}
                onError={setError}
              />
            ))}
            {rows.length === 0 && (
              <tr>
                <td className="empty" colSpan={COLUMNS.length + 1}>
                  {filter ? "沒有符合條件的工作" : "還沒有工作，按「＋ 新增工作」開始吧"}
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
      {searching && (
        <SearchDialog initial={filter ?? EMPTY_QUERY} onSearch={setFilter} onClose={() => setSearching(false)} />
      )}
      {addingDayOff && <DayOffForm onClose={() => setAddingDayOff(false)} />}
      {creating && <WorkForm onClose={() => setCreating(false)} onSaved={refresh} />}
      {editingId !== null && (
        <WorkForm workId={editingId} onClose={() => setEditingId(null)} onSaved={refresh} />
      )}
    </div>
  );
}
