mod common;

use common::{Fixture, open, work};
use work_managment_lib::schedule::{DayOffInput, Error};

fn day_off(start: &str, end: &str, reason: &str) -> DayOffInput {
    DayOffInput {
        start_date: start.into(),
        end_date: end.into(),
        reason: reason.into(),
    }
}

fn add(f: &Fixture, start: &str, end: &str) -> i64 {
    f.schedule.add_day_off(day_off(start, end, "請假")).unwrap()
}

fn estimate(f: &Fixture, start: &str, end: &str) -> f64 {
    f.schedule.compute_estimate(start, end).unwrap()
}

#[test]
fn day_off_on_weekdays_is_not_a_working_day() {
    let f = open();
    // 2026-01-05（一）– 01-09（五）中請 01-07、01-08
    add(&f, "2026-01-07", "2026-01-08");
    assert_eq!(estimate(&f, "2026-01-05", "2026-01-09"), 24.0);
}

#[test]
fn day_off_partly_outside_the_range_only_counts_inside() {
    let f = open();
    add(&f, "2026-01-01", "2026-01-06");
    assert_eq!(estimate(&f, "2026-01-05", "2026-01-09"), 24.0);
}

#[test]
fn overlapping_day_offs_do_not_double_count() {
    let f = open();
    add(&f, "2026-01-06", "2026-01-08");
    add(&f, "2026-01-07", "2026-01-09");
    assert_eq!(estimate(&f, "2026-01-05", "2026-01-09"), 8.0);
}

#[test]
fn day_off_on_weekend_changes_nothing() {
    let f = open();
    add(&f, "2026-01-10", "2026-01-11");
    assert_eq!(estimate(&f, "2026-01-05", "2026-01-11"), 40.0);
}

#[test]
fn range_fully_covered_by_day_off_is_zero() {
    let f = open();
    add(&f, "2026-01-01", "2026-01-31");
    assert_eq!(estimate(&f, "2026-01-05", "2026-01-09"), 0.0);
}

#[test]
fn adding_or_deleting_day_off_does_not_recompute_existing_works() {
    let f = open();
    let id = f
        .schedule
        .create_work(work("A", "2026-01-05", "2026-01-09"))
        .unwrap();
    let off = add(&f, "2026-01-07", "2026-01-07");
    assert_eq!(f.schedule.get_work(id).unwrap().estimate_hours, 40.0);

    f.schedule.delete_day_off(off).unwrap();
    assert_eq!(f.schedule.get_work(id).unwrap().estimate_hours, 40.0);
}

#[test]
fn day_off_can_be_updated_and_deleted() {
    let f = open();
    let id = add(&f, "2026-01-07", "2026-01-07");
    f.schedule
        .update_day_off(id, day_off("2026-01-08", "2026-01-09", "出差"))
        .unwrap();

    let offs = f.schedule.list_day_offs().unwrap();
    assert_eq!(offs.len(), 1);
    assert_eq!(
        (
            offs[0].start_date.as_str(),
            offs[0].end_date.as_str(),
            offs[0].reason.as_str(),
            offs[0].read_only
        ),
        ("2026-01-08", "2026-01-09", "出差", false)
    );
    assert_eq!(estimate(&f, "2026-01-05", "2026-01-09"), 24.0);

    f.schedule.delete_day_off(id).unwrap();
    assert!(f.schedule.list_day_offs().unwrap().is_empty());
}

#[test]
fn validates_day_off() {
    let f = open();
    for input in [
        day_off("2026-01-08", "2026-01-07", "請假"),
        day_off("2026-01-07", "2026-01-07", "   "),
        day_off("2026-01-07", "2026-01-07", &"x".repeat(51)),
        day_off("", "2026-01-07", "請假"),
    ] {
        assert!(matches!(
            f.schedule.add_day_off(input).unwrap_err(),
            Error::Validation(_)
        ));
    }
}

#[test]
fn missing_day_off_cannot_be_changed() {
    let f = open();
    assert!(matches!(
        f.schedule.delete_day_off(7).unwrap_err(),
        Error::DayOffNotFound(7)
    ));
    assert!(matches!(
        f.schedule
            .update_day_off(7, day_off("2026-01-07", "2026-01-07", "x"))
            .unwrap_err(),
        Error::DayOffNotFound(7)
    ));
}
