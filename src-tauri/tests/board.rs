mod common;

use chrono::NaiveDate;
use common::{Fixture, open, work};
use work_managment_lib::schedule::{Board, Status, Urgency, WorkPatch, WorkSummary};

fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

fn names(works: &[WorkSummary]) -> Vec<&str> {
    works.iter().map(|w| w.name.as_str()).collect()
}

fn add(f: &Fixture, name: &str, end: &str, urgency: Urgency, status: Status) -> i64 {
    let mut w = work(name, "2026-01-01", end);
    w.urgency = urgency;
    w.status = status;
    f.schedule.create_work(w).unwrap()
}

fn board(f: &Fixture) -> Board {
    f.schedule.board(today()).unwrap()
}

/// `today() + days` 那天的 Done 群組是否包含 `id`。
fn done_on(f: &Fixture, id: i64, days: u64) -> bool {
    let day = today() + chrono::Days::new(days);
    let b = f.schedule.board(day).unwrap();
    b.done.iter().any(|w| w.work_id == id)
}

fn set_status(f: &Fixture, id: i64, status: Status) {
    f.schedule
        .patch_work(id, WorkPatch::Status(status))
        .unwrap();
}

#[test]
fn works_are_grouped_by_status() {
    let f = open();
    add(&f, "T", "2026-01-09", Urgency::Normal, Status::Todo);
    add(&f, "P", "2026-01-09", Urgency::Normal, Status::InProcess);
    add(&f, "D", "2026-01-09", Urgency::Normal, Status::Done);
    let b = board(&f);
    assert_eq!(names(&b.todo), ["T"]);
    assert_eq!(names(&b.in_process), ["P"]);
    assert_eq!(names(&b.done), ["D"]);
}

#[test]
fn cards_are_sorted_by_end_date_then_urgency() {
    let f = open();
    add(&f, "late", "2026-01-20", Urgency::Urgent, Status::Todo);
    add(&f, "low", "2026-01-09", Urgency::Low, Status::Todo);
    add(&f, "urgent", "2026-01-09", Urgency::Urgent, Status::Todo);
    add(&f, "normal", "2026-01-09", Urgency::Normal, Status::Todo);
    add(&f, "early", "2026-01-05", Urgency::Low, Status::Todo);
    add(&f, "high", "2026-01-09", Urgency::High, Status::Todo);
    assert_eq!(
        names(&board(&f).todo),
        ["early", "urgent", "high", "normal", "low", "late"]
    );
}

#[test]
fn done_work_stays_in_done_group_for_14_days() {
    let f = open();
    let id = add(&f, "A", "2026-01-09", Urgency::Normal, Status::InProcess);
    set_status(&f, id, Status::Done);
    assert!(done_on(&f, id, 0));
    assert!(done_on(&f, id, 14));
    assert!(!done_on(&f, id, 15));
}

#[test]
fn leaving_done_removes_it_and_finishing_again_restarts_the_count() {
    let f = open();
    let id = add(&f, "A", "2026-01-09", Urgency::Normal, Status::Done);
    set_status(&f, id, Status::InProcess);
    assert!(!done_on(&f, id, 0));
    set_status(&f, id, Status::Done);
    assert!(done_on(&f, id, 14));
    assert!(!done_on(&f, id, 15));
}

#[test]
fn editing_a_done_work_does_not_extend_its_window() {
    let f = open();
    let id = add(&f, "A", "2026-01-09", Urgency::Normal, Status::Done);
    let mut w = f.schedule.get_work(id).unwrap().into_input();
    w.name = "B".into();
    w.note = Some("改備註".into());
    f.schedule.update_work(id, w).unwrap();
    assert!(done_on(&f, id, 0));
    assert!(!done_on(&f, id, 15));
}

#[test]
fn reaching_100_percent_records_the_done_date() {
    let f = open();
    let id = add(&f, "A", "2026-01-09", Urgency::Normal, Status::InProcess);
    f.schedule.patch_work(id, WorkPatch::Progress(100)).unwrap();
    assert!(done_on(&f, id, 14));
    assert!(!done_on(&f, id, 15));
}

#[test]
fn hidden_done_work_is_still_listed() {
    let f = open();
    let id = add(&f, "A", "2026-01-09", Urgency::Normal, Status::Done);
    assert!(!done_on(&f, id, 15));
    assert_eq!(f.schedule.list_works().unwrap()[0].work_id, id);
}

#[test]
fn done_date_is_not_sent_to_the_frontend() {
    let f = open();
    let id = add(&f, "A", "2026-01-09", Urgency::Normal, Status::Done);
    let detail = serde_json::to_string(&f.schedule.get_work(id).unwrap()).unwrap();
    let board = serde_json::to_string(&board(&f)).unwrap();
    for json in [detail, board] {
        assert!(
            !json.to_lowercase().contains("done_date") && !json.contains("doneDate"),
            "{json}"
        );
    }
}

#[test]
fn work_created_as_done_is_in_done_group_from_today() {
    let f = open();
    let id = add(&f, "A", "2026-01-09", Urgency::Normal, Status::Done);
    assert!(done_on(&f, id, 0));
    assert!(done_on(&f, id, 14));
    assert!(!done_on(&f, id, 15));
}
