//! The age rule behind the neutral age gate (FR-21, 02 §11.1). 🎓 `learn` exercise 1.
//!
//! Today's date is a parameter, so these functions stay pure and easy to test.

const ADULT_AGE: i32 = 18;
const OLDEST_PLAUSIBLE_AGE: i32 = 120;

/// Whether someone born in this month is certainly 18 or older today.
///
/// The day of birth is unknown, so a person whose 18th birthday falls in the current month
/// counts as not yet 18.
pub fn is_adult(birth_month: u8, birth_year: i32, today_month: u8, today_year: i32) -> bool {
    let years = today_year - birth_year;
    years > ADULT_AGE || (years == ADULT_AGE && today_month > birth_month)
}

/// Whether this can be the birth month of a living visitor: a real month, not in the future,
/// and at most 120 calendar years ago.
pub fn is_plausible(birth_month: u8, birth_year: i32, today_month: u8, today_year: i32) -> bool {
    let oldest_year = today_year - OLDEST_PLAUSIBLE_AGE;
    (1..=12).contains(&birth_month)
        && birth_year >= oldest_year
        && (birth_year, birth_month) <= (today_year, today_month)
}

#[cfg(test)]
mod tests {
    use super::*;

    const YEAR: i32 = 2026;
    const JUNE: u8 = 6;

    fn adult(birth_month: u8, birth_year: i32) -> bool {
        is_adult(birth_month, birth_year, JUNE, YEAR)
    }

    fn plausible(birth_month: u8, birth_year: i32) -> bool {
        is_plausible(birth_month, birth_year, JUNE, YEAR)
    }

    #[test]
    fn seventeen_years_and_eleven_months_is_not_adult() {
        assert!(!adult(7, 2008));
    }

    #[test]
    fn the_current_birth_month_is_not_yet_adult() {
        assert!(!adult(JUNE, 2008));
    }

    #[test]
    fn eighteen_years_and_one_month_is_adult() {
        assert!(adult(5, 2008));
    }

    #[test]
    fn the_month_does_not_matter_in_other_years() {
        assert!(adult(12, 2007) && adult(1, 2007));
        assert!(!adult(1, 2009) && !adult(12, 2009));
    }

    #[test]
    fn january_and_december_edges() {
        assert!(!is_adult(12, 2008, 1, YEAR));
        assert!(is_adult(12, 2007, 1, YEAR));
        assert!(is_adult(11, 2008, 12, YEAR));
        assert!(!is_adult(12, 2008, 12, YEAR));
    }

    #[test]
    fn year_bounds() {
        assert!(plausible(1, YEAR - 120));
        assert!(!plausible(12, YEAR - 121));
        assert!(!plausible(1, YEAR + 1));
    }

    #[test]
    fn future_months_are_implausible() {
        assert!(plausible(JUNE, YEAR));
        assert!(!plausible(JUNE + 1, YEAR));
    }

    #[test]
    fn months_must_exist() {
        assert!(!plausible(0, 2000));
        assert!(!plausible(13, 2000));
    }
}
