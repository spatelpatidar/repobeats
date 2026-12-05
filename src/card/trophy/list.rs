//! The ranks, the trophies and which of them a card shows.

use super::{data::TrophyStats, options::TrophyOptions};

/// A rank, best first: the order the trophies are sorted in.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum TrophyRank {
    Secret,
    Sss,
    Ss,
    S,
    Aaa,
    Aa,
    A,
    B,
    C,
    Unknown,
}

impl TrophyRank {
    /// The name used by the `rank` option.
    pub fn name(self) -> &'static str {
        match self {
            Self::Secret => "SECRET",
            Self::Sss => "SSS",
            Self::Ss => "SS",
            Self::S => "S",
            Self::Aaa => "AAA",
            Self::Aa => "AA",
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::Unknown => "?",
        }
    }

    fn is_s(self) -> bool {
        matches!(self, Self::Sss | Self::Ss | Self::S)
    }
}

/// The score a rank needs and the words under the cup, best rank first.
type Step = (TrophyRank, &'static str, u64);

/// The eight steps from `SSS` down to `C`.
const fn ladder(names: [&'static str; 8], scores: [u64; 8]) -> [Step; 8] {
    use TrophyRank::{A, Aa, Aaa, B, C, S, Ss, Sss};
    [
        (Sss, names[0], scores[0]),
        (Ss, names[1], scores[1]),
        (S, names[2], scores[2]),
        (Aaa, names[3], scores[3]),
        (Aa, names[4], scores[4]),
        (A, names[5], scores[5]),
        (B, names[6], scores[6]),
        (C, names[7], scores[7]),
    ]
}

const STARS: [Step; 8] = ladder(
    [
        "Super Stargazer",
        "High Stargazer",
        "Stargazer",
        "Super Star",
        "High Star",
        "You are a Star",
        "Middle Star",
        "First Star",
    ],
    [2000, 700, 200, 100, 50, 30, 10, 1],
);
const COMMITS: [Step; 8] = ladder(
    [
        "God Committer",
        "Deep Committer",
        "Super Committer",
        "Ultra Committer",
        "Hyper Committer",
        "High Committer",
        "Middle Committer",
        "First Commit",
    ],
    [4000, 2000, 1000, 500, 200, 100, 10, 1],
);
const FOLLOWERS: [Step; 8] = ladder(
    [
        "Super Celebrity",
        "Ultra Celebrity",
        "Hyper Celebrity",
        "Famous User",
        "Active User",
        "Dynamic User",
        "Many Friends",
        "First Friend",
    ],
    [1000, 400, 200, 100, 50, 20, 10, 1],
);
const ISSUES: [Step; 8] = ladder(
    [
        "God Issuer",
        "Deep Issuer",
        "Super Issuer",
        "Ultra Issuer",
        "Hyper Issuer",
        "High Issuer",
        "Middle Issuer",
        "First Issue",
    ],
    [1000, 500, 200, 100, 50, 20, 10, 1],
);
const PULL_REQUESTS: [Step; 8] = ladder(
    [
        "God Puller",
        "Deep Puller",
        "Super Puller",
        "Ultra Puller",
        "Hyper Puller",
        "High Puller",
        "Middle Puller",
        "First Pull",
    ],
    [1000, 500, 200, 100, 50, 20, 10, 1],
);
const REPOSITORIES: [Step; 8] = ladder(
    [
        "God Repo Creator",
        "Deep Repo Creator",
        "Super Repo Creator",
        "Ultra Repo Creator",
        "Hyper Repo Creator",
        "High Repo Creator",
        "Middle Repo Creator",
        "First Repository",
    ],
    [50, 45, 40, 35, 30, 20, 10, 1],
);
const REVIEWS: [Step; 8] = ladder(
    [
        "God Reviewer",
        "Deep Reviewer",
        "Super Reviewer",
        "Ultra Reviewer",
        "Hyper Reviewer",
        "Active Reviewer",
        "Intermediate Reviewer",
        "New Reviewer",
    ],
    [70, 57, 45, 30, 20, 8, 3, 1],
);
/// Scores in steps of 100 days.
const EXPERIENCE: [Step; 8] = ladder(
    [
        "Seasoned Veteran",
        "Grandmaster",
        "Master Dev",
        "Expert Dev",
        "Experienced Dev",
        "Intermediate Dev",
        "Junior Dev",
        "Newbie",
    ],
    [70, 55, 40, 28, 18, 11, 6, 2],
);

const ALL_SUPER_RANK: [Step; 1] = [(TrophyRank::Secret, "S Rank Hacker", 1)];
const MULTI_LANGUAGE: [Step; 1] = [(TrophyRank::Secret, "Rainbow Lang User", 10)];
const LONG_TIME_USER: [Step; 1] = [(TrophyRank::Secret, "Village Elder", 10)];
const ANCIENT_USER: [Step; 1] = [(TrophyRank::Secret, "Ancient User", 1)];
const OG_USER: [Step; 1] = [(TrophyRank::Secret, "OG User", 1)];
const JOINED_2020: [Step; 1] = [(TrophyRank::Secret, "Everything started...", 1)];
const ORGANIZATIONS: [Step; 1] = [(TrophyRank::Secret, "Jack of all Trades", 3)];

/// One trophy as it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct Trophy {
    pub title: &'static str,
    /// The names the `title` option selects this trophy by.
    pub aliases: &'static [&'static str],
    pub rank: TrophyRank,
    /// The words under the cup.
    pub message: &'static str,
    /// The line under the message: the score, or a fixed text.
    pub detail: String,
    /// How far the score is towards the next rank, from 0 to 1.
    pub progress: f64,
    /// A secret trophy is shown only once it is earned.
    pub secret: bool,
}

