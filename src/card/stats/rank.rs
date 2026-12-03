//! The rank of a user, from `S` (top 1%) down to `C`.
//!
//! The formula is the one of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (MIT): every number is compared with a median, squashed into 0 to 1 with a
//! cumulative distribution, and the weighted mean decides the percentile. The
//! lower the percentile, the better the rank.

/// What the rank depends on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RankInput {
    /// Whether `commits` counts every commit ever (a higher median applies).
    pub all_commits: bool,
    pub commits: u64,
    pub prs: u64,
    pub issues: u64,
    pub reviews: u64,
    pub stars: u64,
    pub followers: u64,
}

/// The rank of a user: a level (`S`, `A+`, ... `C`) and the percentile it
/// comes from (100 is the bottom, 0 the top).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rank {
    pub level: &'static str,
    pub percentile: f64,
}

impl Default for Rank {
    fn default() -> Self {
        Self {
            level: "C",
            percentile: 100.0,
        }
    }
}

const THRESHOLDS: [f64; 9] = [1.0, 12.5, 25.0, 37.5, 50.0, 62.5, 75.0, 87.5, 100.0];
const LEVELS: [&str; 9] = ["S", "A+", "A", "A-", "B+", "B", "B-", "C+", "C"];

fn exponential_cdf(x: f64) -> f64 {
    1.0 - 2.0_f64.powf(-x)
}

fn log_normal_cdf(x: f64) -> f64 {
    // an approximation
    x / (1.0 + x)
}

/// The rank for `input`.
pub fn calculate_rank(input: RankInput) -> Rank {
    let commits_median = if input.all_commits { 1000.0 } else { 250.0 };
    const COMMITS_WEIGHT: f64 = 2.0;
    const PRS_MEDIAN: f64 = 50.0;
    const PRS_WEIGHT: f64 = 3.0;
    const ISSUES_MEDIAN: f64 = 25.0;
    const ISSUES_WEIGHT: f64 = 1.0;
    const REVIEWS_MEDIAN: f64 = 2.0;
    const REVIEWS_WEIGHT: f64 = 1.0;
    const STARS_MEDIAN: f64 = 50.0;
    const STARS_WEIGHT: f64 = 4.0;
    const FOLLOWERS_MEDIAN: f64 = 10.0;
    const FOLLOWERS_WEIGHT: f64 = 1.0;
    const TOTAL_WEIGHT: f64 = COMMITS_WEIGHT
        + PRS_WEIGHT
        + ISSUES_WEIGHT
        + REVIEWS_WEIGHT
        + STARS_WEIGHT
        + FOLLOWERS_WEIGHT;

    let rank = 1.0
        - (COMMITS_WEIGHT * exponential_cdf(input.commits as f64 / commits_median)
            + PRS_WEIGHT * exponential_cdf(input.prs as f64 / PRS_MEDIAN)
            + ISSUES_WEIGHT * exponential_cdf(input.issues as f64 / ISSUES_MEDIAN)
            + REVIEWS_WEIGHT * exponential_cdf(input.reviews as f64 / REVIEWS_MEDIAN)
            + STARS_WEIGHT * log_normal_cdf(input.stars as f64 / STARS_MEDIAN)
            + FOLLOWERS_WEIGHT * log_normal_cdf(input.followers as f64 / FOLLOWERS_MEDIAN))
            / TOTAL_WEIGHT;

    let percentile = rank * 100.0;
    let level = THRESHOLDS
        .iter()
        .position(|threshold| percentile <= *threshold)
        .map_or(LEVELS[LEVELS.len() - 1], |index| LEVELS[index]);
    Rank { level, percentile }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_is_at_the_bottom() {
        let rank = calculate_rank(RankInput::default());
        assert_eq!(rank.level, "C");
        assert!((rank.percentile - 100.0).abs() < 1e-9);
        assert_eq!(rank, Rank::default());
    }

    #[test]
    fn a_lot_of_everything_is_s() {
        let rank = calculate_rank(RankInput {
            all_commits: false,
            commits: 100_000,
            prs: 100_000,
            issues: 100_000,
            reviews: 100_000,
            stars: 10_000_000,
            followers: 10_000_000,
        });
        assert_eq!(rank.level, "S");
        assert!(rank.percentile <= 1.0, "{}", rank.percentile);
    }

    #[test]
    fn the_medians_land_in_the_middle() {
        // Every number at its median: the three cdfs give 0.5, so the
        // percentile is 50 and the level is B+.
        let rank = calculate_rank(RankInput {
            all_commits: false,
            commits: 250,
            prs: 50,
            issues: 25,
            reviews: 2,
            stars: 50,
            followers: 10,
        });
        assert_eq!(rank.level, "B+");
        assert!((rank.percentile - 50.0).abs() < 1e-9, "{}", rank.percentile);
    }

    #[test]
    fn all_commits_use_a_higher_median() {
        let few = RankInput {
            commits: 250,
            ..RankInput::default()
        };
        let all = RankInput {
            all_commits: true,
            ..few
        };
        assert!(calculate_rank(all).percentile > calculate_rank(few).percentile);
    }
}
