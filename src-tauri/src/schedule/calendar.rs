//! 工作天與預估工時的計算。

use chrono::{Datelike, NaiveDate, Weekday};
use rusqlite::Connection;

pub const HOURS_PER_DAY: f64 = 8.0;

fn is_weekend(d: NaiveDate) -> bool {
    matches!(d.weekday(), Weekday::Sat | Weekday::Sun)
}

/// [start, end]（兩端都算）之間的工作天數。
pub fn working_days(_conn: &Connection, start: NaiveDate, end: NaiveDate) -> rusqlite::Result<u32> {
    Ok(start
        .iter_days()
        .take_while(|d| *d <= end)
        .filter(|d| !is_weekend(*d))
        .count() as u32)
}

pub fn estimate_hours(
    conn: &Connection,
    start: NaiveDate,
    end: NaiveDate,
) -> rusqlite::Result<f64> {
    Ok(working_days(conn, start, end)? as f64 * HOURS_PER_DAY)
}
