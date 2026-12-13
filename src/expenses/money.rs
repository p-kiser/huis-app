//! Money as integers in Rappen (1 CHF = 100 Rappen): parsing user input and
//! splitting amounts without losing or inventing a single Rappen.

use laravel::validation::{Field, RuleError, ValidationRule};

/// The largest amount accepted: CHF 1'000'000.00.
pub const MAX_AMOUNT: i64 = 100_000_000;

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum MoneyError {
    #[error("not an amount")]
    Invalid,
    #[error("the amount must be greater than zero")]
    NotPositive,
    #[error("the amount is too large")]
    TooLarge,
    #[error("an amount needs at least one participant")]
    NoParticipants,
}

/// Thousands separators people use: `1'234`, `1’234` (typographic), `1 234`.
const THOUSANDS: [char; 5] = ['\'', '’', ' ', '\u{a0}', '\u{202f}'];

/// Parses an amount as people type it: `12`, `12.5`, `12.50`, `12,50`, `1'234.50`, `.50`.
/// Thousands separators are only accepted between groups of three digits, so a slip
/// like `12 50` (meant: 12.50) is rejected instead of becoming CHF 1'250.
pub fn parse_chf(input: &str) -> Result<i64, MoneyError> {
    let normalized: String = input.trim().chars().map(|c| if c == ',' { '.' } else { c }).collect();

    let (francs, rappen) = match normalized.split_once('.') {
        Some((francs, rappen)) => (francs, rappen),
        None => (normalized.as_str(), ""),
    };

    // `1'234'567`: a first group of 1–3 digits, then groups of exactly three.
    let groups: Vec<&str> = francs.split(THOUSANDS).collect();
    if groups.len() > 1 && (!(1..=3).contains(&groups[0].len()) || groups[1..].iter().any(|group| group.len() != 3)) {
        return Err(MoneyError::Invalid);
    }
    let francs = groups.concat();
    let francs = francs.as_str();

    let digits = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    if (francs.is_empty() && rappen.is_empty()) || !digits(francs) || !digits(rappen) || rappen.len() > 2 {
        return Err(MoneyError::Invalid);
    }
    // More than 9 digits can't be valid anyway, and keeps the parse below from overflowing.
    if francs.trim_start_matches('0').len() > 9 {
        return Err(MoneyError::TooLarge);
    }

    let francs: i64 = if francs.is_empty() {
        0
    } else {
        francs.parse().map_err(|_| MoneyError::Invalid)?
    };
    let rappen: i64 = format!("{rappen:0<2}").parse().map_err(|_| MoneyError::Invalid)?;
    let amount = francs * 100 + rappen;

    match amount {
        0 => Err(MoneyError::NotPositive),
        a if a > MAX_AMOUNT => Err(MoneyError::TooLarge),
        a => Ok(a),
    }
}

/// Splits `total` equally between `participants` (user ids). The remainder of the
/// division (at most n−1 Rappen) goes one Rappen each to the payer first, then to
/// the others by ascending id, so the parts always add up exactly to `total` and
/// the same input always gives the same result. Returns `(user_id, part)` by id.
pub fn split_equally(total: i64, participants: &[i64], payer: i64) -> Result<Vec<(i64, i64)>, MoneyError> {
    let mut ids = participants.to_vec();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Err(MoneyError::NoParticipants);
    }

    let count = ids.len() as i64;
    let base = total / count;
    let remainder = (total % count) as usize;

    // Who gets the extra Rappen: the payer (if participating), then the rest by id.
    let mut order: Vec<i64> = ids.iter().copied().filter(|&id| id == payer).collect();
    order.extend(ids.iter().copied().filter(|&id| id != payer));
    let extra = &order[..remainder];

    Ok(ids
        .into_iter()
        .map(|id| (id, base + i64::from(extra.contains(&id))))
        .collect())
}

/// An amount as people type it (`12,50`, `1'234.50`); see `parse_chf`.
pub struct Amount;

