mod common;

use chrono::NaiveDate;
use common::{Fixture, open, work};
use work_managment_lib::public_holidays::PublicHoliday;
use work_managment_lib::schedule::{CalendarMonth, DayOffInput, Status, Urgency, WorkPatch};

fn date(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

fn calendar(f: &Fixture, month: &str) -> CalendarMonth {
    f.schedule.calendar(month, date("2026-01-15")).unwrap()
}

fn first_and_last(c: &CalendarMonth) -> (&str, &str) {
    (c.days[0].date.as_str(), c.days[41].date.as_str())
}

#[test]
fn days_are_42_days_from_the_sunday_of_the_first_week() {
    let f = open();
    // 2026-01-01 是週四。
    let c = calendar(&f, "2026-01-01");
    assert_eq!(c.days.len(), 42);
    assert_eq!(first_and_last(&c), ("2025-12-28", "2026-02-07"));
}

#[test]
fn grid_starts_on_the_first_when_it_is_a_sunday() {
    let f = open();
    // 2026-02-01 是週日；二月只有 28 天，後面接著三月的日子。
    let c = calendar(&f, "2026-02-01");
    assert_eq!(first_and_last(&c), ("2026-02-01", "2026-03-14"));
}

#[test]
fn any_day_of_the_month_or_year_month_gives_the_same_grid() {
    let f = open();
    assert_eq!(
        calendar(&f, "2026-12-31").days,
        calendar(&f, "2026-12").days
    );
    // 2026-12-01 是週二，格子從 11-29 起，跨年到 2027-01-09。
    assert_eq!(
        first_and_last(&calendar(&f, "2026-12")),
        ("2026-11-29", "2027-01-09")
    );
}

#[test]
fn invalid_month_is_rejected() {
    let f = open();
    for month in ["2026-1", "2026-13", "2026-02-30", ""] {
        assert!(
            f.schedule.calendar(month, date("2026-01-15")).is_err(),
            "{month}"
        );
    }
}

fn add(f: &Fixture, name: &str, start: &str, end: &str) -> i64 {
    f.schedule.create_work(work(name, start, end)).unwrap()
}

fn names(c: &CalendarMonth) -> Vec<&str> {
    c.works.iter().map(|w| w.summary.name.as_str()).collect()
}

#[test]
fn works_touching_the_first_or_last_day_are_listed_in_gantt_order() {
    let f = open();
    // 2026-01 的格子：2025-12-28 – 2026-02-07。
    add(&f, "ends on first day", "2025-12-01", "2025-12-28");
    add(&f, "starts on last day", "2026-02-07", "2026-02-20");
    add(&f, "ends before", "2025-12-01", "2025-12-27");
    add(&f, "starts after", "2026-02-08", "2026-02-20");
    let mut urgent = work("urgent", "2026-01-12", "2026-01-13");
    urgent.urgency = Urgency::Urgent;
    f.schedule.create_work(urgent).unwrap();
    let mut done = work("done", "2026-01-12", "2026-01-13");
    done.status = Status::Done;
    f.schedule.create_work(done).unwrap();
    assert_eq!(
        names(&calendar(&f, "2026-01")),
        ["ends on first day", "urgent", "done", "starts on last day"]
    );
}

#[test]
fn work_is_overdue_only_after_its_end_date_unless_done() {
    let f = open();
    let id = add(&f, "A", "2026-01-05", "2026-01-09");
    let overdue =
        |today: &str| f.schedule.calendar("2026-01", date(today)).unwrap().works[0].overdue;
    assert!(!overdue("2026-01-09"));
    assert!(overdue("2026-01-10"));
    f.schedule
        .patch_work(id, WorkPatch::Status(Status::Done))
        .unwrap();
    assert!(!overdue("2026-01-10"));
}

fn day_off(start: &str, end: &str, reason: &str) -> DayOffInput {
    DayOffInput {
        start_date: start.into(),
        end_date: end.into(),
        reason: reason.into(),
    }
}

fn leave(f: &Fixture, start: &str, end: &str, reason: &str) -> i64 {
    f.schedule.add_day_off(day_off(start, end, reason)).unwrap()
}

fn day(c: &CalendarMonth, d: &str) -> (bool, Option<String>, Option<i64>) {
    let day = c.days.iter().find(|day| day.date == d).unwrap();
    (day.off, day.label.clone(), day.personal_day_off_id)
}

#[test]
fn personal_day_off_id_points_at_the_day_off_that_gives_the_label() {
    let f = open();
    let first = leave(&f, "2026-01-07", "2026-01-12", "先請");
    let second = leave(&f, "2026-01-05", "2026-01-08", "後請");
    f.schedule
        .replace_public_holidays(
            2026,
            &[PublicHoliday {
                date: date("2026-01-06"),
                name: "某節日".into(),
            }],
        )
        .unwrap();
    let c = calendar(&f, "2026-01");
    assert_eq!(
        day(&c, "2026-01-05"),
        (true, Some("後請".into()), Some(second))
    );
    // 國定假日優先，即使同一天也有自訂放假。
    assert_eq!(day(&c, "2026-01-06"), (true, Some("某節日".into()), None));
    // 重疊時取 dayoff_id 最小的那筆。
    assert_eq!(
        day(&c, "2026-01-07"),
        (true, Some("先請".into()), Some(first))
    );
    // 週末不寫自訂放假。
    assert_eq!(day(&c, "2026-01-10"), (true, None, None));
    assert_eq!(day(&c, "2026-01-13"), (false, None, None));
}

#[test]
fn updating_or_deleting_a_day_off_changes_the_calendar() {
    let f = open();
    let id = leave(&f, "2026-01-07", "2026-01-07", "請假");
    f.schedule
        .update_day_off(id, day_off("2026-01-08", "2026-01-08", "出差"))
        .unwrap();
    let c = calendar(&f, "2026-01");
    assert_eq!(day(&c, "2026-01-07"), (false, None, None));
    assert_eq!(day(&c, "2026-01-08"), (true, Some("出差".into()), Some(id)));

    f.schedule.delete_day_off(id).unwrap();
    assert_eq!(
        day(&calendar(&f, "2026-01"), "2026-01-08"),
        (false, None, None)
    );
}
