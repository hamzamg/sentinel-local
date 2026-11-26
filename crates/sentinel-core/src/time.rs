use chrono::{DateTime, Local, NaiveDate, SecondsFormat, TimeZone, Utc};

pub fn now_utc() -> DateTime<Utc> {
    Utc::now()
}

pub fn to_db_time(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn parse_db_time(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|parsed| parsed.with_timezone(&Utc))
}

/// Start and end (exclusive) of a local calendar day, returned in UTC.
pub fn local_day_bounds_utc(date: NaiveDate) -> (DateTime<Utc>, DateTime<Utc>) {
    let start_local = Local
        .from_local_datetime(&date.and_hms_opt(0, 0, 0).unwrap_or_default())
        .earliest()
        .unwrap_or_else(|| {
            Utc.from_utc_datetime(&date.and_hms_opt(0, 0, 0).unwrap_or_default())
                .with_timezone(&Local)
        });
    let next_date = date.succ_opt().unwrap_or(date);
    let end_local = Local
        .from_local_datetime(&next_date.and_hms_opt(0, 0, 0).unwrap_or_default())
        .earliest()
        .unwrap_or_else(|| {
            Utc.from_utc_datetime(&next_date.and_hms_opt(0, 0, 0).unwrap_or_default())
                .with_timezone(&Local)
        });
    (
        start_local.with_timezone(&Utc),
        end_local.with_timezone(&Utc),
    )
}

pub fn local_week_bounds_utc(date: NaiveDate) -> (DateTime<Utc>, DateTime<Utc>) {
    use chrono::Datelike;
    let weekday = date.weekday().num_days_from_monday() as i64;
    let monday = date - chrono::Duration::days(weekday);
    let start = local_day_bounds_utc(monday).0;
    let end = local_day_bounds_utc(monday + chrono::Duration::days(7)).0;
    (start, end)
}

pub fn iso_week_label(date: NaiveDate) -> String {
    use chrono::Datelike;
    let iso = date.iso_week();
    format!("{}-W{:02}", iso.year(), iso.week())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db_time_round_trips() {
        let now = Utc::now();
        let encoded = to_db_time(now);
        let decoded = parse_db_time(&encoded).expect("valid");
        assert_eq!(now.timestamp_millis(), decoded.timestamp_millis());
    }

    #[test]
    fn week_label_is_iso() {
        let date = NaiveDate::from_ymd_opt(2026, 11, 24).expect("valid date");
        assert_eq!(iso_week_label(date), "2026-W48");
    }
}
