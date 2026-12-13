#![allow(dead_code)]

use tempfile::TempDir;
use work_managment_lib::schedule::{Schedule, Status, Urgency, WorkInput, WorkItemInput};

pub struct Fixture {
    pub dir: TempDir,
    pub schedule: Schedule,
}

pub fn open() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let schedule = Schedule::open(dir.path().join("work.db")).unwrap();
    Fixture { dir, schedule }
}

pub fn work(name: &str, start: &str, end: &str) -> WorkInput {
    WorkInput {
        name: name.into(),
        start_date: start.into(),
        end_date: end.into(),
        urgency: Urgency::Normal,
        status: Status::Todo,
        estimate_hours: None,
        progress: 0,
        note: None,
        items: vec![],
    }
}

pub fn item(content: &str, children: Vec<WorkItemInput>) -> WorkItemInput {
    WorkItemInput {
        content: content.into(),
        done: false,
        children,
    }
}
