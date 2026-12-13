//! Tauri commands：工作排程模組的薄轉接層。

use std::sync::Mutex;

use tauri::State;

use crate::schedule::{Schedule, WorkInput, WorkSummary};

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
pub fn compute_estimate(state: State<AppState>, start: String, end: String) -> CmdResult<f64> {
    with(&state, |s| s.compute_estimate(&start, &end))
}

#[tauri::command]
pub fn create_work(state: State<AppState>, input: WorkInput) -> CmdResult<i64> {
    with(&state, |s| s.create_work(input))
}
