//! Tauri commands：工作排程模組的薄轉接層。

use std::sync::Mutex;

use tauri::State;

use crate::schedule::{
    DayOffInput, Schedule, SearchQuery, WorkDetail, WorkInput, WorkPatch, WorkSummary,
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
