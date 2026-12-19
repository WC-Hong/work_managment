mod commands;
pub mod public_holidays;
pub mod schedule;

use std::sync::Mutex;

use tauri::Manager;

use commands::AppState;
use schedule::Schedule;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let schedule = Schedule::open(dir.join("work.db"))?;
            app.manage(AppState(Mutex::new(schedule)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_works,
            commands::search_works,
            commands::board,
            commands::gantt,
            commands::calendar,
            commands::shift_dates,
            commands::compute_estimate,
            commands::create_work,
            commands::get_work,
            commands::update_work,
            commands::patch_work,
            commands::delete_work,
            commands::add_day_off,
            commands::list_day_offs,
            commands::update_day_off,
            commands::delete_day_off,
            commands::sync_public_holidays,
            commands::export_db,
            commands::check_import,
            commands::import_db,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