impl Trophy {
    fn new(
        title: &'static str,
        aliases: &'static [&'static str],
        score: u64,
        steps: &[Step],
    ) -> Self {
        let reached = steps.iter().position(|(_, _, needed)| score >= *needed);
        let (rank, message, progress) = match reached {
            None => (TrophyRank::Unknown, "Unknown", 0.0),
            Some(index) => {
                let (rank, message, needed) = steps[index];
                // The best step of a ladder has no next one.
                let progress = match index.checked_sub(1) {
                    None => 1.0,
                    Some(next) => (score - needed) as f64 / (steps[next].2 - needed) as f64,
                };
                (rank, message, progress)
            }
        };
        Self {
            title,
            aliases,
            rank,
            message,
            detail: abridge_score(score),
            progress,
            secret: false,
        }
    }

    fn secret(mut self) -> Self {
        self.secret = true;
        self
    }

    fn detail(mut self, text: &str) -> Self {
        self.detail = text.to_owned();
        self
    }
}

/// `0pt`, `999pt`, `1.0kpt`.
fn abridge_score(score: u64) -> String {
    match score {
        0..=999 => format!("{score}pt"),
        // `{:.1}` rounds an exact half to even; the original rounds it up.
        _ if score % 1000 == 250 => format!("{}.3kpt", score / 1000),
        _ => format!("{:.1}kpt", score as f64 / 1000.0),
    }
}

