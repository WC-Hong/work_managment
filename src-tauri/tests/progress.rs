mod common;

use common::{Fixture, open, work};
use work_managment_lib::schedule::Status;

fn create(f: &Fixture, progress: u8, status: Status) -> (u8, Status) {
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.progress = progress;
    w.status = status;
    f.schedule.create_work(w).unwrap();
    let saved = &f.schedule.list_works().unwrap()[0];
    (saved.progress, saved.status)
}

#[test]
fn progress_between_1_and_99_means_in_process() {
    let f = open();
    assert_eq!(create(&f, 1, Status::Todo), (1, Status::InProcess));
    assert_eq!(create(&f, 99, Status::Todo), (99, Status::InProcess));
}

#[test]
fn progress_100_means_done() {
    let f = open();
    assert_eq!(create(&f, 100, Status::Todo), (100, Status::Done));
}

#[test]
fn progress_0_means_todo() {
    let f = open();
    let id = f
        .schedule
        .create_work(work("A", "2026-01-05", "2026-01-09"))
        .unwrap();
    let mut w = f.schedule.get_work(id).unwrap().into_input();
    w.progress = 40;
    f.schedule.update_work(id, w.clone()).unwrap();
    w.progress = 0;
    w.status = Status::InProcess;
    f.schedule.update_work(id, w).unwrap();
    let saved = f.schedule.get_work(id).unwrap();
    assert_eq!((saved.progress, saved.status), (0, Status::Todo));
}

#[test]
fn choosing_done_without_touching_progress_sets_100() {
    let f = open();
    assert_eq!(create(&f, 0, Status::Done), (100, Status::Done));
}

#[test]
fn choosing_in_process_on_create_sets_progress_1() {
    let f = open();
    assert_eq!(create(&f, 0, Status::InProcess), (1, Status::InProcess));
}

#[test]
fn changed_progress_wins_over_chosen_status() {
    let f = open();
    assert_eq!(create(&f, 30, Status::Done), (30, Status::InProcess));
}

#[test]
fn choosing_todo_sets_progress_0_on_update() {
    let f = open();
    let id = f
        .schedule
        .create_work(work("A", "2026-01-05", "2026-01-09"))
        .unwrap();
    let mut w = f.schedule.get_work(id).unwrap().into_input();
    w.progress = 60;
    f.schedule.update_work(id, w.clone()).unwrap();
    w.status = Status::Todo;
    f.schedule.update_work(id, w).unwrap();
    let saved = f.schedule.get_work(id).unwrap();
    assert_eq!((saved.progress, saved.status), (0, Status::Todo));
}

#[test]
fn choosing_in_process_after_done_sets_99_on_update() {
    let f = open();
    let id = f
        .schedule
        .create_work(work("A", "2026-01-05", "2026-01-09"))
        .unwrap();
    let mut w = f.schedule.get_work(id).unwrap().into_input();
    w.status = Status::Done;
    f.schedule.update_work(id, w.clone()).unwrap();
    let mut w = f.schedule.get_work(id).unwrap().into_input();
    w.status = Status::InProcess;
    f.schedule.update_work(id, w).unwrap();
    let saved = f.schedule.get_work(id).unwrap();
    assert_eq!((saved.progress, saved.status), (99, Status::InProcess));
}

#[test]
fn rejects_progress_over_100() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.progress = 101;
    assert!(f.schedule.create_work(w).is_err());
}
