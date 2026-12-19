//! v1 → v2 升級。`fixtures/v1.db` 是 v1 的資料庫：
//! 「完成的」Done 100%、「還沒開始」TODO 0%、「進行中」In Process 40%。

mod common;

use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use common::open;
use rusqlite::Connection;
use work_managment_lib::schedule::{Error, Schedule, Status, WorkPatch};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/v1.db")
}

/// 複製一份 v1 資料庫，避免改到 fixture 本身。
fn copy_of_v1() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v1.db");
    std::fs::copy(fixture(), &path).unwrap();
    (dir, path)
}

fn assert_upgraded(s: &Schedule) {
    let mut works: Vec<(String, u8, Status)> = s
        .list_works()
        .unwrap()
        .into_iter()
        .map(|w| (w.name, w.progress, w.status))
        .collect();
    works.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        works,
        [
            ("完成的".into(), 99, Status::InProcess),
            ("進行中".into(), 40, Status::InProcess),
            ("還沒開始".into(), 0, Status::Todo),
        ]
    );
    let today = NaiveDate::from_ymd_opt(2026, 1, 9).unwrap();
    assert!(s.board(today).unwrap().done.is_empty());
}

#[test]
fn opening_a_v1_database_upgrades_it() {
    let (_dir, path) = copy_of_v1();
    let s = Schedule::open(&path).unwrap();
    assert_upgraded(&s);
    // 升級後的資料庫可以正常寫入，再開一次不會重複升級。
    let id = s.list_works().unwrap()[0].work_id;
    s.patch_work(id, WorkPatch::Status(Status::Done)).unwrap();
    drop(s);
    let s = Schedule::open(&path).unwrap();
    assert_eq!(s.get_work(id).unwrap().status, Status::Done);
}

#[test]
fn importing_a_v1_file_upgrades_it() {
    let mut f = open();
    let (_dir, path) = copy_of_v1();
    Schedule::check_import(&path).unwrap();
    f.schedule.import(&path).unwrap();
    assert_upgraded(&f.schedule);
}

#[test]
fn importing_a_file_newer_than_v2_is_rejected() {
    let mut f = open();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("v3.db");
    f.schedule.export(&path).unwrap();
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", 3)
        .unwrap();
    assert!(matches!(
        f.schedule.import(&path).unwrap_err(),
        Error::InvalidImport(_)
    ));
}
