import { CSSProperties, DragEvent, useCallback, useEffect, useState } from "react";
import { api, Board as BoardData, STATUS_LABELS, Status, URGENCY_LABELS, WorkSummary } from "./api";
import { WorkForm } from "./WorkForm";

const GROUPS: { status: Status; key: keyof BoardData }[] = [
  { status: 0, key: "todo" },
  { status: 1, key: "inProcess" },
  { status: 2, key: "done" },
];

const EMPTY_BOARD: BoardData = { todo: [], inProcess: [], done: [] };

/** 工作板：依目前狀態分成三個群組，拖拉卡片改狀態，點擊卡片開啟修改視窗。 */
export function Board() {
  const [board, setBoard] = useState<BoardData>(EMPTY_BOARD);
  const [error, setError] = useState<string | null>(null);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [creatingStatus, setCreatingStatus] = useState<Status | null>(null);
  const [dragging, setDragging] = useState<WorkSummary | null>(null);
  const [dropStatus, setDropStatus] = useState<Status | null>(null);

  const refresh = useCallback(async () => {
    try {
      setBoard(await api.board());
    } catch (err) {
      setError(String(err));
    }
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  async function drop(status: Status) {
    const work = dragging;
    setDragging(null);
    setDropStatus(null);
    if (!work || work.status === status) return;
    try {
      await api.patchWork(work.workId, { field: "status", value: status });
    } catch (err) {
      setError(String(err));
    }
    // 失敗時重新取得的資料就是原本的狀態，卡片回到原本的群組。
    refresh();
  }

  return (
    <div className="board-view">
      {error && (
        <p className="field-error">
          {error}{" "}
          <button className="link" onClick={() => setError(null)}>
            ✕
          </button>
        </p>
      )}
      <div className="board">
        {GROUPS.map(({ status, key }) => {
          const works = board[key];
          const canCreate = status !== 2;
          const dropTarget = dragging !== null && dropStatus === status && dragging.status !== status;
          return (
            <section
              key={status}
              className={`group status-${status}${dropTarget ? " drop-target" : ""}`}
              onDragOver={(e) => {
                if (!dragging) return;
                e.preventDefault();
                e.dataTransfer.dropEffect = "move";
                setDropStatus(status);
              }}
              onDragLeave={(e) => {
                // 移到群組裡的卡片上也會觸發 dragleave，只有真的離開群組才取消提示。
                if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setDropStatus(null);
              }}
              onDrop={(e) => {
                e.preventDefault();
                drop(status);
              }}
            >
              <header className="group-header">
                <h2>{STATUS_LABELS[status]}</h2>
                <span className="group-count">{works.length}</span>
                <span className="spacer" />
                {canCreate && (
                  <button className="link group-add" title="新增工作" onClick={() => setCreatingStatus(status)}>
                    ＋
                  </button>
                )}
              </header>
              <div className="cards">
                {works.map((w) => (
                  <Card
                    key={w.workId}
                    work={w}
                    dragging={dragging?.workId === w.workId}
                    onOpen={() => setEditingId(w.workId)}
                    onDragStart={(e) => {
                      e.dataTransfer.effectAllowed = "move";
                      e.dataTransfer.setData("text/plain", String(w.workId));
                      setDragging(w);
                    }}
                    onDragEnd={() => {
                      setDragging(null);
                      setDropStatus(null);
                    }}
                  />
                ))}
              </div>
              {canCreate && (
                <button className="group-add-bottom" onClick={() => setCreatingStatus(status)}>
                  ＋ 新增工作
                </button>
              )}
            </section>
          );
        })}
      </div>
      {creatingStatus !== null && (
        <WorkForm initialStatus={creatingStatus} onClose={() => setCreatingStatus(null)} onSaved={refresh} />
      )}
      {editingId !== null && <WorkForm workId={editingId} onClose={() => setEditingId(null)} onSaved={refresh} />}
    </div>
  );
}

interface CardProps {
  work: WorkSummary;
  dragging: boolean;
  onOpen: () => void;
  onDragStart: (e: DragEvent) => void;
  onDragEnd: () => void;
}

/** 工作板上的一張卡片，唯讀；點擊開啟修改視窗，可以拖到別的群組。 */
function Card({ work: w, dragging, onOpen, onDragStart, onDragEnd }: CardProps) {
  return (
    <article
      className={`card${dragging ? " dragging" : ""}`}
      draggable
      title="點擊開啟修改視窗，拖拉到別的群組改目前狀態"
      onClick={onOpen}
      onDragStart={onDragStart}
      onDragEnd={onDragEnd}
    >
      <div className="card-title">
        <span className="card-name">{w.name}</span>
        <span className={`urgency-tag urgency-${w.urgency}`}>{URGENCY_LABELS[w.urgency]}</span>
      </div>
      <div className="card-dates">
        {w.startDate} – {w.endDate}
      </div>
      <div className="progress">
        <div className="progress-track" style={{ "--value": `${w.progress}%` } as CSSProperties} />
        <span className="progress-text">{w.progress}%</span>
      </div>
    </article>
  );
}