/// Every trophy of `stats`, earned or not.
fn all_trophies(stats: &TrophyStats) -> Vec<Trophy> {
    let mut trophies = vec![
        Trophy::new("Stars", &["Star", "Stars"], stats.stars, &STARS),
        Trophy::new("Commits", &["Commit", "Commits"], stats.commits, &COMMITS),
        Trophy::new(
            "Followers",
            &["Follower", "Followers"],
            stats.followers,
            &FOLLOWERS,
        ),
        Trophy::new("Issues", &["Issue", "Issues"], stats.issues, &ISSUES),
        Trophy::new(
            "PullRequest",
            &["PR", "PullRequest", "Pulls", "Puller"],
            stats.pull_requests,
            &PULL_REQUESTS,
        ),
        Trophy::new(
            "Repositories",
            &["Repo", "Repository", "Repositories"],
            stats.repositories,
            &REPOSITORIES,
        ),
        Trophy::new("Reviews", &["Review", "Reviews"], stats.reviews, &REVIEWS),
    ];
    let all_s = u64::from(trophies.iter().all(|trophy| trophy.rank.is_s()));
    let year = stats.created_year;
    trophies.extend([
        Trophy::new("AllSuperRank", &["AllSuperRank"], all_s, &ALL_SUPER_RANK)
            .detail("All S Rank")
            .secret(),
        Trophy::new(
            "MultiLanguage",
            &["MultipleLang", "MultiLanguage"],
            stats.languages,
            &MULTI_LANGUAGE,
        )
        .secret(),
        Trophy::new(
            "LongTimeUser",
            &["LongTimeUser"],
            stats.account_years,
            &LONG_TIME_USER,
        )
        .secret(),
        Trophy::new(
            "AncientUser",
            &["AncientUser"],
            u64::from(year <= 2010),
            &ANCIENT_USER,
        )
        .detail("Before 2010")
        .secret(),
        Trophy::new("OGUser", &["OGUser"], u64::from(year <= 2008), &OG_USER)
            .detail("Joined 2008")
            .secret(),
        Trophy::new(
            "Joined2020",
            &["Joined2020"],
            u64::from(year == 2020),
            &JOINED_2020,
        )
        .detail("Joined 2020")
        .secret(),
        Trophy::new(
            "Organizations",
            &["Organizations", "Orgs", "Teams"],
            stats.organizations,
            &ORGANIZATIONS,
        )
        .secret(),
        Trophy::new(
            "Experience",
            &["Experience", "Duration", "Since"],
            stats.account_hundred_days,
            &EXPERIENCE,
        ),
    ]);
    trophies
}

/// The trophies of a card: unearned secrets left out, then the `title` and
/// `rank` options applied, best rank first.
///
/// `title=A,B` keeps those, `title=-A` drops one (by its full title).
/// `rank=S,AAA` keeps those ranks; when any entry has a `-`, the list is of
/// ranks to drop, and each entry loses its first character.
pub fn select_trophies(stats: &TrophyStats, options: &TrophyOptions) -> Vec<Trophy> {
    let mut trophies = all_trophies(stats);
    trophies.retain(|trophy| !trophy.secret || trophy.rank != TrophyRank::Unknown);

    let (excluded, included): (Vec<&String>, Vec<&String>) = options
        .titles
        .iter()
        .partition(|title| title.starts_with('-'));
    if !included.is_empty() {
        trophies.retain(|trophy| {
            trophy
                .aliases
                .iter()
                .any(|alias| included.iter().any(|title| title.as_str() == *alias))
        });
    }
    trophies.retain(|trophy| !excluded.iter().any(|title| title[1..] == *trophy.title));

    if !options.ranks.is_empty() {
        let exclude = options.ranks.iter().any(|rank| rank.contains('-'));
        trophies.retain(|trophy| {
            let listed = options.ranks.iter().any(|rank| {
                let name = if exclude {
                    let mut rest = rank.chars();
                    rest.next();
                    rest.as_str()
                } else {
                    rank.as_str()
                };
                name == trophy.rank.name()
            });
            listed != exclude
        });
    }

    // Stable: trophies of one rank keep the order they were made in.
    trophies.sort_by_key(|trophy| trophy.rank);
    trophies
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_are_abridged_like_the_original() {
        for (score, text) in [
            (0, "0pt"),
            (999, "999pt"),
            (1000, "1.0kpt"),
            (1050, "1.1kpt"),
            (1150, "1.1kpt"),
            (1250, "1.3kpt"),
            (1750, "1.8kpt"),
            (12_345, "12.3kpt"),
        ] {
            assert_eq!(abridge_score(score), text, "{score}");
        }
    }

    #[test]
    fn a_score_takes_the_best_rank_it_reaches() {
        let trophy = |score| Trophy::new("Stars", &[], score, &STARS);
        assert_eq!(trophy(0).rank, TrophyRank::Unknown);
        assert_eq!(trophy(0).progress, 0.0);
        assert_eq!(trophy(1).rank, TrophyRank::C);
        assert_eq!(trophy(30).rank, TrophyRank::A);
        assert_eq!(trophy(40).progress, 0.5);
        assert_eq!(trophy(5000).rank, TrophyRank::Sss);
        assert_eq!(trophy(5000).progress, 1.0);
    }
}
