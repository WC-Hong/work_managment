//! 國定假日來源：「給我某一年的國定假日清單，失敗就回錯誤」。
//!
//! 主要來源是政府資料開放平臺資料集 14718（行政院人事行政總處辦公日曆表），
//! 備援來源是 jsDelivr 上的 ruyut/TaiwanCalendar。

use std::time::Duration;

use chrono::NaiveDate;
use serde::Deserialize;

/// 一天國定假日（或補假）；名稱就是辦公日曆表的備註。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicHoliday {
    pub date: NaiveDate,
    pub name: String,
}

pub trait PublicHolidaySource {
    /// `year` 是西元年。
    fn fetch(&self, year: i32) -> Result<Vec<PublicHoliday>, String>;
}

impl<T: PublicHolidaySource + ?Sized> PublicHolidaySource for &T {
    fn fetch(&self, year: i32) -> Result<Vec<PublicHoliday>, String> {
        (**self).fetch(year)
    }
}

impl<T: PublicHolidaySource + ?Sized> PublicHolidaySource for Box<T> {
    fn fetch(&self, year: i32) -> Result<Vec<PublicHoliday>, String> {
        (**self).fetch(year)
    }
}

/// 依序嘗試每個來源，第一個回傳非空結果的就採用。
pub struct FallbackSource<S> {
    sources: Vec<S>,
}

impl<S: PublicHolidaySource> FallbackSource<S> {
    pub fn new(sources: Vec<S>) -> Self {
        Self { sources }
    }
}

impl<S: PublicHolidaySource> PublicHolidaySource for FallbackSource<S> {
    fn fetch(&self, year: i32) -> Result<Vec<PublicHoliday>, String> {
        let mut errors = vec![];
        for source in &self.sources {
            match source.fetch(year) {
                Ok(h) if !h.is_empty() => return Ok(h),
                Ok(_) => errors.push(format!("{year} 年沒有資料")),
                Err(e) => errors.push(e),
            }
        }
        Err(errors.join("；"))
    }
}

// ---------------------------------------------------------------------------
// 解析

const BOM: &[u8] = b"\xEF\xBB\xBF";

/// 解析辦公日曆表 CSV（`西元日期,星期,是否放假,備註`）。編碼先試 UTF-8（去掉 BOM），失敗再用 Big5。
/// 只保留「是否放假 = 2」而且備註不是空白的日期。
pub fn parse_calendar_csv(bytes: &[u8]) -> Result<Vec<PublicHoliday>, String> {
    let bytes = bytes.strip_prefix(BOM).unwrap_or(bytes);
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t.to_string(),
        Err(_) => encoding_rs::BIG5
            .decode_without_bom_handling_and_without_replacement(bytes)
            .ok_or("CSV 既不是 UTF-8 也不是 Big5")?
            .into_owned(),
    };

    let mut lines = text.lines();
    let header = split_csv(lines.next().ok_or("CSV 是空的")?);
    let col = |name: &str| {
        header
            .iter()
            .position(|h| h == name)
            .ok_or(format!("CSV 缺少欄位「{name}」"))
    };
    let (date_col, off_col, note_col) = (col("西元日期")?, col("是否放假")?, col("備註")?);

    let mut holidays = vec![];
    for line in lines.filter(|l| !l.trim().is_empty()) {
        let cells = split_csv(line);
        let cell = |i: usize| cells.get(i).map(String::as_str).unwrap_or("");
        let name = cell(note_col);
        if cell(off_col) != "2" || name.is_empty() {
            continue;
        }
        holidays.push(PublicHoliday {
            date: parse_yyyymmdd(cell(date_col))?,
            name: name.to_string(),
        });
    }
    Ok(holidays)
}

fn split_csv(line: &str) -> Vec<String> {
    line.split(',')
        .map(|c| c.trim().trim_matches('"').trim().to_string())
        .collect()
}

