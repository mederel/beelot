//! Seasons of the leaderboards (US-230): the calendar quarters, in UTC. Season `2026-Q4` runs from 1 October 2026 at
//! midnight up to, and excluding, 1 January 2027 at midnight, so every instant is in exactly one season.
//!
//! A match belongs to the season of the instant it ended at, as a whole.

use std::fmt;

use time::{Date, Month, OffsetDateTime, PrimitiveDateTime, Time};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Season {
    year: i32,
    /// 1 to 4.
    quarter: u8,
}

impl Season {
    /// The season that holds this instant.
    pub fn of(at: OffsetDateTime) -> Self {
        let at = at.to_offset(time::UtcOffset::UTC);
        Self {
            year: at.year(),
            quarter: (at.month() as u8 - 1) / 3 + 1,
        }
    }

    /// The season written `2026-Q4`, or nothing for any other text.
    pub fn parse(text: &str) -> Option<Self> {
        let (year, quarter) = text.split_once("-Q")?;
        if year.len() != 4 {
            return None;
        }
        let year: i32 = year.parse().ok()?;
        let quarter: u8 = quarter.parse().ok()?;
        (1..=4).contains(&quarter).then_some(Self { year, quarter })
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn quarter(self) -> u8 {
        self.quarter
    }

    /// The first instant of the season.
    pub fn start(self) -> OffsetDateTime {
        let month = Month::try_from(3 * (self.quarter - 1) + 1).expect("a month of the year");
        let date = Date::from_calendar_date(self.year, month, 1).expect("the first day of a month");
        PrimitiveDateTime::new(date, Time::MIDNIGHT).assume_utc()
    }

    /// The following season.
    pub fn next(self) -> Self {
        if self.quarter == 4 {
            Self {
                year: self.year + 1,
                quarter: 1,
            }
        } else {
            Self {
                quarter: self.quarter + 1,
                ..self
            }
        }
    }

    /// The first instant of the following season: the season holds the instants before it.
    pub fn end(self) -> OffsetDateTime {
        self.next().start()
    }
}

impl fmt::Display for Season {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-Q{}", self.year, self.quarter)
    }
}

#[cfg(test)]
mod tests {
    use time::Duration;
    use time::macros::datetime;

    use super::*;

    fn at(text: &str) -> Season {
        Season::of(
            OffsetDateTime::parse(text, &time::format_description::well_known::Rfc3339).unwrap(),
        )
    }

    #[test]
    fn a_season_holds_its_first_instant_and_not_its_end() {
        let season = Season::parse("2026-Q4").unwrap();
        assert_eq!(season.start(), datetime!(2026-10-01 0:00 UTC));
        assert_eq!(season.end(), datetime!(2027-01-01 0:00 UTC));
        assert_eq!(Season::of(season.start()), season);
        assert_eq!(Season::of(season.end() - Duration::nanoseconds(1)), season);
        assert_eq!(Season::of(season.end()), season.next());
        assert_eq!(season.next().to_string(), "2027-Q1");
    }

    #[test]
    fn every_quarter_starts_on_the_first_of_its_first_month() {
        for (text, month) in [("Q1", "01"), ("Q2", "04"), ("Q3", "07"), ("Q4", "10")] {
            let season = Season::parse(&format!("2026-{text}")).unwrap();
            assert_eq!(season.start().month() as u8, month.parse::<u8>().unwrap());
            assert_eq!(season.start().day(), 1);
            assert_eq!(season.end(), season.next().start());
        }
        assert_eq!(at("2026-03-31T23:59:59.999999Z").to_string(), "2026-Q1");
        assert_eq!(at("2026-04-01T00:00:00Z").to_string(), "2026-Q2");
        assert_eq!(at("2026-06-30T23:59:59Z").to_string(), "2026-Q2");
        assert_eq!(at("2026-07-01T00:00:00Z").to_string(), "2026-Q3");
        assert_eq!(at("2026-09-30T23:59:59Z").to_string(), "2026-Q3");
    }

    #[test]
    fn the_season_is_read_in_utc_whatever_the_offset() {
        // 23:30 on 31 December in Paris is 22:30 UTC the same day; 00:30 on 1 January in Paris is still 2026 in UTC.
        assert_eq!(at("2026-12-31T23:30:00+01:00").to_string(), "2026-Q4");
        assert_eq!(at("2027-01-01T00:30:00+01:00").to_string(), "2026-Q4");
        assert_eq!(at("2027-01-01T00:30:00Z").to_string(), "2027-Q1");
    }

    #[test]
    fn a_match_that_straddles_two_seasons_belongs_to_the_one_it_ends_in() {
        let started = datetime!(2026-12-31 23:50 UTC);
        let ended = datetime!(2027-01-01 0:10 UTC);
        assert_eq!(Season::of(started).to_string(), "2026-Q4");
        assert_eq!(Season::of(ended).to_string(), "2027-Q1");
    }

    #[test]
    fn only_a_written_season_is_parsed() {
        assert_eq!(Season::parse("2026-Q1").unwrap().to_string(), "2026-Q1");
        for text in [
            "", "2026", "2026-Q0", "2026-Q5", "26-Q1", "2026-q1", "2026-Q", "2026-Q1x", "all",
            "current",
        ] {
            assert_eq!(Season::parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn seasons_are_ordered_by_time() {
        assert!(Season::parse("2026-Q4") < Season::parse("2027-Q1"));
        assert!(Season::parse("2026-Q2") < Season::parse("2026-Q3"));
    }
}
