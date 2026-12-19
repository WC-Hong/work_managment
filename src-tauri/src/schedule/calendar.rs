//! 工作天與預估工時的計算。

use std::collections::HashSet;

use chrono::{Datelike, NaiveDate, Weekday};
use rusqlite::Connection;

pub const HOURS_PER_DAY: f64 = 8.0;

fn is_weekend(d: NaiveDate) -> bool {
    matches!(d.weekday(), Weekday::Sat | Weekday::Sun)
}

/// [start, end]（兩端都算）之間，不是週末也不在任何放假範圍內的天數。
pub fn working_days(conn: &Connection, start: NaiveDate, end: NaiveDate) -> rusqlite::Result<u32> {
    let mut stmt = conn.prepare(
        "SELECT start_date, end_date FROM day_off WHERE start_date <= ?2 AND end_date >= ?1",
    )?;
    let mut off = HashSet::new();
    let rows = stmt.query_map([start.to_string(), end.to_string()], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })?;
    for row in rows {
        let (s, e) = row?;
        let (Ok(s), Ok(e)) = (s.parse::<NaiveDate>(), e.parse::<NaiveDate>()) else {
            continue;
        };
        off.extend(s.max(start).iter_days().take_while(|d| *d <= e.min(end)));
    }
    Ok(days(start, end)
        .filter(|d| !is_weekend(*d) && !off.contains(d))
        .count() as u32)
}

fn days(start: NaiveDate, end: NaiveDate) -> impl Iterator<Item = NaiveDate> {
    start.iter_days().take_while(move |d| *d <= end)
}

pub fn estimate_hours(
    conn: &Connection,
    start: NaiveDate,
    end: NaiveDate,
) -> rusqlite::Result<f64> {
    Ok(working_days(conn, start, end)? as f64 * HOURS_PER_DAY)
}
