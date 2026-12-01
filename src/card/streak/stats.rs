//! Streak numbers from a list of daily contribution counts.
//!
//! Pure code, no network. It follows the rules of github-readme-streak-stats:
//! a streak is a run of days with at least one contribution (or, in weekly
//! mode, a run of weeks). Today may still be empty without ending the current
//! streak, because the day is not over. Days listed in `exclude_days` do not
//! break a running streak.

use chrono::{Datelike, Days, NaiveDate, Weekday};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StreakMode {
    /// One day with a contribution extends the streak.
    #[default]
    Daily,
    /// One week (Sunday to Saturday) with a contribution extends the streak.
    Weekly,
}

/// A run of days (or weeks) and where it starts and ends. In weekly mode the
/// dates are the Sundays that start the first and the last week.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Streak {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub length: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreakStats {
    pub mode: StreakMode,
    pub total_contributions: u64,
    /// The first day with a contribution, or the first day listed when there is none.
    pub first_contribution: NaiveDate,
    pub longest: Streak,
    pub current: Streak,
    /// Days that do not break a streak (daily mode only).
    pub excluded_days: Vec<Weekday>,
}

/// The Sunday on or before `date`.
fn previous_sunday(date: NaiveDate) -> NaiveDate {
    date - Days::new(u64::from(date.weekday().num_days_from_sunday()))
}

/// Days up to `today`, plus tomorrow when it already has a contribution (a
/// timezone ahead of UTC can see tomorrow's date). `days` is in any order.
pub fn counted_days(days: &[(NaiveDate, u32)], today: NaiveDate) -> Vec<(NaiveDate, u32)> {
    let tomorrow = today + Days::new(1);
    let mut kept: Vec<(NaiveDate, u32)> = days
        .iter()
        .copied()
        .filter(|(date, count)| *date <= today || (*date == tomorrow && *count > 0))
        .collect();
    kept.sort_by_key(|(date, _)| *date);
    kept.dedup_by_key(|(date, _)| *date);
    kept
}

impl StreakStats {
    /// `None` when `days` is empty. `today` is the date the card is drawn for.
    pub fn compute(
        days: &[(NaiveDate, u32)],
        today: NaiveDate,
        mode: StreakMode,
        excluded_days: &[Weekday],
    ) -> Option<Self> {
        let days = counted_days(days, today);
        match mode {
            StreakMode::Daily => Self::daily(&days, excluded_days),
            StreakMode::Weekly => Self::weekly(&days),
        }
    }

    fn daily(days: &[(NaiveDate, u32)], excluded_days: &[Weekday]) -> Option<Self> {
        let (first, _) = *days.first()?;
        let (today, _) = *days.last()?;
        let empty = Streak {
            start: first,
            end: first,
            length: 0,
        };
        let mut stats = Self {
            mode: StreakMode::Daily,
            total_contributions: 0,
            first_contribution: first,
            longest: empty,
            current: empty,
            excluded_days: excluded_days.to_vec(),
        };
        let mut seen_contribution = false;
        for &(date, count) in days {
            stats.total_contributions += u64::from(count);
            let excluded = excluded_days.contains(&date.weekday());
            if count > 0 || (stats.current.length > 0 && excluded) {
                stats.current.length += 1;
                stats.current.end = date;
                if stats.current.length == 1 {
                    stats.current.start = date;
                }
                if !seen_contribution && count > 0 {
                    stats.first_contribution = date;
                    seen_contribution = true;
                }
                if stats.current.length > stats.longest.length {
                    stats.longest = stats.current;
                }
            } else if date != today {
                stats.current = Streak {
                    start: today,
                    end: today,
                    length: 0,
                };
            }
        }
        Some(stats)
    }

