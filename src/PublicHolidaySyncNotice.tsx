import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "./api";

interface SyncFailed {
  year: number;
  message: string;
}

// React StrictMode 在開發模式會執行兩次 effect；同步只需要啟動一次。
let started = false;

/** 啟動國定假日的背景同步；失敗時在角落顯示不打斷操作的提示。 */
export function PublicHolidaySyncNotice() {
  const [failures, setFailures] = useState<SyncFailed[]>([]);

  useEffect(() => {
    const unlisten = listen<SyncFailed>("public-holiday-sync-failed", (e) => setFailures((f) => [...f, e.payload]));
    unlisten.then(() => {
      if (started) return;
      started = true;
      api.syncPublicHolidays().catch((err) => setFailures((f) => [...f, { year: 0, message: String(err) }]));
    });
    return () => {
      unlisten.then((f) => f());
    };
  }, []);

  if (failures.length === 0) return null;
  return (
    <div className="toast" role="status">
      <div>
        {failures.map((f, i) => (
          <div key={i} title={f.message}>
            {f.year ? `無法取得 ${f.year} 年國定假日，沿用既有資料` : `國定假日同步失敗：${f.message}`}
          </div>
        ))}
      </div>
      <button className="link" title="關閉" onClick={() => setFailures([])}>
        ✕
      </button>
    </div>
  );
}
