mod common;

use common::{Fixture, open, work};
use work_managment_lib::schedule::{Error, Status, Urgency, WorkPatch};

/// 一筆 2026-01-05（一）– 01-09（五）、手動預估 3h、進度 40% 的工作。
fn setup() -> (Fixture, i64) {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.estimate_hours = Some(3.0);
    w.progress = 40;
    let id = f.schedule.create_work(w).unwrap();
    (f, id)
}

#[test]
fn changing_start_date_recomputes_estimate() {
    let (f, id) = setup();
    f.schedule
        .patch_work(id, WorkPatch::StartDate("2026-01-08".into()))
        .unwrap();
    let w = f.schedule.get_work(id).unwrap();
    assert_eq!(w.start_date, "2026-01-08");
    assert_eq!(w.estimate_hours, 16.0);
}

#[test]
fn changing_end_date_recomputes_estimate() {
    let (f, id) = setup();
    f.schedule
        .patch_work(id, WorkPatch::EndDate("2026-01-12".into()))
        .unwrap();
    let w = f.schedule.get_work(id).unwrap();
    assert_eq!(w.end_date, "2026-01-12");
    assert_eq!(w.estimate_hours, 48.0);
}

#[test]
fn rejects_end_date_before_start_date_and_keeps_old_values() {
    let (f, id) = setup();
    let err = f
        .schedule
        .patch_work(id, WorkPatch::EndDate("2026-01-04".into()))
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

#[test]
fn changing_status_to_todo_keeps_progress() {
    let (f, id) = setup();
    f.schedule
        .patch_work(id, WorkPatch::Status(Status::Todo))
        .unwrap();
    let w = f.schedule.get_work(id).unwrap();
    assert_eq!((w.progress, w.status), (40, Status::Todo));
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
