mod common;

use chrono::NaiveDate;
use common::{Fixture, item, open, work};
use work_managment_lib::schedule::{SearchQuery, Status, Urgency};

const TODAY: &str = "2026-03-15";

fn today() -> NaiveDate {
    NaiveDate::parse_from_str(TODAY, "%Y-%m-%d").unwrap()
}

fn names(f: &Fixture, q: SearchQuery) -> Vec<String> {
    let mut names: Vec<String> = f
        .schedule
        .search(&q, today())
        .unwrap()
        .into_iter()
        .map(|w| w.name)
        .collect();
    names.sort();
    names
}

fn add(f: &Fixture, name: &str, start: &str, end: &str) -> i64 {
    f.schedule.create_work(work(name, start, end)).unwrap()
}

#[test]
fn empty_query_returns_everything_newest_first() {
    let f = open();
    let a = add(&f, "A", "2026-01-05", "2026-01-09");
    let b = add(&f, "B", "2026-01-05", "2026-01-09");
    let ids: Vec<i64> = f
        .schedule
        .search(&SearchQuery::default(), today())
        .unwrap()
        .iter()
        .map(|w| w.work_id)
        .collect();
    assert_eq!(ids, vec![b, a]);
}

#[test]
fn name_keywords_match_any() {
    let f = open();
    add(&f, "無人機飛控", "2026-01-05", "2026-01-09");
    add(&f, "地面站 UI", "2026-01-05", "2026-01-09");
    add(&f, "文件", "2026-01-05", "2026-01-09");
    let q = SearchQuery {
        name: "無人機  地面站".into(),
        ..Default::default()
    };
    assert_eq!(names(&f, q), vec!["地面站 UI", "無人機飛控"]);
}

#[test]
fn note_keywords_match_any() {
    let f = open();
    for (name, note) in [("A", "等硬體"), ("B", "等客戶回覆"), ("C", "進行中")] {
        let mut w = work(name, "2026-01-05", "2026-01-09");
        w.note = Some(note.into());
        f.schedule.create_work(w).unwrap();
    }
    add(&f, "D", "2026-01-05", "2026-01-09");
    let q = SearchQuery {
        note: "硬體 客戶".into(),
        ..Default::default()
    };
    assert_eq!(names(&f, q), vec!["A", "B"]);
}

#[test]
fn content_matches_items_at_any_depth_without_duplicates() {
    let f = open();
    let mut w = work("深層", "2026-01-05", "2026-01-09");
    w.items = vec![item(
        "第一層",
        vec![item("第二層", vec![item("焊接電路板", vec![])])],
    )];
    f.schedule.create_work(w).unwrap();
    let mut w = work("兩個都中", "2026-01-05", "2026-01-09");
    w.items = vec![item("焊接", vec![]), item("電路", vec![])];
    f.schedule.create_work(w).unwrap();
    add(&f, "沒有內容", "2026-01-05", "2026-01-09");

    let q = SearchQuery {
        content: "焊接 電路".into(),
        ..Default::default()
    };
    assert_eq!(names(&f, q), vec!["兩個都中", "深層"]);
}

#[test]
fn urgency_and_status_filter() {
    let f = open();
    for (name, urgency, progress) in [
        ("urgent-todo", Urgency::Urgent, 0),
        ("urgent-doing", Urgency::Urgent, 50),
        ("low-doing", Urgency::Low, 50),
    ] {
        let mut w = work(name, "2026-01-05", "2026-01-09");
        w.urgency = urgency;
        w.progress = progress;
        f.schedule.create_work(w).unwrap();
    }
    let q = SearchQuery {
        urgency: Some(Urgency::Urgent),
        ..Default::default()
    };
    assert_eq!(names(&f, q), vec!["urgent-doing", "urgent-todo"]);
    let q = SearchQuery {
        status: Some(Status::InProcess),
        ..Default::default()
    };
    assert_eq!(names(&f, q), vec!["low-doing", "urgent-doing"]);
}

#[test]
fn different_conditions_must_all_match() {
    let f = open();
    let mut w = work("無人機", "2026-01-05", "2026-01-09");
    w.urgency = Urgency::Urgent;
    f.schedule.create_work(w).unwrap();
    add(&f, "無人機 2", "2026-01-05", "2026-01-09");

    let q = SearchQuery {
        name: "無人機".into(),
        urgency: Some(Urgency::Urgent),
        ..Default::default()
    };
    assert_eq!(names(&f, q), vec!["無人機"]);
}

/// 期間：1 月、2 月、3/10–3/20（跨今天）、4 月
fn dated(f: &Fixture) {
    add(f, "jan", "2026-01-05", "2026-01-30");
    add(f, "feb", "2026-02-02", "2026-02-27");
    add(f, "mar", "2026-03-10", "2026-03-20");
    add(f, "apr", "2026-04-01", "2026-04-30");
}

fn range(start: Option<&str>, end: Option<&str>) -> SearchQuery {
    SearchQuery {
        start_date: start.map(Into::into),
        end_date: end.map(Into::into),
        ..Default::default()
    }
}

#[test]
fn both_dates_find_overlapping_works() {
    let f = open();
    dated(&f);
    // 01-30 只碰到 jan 的最後一天；02-02 碰到 feb 的第一天
    assert_eq!(
        names(&f, range(Some("2026-01-30"), Some("2026-02-02"))),
        vec!["feb", "jan"]
    );
}

#[test]
fn only_start_date_ranges_until_today() {
    let f = open();
    dated(&f);
    assert_eq!(
        names(&f, range(Some("2026-02-15"), None)),
        vec!["feb", "mar"]
    );
}

#[test]
fn only_end_date_ranges_from_the_beginning() {
    let f = open();
    dated(&f);
    assert_eq!(names(&f, range(None, Some("2026-02-01"))), vec!["jan"]);
}

#[test]
fn start_date_after_today_without_end_date_finds_nothing() {
    let f = open();
    dated(&f);
    assert!(names(&f, range(Some("2026-03-16"), None)).is_empty());
}

#[test]
fn rejects_search_range_with_end_before_start() {
    let f = open();
    assert!(
        f.schedule
            .search(&range(Some("2026-02-02"), Some("2026-02-01")), today())
            .is_err()
    );
}

#[test]
fn like_wildcards_are_matched_literally() {
    let f = open();
    add(&f, "100% 完成", "2026-01-05", "2026-01-09");
    add(&f, "1000 完成", "2026-01-05", "2026-01-09");
    add(&f, "a_b", "2026-01-05", "2026-01-09");
    add(&f, "axb", "2026-01-05", "2026-01-09");
    add(&f, r"c\d", "2026-01-05", "2026-01-09");

    let by_name = |kw: &str| {
        names(
            &f,
            SearchQuery {
                name: kw.into(),
                ..Default::default()
            },
        )
    };
    assert_eq!(by_name("0%"), vec!["100% 完成"]);
    assert_eq!(by_name("a_b"), vec!["a_b"]);
    assert_eq!(by_name(r"c\d"), vec![r"c\d"]);
}
