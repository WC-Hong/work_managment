import { useState } from "react";
import { PublicHolidaySyncNotice } from "./PublicHolidaySyncNotice";
import { WorkList } from "./WorkList";
import "./App.css";

const TABS = ["工作清單", "工作板", "甘特圖", "日曆"] as const;
type Tab = (typeof TABS)[number];

function App() {
  const [tab, setTab] = useState<Tab>("工作清單");

  return (
    <main className="app">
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
      <section className="tab-panel">{tab === "工作清單" ? <WorkList /> : null}</section>
      <PublicHolidaySyncNotice />
    </main>
  );
}

export default App;
