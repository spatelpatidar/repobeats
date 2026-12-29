//! Which achievements a user has and at what rank. The thresholds and wording
//! are those of the achievements plugin of lowlighter/metrics (MIT).

use chrono::{DateTime, Utc};

use crate::card::render::compact;

use super::{
    data::AchievementsData,
    options::{AchievementsOptions, Display},
};

/// Every achievement, as written in `only` and `ignored`.
pub const ACHIEVEMENT_IDS: [&str; 22] = [
    "developer",
    "forker",
    "contributor",
    "manager",
    "reviewer",
    "packager",
    "gister",
    "worker",
    "stargazer",
    "follower",
    "influencer",
    "maintainer",
    "inspirer",
    "polyglot",
    "member",
    "sponsor",
    "deployer",
    "chatter",
    "helper",
    "verified",
    "automator",
    "octonaut",
];

/// Lowest first. `Secret` is a yes-or-no achievement that was earned.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Rank {
    X,
    Secret,
    C,
    B,
    A,
    S,
}

impl Rank {
    pub fn prefix(self) -> &'static str {
        match self {
            Self::S => "Master",
            Self::A => "Super",
            Self::B => "Great",
            _ => "",
        }
    }

    /// The primary and secondary color of the badge.
    pub fn colors(self) -> (&'static str, &'static str) {
        match self {
            Self::S => ("#EB355E", "#731237"),
            Self::A => ("#B59151", "#FFD576"),
            Self::B => ("#7D6CFF", "#B2A8FF"),
            Self::C => ("#2088FF", "#79B8FF"),
            Self::Secret => ("#FF48BD", "#FF92D8"),
            Self::X => ("#7A7A7A", "#B0B0B0"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Achievement {
    pub id: &'static str,
    pub title: String,
    pub text: String,
    pub rank: Rank,
    /// Towards the next rank. Can pass 1.0 at rank S.
    pub progress: f64,
    pub value: u64,
    /// Such as `ranked 12 out of 3400 users`.
    pub leaderboard: Option<String>,
}

/// The rank of `value` against the thresholds of C, B, A, S and the maximum.
pub fn rank(value: f64, [c, b, a, s, max]: [f64; 5]) -> (Rank, f64) {
    let step = |from: f64, to: f64| (value - from) / (to - from);
    if value >= s {
        (Rank::S, step(s, max))
    } else if value >= a {
        (Rank::A, step(a, s))
    } else if value >= b {
        (Rank::B, step(b, a))
    } else if value >= c {
        (Rank::C, step(c, b))
    } else {
        (Rank::X, value / c)
    }
}

fn s(count: u64) -> &'static str {
    if count == 1 { "" } else { "s" }
}

fn y(count: u64) -> &'static str {
    if count == 1 { "y" } else { "ies" }
}

/// Every achievement the data can answer, before any filter.
pub fn achievements(data: &AchievementsData, now: DateTime<Utc>) -> Vec<Achievement> {
    let mut list = Vec::new();
    let mut ranked = |id, title: &str, text: String, value: u64, steps| {
        let (rank, progress) = rank(value as f64, steps);
        list.push(Achievement {
            id,
            title: title.to_owned(),
            text,
            rank,
            progress,
            value,
            leaderboard: None,
        });
    };
    const SMALL: [f64; 5] = [1.0, 20.0, 50.0, 100.0, 250.0];
    const LARGE: [f64; 5] = [1.0, 200.0, 500.0, 1000.0, 2500.0];

    let v = data.repositories;
    ranked(
        "developer",
        "Developer",
        format!("Published {v} public repositor{}", y(v)),
        v,
        SMALL,
    );
    let v = data.forks;
    ranked(
        "forker",
        "Forker",
        format!("Forked {v} public repositor{}", y(v)),
        v,
        [1.0, 5.0, 10.0, 20.0, 50.0],
    );
    let v = data.pull_requests;
    ranked(
        "contributor",
        "Contributor",
        format!("Opened {v} pull request{}", s(v)),
        v,
        LARGE,
    );
    if let Some(v) = data.projects {
        ranked(
            "manager",
            "Manager",
            format!("Created {v} user project{}", s(v)),
            v,
            [1.0, 2.0, 3.0, 4.0, 5.0],
        );
    }
    let v = data.reviews;
    ranked(
        "reviewer",
        "Reviewer",
        format!("Reviewed {v} pull request{}", s(v)),
        v,
        LARGE,
    );
    if let Some(v) = data.packages {
        ranked(
            "packager",
            "Packager",
            format!("Created {v} package{}", s(v)),
            v,
            [1.0, 5.0, 10.0, 20.0, 30.0],
        );
    }
    let v = data.gists;
    ranked(
        "gister",
        "Gister",
        format!("Published {v} gist{}", s(v)),
        v,
        SMALL,
    );
    if let Some(v) = data.organizations {
        ranked(
            "worker",
            "Worker",
            format!("Joined {v} organization{}", s(v)),
            v,
            [1.0, 2.0, 4.0, 8.0, 10.0],
        );
    }
    let v = data.starred;
    ranked(
        "stargazer",
        "Stargazer",
        format!("Starred {v} repositor{}", y(v)),
        v,
        LARGE,
    );
    let v = data.following;
    ranked(
        "follower",
        "Follower",
        format!("Following {v} user{}", s(v)),
        v,
        LARGE,
    );
    let v = data.followers;
    ranked(
        "influencer",
        "Influencer",
        format!("Followed by {v} user{}", s(v)),
        v,
        LARGE,
    );
    let v = data.top_stars;
    ranked(
        "maintainer",
        "Maintainer",
        format!("Maintaining a repository with {v} star{}", s(v)),
        v,
        [1.0, 1000.0, 5000.0, 10000.0, 25000.0],
    );
    let v = data.top_forks;
    ranked(
        "inspirer",
        "Inspirer",
        format!(
            "Maintaining or created a repository which has been forked {v} time{}",
            s(v)
        ),
        v,
        [1.0, 100.0, 500.0, 1000.0, 2500.0],
    );
    let v = data.languages;
    ranked(
        "polyglot",
        "Polyglot",
        format!("Using {v} different programming language{}", s(v)),
        v,
        [1.0, 4.0, 8.0, 16.0, 32.0],
    );
    let v = u64::try_from((now - data.created_at).num_days()).unwrap_or(0) * 4 / 1461;
    ranked(
        "member",
        "Member",
        format!("Registered {v} year{} ago", s(v)),
        v,
        [1.0, 3.0, 5.0, 10.0, 15.0],
    );
    if let Some(v) = data.sponsoring {
        ranked(
            "sponsor",
            "Sponsor",
            format!("Sponsoring {v} user{} or organization{}", s(v), s(v)),
            v,
            [1.0, 3.0, 5.0, 10.0, 25.0],
        );
    }
    let v = data.deployments;
    ranked(
        "deployer",
        "Deployer",
        format!("Repositories have been deployed {v} time{}", s(v)),
        v,
        LARGE,
    );
    let v = data.discussions;
    ranked(
        "chatter",
        "Chatter",
        format!("Participated in discussions {v} time{}", s(v)),
        v,
        LARGE,
    );
    let v = data.answers;
    ranked(
        "helper",
        "Helper",
        format!("Answered and solved {v} discussion{}", s(v)),
        v,
        SMALL,
    );

    let secrets = [
        (
            "verified",
            "Verified",
            "Registered a GPG key to sign commits",
            data.gpg_key,
        ),
        (
            "automator",
            "Automator",
            "Use GitHub Actions to automate profile updates",
            Some(data.in_actions),
        ),
        (
            "octonaut",
            "Octonaut",
            "Following octocat",
            data.follows_octocat,
        ),
    ];
    for (id, title, text, earned) in secrets {
        let Some(earned) = earned else { continue };
        list.push(Achievement {
            id,
            title: title.to_owned(),
            text: text.to_owned(),
            rank: if earned { Rank::Secret } else { Rank::X },
            progress: f64::from(u8::from(earned)),
            value: u64::from(earned),
            leaderboard: None,
        });
    }

    if let Some(ranking) = data.ranking {
        // (id, the user's number, the least that is ranked, how many are ahead, of how many)
        let boards = [
            (
                "developer",
                data.repositories,
                1,
                ranking.more_repositories,
                ranking.all_users,
                "users",
            ),
            (
                "influencer",
                data.followers,
                3,
                ranking.more_followers,
                ranking.all_users,
                "users",
            ),
            (
                "maintainer",
                data.top_stars,
                5,
                ranking.more_stars,
                ranking.all_repositories,
                "repositories",
            ),
            (
                "inspirer",
                data.top_forks,
                1,
                ranking.more_forks,
                ranking.all_repositories,
                "repositories",
            ),
        ];
        for (id, value, least, ahead, total, kind) in boards {
            if value >= least
                && let Some(entry) = list.iter_mut().find(|entry| entry.id == id)
            {
                entry.leaderboard = Some(format!(
                    "ranked {} out of {} {kind}",
                    compact(ahead + 1),
                    compact(total)
                ));
            }
        }
    }
    list
}

/// The achievements `options` asks for, best first.
pub fn select(
    data: &AchievementsData,
    options: &AchievementsOptions,
    now: DateTime<Utc>,
) -> Vec<Achievement> {
    let mut list: Vec<_> = achievements(data, now)
        .into_iter()
        .filter(|a| a.rank >= options.threshold || (a.rank == Rank::Secret && options.secrets))
        .filter(|a| a.rank != Rank::Secret || options.secrets)
        .filter(|a| options.only.is_empty() || options.only.iter().any(|id| id == a.id))
        .filter(|a| !options.ignored.iter().any(|id| id == a.id))
        .collect();
    let score = |a: &Achievement| f64::from(a.rank as u8) + a.progress * 0.99;
    list.sort_by(|a, b| score(b).total_cmp(&score(a)));
    if options.limit > 0 {
        list.truncate(options.limit as usize);
    }
    // In the compact layout a title has little room, so it goes without its prefix.
    if options.display == Display::Detailed {
        for entry in &mut list {
            let prefix = entry.rank.prefix();
            if !prefix.is_empty() {
                entry.title = format!("{prefix} {}", entry.title.to_lowercase());
            }
        }
    }
    list
}
