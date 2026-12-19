//! Tauri commands：工作排程模組的薄轉接層。

use std::sync::Mutex;

use chrono::Datelike;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::public_holidays::{self, PublicHolidaySource};

use crate::schedule::{
    Board, CalendarMonth, DayOff, DayOffInput, Gantt, Schedule, SearchQuery, WorkDetail, WorkInput,
    WorkPatch, WorkSummary,
};

pub struct AppState(pub Mutex<Schedule>);

type CmdResult<T> = Result<T, String>;

fn with<T>(
    state: &State<AppState>,
    f: impl FnOnce(&mut Schedule) -> crate::schedule::Result<T>,
) -> CmdResult<T> {
    let mut schedule = state.0.lock().map_err(|e| e.to_string())?;
    f(&mut schedule).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_works(state: State<AppState>) -> CmdResult<Vec<WorkSummary>> {
    with(&state, |s| s.list_works())
}

#[tauri::command]
pub fn search_works(state: State<AppState>, query: SearchQuery) -> CmdResult<Vec<WorkSummary>> {
    let today = chrono::Local::now().date_naive();
    with(&state, |s| s.search(&query, today))
}

#[tauri::command]
pub fn board(state: State<AppState>) -> CmdResult<Board> {
    let today = chrono::Local::now().date_naive();
    with(&state, |s| s.board(today))
}

/// `from` 是甘特圖視窗的第一天（YYYY-MM-DD）。
#[tauri::command]
pub fn gantt(state: State<AppState>, from: String) -> CmdResult<Gantt> {
    let today = chrono::Local::now().date_naive();
    with(&state, |s| s.gantt(&from, today))
}

/// `month` 是該月任一天（YYYY-MM-DD）或 YYYY-MM。
#[tauri::command]
pub fn calendar(state: State<AppState>, month: String) -> CmdResult<CalendarMonth> {
    let today = chrono::Local::now().date_naive();
    with(&state, |s| s.calendar(&month, today))
}

/// 回傳 `[start, end]`。
#[tauri::command]
pub fn shift_dates(
    state: State<AppState>,
    start: String,
    end: String,
    delta_days: i64,
) -> CmdResult<(String, String)> {
    with(&state, |s| s.shift_dates(&start, &end, delta_days))
}

#[tauri::command]
pub fn compute_estimate(state: State<AppState>, start: String, end: String) -> CmdResult<f64> {
    with(&state, |s| s.compute_estimate(&start, &end))
}

#[tauri::command]
pub fn create_work(state: State<AppState>, input: WorkInput) -> CmdResult<i64> {
    with(&state, |s| s.create_work(input))
}

#[tauri::command]
pub fn get_work(state: State<AppState>, work_id: i64) -> CmdResult<WorkDetail> {
    with(&state, |s| s.get_work(work_id))
}

#[tauri::command]
pub fn update_work(state: State<AppState>, work_id: i64, input: WorkInput) -> CmdResult<()> {
    with(&state, |s| s.update_work(work_id, input))
}

#[tauri::command]
pub fn delete_work(state: State<AppState>, work_id: i64) -> CmdResult<()> {
    with(&state, |s| s.delete_work(work_id))
}

#[tauri::command]
pub fn patch_work(state: State<AppState>, work_id: i64, patch: WorkPatch) -> CmdResult<()> {
    with(&state, |s| s.patch_work(work_id, patch))
}

#[tauri::command]
pub fn add_day_off(state: State<AppState>, input: DayOffInput) -> CmdResult<i64> {
    with(&state, |s| s.add_day_off(input))
}

#[tauri::command]
pub fn list_day_offs(state: State<AppState>) -> CmdResult<Vec<DayOff>> {
    with(&state, |s| s.list_day_offs())
}

#[tauri::command]
pub fn update_day_off(state: State<AppState>, dayoff_id: i64, input: DayOffInput) -> CmdResult<()> {
    with(&state, |s| s.update_day_off(dayoff_id, input))
}

#[tauri::command]
pub fn delete_day_off(state: State<AppState>, dayoff_id: i64) -> CmdResult<()> {
    with(&state, |s| s.delete_day_off(dayoff_id))
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PublicHolidaySyncFailed {
    year: i32,
    message: String,
}

/// 在背景同步今年和明年的國定假日，立即返回。失敗時發出 `public-holiday-sync-failed` 事件。
#[tauri::command]
pub fn sync_public_holidays(app: AppHandle) {
    std::thread::spawn(move || {
        let source = public_holidays::default_source();
        let this_year = chrono::Local::now().year();
        for year in [this_year, this_year + 1] {
            // 下載時不鎖資料庫，避免拖慢 UI 的操作。
            let result = source
                .fetch(year)
                .map_err(|e| e.to_string())
                .and_then(|holidays| {
                    let state = app.state::<AppState>();
                    let schedule = state.0.lock().map_err(|e| e.to_string())?;
                    schedule
                        .replace_public_holidays(year, &holidays)
                        .map_err(|e| e.to_string())
                });
            if let Err(message) = result {
                let _ = app.emit(
                    "public-holiday-sync-failed",
                    PublicHolidaySyncFailed { year, message },
                );
            }
        }
    });
}

#[tauri::command]
pub fn export_db(state: State<AppState>, path: String) -> CmdResult<()> {
    with(&state, |s| s.export(&path))
}

#[tauri::command]
pub fn check_import(path: String) -> CmdResult<()> {
    Schedule::check_import(&path).map_err(|e| e.to_string())
}

/// 回傳匯入前自動產生的備份檔路徑。
#[tauri::command]
pub fn import_db(state: State<AppState>, path: String) -> CmdResult<String> {
    with(&state, |s| s.import(&path)).map(|backup| backup.display().to_string())
}
