mod common;

use common::{Fixture, open, work};
use work_managment_lib::schedule::{Error, Status, Urgency, WorkPatch};

/// 一筆 2026-01-05（一）– 01-09（五）、手動預估 3h、進度 40% 的工作。
fn setup() -> (Fixture, i64) {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.estimate_hours = 3.0;
    w.progress = 40;
    let id = f.schedule.create_work(w).unwrap();
    (f, id)
}

fn dates(start: &str, end: &str, estimate_hours: f64) -> WorkPatch {
    WorkPatch::Dates {
        start_date: start.into(),
        end_date: end.into(),
        estimate_hours,
    }
}

#[test]
fn changing_dates_stores_dates_and_the_recomputed_estimate_together() {
    let (f, id) = setup();
    f.schedule
        .patch_work(id, dates("2026-01-08", "2026-01-12", 24.0))
        .unwrap();
    let w = f.schedule.get_work(id).unwrap();
    assert_eq!(
        (w.start_date.as_str(), w.end_date.as_str(), w.estimate_hours),
        ("2026-01-08", "2026-01-12", 24.0)
    );
}

#[test]
fn rejects_end_date_before_start_date_and_keeps_old_values() {
    let (f, id) = setup();
    let err = f
        .schedule
        .patch_work(id, dates("2026-01-05", "2026-01-04", 0.0))
        .unwrap_err();
    assert!(matches!(err, Error::Validation(_)));
    let w = f.schedule.get_work(id).unwrap();
    assert_eq!((w.end_date.as_str(), w.estimate_hours), ("2026-01-09", 3.0));
}

#[test]
fn changing_urgency_keeps_manual_estimate() {
    let (f, id) = setup();
    f.schedule
        .patch_work(id, WorkPatch::Urgency(Urgency::High))
        .unwrap();
    let w = f.schedule.get_work(id).unwrap();
    assert_eq!(w.urgency, Urgency::High);
    assert_eq!(w.estimate_hours, 3.0);
}

#[test]
fn changing_status_to_done_sets_progress_100() {
    let (f, id) = setup();
    f.schedule
        .patch_work(id, WorkPatch::Status(Status::Done))
        .unwrap();
    let w = f.schedule.get_work(id).unwrap();
    assert_eq!((w.progress, w.status), (100, Status::Done));
}

fn set_status(f: &Fixture, id: i64, status: Status) -> (u8, Status) {
    f.schedule
        .patch_work(id, WorkPatch::Status(status))
        .unwrap();
    let w = f.schedule.get_work(id).unwrap();
    (w.progress, w.status)
}

#[test]
fn changing_status_to_todo_sets_progress_0() {
    let (f, id) = setup();
    assert_eq!(set_status(&f, id, Status::Todo), (0, Status::Todo));
}

#[test]
fn changing_status_from_todo_to_in_process_sets_progress_1() {
    let f = open();
    let id = f
        .schedule
        .create_work(work("A", "2026-01-05", "2026-01-09"))
        .unwrap();
    assert_eq!(
        set_status(&f, id, Status::InProcess),
        (1, Status::InProcess)
    );
}

#[test]
fn changing_status_from_done_to_in_process_sets_progress_99() {
    let (f, id) = setup();
    set_status(&f, id, Status::Done);
    assert_eq!(
        set_status(&f, id, Status::InProcess),
        (99, Status::InProcess)
    );
}

#[test]
fn in_process_progress_between_1_and_99_is_kept() {
    let (f, id) = setup();
    assert_eq!(
        set_status(&f, id, Status::InProcess),
        (40, Status::InProcess)
    );
    assert_eq!(set_status(&f, id, Status::Todo), (0, Status::Todo));
    assert_eq!(
        set_status(&f, id, Status::InProcess),
        (1, Status::InProcess)
    );
    assert_eq!(set_status(&f, id, Status::Done), (100, Status::Done));
    assert_eq!(
        set_status(&f, id, Status::InProcess),
        (99, Status::InProcess)
    );
}

#[test]
fn changing_progress_links_status() {
    let (f, id) = setup();
    for (progress, status) in [
        (100, Status::Done),
        (0, Status::Todo),
        (60, Status::InProcess),
    ] {
        f.schedule
            .patch_work(id, WorkPatch::Progress(progress))
            .unwrap();
        let w = f.schedule.get_work(id).unwrap();
        assert_eq!((w.progress, w.status), (progress, status));
    }
    assert!(f.schedule.patch_work(id, WorkPatch::Progress(101)).is_err());
}

#[test]
fn estimate_can_be_set_directly() {
    let (f, id) = setup();
    f.schedule
        .patch_work(id, WorkPatch::Estimate(170.0))
        .unwrap();
    assert_eq!(f.schedule.get_work(id).unwrap().estimate_hours, 170.0);
    assert!(
        f.schedule
            .patch_work(id, WorkPatch::Estimate(-1.0))
            .is_err()
    );
}

#[test]
fn patch_keeps_work_items() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.items = vec![common::item("x", vec![])];
    let id = f.schedule.create_work(w.clone()).unwrap();
    f.schedule
        .patch_work(id, WorkPatch::Urgency(Urgency::Low))
        .unwrap();
    assert_eq!(f.schedule.get_work(id).unwrap().into_input().items, w.items);
}

#[test]
fn missing_work_cannot_be_patched() {
    let f = open();
    assert!(matches!(
        f.schedule
            .patch_work(9, WorkPatch::Estimate(1.0))
            .unwrap_err(),
        Error::WorkNotFound(9)
    ));
}
