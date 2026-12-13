mod common;

use std::cell::Cell;

use chrono::NaiveDate;
use common::{Fixture, open, work};
use work_managment_lib::public_holidays::{FallbackSource, PublicHoliday, PublicHolidaySource};
use work_managment_lib::schedule::{DayOff, DayOffInput, Error};

fn h(date: &str, name: &str) -> PublicHoliday {
    PublicHoliday {
        date: NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap(),
        name: name.into(),
    }
}

/// 回傳固定結果的假來源，並記錄被呼叫幾次。
struct Fake {
    result: Result<Vec<PublicHoliday>, String>,
    calls: Cell<u32>,
}

impl Fake {
    fn ok(holidays: Vec<PublicHoliday>) -> Self {
        Self {
            result: Ok(holidays),
            calls: Cell::new(0),
        }
    }
    fn failing() -> Self {
        Self {
            result: Err("offline".into()),
            calls: Cell::new(0),
        }
    }
}

impl PublicHolidaySource for Fake {
    fn fetch(&self, _year: i32) -> Result<Vec<PublicHoliday>, String> {
        self.calls.set(self.calls.get() + 1);
        self.result.clone()
    }
}

fn public(f: &Fixture) -> Vec<(String, String)> {
    f.schedule
        .list_day_offs()
        .unwrap()
        .into_iter()
        .filter(|d| d.read_only)
        .map(|d| (d.start_date, d.reason))
        .collect()
}

fn s(date: &str, name: &str) -> (String, String) {
    (date.into(), name.into())
}

#[test]
fn sync_stores_each_public_holiday_as_read_only_day_off() {
    let f = open();
    let source = Fake::ok(vec![h("2026-01-01", "開國紀念日"), h("2026-02-20", "補假")]);

    assert_eq!(f.schedule.sync_public_holidays(&source, 2026).unwrap(), 2);

    let offs = f.schedule.list_day_offs().unwrap();
    assert_eq!(
        offs.iter()
            .map(|d: &DayOff| (
                d.start_date.as_str(),
                d.end_date.as_str(),
                d.reason.as_str(),
                d.read_only
            ))
            .collect::<Vec<_>>(),
        vec![
            ("2026-01-01", "2026-01-01", "開國紀念日", true),
            ("2026-02-20", "2026-02-20", "補假", true),
        ]
    );
    // 2026-02-20 是週五，預估工時會扣掉
    assert_eq!(
        f.schedule
            .compute_estimate("2026-02-16", "2026-02-20")
            .unwrap(),
        32.0
    );
}

#[test]
fn sync_replaces_that_years_public_holidays_only() {
    let f = open();
    f.schedule
        .sync_public_holidays(&Fake::ok(vec![h("2026-01-01", "舊")]), 2026)
        .unwrap();
    f.schedule
        .sync_public_holidays(&Fake::ok(vec![h("2027-01-01", "明年")]), 2027)
        .unwrap();

    f.schedule
        .sync_public_holidays(&Fake::ok(vec![h("2026-01-02", "新")]), 2026)
        .unwrap();

    assert_eq!(
        public(&f),
        vec![s("2026-01-02", "新"), s("2027-01-01", "明年")]
    );
}

#[test]
fn failed_sync_keeps_existing_public_holidays() {
    let f = open();
    f.schedule
        .sync_public_holidays(&Fake::ok(vec![h("2026-01-01", "開國紀念日")]), 2026)
        .unwrap();

    let err = f
        .schedule
        .sync_public_holidays(&Fake::failing(), 2026)
        .unwrap_err();

    assert!(matches!(err, Error::PublicHolidaySource(_)));
    assert_eq!(public(&f), vec![s("2026-01-01", "開國紀念日")]);
}

