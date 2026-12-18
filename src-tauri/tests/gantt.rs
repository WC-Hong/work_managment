mod common;

use chrono::NaiveDate;
use common::{Fixture, open, work};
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
