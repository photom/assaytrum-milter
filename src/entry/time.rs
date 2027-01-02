//! The time of a store entry.

/// The seconds of a day. UTC as computers count it has no leap seconds.
const DAY: u64 = 86_400;
/// 9999-12-31T23:59:59Z, the last time with a year of four digits.
const LAST: u64 = 253_402_300_799;

/// When the verifier milter wrote a store entry, in UTC and in whole seconds
/// (ORG-002). Its year has four digits, so the line `time:` of the
/// [block](super::Block) always has the same length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryTime(u64);

impl EntryTime {
    /// Takes the seconds since 1970-01-01T00:00:00Z. After the year 9999, it
    /// gives `None`.
    pub fn from_unix_seconds(seconds: u64) -> Option<EntryTime> {
        if seconds > LAST {
            return None;
        }
        Some(EntryTime(seconds))
    }

    /// Reads a time in the form that [`text`](EntryTime::text) gives.
    pub(super) fn read(text: &str) -> Option<EntryTime> {
        let mut parts = text.split(['-', 'T', ':', 'Z']);
        let year = number(parts.next()?, 4)?;
        let month = number(parts.next()?, 2)?;
        let day = number(parts.next()?, 2)?;
        let hour = number(parts.next()?, 2)?;
        let minute = number(parts.next()?, 2)?;
        let second = number(parts.next()?, 2)?;
        let days = days_before(year, month.checked_sub(1)?) + day.checked_sub(1)?;
        let time = EntryTime::from_unix_seconds(days * DAY + hour * 3600 + minute * 60 + second)?;
        // A month 13, a day 31 in a short month or another separator gives a
        // time that has another text.
        if time.text() != text {
            return None;
        }
        Some(time)
    }

    /// Gives the time in the form `2026-12-30T14:20:05Z`.
    pub(super) fn text(self) -> String {
        let (year, month, day) = date(self.0 / DAY);
        let second = self.0 % DAY;
        format!(
            "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
            second / 3600,
            second / 60 % 60,
            second % 60
        )
    }
}

/// Gives the year, the month and the day that are `days` days after
/// 1970-01-01.
fn date(mut days: u64) -> (u64, u64, u64) {
    let mut year = 1970;
    while days >= year_length(year) {
        days -= year_length(year);
        year += 1;
    }
    let mut month = 1;
    for length in month_lengths(year) {
        if days < length {
            break;
        }
        days -= length;
        month += 1;
    }
    (year, month, days + 1)
}

/// Gives the days from 1970-01-01 to the day after the first `months` months
/// of `year`.
fn days_before(year: u64, months: u64) -> u64 {
    let mut days = 0;
    for earlier in 1970..year {
        days += year_length(earlier);
    }
    for (_, length) in (0..months).zip(month_lengths(year)) {
        days += length;
    }
    days
}

/// Reads a number that has `length` digits.
fn number(text: &str, length: usize) -> Option<u64> {
    if text.len() != length {
        return None;
    }
    text.parse().ok()
}

/// The days of a year in the Gregorian calendar.
fn year_length(year: u64) -> u64 {
    if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) {
        366
    } else {
        365
    }
}

/// The days of each month of a year.
fn month_lengths(year: u64) -> [u64; 12] {
    let february = year_length(year) - 337;
    [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
}

#[cfg(test)]
mod tests {
    use super::EntryTime;

    /// The text of the time `seconds` after the start of 1970.
    fn text(seconds: u64) -> Option<String> {
        Some(EntryTime::from_unix_seconds(seconds)?.text())
    }

    #[test]
    fn entry_043_writes_the_time_in_utc() {
        let cases = [
            (1_798_761_600, "2027-01-01T00:00:00Z"),
            (1_835_481_599, "2028-02-29T23:59:59Z"),
        ];
        for (seconds, expected) in cases {
            assert_eq!(text(seconds).as_deref(), Some(expected));
        }
    }

    #[test]
    fn entry_044_has_years_with_four_digits_only() {
        assert_eq!(text(0).as_deref(), Some("1970-01-01T00:00:00Z"));
        assert_eq!(
            text(253_402_300_799).as_deref(),
            Some("9999-12-31T23:59:59Z")
        );
        assert_eq!(text(253_402_300_800), None);
    }
}
