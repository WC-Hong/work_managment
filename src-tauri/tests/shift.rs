mod common;

use common::{Fixture, open};
use work_managment_lib::schedule::DayOffInput;

fn shift(f: &Fixture, start: &str, end: &str, delta: i64) -> (String, String) {
    f.schedule.shift_dates(start, end, delta).unwrap()
}

fn range(start: &str, end: &str) -> (String, String) {
    (start.into(), end.into())
}

fn leave(f: &Fixture, start: &str, end: &str) {
    f.schedule
        .add_day_off(DayOffInput {
            start_date: start.into(),
            end_date: end.into(),
            reason: "請假".into(),
        })
        .unwrap();
}

#[test]
fn shifting_right_across_a_weekend_keeps_the_working_days() {
    let f = open();
    // 01-08（四）– 01-09（五）往右一天：01-09（五）– 01-12（一）。
    assert_eq!(
        shift(&f, "2026-01-08", "2026-01-09", 1),
        range("2026-01-09", "2026-01-12")
    );
}

#[test]
fn shifting_left_onto_a_weekend_snaps_backwards() {
    let f = open();
    // 01-12（一）– 01-13（二）往左一天落在週日，往前對齊到 01-09（五）。
    assert_eq!(
        shift(&f, "2026-01-12", "2026-01-13", -1),
        range("2026-01-09", "2026-01-12")
    );
}

#[test]
fn shifting_right_onto_a_weekend_snaps_forwards() {
    let f = open();
    assert_eq!(
        shift(&f, "2026-01-05", "2026-01-05", 5),
        range("2026-01-12", "2026-01-12")
    );
}

#[test]
fn shifting_skips_own_day_offs() {
    let f = open();
    leave(&f, "2026-01-14", "2026-01-14");
    assert_eq!(
        shift(&f, "2026-01-12", "2026-01-13", 1),
        range("2026-01-13", "2026-01-15")
    );
}

#[test]
fn shifting_skips_day_offs_far_from_the_original_dates() {
    let f = open();
    leave(&f, "2026-03-03", "2026-03-03");
    // 01-05（一）– 01-06（二）往右 57 天落在 03-03（二）的放假，對齊到 03-04。
    assert_eq!(
        shift(&f, "2026-01-05", "2026-01-06", 57),
        range("2026-03-04", "2026-03-05")
    );
}

#[test]
fn range_without_working_days_moves_as_is() {
    let f = open();
    assert_eq!(
        shift(&f, "2026-01-10", "2026-01-11", 3),
        range("2026-01-13", "2026-01-14")
    );
}

#[test]
fn zero_delta_returns_the_range_unchanged() {
    let f = open();
    assert_eq!(
        shift(&f, "2026-01-10", "2026-01-12", 0),
        range("2026-01-10", "2026-01-12")
    );
}