impl ValidationRule for Amount {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()).map(parse_chf) {
            Some(Ok(_)) => Ok(()),
            _ => Err(field.reject("errors.expense.amount")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_what_people_type() {
        assert_eq!(parse_chf("12"), Ok(1200));
        assert_eq!(parse_chf("12.5"), Ok(1250));
        assert_eq!(parse_chf("12.50"), Ok(1250));
        assert_eq!(parse_chf("12,50"), Ok(1250));
        assert_eq!(parse_chf(" 1'234.50 "), Ok(123_450));
        assert_eq!(parse_chf("1’234.05"), Ok(123_405));
        assert_eq!(parse_chf("1 234"), Ok(123_400));
        assert_eq!(parse_chf("999'999.95"), Ok(99_999_995));
        assert_eq!(parse_chf(".50"), Ok(50));
        assert_eq!(parse_chf("12."), Ok(1200));
        assert_eq!(parse_chf("0.01"), Ok(1));
    }

    #[test]
    fn rejects_what_isnt_an_amount() {
        for input in [
            "", " ", ".", "abc", "12.345", "-5", "+5", "1.2.3", "12,5,0", "1e3", "CHF 12",
        ] {
            assert_eq!(parse_chf(input), Err(MoneyError::Invalid), "{input:?}");
        }
        assert_eq!(parse_chf("0"), Err(MoneyError::NotPositive));
        assert_eq!(parse_chf("0.00"), Err(MoneyError::NotPositive));
        assert_eq!(parse_chf("1000000.01"), Err(MoneyError::TooLarge));
        assert_eq!(parse_chf("99999999999999999999"), Err(MoneyError::TooLarge));
        assert_eq!(parse_chf("1000000"), Ok(MAX_AMOUNT));
    }

    #[test]
    fn thousands_separators_only_between_groups_of_three() {
        // A space instead of the decimal point must not make it a hundred times more.
        for input in ["12 50", "1'23", "12'34.50", "'123", "1234'567", "1 234.5 0", "1.234'5"] {
            assert_eq!(parse_chf(input), Err(MoneyError::Invalid), "{input:?}");
        }
    }

    #[test]
    fn splits_evenly_when_possible() {
        assert_eq!(split_equally(1000, &[1, 2], 1), Ok(vec![(1, 500), (2, 500)]));
    }

    #[test]
    fn the_payer_gets_the_extra_rappen_first() {
        assert_eq!(split_equally(1001, &[1, 2], 2), Ok(vec![(1, 500), (2, 501)]));
        assert_eq!(split_equally(1001, &[1, 2], 1), Ok(vec![(1, 501), (2, 500)]));
        // Payer not participating: the extra Rappen go by ascending id.
        assert_eq!(
            split_equally(1001, &[1, 2, 3], 9),
            Ok(vec![(1, 334), (2, 334), (3, 333)])
        );
    }

    #[test]
    fn parts_always_add_up_to_the_total() {
        for total in [1, 2, 3, 7, 100, 1001, 9_999, 123_457] {
            for participants in [&[1][..], &[1, 2], &[1, 2, 3], &[3, 1, 2, 7]] {
                let parts = split_equally(total, participants, 2).unwrap();
                assert_eq!(parts.iter().map(|(_, part)| part).sum::<i64>(), total);
                let (min, max) = parts
                    .iter()
                    .fold((i64::MAX, 0), |(lo, hi), (_, p)| (lo.min(*p), hi.max(*p)));
                assert!(max - min <= 1, "parts differ by more than 1 Rappen");
            }
        }
    }

    #[test]
    fn one_rappen_between_two() {
        assert_eq!(split_equally(1, &[1, 2], 2), Ok(vec![(1, 0), (2, 1)]));
    }

    #[test]
    fn a_single_participant_owes_everything() {
        assert_eq!(split_equally(4990, &[2], 1), Ok(vec![(2, 4990)]));
    }

    #[test]
    fn duplicates_count_once_and_empty_is_an_error() {
        assert_eq!(split_equally(100, &[1, 1, 2], 1), Ok(vec![(1, 50), (2, 50)]));
        assert_eq!(split_equally(100, &[], 1), Err(MoneyError::NoParticipants));
    }
}
