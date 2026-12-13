//! 詳細工作內容樹的存取。樹在資料庫裡以 parent_item_id + sort_order 表示。

use std::collections::HashMap;

use rusqlite::{Connection, params};

use super::{Result, WorkItem, WorkItemInput, check_len};

const CONTENT_MAX: usize = 255;

/// 去掉內容空白的節點（連同它的子工作），並驗證長度。
pub fn prune(items: Vec<WorkItemInput>) -> Result<Vec<WorkItemInput>> {
    items
        .into_iter()
        .filter(|i| !i.content.trim().is_empty())
        .map(|i| {
            let content = i.content.trim().to_string();
            check_len("詳細工作內容", &content, CONTENT_MAX)?;
            Ok(WorkItemInput {
                content,
                done: i.done,
                children: prune(i.children)?,
            })
        })
        .collect::<Result<_>>()
}

/// 用 `items` 整個取代該工作的樹。呼叫端負責 transaction。
pub fn replace(conn: &Connection, work_id: i64, items: &[WorkItemInput]) -> Result<()> {
    conn.execute("DELETE FROM work_item WHERE work_id = ?1", [work_id])?;
    insert(conn, work_id, None, items)
}

fn insert(
    conn: &Connection,
    work_id: i64,
    parent: Option<i64>,
    items: &[WorkItemInput],
) -> Result<()> {
    for (order, item) in items.iter().enumerate() {
        conn.execute(
            "INSERT INTO work_item (work_id, parent_item_id, content, done, sort_order)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![work_id, parent, item.content, item.done, order as i64],
        )?;
        let id = conn.last_insert_rowid();
        insert(conn, work_id, Some(id), &item.children)?;
    }
    Ok(())
}

pub fn load(conn: &Connection, work_id: i64) -> Result<Vec<WorkItem>> {
    let mut stmt = conn.prepare(
        "SELECT item_id, parent_item_id, content, done FROM work_item
         WHERE work_id = ?1 ORDER BY sort_order, item_id",
    )?;
    let mut by_parent: HashMap<Option<i64>, Vec<WorkItem>> = HashMap::new();
    let rows = stmt.query_map([work_id], |r| {
        Ok((
            r.get::<_, Option<i64>>(1)?,
            WorkItem {
                item_id: r.get(0)?,
                content: r.get(2)?,
                done: r.get(3)?,
                children: vec![],
            },
        ))
    })?;
    for row in rows {
        let (parent, item) = row?;
        by_parent.entry(parent).or_default().push(item);
    }
    Ok(attach(None, &mut by_parent))
}

fn attach(
    parent: Option<i64>,
    by_parent: &mut HashMap<Option<i64>, Vec<WorkItem>>,
) -> Vec<WorkItem> {
    let mut items = by_parent.remove(&parent).unwrap_or_default();
    for item in &mut items {
        item.children = attach(Some(item.item_id), by_parent);
    }
    items
}
