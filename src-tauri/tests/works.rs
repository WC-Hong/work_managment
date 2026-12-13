mod common;

use common::{open, work};
use work_managment_lib::schedule::{Error, Status, Urgency};

#[test]
fn created_work_is_listed_newest_first() {
    let f = open();
    let first = f
        .schedule
        .create_work(work("無人機", "2026-01-05", "2026-01-09"))
        .unwrap();
    let second = f
        .schedule
        .create_work(work("地面站", "2026-02-02", "2026-02-03"))
        .unwrap();

    let list = f.schedule.list_works().unwrap();

    assert_eq!(
        list.iter().map(|w| w.work_id).collect::<Vec<_>>(),
        vec![second, first]
    );
    let w = &list[1];
    assert_eq!(w.name, "無人機");
    assert_eq!(w.start_date, "2026-01-05");
    assert_eq!(w.end_date, "2026-01-09");
    assert_eq!(w.urgency, Urgency::Normal);
    assert_eq!(w.status, Status::Todo);
    assert_eq!(w.progress, 0);
    assert_eq!(w.note, None);
}

#[test]
fn works_survive_reopening_the_database() {
    let f = open();
    f.schedule
        .create_work(work("A", "2026-01-05", "2026-01-05"))
        .unwrap();
    drop(f.schedule);

    let reopened =
        work_managment_lib::schedule::Schedule::open(f.dir.path().join("work.db")).unwrap();

    assert_eq!(reopened.list_works().unwrap().len(), 1);
}

#[test]
fn rejects_missing_name() {
    let f = open();
    let err = f
        .schedule
        .create_work(work("  ", "2026-01-05", "2026-01-05"))
        .unwrap_err();
    assert!(matches!(err, Error::Validation(_)));
}

#[test]
fn rejects_name_longer_than_50_chars() {
    let f = open();
    assert!(
        f.schedule
            .create_work(work(&"工".repeat(50), "2026-01-05", "2026-01-05"))
            .is_ok()
    );
    let err = f
        .schedule
        .create_work(work(&"工".repeat(51), "2026-01-05", "2026-01-05"))
        .unwrap_err();
    assert!(matches!(err, Error::Validation(_)));
}

#[test]
fn rejects_note_longer_than_255_chars() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-05");
    w.note = Some("x".repeat(256));
    assert!(matches!(
        f.schedule.create_work(w).unwrap_err(),
        Error::Validation(_)
    ));
}

#[test]
fn rejects_end_date_before_start_date() {
    let f = open();
    let err = f
        .schedule
        .create_work(work("A", "2026-01-06", "2026-01-05"))
        .unwrap_err();
    assert!(matches!(err, Error::Validation(_)));
}

#[test]
fn rejects_dates_not_in_iso_format() {
    let f = open();
    for (s, e) in [
        ("", "2026-01-05"),
        ("2026/01/05", "2026-01-05"),
        ("2026-01-05", "2026-1-6"),
    ] {
        let err = f.schedule.create_work(work("A", s, e)).unwrap_err();
        assert!(matches!(err, Error::Validation(_)), "{s} {e}");
    }
}
