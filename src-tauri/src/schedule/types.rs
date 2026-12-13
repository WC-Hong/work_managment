use serde::{Deserialize, Serialize};

/// 緊急程度。前端與資料庫都用整數 0–3 表示。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum Urgency {
    Urgent = 0,
    High = 1,
    Normal = 2,
    Low = 3,
}

impl Urgency {
    pub(crate) fn from_db(v: i64) -> Self {
        Self::try_from(v as u8).unwrap_or(Self::Normal)
    }
}

impl TryFrom<u8> for Urgency {
    type Error = String;
    fn try_from(v: u8) -> Result<Self, String> {
        match v {
            0 => Ok(Self::Urgent),
            1 => Ok(Self::High),
            2 => Ok(Self::Normal),
            3 => Ok(Self::Low),
            _ => Err(format!("invalid urgency {v}")),
        }
    }
}

impl From<Urgency> for u8 {
    fn from(v: Urgency) -> u8 {
        v as u8
    }
}

/// 目前狀態。前端與資料庫都用整數 0–2 表示。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum Status {
    Todo = 0,
    InProcess = 1,
    Done = 2,
}

impl Status {
    pub(crate) fn from_db(v: i64) -> Self {
        Self::try_from(v as u8).unwrap_or(Self::Todo)
    }
}

impl TryFrom<u8> for Status {
    type Error = String;
    fn try_from(v: u8) -> Result<Self, String> {
        match v {
            0 => Ok(Self::Todo),
            1 => Ok(Self::InProcess),
            2 => Ok(Self::Done),
            _ => Err(format!("invalid status {v}")),
        }
    }
}

impl From<Status> for u8 {
    fn from(v: Status) -> u8 {
        v as u8
    }
}

/// 表單送出的一筆工作。
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkInput {
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub urgency: Urgency,
    pub status: Status,
    /// `None` 表示依日期自動計算；`Some` 是使用者在最後一次改日期之後手動設定的值。
    pub estimate_hours: Option<f64>,
    pub progress: u8,
    pub note: Option<String>,
    pub items: Vec<WorkItemInput>,
}

/// 詳細工作內容樹的一個節點；`children` 的順序就是兄弟之間的順序。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkItemInput {
    pub content: String,
    pub done: bool,
    pub children: Vec<WorkItemInput>,
}

/// 在表格上直接修改的單一欄位。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "field", content = "value", rename_all = "camelCase")]
pub enum WorkPatch {
    StartDate(String),
    EndDate(String),
    Urgency(Urgency),
    Status(Status),
    Estimate(f64),
}

/// 工作清單表格的一列。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkSummary {
    pub work_id: i64,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub urgency: Urgency,
    pub status: Status,
    pub estimate_hours: f64,
    pub progress: u8,
    pub note: Option<String>,
}

/// 一筆工作的完整內容，包含詳細工作內容樹。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkDetail {
    #[serde(flatten)]
    pub summary: WorkSummary,
    pub items: Vec<WorkItem>,
}

impl std::ops::Deref for WorkDetail {
    type Target = WorkSummary;
    fn deref(&self) -> &WorkSummary {
        &self.summary
    }
}

impl WorkDetail {
    /// 轉成可以原樣送回 `update_work` 的表單內容（保留目前的預估工時）。
    pub fn into_input(self) -> WorkInput {
        let s = self.summary;
        WorkInput {
            name: s.name,
            start_date: s.start_date,
            end_date: s.end_date,
            urgency: s.urgency,
            status: s.status,
            estimate_hours: Some(s.estimate_hours),
            progress: s.progress,
            note: s.note,
            items: self.items.into_iter().map(WorkItem::into_input).collect(),
        }
    }
}

/// 已存檔的詳細工作內容節點。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkItem {
    pub item_id: i64,
    pub content: String,
    pub done: bool,
    pub children: Vec<WorkItem>,
}

impl WorkItem {
    pub fn into_input(self) -> WorkItemInput {
        WorkItemInput {
            content: self.content,
            done: self.done,
            children: self
                .children
                .into_iter()
                .map(WorkItem::into_input)
                .collect(),
        }
    }
}

/// 搜尋條件。文字欄位用空白切開成關鍵字，同一欄位內是 OR；不同條件之間是 AND。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SearchQuery {
    pub name: String,
    pub content: String,
    pub note: String,
    pub urgency: Option<Urgency>,
    pub status: Option<Status>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// 使用者新增或修改放假時送出的內容。
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayOffInput {
    pub start_date: String,
    pub end_date: String,
    pub reason: String,
}

/// 一筆放假，起訖日期都算在內。`read_only` 為 true 時是國定假日。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayOff {
    pub dayoff_id: i64,
    pub start_date: String,
    pub end_date: String,
    pub reason: String,
    pub read_only: bool,
}
