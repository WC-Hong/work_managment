//! 工作排程模組：工作、詳細工作內容、放假的儲存與業務規則。
//!
//! SQLite schema、工作天計算、進度與狀態的連動規則都封裝在這裡，
//! 對外只提供 [`Schedule`] 的方法。

mod calendar;
mod day_off;
mod items;
mod schema;
mod search;
mod types;

use std::path::{Path, PathBuf};

use chrono::{Datelike, NaiveDate};
use rusqlite::{Connection, OptionalExtension, ToSql};

pub use types::*;

use crate::public_holidays::{PublicHoliday, PublicHolidaySource};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Validation(String),
    #[error("找不到工作 {0}")]
    WorkNotFound(i64),
    #[error("找不到放假 {0}")]
    DayOffNotFound(i64),
    #[error("國定假日不能修改或刪除")]
    ReadOnlyDayOff(i64),
    #[error("無法取得國定假日：{0}")]
    PublicHolidaySource(String),
    #[error("無法匯入：{0}")]
    InvalidImport(String),
    #[error("檔案錯誤：{0}")]
    Io(#[from] std::io::Error),
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

pub struct Schedule {
    conn: Connection,
    path: PathBuf,
}

const NAME_MAX: usize = 50;
const NOTE_MAX: usize = 255;
/// 完成後在工作板 Done 群組顯示的天數。
const DONE_VISIBLE_DAYS: u64 = 14;
/// 甘特圖一次顯示的天數（三週）。
const GANTT_DAYS: u64 = 21;
/// 日曆一次顯示的天數（六週）。
const CALENDAR_DAYS: u64 = 42;

impl Schedule {
    /// 開啟（必要時建立）位於 `path` 的資料庫。
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let conn = schema::open(&path)?;
        Ok(Self { conn, path })
    }

    /// 依 [start, end] 內的工作天數算出預設的預估工時（小時）。
    pub fn compute_estimate(&self, start: &str, end: &str) -> Result<f64> {
        let (s, e) = validate_range(start, end)?;
        Ok(calendar::estimate_hours(&self.conn, s, e)?)
    }

    pub fn create_work(&self, input: WorkInput) -> Result<i64> {
        let input = self.prepare(input, (0, Status::Todo))?;
        self.save(None, input)
    }

    /// 用表單送出的內容整個取代一筆工作。
    pub fn update_work(&self, work_id: i64, input: WorkInput) -> Result<()> {
        let current = self.get_work(work_id)?;
        let input = self.prepare(input, (current.progress, current.status))?;
        self.save(Some(work_id), input).map(|_| ())
    }

    /// 在同一個 transaction 裡寫入工作和它的詳細工作內容樹；`work_id` 為 `None` 時新增。
    /// 完成日期：變成 Done 時設為今天，原本就是 Done 時不變，不是 Done 時清空。
    fn save(&self, work_id: Option<i64>, input: Prepared) -> Result<i64> {
        let tx = self.conn.unchecked_transaction()?;
        let today = chrono::Local::now().date_naive().to_string();
        let columns: [&dyn ToSql; 9] = [
            &input.name,
            &input.start_date,
            &input.end_date,
            &input.urgency,
            &input.status,
            &input.estimate_hours,
            &input.progress,
            &input.note,
            &today,
        ];
        let work_id = match work_id {
            None => {
                tx.execute(
                    "INSERT INTO work (name, start_date, end_date, urgency, status, estimate_hours, progress, note, done_date)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, CASE WHEN ?5 = 2 THEN ?9 END)",
                    &columns[..],
                )?;
                tx.last_insert_rowid()
            }
            Some(id) => {
                let mut params = columns.to_vec();
                params.push(&id);
                // SET 右邊的 status、done_date 是存檔前的值。
                tx.execute(
                    "UPDATE work SET name = ?1, start_date = ?2, end_date = ?3, urgency = ?4, status = ?5,
                         estimate_hours = ?6, progress = ?7, note = ?8,
                         done_date = CASE WHEN ?5 = 2 THEN CASE WHEN status = 2 THEN done_date ELSE ?9 END END
                     WHERE work_id = ?10",
                    params.as_slice(),
                )?;
                id
            }
        };
        items::replace(&tx, work_id, &input.items)?;
        tx.commit()?;
        Ok(work_id)
    }

    /// 局部更新欄位，套用跟表單存檔相同的規則（改狀態或進度時互相連動）。
    pub fn patch_work(&self, work_id: i64, patch: WorkPatch) -> Result<()> {
        let mut input = self.get_work(work_id)?.into_input();
        match patch {
            WorkPatch::Dates {
                start_date,
                end_date,
                estimate_hours,
            } => {
                input.start_date = start_date;
                input.end_date = end_date;
                input.estimate_hours = estimate_hours;
            }
            WorkPatch::Urgency(u) => input.urgency = u,
            WorkPatch::Status(s) => input.status = s,
            WorkPatch::Estimate(h) => input.estimate_hours = h,
            WorkPatch::Progress(p) => input.progress = p,
        }
        self.update_work(work_id, input)
    }

    /// 刪除工作；它的詳細工作內容透過外鍵 cascade 一起刪除。
    pub fn delete_work(&self, work_id: i64) -> Result<()> {
        let n = self
            .conn
            .execute("DELETE FROM work WHERE work_id = ?1", [work_id])?;
        if n == 0 {
            return Err(Error::WorkNotFound(work_id));
        }
        Ok(())
    }

    pub fn get_work(&self, work_id: i64) -> Result<WorkDetail> {
        let summary = self
            .conn
            .query_row(
                &format!("{SUMMARY_SELECT} WHERE work_id = ?1"),
                [work_id],
                summary_from_row,
            )
            .optional()?
            .ok_or(Error::WorkNotFound(work_id))?;
        Ok(WorkDetail {
            summary,
            items: items::load(&self.conn, work_id)?,
        })
    }

    /// 驗證並套用進度與狀態的連動規則。
    fn prepare(&self, input: WorkInput, previous: (u8, Status)) -> Result<Prepared> {
        validate_work(&input)?;
        let (progress, status) = link_progress_and_status(previous, (input.progress, input.status));
        Ok(Prepared {
            name: input.name.trim().to_string(),
            start_date: input.start_date,
            end_date: input.end_date,
            urgency: input.urgency,
            status,
            estimate_hours: input.estimate_hours,
            progress,
            note: normalize_note(input.note),
            items: items::prune(input.items)?,
        })
    }

    /// 符合條件的工作，work_id 由大到小。`today` 用於只填起始日期時的範圍結束。
    pub fn search(&self, query: &SearchQuery, today: NaiveDate) -> Result<Vec<WorkSummary>> {
        let Some(filter) = search::build(query, today)? else {
            return Ok(vec![]);
        };
        let where_clause = if filter.clauses.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", filter.clauses.join(" AND "))
        };
        let mut stmt = self.conn.prepare(&format!(
            "{SUMMARY_SELECT}{where_clause} ORDER BY work_id DESC"
        ))?;
        let rows = stmt.query_map(rusqlite::params_from_iter(filter.params), summary_from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// 新增使用者自己的放假。不會重算既有工作的預估工時。
    pub fn add_day_off(&self, input: DayOffInput) -> Result<i64> {
        day_off::add(&self.conn, &input)
    }

    pub fn update_day_off(&self, dayoff_id: i64, input: DayOffInput) -> Result<()> {
        day_off::update(&self.conn, dayoff_id, &input)
    }

    pub fn delete_day_off(&self, dayoff_id: i64) -> Result<()> {
        day_off::delete(&self.conn, dayoff_id)
    }

    /// 從 `source` 下載 `year`（西元）的國定假日並取代該年的資料。失敗時完全不動該年的資料。
    /// 不會重算既有工作的預估工時。回傳寫入的天數。
    pub fn sync_public_holidays(
        &self,
        source: &impl PublicHolidaySource,
        year: i32,
    ) -> Result<usize> {
        let holidays = source.fetch(year).map_err(Error::PublicHolidaySource)?;
        self.replace_public_holidays(year, &holidays)
    }

    /// 在同一個 transaction 裡刪掉該年所有國定假日，再寫入 `holidays`。
    /// 結果是空的或含有別年的日期時視為失敗，不動既有資料。
    pub fn replace_public_holidays(&self, year: i32, holidays: &[PublicHoliday]) -> Result<usize> {
        day_off::replace_public(&self.conn, year, holidays)
    }

    /// 所有放假（含國定假日），依起始日期排序。
    pub fn list_day_offs(&self) -> Result<Vec<DayOff>> {
        day_off::list(&self.conn)
    }

    /// 把整個資料庫複製到 `dest`（已存在時覆寫）。
    pub fn export(&self, dest: impl AsRef<Path>) -> Result<()> {
        let dest = dest.as_ref();
        // 先寫到暫存檔再改名，避免覆寫到一半留下壞掉的檔案。
        let tmp = dest.with_extension("exporting");
        let _ = std::fs::remove_file(&tmp);
        self.conn.backup(
            rusqlite::MAIN_DB,
            &tmp,
            None::<fn(rusqlite::backup::Progress)>,
        )?;
        std::fs::rename(&tmp, dest)?;
        Ok(())
    }

    /// 確認 `src` 可以匯入（SQLite 檔、版本相符、必要的表和欄位都在），不會改動任何資料。
    pub fn check_import(src: impl AsRef<Path>) -> Result<()> {
        schema::validate_import(src.as_ref()).map_err(Error::InvalidImport)
    }

    /// 用 `src` 整個取代目前的資料（舊版檔案匯入後升級）。先驗證來源，通過後把目前的資料庫備份成帶時間戳記的
    /// `.bak`，再換成新資料。驗證失敗時現有資料完全不動。回傳備份檔的路徑。
    pub fn import(&mut self, src: impl AsRef<Path>) -> Result<PathBuf> {
        let src = src.as_ref();
        Self::check_import(src)?;

        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S-%3f");
        let stem = self.path.file_stem().unwrap_or_default().to_string_lossy();
        let backup = self.path.with_file_name(format!("{stem}.{stamp}.bak"));
        self.export(&backup)?;

        self.conn.restore(
            rusqlite::MAIN_DB,
            src,
            None::<fn(rusqlite::backup::Progress)>,
        )?;
        schema::migrate(&self.conn)?;
        Ok(backup)
    }

    /// 工作板的三個群組，依結束日期、再依緊急程度排序。
    /// Done 群組只包含完成日期在 `today` 之前 [`DONE_VISIBLE_DAYS`] 天內的工作。
    pub fn board(&self, today: NaiveDate) -> Result<Board> {
        let mut board = Board {
            todo: vec![],
            in_process: vec![],
            done: vec![],
        };
        // urgency 以 0 = urgent 儲存，由小到大就是由急到緩。
        let mut stmt = self.conn.prepare(&format!(
            "{SUMMARY_SELECT} WHERE status != 2 OR done_date >= ?1
             ORDER BY end_date, urgency, work_id"
        ))?;
        let since = (today - chrono::Days::new(DONE_VISIBLE_DAYS)).to_string();
        for w in stmt.query_map([since], summary_from_row)? {
            let w = w?;
            match w.status {
                Status::Todo => board.todo.push(w),
                Status::InProcess => board.in_process.push(w),
                Status::Done => board.done.push(w),
            }
        }
        Ok(board)
    }

    /// 從 `from` 起 [`GANTT_DAYS`] 天的甘特圖：每天是否放假與放假原因、跟這段日期重疊的所有工作（不分目前狀態），
    /// 以及在 `today` 時全部超時的工作。
    pub fn gantt(&self, from: &str, today: NaiveDate) -> Result<Gantt> {
        let (days, works) = self.span(parse_date(from)?, GANTT_DAYS, today)?;
        let mut stmt = self.conn.prepare(
            "SELECT work_id, end_date FROM work WHERE status != 2 AND end_date < ?1
             ORDER BY end_date DESC, work_id",
        )?;
        let overdue = stmt
            .query_map([today.to_string()], |r| {
                Ok(OverdueWork {
                    work_id: r.get(0)?,
                    end_date: r.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Gantt {
            days,
            works,
            overdue,
        })
    }

    /// `month`（該月任一天 YYYY-MM-DD，或 YYYY-MM）的日曆：從 1 號所在那週的週日起 [`CALENDAR_DAYS`] 天，
    /// 每天是否放假與放假原因，以及跟這段日期重疊的所有工作（不分目前狀態）。
    pub fn calendar(&self, month: &str, today: NaiveDate) -> Result<CalendarMonth> {
        let day = if month.len() == 7 {
            parse_date(&format!("{month}-01"))?
        } else {
            parse_date(month)?
        };
        let first = day.with_day(1).expect("每個月都有 1 號");
        let from = first - chrono::Days::new(first.weekday().num_days_from_sunday().into());
        let (days, works) = self.span(from, CALENDAR_DAYS, today)?;
        Ok(CalendarMonth { days, works })
    }

    /// 從 `from` 起 `n` 天的每一天，以及跟這段日期重疊的工作，依起始日期、緊急程度、名稱排序。
    fn span(
        &self,
        from: NaiveDate,
        n: u64,
        today: NaiveDate,
    ) -> Result<(Vec<GanttDay>, Vec<GanttWork>)> {
        let last = from + chrono::Days::new(n - 1);
        let calendar = calendar::Calendar::load(&self.conn, from, last)?;
        let days = from
            .iter_days()
            .take(n as usize)
            .map(|d| {
                let (label, personal_day_off_id) = calendar.label(d);
                GanttDay {
                    date: d.to_string(),
                    off: calendar.is_off(d),
                    label,
                    personal_day_off_id,
                }
            })
            .collect();
        // urgency 以 0 = urgent 儲存，由小到大就是由急到緩。
        let mut stmt = self.conn.prepare(&format!(
            "{SUMMARY_SELECT} WHERE start_date <= ?2 AND end_date >= ?1
             ORDER BY start_date, urgency, name, work_id"
        ))?;
        let today = today.to_string();
        let works = stmt
            .query_map([from.to_string(), last.to_string()], summary_from_row)?
            .map(|w| {
                w.map(|summary| GanttWork {
                    overdue: summary.status != Status::Done && summary.end_date < today,
                    summary,
                })
            })
            .collect::<rusqlite::Result<_>>()?;
        Ok((days, works))
    }

    /// 把 [start, end] 整段平移 `delta_days` 天，工作天數不變：新的起始日期是 `start + delta`，
    /// 不是工作天時沿 delta 的方向找最近的工作天；新的結束日期是從新的起始日期起算的第 N 個工作天。
    /// 原區間沒有工作天時直接平移不對齊。只計算，不存檔。
    pub fn shift_dates(&self, start: &str, end: &str, delta_days: i64) -> Result<(String, String)> {
        let (s, e) = validate_range(start, end)?;
        if delta_days == 0 {
            return Ok((start.to_string(), end.to_string()));
        }
        let calendar = calendar::Calendar::load_all(&self.conn)?;
        let n = s
            .iter_days()
            .take_while(|d| *d <= e)
            .filter(|d| !calendar.is_off(*d))
            .count();
        let delta = chrono::Duration::days(delta_days);
        let out_of_range = || Error::Validation("日期超出範圍".into());
        let moved = s.checked_add_signed(delta).ok_or_else(out_of_range)?;
        if n == 0 {
            let moved_end = e.checked_add_signed(delta).ok_or_else(out_of_range)?;
            return Ok((moved.to_string(), moved_end.to_string()));
        }
        let step = chrono::Duration::days(delta_days.signum());
        let mut new_start = moved;
        while calendar.is_off(new_start) {
            new_start = new_start
                .checked_add_signed(step)
                .ok_or_else(out_of_range)?;
        }
        let new_end = new_start
            .iter_days()
            .filter(|d| !calendar.is_off(*d))
            .nth(n - 1)
            .ok_or_else(out_of_range)?;
        Ok((new_start.to_string(), new_end.to_string()))
    }

    /// 所有工作，work_id 由大到小。
    pub fn list_works(&self) -> Result<Vec<WorkSummary>> {
        let mut stmt = self
            .conn
            .prepare(&format!("{SUMMARY_SELECT} ORDER BY work_id DESC"))?;
        let rows = stmt.query_map([], summary_from_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

struct Prepared {
    name: String,
    start_date: String,
    end_date: String,
    urgency: Urgency,
    status: Status,
    estimate_hours: f64,
    progress: u8,
    note: Option<String>,
    items: Vec<WorkItemInput>,
}

/// 進度有變時由進度決定狀態；否則狀態有變時由狀態決定進度：
/// TODO → 0、Done → 100、In Process → 夾在 1–99 之間。
fn link_progress_and_status(previous: (u8, Status), next: (u8, Status)) -> (u8, Status) {
    let (prev_progress, prev_status) = previous;
    let (progress, status) = next;
    if progress != prev_progress {
        let status = match progress {
            0 => Status::Todo,
            100 => Status::Done,
            _ => Status::InProcess,
        };
        (progress, status)
    } else if status != prev_status {
        let progress = match status {
            Status::Todo => 0,
            Status::Done => 100,
            Status::InProcess => progress.clamp(1, 99),
        };
        (progress, status)
    } else {
        (progress, status)
    }
}

const SUMMARY_SELECT: &str = "SELECT work_id, name, start_date, end_date, urgency, status, estimate_hours, progress, note FROM work";

fn summary_from_row(row: &rusqlite::Row) -> rusqlite::Result<WorkSummary> {
    Ok(WorkSummary {
        work_id: row.get(0)?,
        name: row.get(1)?,
        start_date: row.get(2)?,
        end_date: row.get(3)?,
        urgency: row.get(4)?,
        status: row.get(5)?,
        estimate_hours: row.get(6)?,
        progress: row.get(7)?,
        note: row.get(8)?,
    })
}

fn validate_work(input: &WorkInput) -> Result<()> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(Error::Validation("工作名稱為必填".into()));
    }
    check_len("工作名稱", name, NAME_MAX)?;
    if let Some(note) = &input.note {
        check_len("備註", note, NOTE_MAX)?;
    }
    validate_range(&input.start_date, &input.end_date)?;
    validate_estimate(input.estimate_hours)?;
    if input.progress > 100 {
        return Err(Error::Validation("進度必須在 0–100 之間".into()));
    }
    Ok(())
}

fn validate_estimate(hours: f64) -> Result<()> {
    if !hours.is_finite() || hours < 0.0 {
        return Err(Error::Validation("預估工時必須是不小於 0 的數字".into()));
    }
    Ok(())
}

fn check_len(field: &str, value: &str, max: usize) -> Result<()> {
    if value.chars().count() > max {
        return Err(Error::Validation(format!("{field}最多 {max} 字")));
    }
    Ok(())
}

fn parse_date(value: &str) -> Result<NaiveDate> {
    // `%Y-%m-%d` 會接受 `2026-1-6`，所以另外檢查長度。
    if value.len() != 10 {
        return Err(Error::Validation(format!("日期格式錯誤：{value}")));
    }
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| Error::Validation(format!("日期格式錯誤：{value}")))
}

fn validate_range(start: &str, end: &str) -> Result<(NaiveDate, NaiveDate)> {
    let (s, e) = (parse_date(start)?, parse_date(end)?);
    if e < s {
        return Err(Error::Validation("結束日期不能早於起始日期".into()));
    }
    Ok((s, e))
}

fn normalize_note(note: Option<String>) -> Option<String> {
    note.filter(|n| !n.trim().is_empty())
}
