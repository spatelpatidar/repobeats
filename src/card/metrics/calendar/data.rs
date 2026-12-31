//! The contributions of a user, split into years.

use chrono::{Datelike, NaiveDate};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct MetricsCalendarData {
    pub login: String,
    /// Newest first.
    pub years: Vec<MetricsCalendarYear>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MetricsCalendarYear {
    pub year: i32,
    pub total: u64,
    /// Every day of the year up to today, with its contributions.
    pub days: Vec<(NaiveDate, u32)>,
}

impl MetricsCalendarData {
    /// Splits `days` into the years `first..=last`; a year without days stays.
    pub fn new(login: &str, days: &[(NaiveDate, u32)], first: i32, last: i32) -> Self {
        let years = (first..=last)
            .rev()
            .map(|year| {
                let days: Vec<_> = days
                    .iter()
                    .filter(|(date, _)| date.year() == year)
                    .copied()
                    .collect();
                MetricsCalendarYear {
                    year,
                    total: days.iter().map(|(_, count)| u64::from(*count)).sum(),
                    days,
                }
            })
            .collect();
        Self {
            login: login.to_owned(),
            years,
        }
    }
}
