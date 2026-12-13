use chrono::NaiveDate;
use work_managment_lib::public_holidays::{
    PublicHoliday, parse_calendar_csv, parse_jsdelivr_json, select_calendar_csv_url,
};

const METADATA: &[u8] = include_bytes!("fixtures/public_holidays/datagov_metadata.json");
const CSV_115_UTF8_BOM: &[u8] = include_bytes!("fixtures/public_holidays/115_utf8_bom.csv");
const CSV_114_BIG5: &[u8] = include_bytes!("fixtures/public_holidays/114_big5.csv");
const JSDELIVR_2026: &[u8] = include_bytes!("fixtures/public_holidays/jsdelivr_2026.json");

fn h(date: &str, name: &str) -> PublicHoliday {
    PublicHoliday {
        date: NaiveDate::parse_from_str(date, "%Y-%m-%d").unwrap(),
        name: name.into(),
    }
}

#[test]
fn parses_utf8_csv_with_bom_keeping_only_named_days_off() {
    let holidays = parse_calendar_csv(CSV_115_UTF8_BOM).unwrap();

    assert_eq!(holidays.len(), 22);
    assert_eq!(holidays[0], h("2026-01-01", "開國紀念日"));
    assert!(holidays.contains(&h("2026-02-20", "補假")));
    assert!(holidays.contains(&h("2026-09-28", "孔子誕辰紀念日/教師節")));
    // 一般週末（放假但沒有備註）不算
    assert!(!holidays.iter().any(|x| x.date.to_string() == "2026-01-03"));
}

#[test]
fn parses_big5_csv() {
    let holidays = parse_calendar_csv(CSV_114_BIG5).unwrap();

    assert_eq!(holidays.len(), 18);
    assert_eq!(holidays[0], h("2025-01-01", "開國紀念日"));
    assert!(holidays.contains(&h("2025-04-04", "兒童節及民族掃墓節")));
    assert!(holidays.contains(&h("2025-10-24", "補假")));
}

#[test]
fn rejects_csv_without_expected_columns() {
    assert!(parse_calendar_csv("a,b\n1,2\n".as_bytes()).is_err());
    assert!(parse_calendar_csv(b"").is_err());
}

#[test]
fn parses_jsdelivr_json() {
    let holidays = parse_jsdelivr_json(JSDELIVR_2026).unwrap();

    assert_eq!(holidays[0], h("2026-01-01", "開國紀念日"));
    assert!(holidays.contains(&h("2026-02-16", "農曆除夕")));
    assert!(!holidays.iter().any(|x| x.date.to_string() == "2026-01-03"));
    // 跟政府資料一致
    assert_eq!(holidays, parse_calendar_csv(CSV_115_UTF8_BOM).unwrap());
}

#[test]
fn rejects_malformed_json() {
    assert!(parse_jsdelivr_json(b"{\"not\":\"a list\"}").is_err());
}

#[test]
fn selects_the_calendar_csv_for_a_year() {
    let url = select_calendar_csv_url(METADATA, 2026).unwrap();
    assert!(
        url.contains("a52331bd-a189-466b-b0f0-cae3062bbf74"),
        "{url}"
    );
}

#[test]
fn selects_the_newest_distribution_when_a_year_was_republished() {
    // 114 年有原始版本和 1141020 更新版
    let url = select_calendar_csv_url(METADATA, 2025).unwrap();
    assert!(
        url.contains("b84cb88a-803c-4621-a843-d637b2775615"),
        "{url}"
    );
}

#[test]
fn never_selects_the_google_calendar_version() {
    for year in 2017..=2027 {
        let url = select_calendar_csv_url(METADATA, year).unwrap();
        assert!(!url.contains("Google"), "{year}: {url}");
    }
    // 113 年非 Google 版
    let url = select_calendar_csv_url(METADATA, 2024).unwrap();
    assert!(
        url.contains("777152e9-fdd1-4a61-876c-2733e7692538"),
        "{url}"
    );
}

#[test]
fn missing_year_is_an_error() {
    assert!(select_calendar_csv_url(METADATA, 2028).is_err());
}
