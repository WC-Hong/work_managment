import { useState } from "react";
import { Board } from "./Board";
import { Calendar } from "./Calendar";
import { Gantt } from "./Gantt";
import { PublicHolidaySyncNotice } from "./PublicHolidaySyncNotice";
import { WorkList } from "./WorkList";
import "./App.css";

const TABS = ["工作清單", "工作板", "甘特圖", "日曆"] as const;
type Tab = (typeof TABS)[number];

function App() {
  const [tab, setTab] = useState<Tab>("工作清單");

  return (
    <main className="app">
      <header className="topbar">
        <h1 className="brand">工作管理</h1>
        <nav className="tabs" role="tablist">
          {TABS.map((t) => (
            <button
              key={t}
              role="tab"
              aria-selected={t === tab}
              className={t === tab ? "tab active" : "tab"}
              onClick={() => setTab(t)}
            >
              {t}
            </button>
          ))}
        </nav>
      </header>
      <section className="tab-panel">
        {tab === "工作清單" && <WorkList />}
        {tab === "工作板" && <Board />}
        {tab === "甘特圖" && <Gantt />}
        {tab === "日曆" && <Calendar />}
      </section>
      <PublicHolidaySyncNotice />
    </main>
  );
}

export default App;
