mod common;

use chrono::NaiveDate;
use common::{Fixture, open, work};
use work_managment_lib::public_holidays::PublicHoliday;
use work_managment_lib::schedule::{DayOffInput, Gantt, Status, Urgency};

/// 視窗第一天：2026-01-05（一），最後一天 2026-01-25（日）。
const FROM: &str = "2026-01-05";

fn date(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

fn add(f: &Fixture, name: &str, start: &str, end: &str) -> i64 {
    f.schedule.create_work(work(name, start, end)).unwrap()
}

fn gantt(f: &Fixture) -> Gantt {
    f.schedule.gantt(FROM, date("2026-01-15")).unwrap()
}

fn names(g: &Gantt) -> Vec<&str> {
    g.works.iter().map(|w| w.summary.name.as_str()).collect()
}

#[test]
fn works_overlapping_the_window_edges_are_listed() {
    let f = open();
    add(&f, "ends on first day", "2025-12-20", "2026-01-05");
    add(&f, "starts on last day", "2026-01-25", "2026-02-10");
    add(&f, "ends before", "2025-12-20", "2026-01-04");
    add(&f, "starts after", "2026-01-26", "2026-02-10");
    assert_eq!(
        names(&gantt(&f)),
        ["ends on first day", "starts on last day"]
    );
}

#[test]
fn done_works_are_listed_however_long_ago_they_finished() {
    let f = open();
    let mut w = work("done", "2026-01-05", "2026-01-09");
    w.status = Status::Done;
    f.schedule.create_work(w).unwrap();
    // 完成日期是今天；即使 today 遠在一年後，甘特圖仍照常列出。
    let g = f.schedule.gantt(FROM, date("2027-01-15")).unwrap();
    assert_eq!(names(&g), ["done"]);
}

#[test]
fn works_are_sorted_by_start_date_then_urgency_then_name() {
    let f = open();
    let add_with = |name: &str, start: &str, urgency: Urgency| {
        let mut w = work(name, start, "2026-01-20");
        w.urgency = urgency;
        f.schedule.create_work(w).unwrap();
    };
    add_with("late", "2026-01-08", Urgency::Urgent);
    add_with("b-normal", "2026-01-06", Urgency::Normal);
    add_with("low", "2026-01-06", Urgency::Low);
    add_with("a-normal", "2026-01-06", Urgency::Normal);
    add_with("urgent", "2026-01-06", Urgency::Urgent);
    add_with("early", "2026-01-01", Urgency::Low);
    assert_eq!(
        names(&gantt(&f)),
        ["early", "urgent", "a-normal", "b-normal", "low", "late"]
    );
}

#[test]
fn days_cover_21_days_and_mark_weekends_and_day_offs_as_off() {
    let f = open();
    f.schedule
        .add_day_off(day_off("2026-01-07", "2026-01-08", "請假"))
        .unwrap();
    let g = gantt(&f);
    assert_eq!(g.days.len(), 21);
    assert_eq!(g.days[0].date, "2026-01-05");
    assert_eq!(g.days[20].date, "2026-01-25");
    let off: Vec<&str> = g
        .days
        .iter()
        .filter(|d| d.off)
        .map(|d| &d.date[5..])
        .collect();
    assert_eq!(
        off,
        [
            "01-07", "01-08", "01-10", "01-11", "01-17", "01-18", "01-24", "01-25"
        ]
    );
}

#[test]
fn invalid_from_is_rejected() {
    let f = open();
    assert!(f.schedule.gantt("2026-1-5", date("2026-01-15")).is_err());
}

fn day_off(start: &str, end: &str, reason: &str) -> DayOffInput {
    DayOffInput {
        start_date: start.into(),
        end_date: end.into(),
        reason: reason.into(),
    }
}

fn public_holiday(f: &Fixture, dates: &[(&str, &str)]) {
    let holidays: Vec<PublicHoliday> = dates
        .iter()
        .map(|(d, name)| PublicHoliday {
            date: date(d),
            name: (*name).into(),
        })
        .collect();
    f.schedule.replace_public_holidays(2026, &holidays).unwrap();
}

fn leave(f: &Fixture, start: &str, end: &str, reason: &str) {
    f.schedule.add_day_off(day_off(start, end, reason)).unwrap();
}

fn label(g: &Gantt, d: &str) -> Option<String> {
    g.days
        .iter()
        .find(|day| day.date == d)
        .unwrap()
        .label
        .clone()
}

#[test]
fn plain_weekend_and_working_day_have_no_label() {
    let f = open();
    let g = gantt(&f);
    assert_eq!(label(&g, "2026-01-10"), None);
    assert_eq!(label(&g, "2026-01-12"), None);
}

#[test]
fn public_holiday_on_weekend_shows_its_name() {
    let f = open();
    public_holiday(&f, &[("2026-01-10", "某節日")]);
    assert_eq!(label(&gantt(&f), "2026-01-10").as_deref(), Some("某節日"));
}

#[test]
fn own_day_off_on_weekend_has_no_label() {
    let f = open();
    leave(&f, "2026-01-10", "2026-01-11", "出國");
    let g = gantt(&f);
    assert_eq!(label(&g, "2026-01-10"), None);
    assert_eq!(label(&g, "2026-01-11"), None);
}

#[test]
fn public_holiday_wins_over_own_day_off() {
    let f = open();
    leave(&f, "2026-01-06", "2026-01-06", "請假");
    public_holiday(&f, &[("2026-01-06", "某節日")]);
    assert_eq!(label(&gantt(&f), "2026-01-06").as_deref(), Some("某節日"));
}

#[test]
fn overlapping_own_day_offs_use_the_earliest_added() {
    let f = open();
    leave(&f, "2026-01-06", "2026-01-08", "先請");
    leave(&f, "2026-01-05", "2026-01-07", "後請");
    let g = gantt(&f);
    assert_eq!(label(&g, "2026-01-05").as_deref(), Some("後請"));
    assert_eq!(label(&g, "2026-01-07").as_deref(), Some("先請"));
}

#[test]
fn leave_from_thursday_to_monday_across_a_friday_holiday() {
    let f = open();
    // 01-08（四）請假到 01-12（一），01-09（五）是國定假日。
    leave(&f, "2026-01-08", "2026-01-12", "請假");
    public_holiday(&f, &[("2026-01-09", "勞動節")]);
    let g = gantt(&f);
    let labels: Vec<Option<&str>> = ["08", "09", "10", "11", "12"]
        .iter()
        .map(|d| {
            g.days
                .iter()
                .find(|day| day.date == format!("2026-01-{d}"))
                .unwrap()
                .label
                .as_deref()
        })
        .collect();
    assert_eq!(
        labels,
        [Some("請假"), Some("勞動節"), None, None, Some("請假")]
    );
}

fn overdue_on(f: &Fixture, id: i64, today: &str) -> bool {
    let g = f.schedule.gantt(FROM, date(today)).unwrap();
    g.works
        .iter()
        .find(|w| w.summary.work_id == id)
        .unwrap()
        .overdue
}

#[test]
fn work_is_overdue_only_after_its_end_date() {
    let f = open();
    let id = add(&f, "A", "2026-01-05", "2026-01-09");
    assert!(!overdue_on(&f, id, "2026-01-09"));
    assert!(overdue_on(&f, id, "2026-01-10"));
}

#[test]
fn done_work_is_never_overdue() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.status = Status::Done;
    let id = f.schedule.create_work(w).unwrap();
    assert!(!overdue_on(&f, id, "2026-01-20"));
    let g = f.schedule.gantt(FROM, date("2026-01-20")).unwrap();
    assert!(g.overdue.is_empty());
}

#[test]
fn overdue_list_includes_works_outside_the_window_nearest_first() {
    let f = open();
    let outside = add(&f, "outside", "2025-11-01", "2025-11-30");
    let b = add(&f, "b", "2026-01-05", "2026-01-09");
    let a = add(&f, "a", "2026-01-05", "2026-01-09");
    let latest = add(&f, "latest", "2026-01-05", "2026-01-12");
    add(&f, "not yet", "2026-01-05", "2026-01-20");
    let g = f.schedule.gantt(FROM, date("2026-01-15")).unwrap();
    let list: Vec<(i64, &str)> = g
        .overdue
        .iter()
        .map(|o| (o.work_id, o.end_date.as_str()))
        .collect();
    assert_eq!(
        list,
        [
            (latest, "2026-01-12"),
            (b, "2026-01-09"),
            (a, "2026-01-09"),
            (outside, "2025-11-30"),
        ]
    );
}
