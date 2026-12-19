mod common;

use common::{item, open, work};
use work_managment_lib::schedule::WorkItemInput;

fn tree() -> Vec<WorkItemInput> {
    vec![
        item(
            "設計",
            vec![
                item("畫圖", vec![item("草稿", vec![]), item("定稿", vec![])]),
                item("審查", vec![]),
            ],
        ),
        item("實作", vec![]),
    ]
}

#[test]
fn nested_items_round_trip_in_order() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.items = tree();
    w.items[0].children[1].done = true;
    let id = f.schedule.create_work(w.clone()).unwrap();

    assert_eq!(f.schedule.get_work(id).unwrap().into_input().items, w.items);
}

#[test]
fn saving_replaces_the_whole_tree() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.items = tree();
    let id = f.schedule.create_work(w.clone()).unwrap();

    // 對調兩個頂層項目，並刪掉「審查」
    w.items.swap(0, 1);
    w.items[1].children.remove(1);
    f.schedule.update_work(id, w.clone()).unwrap();

    assert_eq!(f.schedule.get_work(id).unwrap().into_input().items, w.items);
}

#[test]
fn blank_items_and_their_children_are_skipped() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.items = vec![
        item("  ", vec![item("被略過的子工作", vec![])]),
        item("保留", vec![item("", vec![]), item("子", vec![])]),
    ];
    let id = f.schedule.create_work(w).unwrap();

    assert_eq!(
        f.schedule.get_work(id).unwrap().into_input().items,
        vec![item("保留", vec![item("子", vec![])])]
    );
}

#[test]
fn rejects_item_longer_than_255_chars() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.items = vec![item("ok", vec![item(&"x".repeat(256), vec![])])];
    assert!(f.schedule.create_work(w).is_err());
}

#[test]
fn failed_update_keeps_the_old_tree() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.items = tree();
    let id = f.schedule.create_work(w.clone()).unwrap();

    let mut bad = w.clone();
    bad.items = vec![item(&"x".repeat(256), vec![])];
    assert!(f.schedule.update_work(id, bad).is_err());

    assert_eq!(f.schedule.get_work(id).unwrap().into_input().items, w.items);
}

#[test]
fn deleting_a_work_deletes_its_items() {
    let f = open();
    let mut w = work("A", "2026-01-05", "2026-01-09");
    w.items = tree();
    let deleted = f.schedule.create_work(w.clone()).unwrap();
    let kept = f.schedule.create_work(w.clone()).unwrap();

    f.schedule.delete_work(deleted).unwrap();

    // 需求本身是「資料庫裡不留孤兒資料」，所以直接看 db 檔。
    let conn = rusqlite::Connection::open(f.dir.path().join("work.db")).unwrap();
    let orphans: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM work_item WHERE work_id = ?1",
            [deleted],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(orphans, 0);
    assert_eq!(
        f.schedule.get_work(kept).unwrap().into_input().items,
        w.items
    );
}
