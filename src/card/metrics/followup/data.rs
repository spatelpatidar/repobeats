//! The counts of the card.

use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct MetricsIssueCounts {
    pub open: u64,
    pub closed: u64,
    pub drafts: u64,
    /// Closed as `wontfix` or `duplicate`.
    pub skipped: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct MetricsPullCounts {
    pub open: u64,
    pub closed: u64,
    pub merged: u64,
    pub drafts: u64,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct MetricsFollowupStatus {
    pub issues: MetricsIssueCounts,
    pub pulls: MetricsPullCounts,
}

impl MetricsIssueCounts {
    pub fn total(&self) -> u64 {
        self.open + self.closed + self.drafts + self.skipped
    }

    pub fn add(&mut self, other: Self) {
        self.open += other.open;
        self.closed += other.closed;
        self.drafts += other.drafts;
        self.skipped += other.skipped;
    }
}

impl MetricsPullCounts {
    pub fn total(&self) -> u64 {
        self.open + self.closed + self.merged + self.drafts
    }

    pub fn add(&mut self, other: Self) {
        self.open += other.open;
        self.closed += other.closed;
        self.merged += other.merged;
        self.drafts += other.drafts;
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct MetricsFollowupData {
    pub login: String,
    /// The profile name, or the login.
    pub name: String,
    /// On the user's repositories.
    pub repositories: Option<MetricsFollowupStatus>,
    /// Of `repositories`, what people from outside opened (`indepth`).
    pub community: Option<MetricsFollowupStatus>,
    /// What the user opened.
    pub user: Option<MetricsFollowupStatus>,
    /// Repositories counted.
    pub counted: u64,
    /// The user has more repositories than were counted.
    pub truncated: bool,
}
