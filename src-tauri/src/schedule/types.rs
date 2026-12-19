use rusqlite::types::{Assign, FromSql, FromSqlError, FromSqlResult, ToSql, ValueRef};
use serde::{Deserialize, Serialize};

/// 宣告一個以整數儲存的列舉：前端（serde）與資料庫（rusqlite）都用同一組數字。
macro_rules! int_enum {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $value:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(try_from = "u8", into = "u8")]
        pub enum $name {
            $($variant = $value),+
        }

        impl TryFrom<u8> for $name {
            type Error = String;
            fn try_from(v: u8) -> Result<Self, String> {
                match v {
                    $($value => Ok(Self::$variant),)+
                    _ => Err(format!("invalid {} {v}", stringify!($name))),
                }
            }
        }

        impl From<$name> for u8 {
            fn from(v: $name) -> u8 {
                v as u8
            }
        }

        impl ToSql for $name {
            fn to_sql(&self, a: Assign) -> rusqlite::Result<()> {
                a.assign_int(*self as i64)
            }
        }

        impl FromSql for $name {
            fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
                let v = value.as_i64()?;
                u8::try_from(v)
                    .ok()
                    .and_then(|v| Self::try_from(v).ok())
                    .ok_or(FromSqlError::OutOfRange(v))
            }
        }
    };
}

int_enum! {
    /// 緊急程度。前端與資料庫都用整數 0–3 表示。
    Urgency { Urgent = 0, High = 1, Normal = 2, Low = 3 }
}

int_enum! {
    /// 目前狀態。前端與資料庫都用整數 0–2 表示。
    Status { Todo = 0, InProcess = 1, Done = 2 }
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
    /// 前端在日期改變時用 `compute_estimate` 重新計算，使用者之後可以手動修改；
    /// 後端照送來的值寫入，不會自己重算。
    pub estimate_hours: f64,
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

/// 在表格上直接修改的欄位。改日期時，前端會先重新計算預估工時，跟日期一起送出。
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(
    tag = "field",
    content = "value",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum WorkPatch {
    Dates {
        start_date: String,
        end_date: String,
        estimate_hours: f64,
    },
    Urgency(Urgency),
    Status(Status),
    Estimate(f64),
    Progress(u8),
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

/// 工作板：依目前狀態分成三個群組。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub todo: Vec<WorkSummary>,
    pub in_process: Vec<WorkSummary>,
    pub done: Vec<WorkSummary>,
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
            estimate_hours: s.estimate_hours,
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

/// 甘特圖：從某天起連續的日子，以及跟這段日期重疊的工作。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gantt {
    pub days: Vec<GanttDay>,
    /// 依起始日期、緊急程度、名稱排序，不分目前狀態。
    pub works: Vec<GanttWork>,
    /// 全部超時的工作（包含視窗外的），依結束日期由近到遠、再依 work_id 排序。
    pub overdue: Vec<OverdueWork>,
}

/// 甘特圖或日曆的一天。`off` 為 true 時是週末或被放假涵蓋。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GanttDay {
    pub date: String,
    pub off: bool,
    /// 放假原因：國定假日寫節日名稱；平日的自訂放假寫原因；其他為 `None`。
    pub label: Option<String>,
    /// `label` 來自自訂放假時，是那筆放假的 dayoff_id；來自國定假日或沒有 `label` 時為 `None`。
    pub personal_day_off_id: Option<i64>,
}

/// 日曆：從該月 1 號所在那週的週日起連續 42 天，以及跟這段日期重疊的工作。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarMonth {
    pub days: Vec<GanttDay>,
    /// 依起始日期、緊急程度、名稱排序，不分目前狀態。
    pub works: Vec<GanttWork>,
}

/// 甘特圖或日曆上的一件工作。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GanttWork {
    #[serde(flatten)]
    pub summary: WorkSummary,
    pub overdue: bool,
}

/// 一件超時的工作：目前狀態不是 Done，而且結束日期早於今天。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverdueWork {
    pub work_id: i64,
    pub end_date: String,
}
