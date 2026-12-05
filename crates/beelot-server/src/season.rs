//! Seasons of the leaderboard (US-230): a season is a calendar quarter in UTC, named `2026-Q4`.
//!
//! A season starts at midnight UTC on the first day of January, April, July or October and ends where the next one starts.
//! A match belongs to the season in which it ended, so a match that straddles two seasons counts for the later one.

use std::fmt;

use time::{Date, Month, OffsetDateTime, Time};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Season {
    year: i32,
    /// 1 to 4.
    quarter: u8,
}

impl Season {
    /// The season in which the instant falls.
    pub fn of(at: OffsetDateTime) -> Season {
        let at = at.to_offset(time::UtcOffset::UTC);
        Season {
            year: at.year(),
            quarter: (u8::from(at.month()) - 1) / 3 + 1,
        }
    }

    /// Reads `2026-Q4`; anything else is `None`.
    pub fn parse(text: &str) -> Option<Season> {
        let (year, quarter) = text.split_once("-Q")?;
        if year.len() != 4 || !year.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let quarter = match quarter {
            "1" => 1,
            "2" => 2,
            "3" => 3,
            "4" => 4,
            _ => return None,
        };
        Some(Season {
            year: year.parse().ok()?,
            quarter,
        })
    }

    /// The first instant of the season.
    pub fn start(self) -> OffsetDateTime {
        let month =
            Month::try_from((self.quarter - 1) * 3 + 1).expect("a quarter starts in a month");
        Date::from_calendar_date(self.year, month, 1)
            .expect("the first day of a month exists")
            .with_time(Time::MIDNIGHT)
            .assume_utc()
    }

    /// The first instant of the next season: the end of this one, which is not part of it.
    pub fn end(self) -> OffsetDateTime {
        self.next().start()
    }

    pub fn next(self) -> Season {
        if self.quarter == 4 {
            Season {
                year: self.year + 1,
                quarter: 1,
            }
        } else {
            Season {
                year: self.year,
                quarter: self.quarter + 1,
            }
        }
    }
}

impl fmt::Display for Season {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-Q{}", self.year, self.quarter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    #[test]
    fn a_season_is_a_calendar_quarter() {
        assert_eq!(
            Season::of(datetime!(2026-12-05 10:00 UTC)).to_string(),
            "2026-Q4"
        );
        assert_eq!(
            Season::of(datetime!(2026-01-01 00:00 UTC)).to_string(),
            "2026-Q1"
        );
        assert_eq!(
            Season::of(datetime!(2026-05-17 12:00 UTC)).to_string(),
            "2026-Q2"
        );
        assert_eq!(
            Season::of(datetime!(2026-09-30 23:59:59 UTC)).to_string(),
            "2026-Q3"
        );
    }

    #[test]
    fn the_boundary_belongs_to_the_later_season() {
        let end = Season::of(datetime!(2026-09-30 12:00 UTC)).end();
        assert_eq!(end, datetime!(2026-10-01 00:00 UTC));
        assert_eq!(Season::of(end).to_string(), "2026-Q4");
        assert_eq!(
            Season::of(end - time::Duration::microseconds(1)).to_string(),
            "2026-Q3"
        );
    }

    #[test]
    fn the_year_turns_with_the_fourth_quarter() {
        let last = Season::of(datetime!(2026-12-31 23:59:59 UTC));
        assert_eq!(last.next().to_string(), "2027-Q1");
        assert_eq!(last.end(), datetime!(2027-01-01 00:00 UTC));
    }

    #[test]
    fn the_instant_is_read_in_utc() {
        // 1 January 2027, 00:30 in Paris, is still the last evening of 2026 in UTC.
        assert_eq!(
            Season::of(datetime!(2027-01-01 00:30 +1)).to_string(),
            "2026-Q4"
        );
    }

    #[test]
    fn a_name_is_read_back_and_a_bad_one_is_refused() {
        let season = Season::of(datetime!(2026-12-05 10:00 UTC));
        assert_eq!(Season::parse(&season.to_string()), Some(season));
        for bad in [
            "", "2026", "2026-Q0", "2026-Q5", "26-Q1", "2026-q1", "2026-Q12", "2026-Q", "x-Q1",
            "2026-Q1 ",
        ] {
            assert_eq!(Season::parse(bad), None, "{bad:?}");
        }
    }
}
