//! 實際連網的檢查，預設不執行：`cargo test --test public_holiday_live -- --ignored`

use work_managment_lib::public_holidays::{DataGovSource, JsDelivrSource, PublicHolidaySource};

#[test]
#[ignore]
fn data_gov_source_downloads_2026() {
    let holidays = DataGovSource.fetch(2026).unwrap();
    assert!(holidays.iter().any(|h| h.name == "開國紀念日"));
}

#[test]
#[ignore]
fn jsdelivr_source_downloads_2026() {
    let holidays = JsDelivrSource.fetch(2026).unwrap();
    assert!(holidays.iter().any(|h| h.name == "開國紀念日"));
}