#[test]
fn empty_or_wrong_year_result_is_treated_as_failure() {
    let f = open();
    f.schedule
        .sync_public_holidays(&Fake::ok(vec![h("2026-01-01", "開國紀念日")]), 2026)
        .unwrap();

    assert!(
        f.schedule
            .sync_public_holidays(&Fake::ok(vec![]), 2026)
            .is_err()
    );
    assert!(
        f.schedule
            .sync_public_holidays(&Fake::ok(vec![h("2025-01-01", "去年")]), 2026)
            .is_err()
    );
    assert_eq!(public(&f), vec![s("2026-01-01", "開國紀念日")]);
}

#[test]
fn user_day_offs_are_untouched_by_sync() {
    let f = open();
    f.schedule
        .add_day_off(DayOffInput {
            start_date: "2026-01-01".into(),
            end_date: "2026-01-02".into(),
            reason: "請假".into(),
        })
        .unwrap();

    f.schedule
        .sync_public_holidays(&Fake::ok(vec![h("2026-01-01", "開國紀念日")]), 2026)
        .unwrap();
    f.schedule
        .sync_public_holidays(&Fake::ok(vec![h("2026-01-01", "開國紀念日")]), 2026)
        .unwrap();

    let user: Vec<_> = f
        .schedule
        .list_day_offs()
        .unwrap()
        .into_iter()
        .filter(|d| !d.read_only)
        .collect();
    assert_eq!(user.len(), 1);
    assert_eq!(user[0].reason, "請假");
}

#[test]
fn sync_does_not_recompute_existing_works() {
    let f = open();
    let id = f
        .schedule
        .create_work(work("A", "2026-01-05", "2026-01-09"))
        .unwrap();
    f.schedule
        .sync_public_holidays(&Fake::ok(vec![h("2026-01-06", "假")]), 2026)
        .unwrap();
    assert_eq!(f.schedule.get_work(id).unwrap().estimate_hours, 40.0);
}

#[test]
fn public_holidays_cannot_be_updated_or_deleted() {
    let f = open();
    f.schedule
        .sync_public_holidays(&Fake::ok(vec![h("2026-01-01", "開國紀念日")]), 2026)
        .unwrap();
    let id = f.schedule.list_day_offs().unwrap()[0].dayoff_id;

    assert!(matches!(
        f.schedule.delete_day_off(id).unwrap_err(),
        Error::ReadOnlyDayOff(_)
    ));
    assert!(matches!(
        f.schedule
            .update_day_off(
                id,
                DayOffInput {
                    start_date: "2026-01-02".into(),
                    end_date: "2026-01-02".into(),
                    reason: "改".into(),
                }
            )
            .unwrap_err(),
        Error::ReadOnlyDayOff(_)
    ));
    assert_eq!(public(&f), vec![s("2026-01-01", "開國紀念日")]);
}

#[test]
fn fallback_source_uses_backup_only_when_primary_fails() {
    let backup = Fake::ok(vec![h("2026-01-01", "備援")]);
    let primary_ok = Fake::ok(vec![h("2026-01-01", "主要")]);

    let both = FallbackSource::new(vec![&primary_ok, &backup]);
    assert_eq!(both.fetch(2026).unwrap(), vec![h("2026-01-01", "主要")]);
    assert_eq!(backup.calls.get(), 0);

    let primary_down = Fake::failing();
    let both = FallbackSource::new(vec![&primary_down, &backup]);
    assert_eq!(both.fetch(2026).unwrap(), vec![h("2026-01-01", "備援")]);
    assert_eq!(backup.calls.get(), 1);

    let all_down = Fake::failing();
    let both = FallbackSource::new(vec![&primary_down, &all_down]);
    assert!(both.fetch(2026).is_err());
}

#[test]
fn fallback_also_covers_an_empty_primary_result() {
    let f = open();
    let empty = Fake::ok(vec![]);
    let backup = Fake::ok(vec![h("2026-01-01", "備援")]);
    f.schedule
        .sync_public_holidays(&FallbackSource::new(vec![&empty, &backup]), 2026)
        .unwrap();
    assert_eq!(public(&f), vec![s("2026-01-01", "備援")]);
}
