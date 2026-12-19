use std::path::Path;

use rusqlite::{Connection, OpenFlags};

/// 目前的 schema 版本，存在 `PRAGMA user_version`，匯入時用來驗證。
pub const VERSION: i64 = 2;

const CREATE: &str = "
CREATE TABLE work (
    work_id        INTEGER PRIMARY KEY AUTOINCREMENT,
    name           TEXT    NOT NULL,
    start_date     TEXT    NOT NULL,
    end_date       TEXT    NOT NULL,
    urgency        INTEGER NOT NULL DEFAULT 2,
    status         INTEGER NOT NULL DEFAULT 0,
    estimate_hours REAL    NOT NULL,
    progress       INTEGER NOT NULL DEFAULT 0 CHECK (progress BETWEEN 0 AND 100),
    note           TEXT,
    done_date      TEXT,
    CHECK (end_date >= start_date)
);
CREATE TABLE work_item (
    item_id        INTEGER PRIMARY KEY AUTOINCREMENT,
    work_id        INTEGER NOT NULL REFERENCES work(work_id) ON DELETE CASCADE,
    parent_item_id INTEGER REFERENCES work_item(item_id) ON DELETE CASCADE,
    content        TEXT    NOT NULL,
    done           INTEGER NOT NULL DEFAULT 0 CHECK (done IN (0, 1)),
    sort_order     INTEGER NOT NULL
);
CREATE INDEX work_item_work ON work_item(work_id);
CREATE TABLE day_off (
    dayoff_id  INTEGER PRIMARY KEY AUTOINCREMENT,
    start_date TEXT    NOT NULL,
    end_date   TEXT    NOT NULL,
    reason     TEXT    NOT NULL,
    read_only  INTEGER NOT NULL DEFAULT 0 CHECK (read_only IN (0, 1)),
    CHECK (end_date >= start_date)
);
";

/// 必要的表與欄位，匯入時用來驗證來源檔案。
pub const REQUIRED_COLUMNS: &[(&str, &[&str])] = &[
    (
        "work",
        &[
            "work_id",
            "name",
            "start_date",
            "end_date",
            "urgency",
            "status",
            "estimate_hours",
            "progress",
            "note",
            "done_date",
        ],
    ),
    (
        "work_item",
        &[
            "item_id",
            "work_id",
            "parent_item_id",
            "content",
            "done",
            "sort_order",
        ],
    ),
    (
        "day_off",
        &["dayoff_id", "start_date", "end_date", "reason", "read_only"],
    ),
];

/// v1 之後才加的欄位；驗證 v1 的匯入檔時不要求。
const ADDED_IN_V2: &[(&str, &str)] = &[("work", "done_date")];

/// v1 → v2：加上完成日期。舊的 Done 工作沒有完成日期，一律改成 In Process 99%。
const MIGRATE_V1: &str = "
ALTER TABLE work ADD COLUMN done_date TEXT;
UPDATE work SET status = 1, progress = 99 WHERE status = 2;
";

pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "foreign_keys", true)?;
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version == 0 {
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(CREATE)?;
        tx.pragma_update(None, "user_version", VERSION)?;
        tx.commit()?;
    }
    migrate(&conn)?;
    Ok(conn)
}

/// 把舊版資料庫升級到目前的版本，整個升級在同一個 transaction 裡。
pub fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    if version == 1 {
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(MIGRATE_V1)?;
        tx.pragma_update(None, "user_version", VERSION)?;
        tx.commit()?;
    }
    Ok(())
}

/// 確認 `path` 是這個 app 的資料庫：SQLite 檔、user_version 不比目前新、必要的表和欄位都在。
pub fn validate_import(path: &Path) -> Result<(), String> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("無法開啟檔案：{e}"))?;
    let version: i64 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(|_| "不是 SQLite 資料庫檔案".to_string())?;
    if !(1..=VERSION).contains(&version) {
        return Err(format!(
            "資料庫版本不符（檔案是 {version}，需要 1–{VERSION}）"
        ));
    }
    for (table, columns) in REQUIRED_COLUMNS {
        let mut stmt = conn
            .prepare("SELECT name FROM pragma_table_info(?1)")
            .map_err(|e| e.to_string())?;
        let present: Vec<String> = stmt
            .query_map([table], |r| r.get(0))
            .and_then(|rows| rows.collect())
            .map_err(|e| e.to_string())?;
        if present.is_empty() {
            return Err(format!("缺少資料表 {table}"));
        }
        let missing = columns
            .iter()
            .filter(|c| version >= 2 || !ADDED_IN_V2.contains(&(*table, **c)))
            .find(|c| !present.iter().any(|p| p == *c));
        if let Some(missing) = missing {
            return Err(format!("資料表 {table} 缺少欄位 {missing}"));
        }
    }
    Ok(())
}
