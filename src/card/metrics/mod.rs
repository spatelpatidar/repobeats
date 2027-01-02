//! Cards ported from [lowlighter/metrics](https://github.com/lowlighter/metrics).
//! Each has its own folder. The Action calls one `metrics_<id>`, the website
//! serves it at `/metrics/<id>`.
//!
//! [`METRICS_CARDS`] is the list the `/metrics` page fills its dropdown from. To
//! add a card, give it a folder and set `ready` here. `server.rs` and
//! `page.html` in this folder are part of `repobeats-server`.

pub mod achievements;
pub mod activity;
pub mod calendar;
pub mod code;
pub mod contributors;
pub mod discussions;
pub mod followup;
pub mod gists;
pub mod habits;
pub(crate) mod look;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MetricsCard {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    /// Built. The others show as "coming soon".
    pub ready: bool,
}

const fn soon(id: &'static str, name: &'static str, group: &'static str) -> MetricsCard {
    MetricsCard {
        id,
        name,
        group,
        ready: false,
    }
}

const GITHUB: &str = "GitHub";
const SERVICES: &str = "Services";
const COMMUNITY: &str = "Community";

pub const METRICS_CARDS: [MetricsCard; 45] = [
    MetricsCard {
        id: "achievements",
        name: "Achievements",
        group: GITHUB,
        ready: true,
    },
    MetricsCard {
        id: "activity",
        name: "Activity",
        group: GITHUB,
        ready: true,
    },
    MetricsCard {
        id: "calendar",
        name: "Calendar",
        group: GITHUB,
        ready: true,
    },
    MetricsCard {
        id: "code",
        name: "Code snippet",
        group: GITHUB,
        ready: true,
    },
    MetricsCard {
        id: "contributors",
        name: "Contributors",
        group: GITHUB,
        ready: true,
    },
    MetricsCard {
        id: "discussions",
        name: "Discussions",
        group: GITHUB,
        ready: true,
    },
    MetricsCard {
        id: "followup",
        name: "Follow-up",
        group: GITHUB,
        ready: true,
    },
    MetricsCard {
        id: "gists",
        name: "Gists",
        group: GITHUB,
        ready: true,
    },
    MetricsCard {
        id: "habits",
        name: "Habits",
        group: GITHUB,
        ready: true,
    },
    soon("introduction", "Introduction", GITHUB),
    soon("isocalendar", "Isometric calendar", GITHUB),
    soon("languages", "Languages", GITHUB),
    soon("licenses", "Licenses", GITHUB),
    soon("lines", "Lines of code", GITHUB),
    soon("notable", "Notable", GITHUB),
    soon("people", "People", GITHUB),
    soon("projects", "Projects", GITHUB),
    soon("reactions", "Reactions", GITHUB),
    soon("repositories", "Repositories", GITHUB),
    soon("sponsors", "Sponsors", GITHUB),
    soon("sponsorships", "Sponsorships", GITHUB),
    soon("stargazers", "Stargazers", GITHUB),
    soon("starlists", "Star lists", GITHUB),
    soon("stars", "Stars", GITHUB),
    soon("topics", "Topics", GITHUB),
    soon("traffic", "Traffic", GITHUB),
    soon("anilist", "AniList", SERVICES),
    soon("leetcode", "LeetCode", SERVICES),
    soon("music", "Music", SERVICES),
    soon("pagespeed", "PageSpeed", SERVICES),
    soon("posts", "Posts", SERVICES),
    soon("rss", "RSS", SERVICES),
    soon("stackoverflow", "Stack Overflow", SERVICES),
    soon("steam", "Steam", SERVICES),
    soon("tweets", "Tweets", SERVICES),
    soon("wakatime", "WakaTime", SERVICES),
    soon("16personalities", "16personalities", COMMUNITY),
    soon("chess", "Chess", COMMUNITY),
    soon("crypto", "Crypto", COMMUNITY),
    soon("fortune", "Fortune", COMMUNITY),
    soon("nightscout", "Nightscout", COMMUNITY),
    soon("poopmap", "PoopMap", COMMUNITY),
    soon("screenshot", "Screenshot", COMMUNITY),
    soon("splatoon", "Splatoon", COMMUNITY),
    soon("stock", "Stock", COMMUNITY),
];