    fn weekly(days: &[(NaiveDate, u32)]) -> Option<Self> {
        let (first, _) = *days.first()?;
        let (last, _) = *days.last()?;
        let this_week = previous_sunday(last);
        let first_week = previous_sunday(first);
        // Contributions per week, oldest first. Weeks with none are kept.
        let mut weeks: Vec<(NaiveDate, u64)> = Vec::new();
        let mut first_contribution = None;
        for &(date, count) in days {
            let week = previous_sunday(date);
            if weeks.last().map(|(w, _)| *w) != Some(week) {
                weeks.push((week, 0));
            }
            if count > 0 {
                weeks.last_mut().expect("a week was just pushed").1 += u64::from(count);
                first_contribution.get_or_insert(date);
            }
        }
        let empty = Streak {
            start: first_week,
            end: first_week,
            length: 0,
        };
        let mut stats = Self {
            mode: StreakMode::Weekly,
            total_contributions: 0,
            first_contribution: first_contribution.unwrap_or(first),
            longest: empty,
            current: empty,
            excluded_days: Vec::new(),
        };
        for (week, count) in weeks {
            stats.total_contributions += count;
            if count > 0 {
                stats.current.length += 1;
                stats.current.end = week;
                if stats.current.length == 1 {
                    stats.current.start = week;
                }
                if stats.current.length > stats.longest.length {
                    stats.longest = stats.current;
                }
            } else if week != this_week {
                stats.current = Streak {
                    start: this_week,
                    end: this_week,
                    length: 0,
                };
            }
        }
        Some(stats)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(text: &str) -> NaiveDate {
        NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
    }

    /// Days from `start`, one per entry of `counts`.
    fn run(start: &str, counts: &[u32]) -> Vec<(NaiveDate, u32)> {
        (0..counts.len())
            .map(|i| (d(start) + Days::new(i as u64), counts[i]))
            .collect()
    }

    fn daily(days: &[(NaiveDate, u32)], today: &str) -> StreakStats {
        StreakStats::compute(days, d(today), StreakMode::Daily, &[]).unwrap()
    }

    #[test]
    fn no_days_is_no_stats() {
        assert!(StreakStats::compute(&[], d("2026-01-01"), StreakMode::Daily, &[]).is_none());
        assert!(StreakStats::compute(&[], d("2026-01-01"), StreakMode::Weekly, &[]).is_none());
    }

    #[test]
    fn totals_and_the_two_streaks() {
        // 2026-03-01 is a Sunday. Streak of 3, a gap, a streak of 2 that runs to today.
        let days = run("2026-03-01", &[2, 1, 4, 0, 5, 1]);
        let stats = daily(&days, "2026-03-06");
        assert_eq!(stats.total_contributions, 13);
        assert_eq!(stats.first_contribution, d("2026-03-01"));
        assert_eq!(
            stats.longest,
            Streak {
                start: d("2026-03-01"),
                end: d("2026-03-03"),
                length: 3
            }
        );
        assert_eq!(
            stats.current,
            Streak {
                start: d("2026-03-05"),
                end: d("2026-03-06"),
                length: 2
            }
        );
    }

    #[test]
    fn an_empty_today_keeps_the_streak_but_an_empty_past_day_ends_it() {
        let days = run("2026-03-01", &[1, 1, 1, 0]);
        let kept = daily(&days, "2026-03-04");
        assert_eq!(kept.current.length, 3);
        assert_eq!(kept.current.end, d("2026-03-03"));

        let days = run("2026-03-01", &[1, 1, 0, 0]);
        let ended = daily(&days, "2026-03-04");
        assert_eq!(ended.current.length, 0);
        assert_eq!(ended.current.start, d("2026-03-04"));
        assert_eq!(ended.longest.length, 2);
    }

    #[test]
    fn a_user_with_no_contributions_has_empty_streaks() {
        let stats = daily(&run("2026-03-01", &[0, 0, 0]), "2026-03-03");
        assert_eq!(stats.total_contributions, 0);
        assert_eq!(stats.longest.length, 0);
        assert_eq!(stats.current.length, 0);
        assert_eq!(stats.first_contribution, d("2026-03-01"));
    }

    #[test]
    fn days_after_today_are_ignored_except_tomorrow_with_a_contribution() {
        let days = run("2026-03-01", &[1, 1, 1, 7, 9]);
        let stats = daily(&days, "2026-03-03");
        // Tomorrow (03-04) counts because it has a contribution. 03-05 does not.
        assert_eq!(stats.total_contributions, 10);
        assert_eq!(stats.current.length, 4);
        let empty_tomorrow = run("2026-03-01", &[1, 1, 1, 0]);
        assert_eq!(daily(&empty_tomorrow, "2026-03-03").current.length, 3);
    }

    #[test]
    fn excluded_days_do_not_break_a_running_streak() {
        // Sun 03-01 .. Sat 03-07: contributions Mon-Tue, nothing Wed, then Thu-Fri.
        let days = run("2026-03-01", &[0, 1, 1, 0, 1, 1, 0]);
        let plain = daily(&days, "2026-03-07");
        assert_eq!(plain.longest.length, 2);
        let skipping = StreakStats::compute(
            &days,
            d("2026-03-07"),
            StreakMode::Daily,
            &[Weekday::Wed, Weekday::Sat],
        )
        .unwrap();
        // Mon, Tue, Wed (skipped), Thu, Fri, Sat (skipped) = 6 days.
        assert_eq!(skipping.longest.length, 6);
        assert_eq!(skipping.longest.start, d("2026-03-02"));
        assert_eq!(skipping.longest.end, d("2026-03-07"));
        assert_eq!(skipping.excluded_days.len(), 2);
        // A skipped day cannot start a streak.
        let leading = StreakStats::compute(
            &run("2026-03-01", &[0, 0, 1]),
            d("2026-03-03"),
            StreakMode::Daily,
            &[Weekday::Sun],
        )
        .unwrap();
        assert_eq!(leading.longest.start, d("2026-03-03"));
    }

    #[test]
    fn weekly_mode_counts_weeks_with_any_contribution() {
        // Weeks start on Sunday. Week 1 (03-01): yes. Week 2 (03-08): none.
        // Week 3 (03-15): yes. Week 4 (03-22): yes, today is Tuesday 03-24.
        let mut days = run("2026-03-01", &[0; 24]);
        for date in ["2026-03-04", "2026-03-18", "2026-03-23"] {
            days.iter_mut().find(|(day, _)| *day == d(date)).unwrap().1 = 3;
        }
        let stats = StreakStats::compute(&days, d("2026-03-24"), StreakMode::Weekly, &[]).unwrap();
        assert_eq!(stats.mode, StreakMode::Weekly);
        assert_eq!(stats.total_contributions, 9);
        assert_eq!(stats.first_contribution, d("2026-03-04"));
        assert_eq!(
            stats.current,
            Streak {
                start: d("2026-03-15"),
                end: d("2026-03-22"),
                length: 2
            }
        );
        assert_eq!(stats.longest.length, 2);
    }

    #[test]
    fn an_empty_current_week_keeps_the_weekly_streak() {
        let mut days = run("2026-03-01", &[0; 10]);
        days[1].1 = 1; // Mon 03-02, first week
        let stats = StreakStats::compute(&days, d("2026-03-10"), StreakMode::Weekly, &[]).unwrap();
        // The week of 03-08 is this week and still empty, so the streak holds.
        assert_eq!(stats.current.length, 1);
        assert_eq!(stats.current.start, d("2026-03-01"));
    }

    #[test]
    fn unsorted_input_with_repeats_gives_the_same_numbers() {
        let mut days = run("2026-03-01", &[1, 2, 3]);
        days.reverse();
        days.push((d("2026-03-02"), 2));
        let stats = daily(&days, "2026-03-03");
        assert_eq!(stats.total_contributions, 6);
        assert_eq!(stats.current.length, 3);
    }
}
