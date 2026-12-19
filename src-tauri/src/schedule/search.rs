//! 把 [`SearchQuery`] 組成 SQL 的 WHERE 條件。

use chrono::NaiveDate;
use rusqlite::types::Value;

use super::{Result, SearchQuery, parse_date, validate_range};

/// 組好的條件；`None` 表示一定查不到任何結果。
pub struct Filter {
    pub clauses: Vec<String>,
    pub params: Vec<Value>,
}

pub fn build(q: &SearchQuery, today: NaiveDate) -> Result<Option<Filter>> {
    let mut f = Filter {
        clauses: vec![],
        params: vec![],
    };

    keywords(&mut f, &q.name, "name LIKE ? ESCAPE '\\'");
    keywords(&mut f, &q.note, "note LIKE ? ESCAPE '\\'");
    keywords(
        &mut f,
        &q.content,
        "EXISTS (SELECT 1 FROM work_item i WHERE i.work_id = work.work_id AND i.content LIKE ? ESCAPE '\\')",
    );
    if let Some(u) = q.urgency {
        f.clauses.push("urgency = ?".into());
        f.params.push(Value::Integer(u8::from(u).into()));
    }
    if let Some(s) = q.status {
        f.clauses.push("status = ?".into());
        f.params.push(Value::Integer(u8::from(s).into()));
    }

    let start = non_empty(&q.start_date);
    let end = non_empty(&q.end_date);
    let range = match (start, end) {
        (Some(s), Some(e)) => {
            validate_range(s, e)?;
            Some((Some(s.to_string()), e.to_string()))
        }
        (Some(s), None) => {
            let s = parse_date(s)?;
            if s > today {
                return Ok(None);
            }
            Some((Some(s.to_string()), today.to_string()))
        }
        (None, Some(e)) => Some((None, parse_date(e)?.to_string())),
        (None, None) => None,
    };
    // 期間重疊：work.start_date ≤ 範圍結束 且 work.end_date ≥ 範圍開始
    if let Some((range_start, range_end)) = range {
        f.clauses.push("start_date <= ?".into());
        f.params.push(Value::Text(range_end));
        if let Some(rs) = range_start {
            f.clauses.push("end_date >= ?".into());
            f.params.push(Value::Text(rs));
        }
    }
    Ok(Some(f))
}

/// 用空白切開；同一個欄位的關鍵字之間是 OR。
fn keywords(f: &mut Filter, text: &str, clause: &str) {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return;
    }
    let ors = vec![clause; words.len()].join(" OR ");
    f.clauses.push(format!("({ors})"));
    f.params.extend(
        words
            .iter()
            .map(|w| Value::Text(format!("%{}%", escape_like(w)))),
    );
}

fn escape_like(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn non_empty(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}
