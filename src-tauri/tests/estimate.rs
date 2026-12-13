mod common;

use common::{open, work};

fn estimate(start: &str, end: &str) -> f64 {
    open().schedule.compute_estimate(start, end).unwrap()
}

#[test]
fn full_week_is_five_working_days() {
    // 2026-01-05 是週一
    assert_eq!(estimate("2026-01-05", "2026-01-11"), 40.0);
}

#[test]
fn same_start_and_end_day_counts_once() {
    assert_eq!(estimate("2026-01-07", "2026-01-07"), 8.0);
}

#[test]
fn weekend_only_range_is_zero() {
    assert_eq!(estimate("2026-01-10", "2026-01-11"), 0.0);
}

#[test]
fn range_across_months() {
    // 1/29 (四) – 2/3 (二)：四、五、一、二
    assert_eq!(estimate("2026-01-29", "2026-02-03"), 32.0);
}

#[test]
fn range_across_years() {
    // 2026-12-31 (四) – 2027-01-04 (一)：四、五、一
    assert_eq!(estimate("2026-12-31", "2027-01-04"), 24.0);
}

#[test]
fn rejects_invalid_range() {
    assert!(
        open()
            .schedule
            .compute_estimate("2026-01-08", "2026-01-07")
            .is_err()
    );
}

#[test]
fn new_work_without_estimate_gets_computed_estimate() {
    let f = open();
    f.schedule
        .create_work(work("A", "2026-01-05", "2026-01-09"))
        .unwrap();
    assert_eq!(f.schedule.list_works().unwrap()[0].estimate_hours, 40.0);
}

#[test]
fn new_work_keeps_manual_estimate() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.estimate_hours = Some(12.5);
    f.schedule.create_work(w).unwrap();
    assert_eq!(f.schedule.list_works().unwrap()[0].estimate_hours, 12.5);
}

#[test]
fn rejects_negative_manual_estimate() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.estimate_hours = Some(-1.0);
    assert!(f.schedule.create_work(w).is_err());
}