fn parse_yyyymmdd(s: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(s, "%Y%m%d").map_err(|_| format!("日期格式錯誤：{s}"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct JsDelivrDay {
    date: String,
    is_holiday: bool,
    description: String,
}

/// 解析 ruyut/TaiwanCalendar 的 JSON。只保留放假而且有名稱的日期。
pub fn parse_jsdelivr_json(bytes: &[u8]) -> Result<Vec<PublicHoliday>, String> {
    let days: Vec<JsDelivrDay> =
        serde_json::from_slice(bytes).map_err(|e| format!("JSON 格式錯誤：{e}"))?;
    days.into_iter()
        .filter(|d| d.is_holiday && !d.description.trim().is_empty())
        .map(|d| {
            Ok(PublicHoliday {
                date: parse_yyyymmdd(&d.date)?,
                name: d.description.trim().to_string(),
            })
        })
        .collect()
}

#[derive(Deserialize)]
struct Metadata {
    result: MetadataResult,
}

#[derive(Deserialize)]
struct MetadataResult {
    distribution: Vec<Distribution>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Distribution {
    resource_description: String,
    resource_download_url: String,
}

/// 從資料集 14718 的 metadata 找出某一年（西元）辦公日曆表 CSV 的網址。
///
/// 描述要以「{民國年}年中華民國政府行政機關辦公日曆表」開頭，排除 Google 行事曆專用版；
/// 同一年有好幾筆時取最新的（網址裡的 `files/YYYYMM/` 較新者，相同時取清單中較後面的）。
pub fn select_calendar_csv_url(metadata: &[u8], year: i32) -> Result<String, String> {
    let meta: Metadata =
        serde_json::from_slice(metadata).map_err(|e| format!("metadata 格式錯誤：{e}"))?;
    let prefix = format!("{}年中華民國政府行政機關辦公日曆表", year - 1911);
    meta.result
        .distribution
        .into_iter()
        .enumerate()
        .filter(|(_, d)| {
            d.resource_description.starts_with(&prefix)
                && !d.resource_description.contains("Google")
        })
        .max_by_key(|(i, d)| (upload_month(&d.resource_download_url), *i))
        .map(|(_, d)| d.resource_download_url)
        .ok_or(format!("政府資料開放平臺還沒有 {year} 年的辦公日曆表"))
}

/// 網址裡 `files/YYYYMM/` 的 YYYYMM；找不到時是 0。
fn upload_month(url: &str) -> u32 {
    url.split("files/")
        .nth(1)
        .and_then(|rest| rest.get(..6))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// HTTP 實作

fn client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("work_managment")
        .build()
        .expect("HTTP client")
}

fn get(client: &reqwest::blocking::Client, url: &str) -> Result<Vec<u8>, String> {
    let resp = client
        .get(url)
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("下載失敗：{e}"))?;
    resp.bytes()
        .map(|b| b.to_vec())
        .map_err(|e| format!("下載失敗：{e}"))
}

/// 主要來源：政府資料開放平臺資料集 14718。
pub struct DataGovSource;

impl PublicHolidaySource for DataGovSource {
    fn fetch(&self, year: i32) -> Result<Vec<PublicHoliday>, String> {
        let client = client();
        let metadata = get(&client, "https://data.gov.tw/api/v2/rest/dataset/14718")?;
        let url = select_calendar_csv_url(&metadata, year)?;
        parse_calendar_csv(&get(&client, &url)?)
    }
}

/// 備援來源：ruyut/TaiwanCalendar（只在執行時下載，不重新散布）。
pub struct JsDelivrSource;

impl PublicHolidaySource for JsDelivrSource {
    fn fetch(&self, year: i32) -> Result<Vec<PublicHoliday>, String> {
        let url = format!("https://cdn.jsdelivr.net/gh/ruyut/TaiwanCalendar/data/{year}.json");
        parse_jsdelivr_json(&get(&client(), &url)?)
    }
}

/// 正式環境用的來源：主要來源失敗時改用備援。
pub fn default_source() -> FallbackSource<Box<dyn PublicHolidaySource + Send + Sync>> {
    FallbackSource::new(vec![Box::new(DataGovSource), Box::new(JsDelivrSource)])
}
