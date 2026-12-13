mod common;

use common::{Fixture, item, open, work};
use rusqlite::Connection;
use work_managment_lib::schedule::{DayOffInput, Error, Schedule, WorkDetail};

/// 一筆有樹的工作和一筆放假。
fn seed(f: &Fixture) {
    let mut w = work("無人機", "2026-01-05", "2026-01-09");
    w.note = Some("備註".into());
    w.items = vec![
        item("設計", vec![item("畫圖", vec![])]),
        item("實作", vec![]),
    ];
    f.schedule.create_work(w).unwrap();
    f.schedule
        .create_work(work("地面站", "2026-02-02", "2026-02-03"))
        .unwrap();
    f.schedule
        .add_day_off(DayOffInput {
            start_date: "2026-01-07".into(),
            end_date: "2026-01-07".into(),
            reason: "請假".into(),
        })
        .unwrap();
}

/// 所有工作（含樹）與放假（起、訖、原因、唯讀），用來比對兩個資料庫的內容。
type Snapshot = (Vec<WorkDetail>, Vec<(String, String, String, bool)>);

fn snapshot(s: &Schedule) -> Snapshot {
    let works = s
        .list_works()
        .unwrap()
        .iter()
        .map(|w| s.get_work(w.work_id).unwrap())
        .collect();
    let offs = s
        .list_day_offs()
        .unwrap()
        .into_iter()
        .map(|d| (d.start_date, d.end_date, d.reason, d.read_only))
        .collect();
    (works, offs)
}

#[test]
fn exported_file_opens_with_the_same_data() {
    let f = open();
    seed(&f);
    let dest = f.dir.path().join("export.db");

    f.schedule.export(&dest).unwrap();

    let exported = Schedule::open(&dest).unwrap();
    assert_eq!(snapshot(&exported), snapshot(&f.schedule));
}

#[test]
fn export_overwrites_an_existing_file() {
    let f = open();
    seed(&f);
    let dest = f.dir.path().join("export.db");
    std::fs::write(&dest, b"old contents").unwrap();

    f.schedule.export(&dest).unwrap();

    assert_eq!(
        snapshot(&Schedule::open(&dest).unwrap()),
        snapshot(&f.schedule)
    );
}

#[test]
fn export_then_import_restores_the_data() {
    let mut f = open();
    seed(&f);
    let before = snapshot(&f.schedule);
    let dest = f.dir.path().join("export.db");
    f.schedule.export(&dest).unwrap();

    let id = f.schedule.list_works().unwrap()[0].work_id;
    f.schedule.delete_work(id).unwrap();
    f.schedule
        .create_work(work("後來加的", "2026-03-02", "2026-03-02"))
        .unwrap();

    f.schedule.import(&dest).unwrap();

    assert_eq!(snapshot(&f.schedule), before);
    // 匯入後仍然可以正常寫入，而且外鍵 cascade 仍有效
    let id = f.schedule.list_works().unwrap()[0].work_id;
    f.schedule.delete_work(id).unwrap();
}

#[test]
fn import_backs_up_the_current_database_first() {
    let mut f = open();
    seed(&f);
    let before = snapshot(&f.schedule);
    let other = open();
    other
        .schedule
        .create_work(work("別的資料", "2026-01-05", "2026-01-05"))
        .unwrap();
    let src = other.dir.path().join("work.db");

    let backup = f.schedule.import(&src).unwrap();

    assert!(backup.extension().is_some_and(|e| e == "bak"), "{backup:?}");
    assert_eq!(backup.parent(), Some(f.dir.path()));
    assert_eq!(snapshot(&Schedule::open(&backup).unwrap()), before);
    assert_eq!(f.schedule.list_works().unwrap()[0].name, "別的資料");
}

fn assert_rejected(f: &mut Fixture, src: &std::path::Path) {
    let before = snapshot(&f.schedule);
    let files_before = std::fs::read_dir(f.dir.path()).unwrap().count();

    let err = f.schedule.import(src).unwrap_err();

    assert!(matches!(err, Error::InvalidImport(_)), "{err:?}");
    assert_eq!(snapshot(&f.schedule), before);
    assert_eq!(
        std::fs::read_dir(f.dir.path()).unwrap().count(),
        files_before,
        "不應產生備份"
    );
}

#[test]
fn rejects_a_file_that_is_not_sqlite() {
    let mut f = open();
    seed(&f);
    let other = tempfile::tempdir().unwrap();
    let src = other.path().join("notes.db");
    std::fs::write(&src, "這不是資料庫".repeat(100)).unwrap();
    assert_rejected(&mut f, &src);
}

#[test]
fn rejects_a_missing_file() {
    let mut f = open();
    let other = tempfile::tempdir().unwrap();
    assert_rejected(&mut f, &other.path().join("nope.db"));
}

/// 建一個合法的匯出檔，再用 `tamper` 破壞它。
fn tampered(tamper: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let src = open();
    seed(&src);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tampered.db");
    src.schedule.export(&path).unwrap();
    Connection::open(&path)
        .unwrap()
        .execute_batch(tamper)
        .unwrap();
    (dir, path)
}

#[test]
fn rejects_a_different_schema_version() {
    let mut f = open();
    let (_dir, src) = tampered("PRAGMA user_version = 99;");
    assert_rejected(&mut f, &src);
}

#[test]
fn rejects_a_missing_table() {
    let mut f = open();
    let (_dir, src) = tampered("PRAGMA foreign_keys = OFF; DROP TABLE day_off;");
    assert_rejected(&mut f, &src);
}

#[test]
fn rejects_a_missing_column() {
    let mut f = open();
    let (_dir, src) = tampered("ALTER TABLE work DROP COLUMN note;");
    assert_rejected(&mut f, &src);
}

#[test]
fn rejects_an_unrelated_sqlite_database() {
    let mut f = open();
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("other.db");
    Connection::open(&src)
        .unwrap()
        .execute_batch("CREATE TABLE t (x INTEGER);")
        .unwrap();
    assert_rejected(&mut f, &src);
}

#[test]
fn import_file_can_be_checked_before_confirming() {
    let f = open();
    seed(&f);
    let dest = f.dir.path().join("export.db");
    f.schedule.export(&dest).unwrap();
    assert!(Schedule::check_import(&dest).is_ok());

    let (_dir, bad) = tampered("PRAGMA user_version = 99;");
    assert!(matches!(
        Schedule::check_import(&bad).unwrap_err(),
        Error::InvalidImport(_)
    ));
}
