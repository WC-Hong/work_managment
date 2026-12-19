//! 工作天與預估工時的計算。

use std::collections::HashSet;

use chrono::{Datelike, NaiveDate, Weekday};
use rusqlite::Connection;

pub const HOURS_PER_DAY: f64 = 8.0;

pub fn is_weekend(d: NaiveDate) -> bool {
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

/// 一筆放假，起訖日期都算在內。
struct Off {
    id: i64,
    start: NaiveDate,
    end: NaiveDate,
    reason: String,
    public: bool,
}

/// 一次載入的放假資料，用來逐日判斷是不是工作天。
pub struct Calendar {
    offs: Vec<Off>,
}

impl Calendar {
    /// 載入跟 [start, end] 重疊的放假，依 dayoff_id 排序。
    pub fn load(conn: &Connection, start: NaiveDate, end: NaiveDate) -> rusqlite::Result<Self> {
        let mut stmt = conn.prepare(
            "SELECT dayoff_id, start_date, end_date, reason, read_only FROM day_off
             WHERE start_date <= ?2 AND end_date >= ?1 ORDER BY dayoff_id",
        )?;
        let rows = stmt.query_map([start.to_string(), end.to_string()], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, bool>(4)?,
            ))
        })?;
        let mut offs = vec![];
        for row in rows {
            let (id, s, e, reason, public) = row?;
            if let (Ok(start), Ok(end)) = (s.parse(), e.parse()) {
                offs.push(Off {
                    id,
                    start,
                    end,
                    reason,
                    public,
                });
            }
        }
        Ok(Self { offs })
    }

    /// 載入所有放假。資料庫以 YYYY-MM-DD 字串比較，所以範圍限定在四位數的年份內。
    pub fn load_all(conn: &Connection) -> rusqlite::Result<Self> {
        let first = NaiveDate::from_ymd_opt(1, 1, 1).unwrap();
        let last = NaiveDate::from_ymd_opt(9999, 12, 31).unwrap();
        Self::load(conn, first, last)
    }

    fn covering(&self, d: NaiveDate) -> impl Iterator<Item = &Off> {
        self.offs.iter().filter(move |o| o.start <= d && d <= o.end)
    }

    fn day_off(&self, d: NaiveDate) -> bool {
        self.covering(d).next().is_some()
    }

    /// 決定放假原因的那筆放假：國定假日優先；週末不寫自訂放假；
    /// 有多筆自訂放假時取 dayoff_id 最小的那筆。
    fn labelled(&self, d: NaiveDate) -> Option<&Off> {
        let public = self.covering(d).find(|o| o.public);
        let own = || {
            self.covering(d)
                .find(|o| !o.public)
                .filter(|_| !is_weekend(d))
        };
        public.or_else(own)
    }

    /// 放假原因，以及原因來自自訂放假時那筆的 dayoff_id。
    pub fn label(&self, d: NaiveDate) -> (Option<String>, Option<i64>) {
        match self.labelled(d) {
            None => (None, None),
            Some(o) => (Some(o.reason.clone()), (!o.public).then_some(o.id)),
        }
    }

    /// 週末或被任何放假涵蓋。
    pub fn is_off(&self, d: NaiveDate) -> bool {
        is_weekend(d) || self.day_off(d)
    }
}
