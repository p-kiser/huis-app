//! When recurring expenses are due. Pure date logic, easy to test.

use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::{self, Date};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Interval {
    #[default]
    Monthly,
    Yearly,
}

/// Due dates are calendar days in Switzerland, whatever the server's time zone.
pub const TIME_ZONE: &str = "Europe/Zurich";

/// Today in Switzerland.
pub fn today() -> laravel::Result<Date> {
    Ok(laravel::now().in_tz(TIME_ZONE)?.date())
}

/// How far back due expenses are created at most. A new template creates its due
/// expenses right away, so without this limit a typo like 2006 instead of 2026 would
/// create hundreds of them; with it, at most a year's worth (12 monthly ones).
pub fn backfill_limit(today: Date) -> Date {
    today.saturating_sub(1.year())
}

/// Safety net against endless loops (e.g. a start date far in the past): 100 years of months.
const MAX_OCCURRENCES: usize = 1200;

/// The due dates after `after` (exclusive; `None` = from the start) up to `until` (inclusive).
///
/// Occurrences fall on the day of `starts_on`, every month or every year (in the month of
/// `starts_on`). A day the month doesn't have becomes its last day: the 31st is the
/// 30th in April and the 28th or 29th in February, and 29 February the 28th in other years.
pub fn due_dates(
    interval: Interval,
    starts_on: Date,
    ends_on: Option<Date>,
    after: Option<Date>,
    until: Date,
) -> Vec<Date> {
    let day = starts_on.day();
    let (mut year, mut month) = (starts_on.year(), starts_on.month());
    let mut dates = Vec::new();

    for _ in 0..MAX_OCCURRENCES {
        let days_in_month = civil::date(year, month, 1).days_in_month();
        let date = civil::date(year, month, day.min(days_in_month));

        if date > until || ends_on.is_some_and(|end| date > end) {
            break;
        }
        if after.is_none_or(|last| date > last) {
            dates.push(date);
        }

        match interval {
            Interval::Monthly if month == 12 => (year, month) = (year + 1, 1),
            Interval::Monthly => month += 1,
            Interval::Yearly => year += 1,
        }
    }

    dates
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(year: i16, month: i8, day: i8) -> Date {
        civil::date(year, month, day)
    }

    #[test]
    fn monthly_from_the_start_up_to_today() {
        assert_eq!(
            due_dates(Interval::Monthly, d(2026, 10, 1), None, None, d(2026, 12, 5)),
            vec![d(2026, 10, 1), d(2026, 11, 1), d(2026, 12, 1)]
        );
    }

    #[test]
    fn nothing_before_the_start() {
        assert!(due_dates(Interval::Monthly, d(2026, 12, 10), None, None, d(2026, 12, 5)).is_empty());
    }

    #[test]
    fn the_start_day_itself_is_due() {
        assert_eq!(
            due_dates(Interval::Monthly, d(2026, 12, 5), None, None, d(2026, 12, 5)),
            vec![d(2026, 12, 5)]
        );
    }

    #[test]
    fn only_dates_after_the_last_generated_one() {
        assert_eq!(
            due_dates(
                Interval::Monthly,
                d(2026, 10, 1),
                None,
                Some(d(2026, 11, 1)),
                d(2026, 12, 5)
            ),
            vec![d(2026, 12, 1)]
        );
        assert!(
            due_dates(
                Interval::Monthly,
                d(2026, 10, 1),
                None,
                Some(d(2026, 12, 1)),
                d(2026, 12, 5)
            )
            .is_empty()
        );
    }

    #[test]
    fn the_31st_becomes_the_last_day_of_shorter_months() {
        assert_eq!(
            due_dates(Interval::Monthly, d(2027, 1, 31), None, None, d(2027, 5, 31)),
            vec![
                d(2027, 1, 31),
                d(2027, 2, 28),
                d(2027, 3, 31),
                d(2027, 4, 30),
                d(2027, 5, 31)
            ]
        );
        assert_eq!(
            due_dates(Interval::Monthly, d(2028, 1, 30), None, None, d(2028, 2, 29)),
            vec![d(2028, 1, 30), d(2028, 2, 29)]
        );
    }

    #[test]
    fn over_new_year() {
        assert_eq!(
            due_dates(Interval::Monthly, d(2026, 11, 15), None, None, d(2027, 1, 20)),
            vec![d(2026, 11, 15), d(2026, 12, 15), d(2027, 1, 15)]
        );
    }

    #[test]
    fn yearly_on_the_same_day() {
        assert_eq!(
            due_dates(Interval::Yearly, d(2024, 3, 15), None, None, d(2026, 12, 5)),
            vec![d(2024, 3, 15), d(2025, 3, 15), d(2026, 3, 15)]
        );
    }

    #[test]
    fn yearly_29_february() {
        assert_eq!(
            due_dates(Interval::Yearly, d(2024, 2, 29), None, None, d(2028, 3, 1)),
            vec![
                d(2024, 2, 29),
                d(2025, 2, 28),
                d(2026, 2, 28),
                d(2027, 2, 28),
                d(2028, 2, 29)
            ]
        );
    }

    #[test]
    fn stops_at_the_end_date() {
        assert_eq!(
            due_dates(
                Interval::Monthly,
                d(2026, 9, 1),
                Some(d(2026, 10, 31)),
                None,
                d(2026, 12, 5)
            ),
            vec![d(2026, 9, 1), d(2026, 10, 1)]
        );
    }
}
