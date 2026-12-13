//! A calendar month as the expenses page shows it: `?month=2026-12`.

use std::fmt;

use laravel::time::civil::{self, Date};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month {
    year: i16,
    month: i8,
}

impl Month {
    /// The month a day falls in.
    pub fn of(day: Date) -> Self {
        Self {
            year: day.year(),
            month: day.month(),
        }
    }

    /// Parses `YYYY-MM`; anything else is `None`.
    pub fn parse(value: &str) -> Option<Self> {
        let (year, month) = value.split_once('-')?;
        if year.len() != 4 || month.len() != 2 {
            return None;
        }
        let (year, month) = (year.parse::<i16>().ok()?, month.parse::<i8>().ok()?);

        ((1..=9999).contains(&year) && (1..=12).contains(&month)).then_some(Self { year, month })
    }

    pub fn first_day(self) -> Date {
        civil::date(self.year, self.month, 1)
    }

    pub fn last_day(self) -> Date {
        self.first_day().last_of_month()
    }

    pub fn previous(self) -> Self {
        match self.month {
            1 => Self {
                year: self.year - 1,
                month: 12,
            },
            month => Self {
                year: self.year,
                month: month - 1,
            },
        }
    }

    pub fn next(self) -> Self {
        match self.month {
            12 => Self {
                year: self.year + 1,
                month: 1,
            },
            month => Self {
                year: self.year,
                month: month + 1,
            },
        }
    }
}

/// `2026-12`, the format of the URL and the props.
impl fmt::Display for Month {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}", self.year, self.month)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints_year_and_month() {
        let month = Month::parse("2026-03").unwrap();
        assert_eq!(month.to_string(), "2026-03");
        assert_eq!(month.first_day(), civil::date(2026, 3, 1));
        assert_eq!(month.last_day(), civil::date(2026, 3, 31));
    }

    #[test]
    fn rejects_anything_else() {
        for value in [
            "",
            "2026",
            "2026-13",
            "2026-00",
            "2026-3",
            "26-03",
            "2026-03-01",
            "abcd-ef",
            "-2026-03",
        ] {
            assert_eq!(Month::parse(value), None, "{value:?}");
        }
    }

    #[test]
    fn steps_over_new_year() {
        let december = Month::parse("2026-12").unwrap();
        assert_eq!(december.next().to_string(), "2027-01");
        assert_eq!(december.next().previous(), december);
        assert_eq!(Month::parse("2026-01").unwrap().previous().to_string(), "2025-12");
    }

    #[test]
    fn february_in_leap_years() {
        assert_eq!(Month::parse("2028-02").unwrap().last_day(), civil::date(2028, 2, 29));
        assert_eq!(Month::parse("2027-02").unwrap().last_day(), civil::date(2027, 2, 28));
    }

    #[test]
    fn the_month_of_a_day() {
        assert_eq!(Month::of(civil::date(2026, 12, 6)).to_string(), "2026-12");
    }
}
