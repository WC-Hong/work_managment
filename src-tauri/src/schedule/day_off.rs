//! 放假的存取。國定假日（read_only = 1）只能透過同步取代，不能修改或刪除。

use chrono::Datelike;
use rusqlite::{Connection, OptionalExtension, params};

use crate::public_holidays::PublicHoliday;

use super::{DayOff, DayOffInput, Error, Result, check_len, validate_range};

const REASON_MAX: usize = 50;

fn validate(input: &DayOffInput) -> Result<String> {
    validate_range(&input.start_date, &input.end_date)?;
    let reason = input.reason.trim();
    if reason.is_empty() {
        return Err(Error::Validation("原因為必填".into()));
    }
    check_len("原因", reason, REASON_MAX)?;
    Ok(reason.to_string())
}

pub fn add(conn: &Connection, input: &DayOffInput) -> Result<i64> {
    let reason = validate(input)?;
    conn.execute(
        "INSERT INTO day_off (start_date, end_date, reason, read_only) VALUES (?1, ?2, ?3, 0)",
        params![input.start_date, input.end_date, reason],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn update(conn: &Connection, id: i64, input: &DayOffInput) -> Result<()> {
    let reason = validate(input)?;
    ensure_editable(conn, id)?;
    conn.execute(
        "UPDATE day_off SET start_date = ?2, end_date = ?3, reason = ?4 WHERE dayoff_id = ?1",
        params![id, input.start_date, input.end_date, reason],
    )?;
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    ensure_editable(conn, id)?;
    conn.execute("DELETE FROM day_off WHERE dayoff_id = ?1", [id])?;
    Ok(())
}

fn ensure_editable(conn: &Connection, id: i64) -> Result<()> {
    let read_only: Option<bool> = conn
        .query_row(
            "SELECT read_only FROM day_off WHERE dayoff_id = ?1",
            [id],
            |r| r.get(0),
        )
        .optional()?;
    match read_only {
        None => Err(Error::DayOffNotFound(id)),
        Some(true) => Err(Error::ReadOnlyDayOff(id)),
        Some(false) => Ok(()),
    }
}

pub fn replace_public(conn: &Connection, year: i32, holidays: &[PublicHoliday]) -> Result<usize> {
    if holidays.is_empty() {
        return Err(Error::PublicHolidaySource(format!(
            "{year} 年沒有任何國定假日"
        )));
    }
    if let Some(h) = holidays.iter().find(|h| h.date.year() != year) {
        return Err(Error::PublicHolidaySource(format!(
            "{year} 年的資料裡出現 {}",
            h.date
        )));
    }
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        "DELETE FROM day_off WHERE read_only = 1 AND start_date LIKE ?1",
        [format!("{year:04}-%")],
    )?;
    for h in holidays {
        let date = h.date.to_string();
        tx.execute(
            "INSERT INTO day_off (start_date, end_date, reason, read_only) VALUES (?1, ?1, ?2, 1)",
            params![date, h.name],
        )?;
    }
    tx.commit()?;
    Ok(holidays.len())
}

pub fn list(conn: &Connection) -> Result<Vec<DayOff>> {
    let mut stmt = conn.prepare(
        "SELECT dayoff_id, start_date, end_date, reason, read_only FROM day_off
         ORDER BY start_date, dayoff_id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(DayOff {
            dayoff_id: r.get(0)?,
            start_date: r.get(1)?,
            end_date: r.get(2)?,
            reason: r.get(3)?,
            read_only: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
