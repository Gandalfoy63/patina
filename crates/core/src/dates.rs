//! Calendar dates as Unix seconds, shared by every crate that reads dates
//! from stores, feeds and databases.

pub const SECONDS_PER_DAY: i64 = 86_400;

/// Days since 1970-01-01 for a date in the proleptic Gregorian calendar
/// (Howard Hinnant's `days_from_civil`).
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_index + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The UTC date of a Unix second, as (year, month, day): the inverse of
/// `days_from_civil` (Howard Hinnant's `civil_from_days`).
pub fn civil_from_unix(seconds: i64) -> (i64, u32, u32) {
    let days = seconds.div_euclid(SECONDS_PER_DAY) + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    // Both are in range by construction: 1 to 31 and 1 to 12.
    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

/// Unix seconds for a UTC date and time, or `None` when a field is out of
/// range.
pub fn unix_seconds(
    year: i64,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
) -> Option<i64> {
    let is_valid = (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second <= 60;
    is_valid.then(|| {
        days_from_civil(year, month, day) * SECONDS_PER_DAY
            + i64::from(hour) * 3_600
            + i64::from(minute) * 60
            + i64::from(second)
    })
}

/// `2026-12-21T17:42:00Z`, `2026-12-21 17:42:00.123+01:00` and the like.
/// A time zone offset, when present, is applied.
pub fn parse_iso_datetime(text: &str) -> Option<i64> {
    let text = text.trim();
    let date = text.get(..10)?;
    let mut date_parts = date.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: u32 = date_parts.next()?.parse().ok()?;
    let day: u32 = date_parts.next()?.parse().ok()?;
    let rest = text.get(10..).unwrap_or_default();
    let rest = rest.strip_prefix(['T', ' ']).unwrap_or(rest);
    if rest.is_empty() {
        return unix_seconds(year, month, day, 0, 0, 0);
    }
    let time = rest.get(..8)?;
    let mut time_parts = time.split(':');
    let hour: u32 = time_parts.next()?.parse().ok()?;
    let minute: u32 = time_parts.next()?.parse().ok()?;
    let second: u32 = time_parts.next()?.parse().ok()?;
    let seconds = unix_seconds(year, month, day, hour, minute, second)?;
    // Skip fractions, then read the offset.
    let zone = rest[8..]
        .trim_start_matches(|character: char| character == '.' || character.is_ascii_digit());
    let offset = match zone.chars().next() {
        Some(sign @ ('+' | '-')) => {
            let digits: String = zone[1..].chars().filter(char::is_ascii_digit).collect();
            let hours: i64 = digits.get(..2)?.parse().ok()?;
            let minutes: i64 = digits.get(2..4).unwrap_or("0").parse().ok()?;
            let offset = hours * 3_600 + minutes * 60;
            if sign == '+' { offset } else { -offset }
        }
        _ => 0,
    };
    Some(seconds - offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates_round_trip() {
        for (year, month, day) in [(1970, 1, 1), (2000, 2, 29), (2026, 12, 21), (1969, 12, 31)] {
            let seconds = days_from_civil(year, month, day) * SECONDS_PER_DAY + 3600;
            assert_eq!(civil_from_unix(seconds), (year, month, day));
        }
    }

    #[test]
    fn counts_days_and_seconds() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(unix_seconds(2021, 1, 25, 10, 0, 0), Some(1_611_568_800));
        assert_eq!(unix_seconds(2021, 13, 1, 0, 0, 0), None);
    }

    #[test]
    fn reads_iso_datetimes() {
        assert_eq!(
            parse_iso_datetime("2021-01-25T10:00:00Z"),
            Some(1_611_568_800)
        );
        assert_eq!(
            parse_iso_datetime("2021-01-25 11:00:00.123456+01:00"),
            Some(1_611_568_800)
        );
        assert_eq!(
            parse_iso_datetime("2021-01-25T05:00:00-0500"),
            Some(1_611_568_800)
        );
        assert_eq!(parse_iso_datetime("2021-01-25"), Some(1_611_532_800));
        assert_eq!(parse_iso_datetime("yesterday"), None);
    }
}
