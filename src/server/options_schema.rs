//! The options of every card, for `GET /options?card=`.
//!
//! The parsers do not read this: the tests at the end run every listed value
//! and limit through them, so the two cannot drift apart unnoticed.
//!
//! `invalid` says what a wrong value does (`error`, or `ignored`: the default
//! is used) and `out_of_range` what a number past `min` or `max` does.

use super::*;
use serde_json::{Value, json};

pub(crate) const ERROR: &str = "error";
pub(crate) const IGNORED: &str = "ignored";
pub(crate) const CLAMPED: &str = "clamped";

pub(crate) fn flag(name: &str, default: bool) -> Value {
    json!({ "name": name, "type": "boolean", "default": default })
}

pub(crate) fn text(name: &str) -> Value {
    json!({ "name": name, "type": "string", "default": null })
}

/// What the card is about, such as `username` or `repo`.
pub(crate) fn target(name: &str, required: bool) -> Value {
    json!({ "name": name, "type": "string", "default": null, "required": required })
}

pub(crate) fn number(
    name: &str,
    kind: &str,
    default: Value,
    min: Option<f64>,
    max: Option<f64>,
    out_of_range: &str,
) -> Value {
    let bound = |bound: Option<f64>| match bound {
        Some(value) if kind == "integer" => json!(value as i64),
        other => json!(other),
    };
    json!({
        "name": name,
        "type": kind,
        "default": default,
        "min": bound(min),
        "max": bound(max),
        "out_of_range": out_of_range,
    })
}

pub(crate) fn integer(
    name: &str,
    default: impl Into<Value>,
    min: u32,
    max: u32,
    out_of_range: &str,
) -> Value {
    let (min, max) = (f64::from(min), f64::from(max));
    number(
        name,
        "integer",
        default.into(),
        Some(min),
        Some(max),
        out_of_range,
    )
}

/// `{id, label}` entries from a list of `{id, name}` themes or locales.
fn labelled(list: impl IntoIterator<Item = Value>) -> Vec<Value> {
    list.into_iter()
        .map(|entry| {
            let label = entry.get("name").unwrap_or(&entry["id"]).clone();
            json!({ "id": entry["id"], "label": label })
        })
        .collect()
}

pub(crate) fn ids(ids: &[&str]) -> Vec<Value> {
    ids.iter()
        .map(|id| json!({ "id": id, "label": id }))
        .collect()
}

pub(crate) fn one_of(name: &str, values: Vec<Value>, default: impl Into<Value>) -> Value {
    json!({ "name": name, "type": "enum", "default": default.into(), "values": values })
}

/// A comma separated list.
pub(crate) fn many(name: &str, values: Vec<Value>) -> Value {
    json!({ "name": name, "type": "list", "default": null, "values": values })
}

pub(crate) fn color(name: &str, gradient: bool, invalid: &str) -> Value {
    json!({
        "name": name,
        "type": "color",
        "default": null,
        "gradient": gradient,
        "invalid": invalid,
    })
}

/// The theme and, for a translated card, the language.
pub(crate) fn look(kind: CardKind, theme: &str) -> Vec<Value> {
    let mut options = vec![one_of("theme", labelled(themes_of(kind)), theme)];
    if let Some(Value::Array(locales)) = card_locales(kind) {
        options.push(one_of("locale", labelled(locales), "en"));
    }
    options
}

pub(crate) fn animation() -> [Value; 2] {
    [flag("animate", true), flag("disable_animations", false)]
}

pub(crate) fn size() -> Value {
    one_of("size", ids(&["small", "medium", "large"]), "medium")
}

/// `colors`: 4 or 5 hex codes that replace the theme.
pub(crate) fn color_scheme() -> Value {
    text("colors")
}

pub(crate) fn repo_card(kind: CardKind, theme: &str) -> Vec<Value> {
    let mut options = vec![target("repo", true), target("username", false)];
    options.extend(look(kind, theme));
    if kind != CardKind::Overview {
        let periods = ids(&["7", "14", "30", "90", "180", "365"]);
        options.push(one_of("period", periods, "30"));
    }
    options.push(size());
    options.push(color_scheme());
    for name in ["bg_color", "border_color", "panel_color", "title_color"] {
        options.push(color(name, name == "bg_color", ERROR));
    }
    for name in [
        "text_color",
        "muted_color",
        "primary_color",
        "secondary_color",
        "tertiary_color",
    ] {
        options.push(color(name, false, ERROR));
    }
    options
}

/// What the pin and gist cards share.
pub(crate) fn repocard(kind: CardKind, theme: &str, radius: f64) -> Vec<Value> {
    let mut options = look(kind, theme);
    options.extend([
        flag("show_owner", false),
        flag("hide_border", false),
        integer("card_height", Value::Null, 100, 1_000, CLAMPED),
        number(
            "border_radius",
            "number",
            json!(radius),
            Some(0.0),
            None,
            IGNORED,
        ),
    ]);
    for name in [
        "title_color",
        "icon_color",
        "text_color",
        "bg_color",
        "border_color",
    ] {
        options.push(color(name, name == "bg_color", IGNORED));
    }
    options
}

/// The options of `kind`, in the order its page would list them.
pub fn options_of(kind: CardKind) -> Vec<Value> {
    let mut options = match kind {
        CardKind::Graph => graph_server::options(),
        CardKind::Languages => languages_server::options(),
        CardKind::Overview => overview_server::options(),
        CardKind::Activity => activity_server::options(),
        CardKind::Contributors => contributors_server::options(),
        CardKind::Streak => streak_server::options(),
        CardKind::Stats => stats_server::options(),
        CardKind::Pin => pin_server::options(),
        CardKind::Gist => gist_server::options(),
        CardKind::Trophy => trophy_server::options(),
        CardKind::Hero => hero_server::options(),
        CardKind::Arcade => arcade_server::options(),
        CardKind::Chat => chat_server::options(),
        CardKind::MetricsAchievements => achievements_server::options(),
        CardKind::MetricsActivity => activity_feed_server::options(),
        CardKind::MetricsCalendar => calendar_years_server::options(),
        CardKind::MetricsCode => code_snippet_server::options(),
        CardKind::MetricsContributors => contributors_of_server::options(),
        CardKind::MetricsDiscussions => discussions_server::options(),
        CardKind::MetricsFollowup => followup_server::options(),
        CardKind::MetricsGists => gists_of_server::options(),
        CardKind::MetricsHabits => habits_server::options(),
    };
    options.extend(animation());
    options
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph_server::parse_request;
    use crate::languages_server::parse_languages_request;
    use repobeats::card::{
        AchievementsOptions, ArcadeOptions, ChatOptions, GistOptions, HeroOptions,
        MetricsActivityOptions, MetricsCalendarOptions, MetricsCodeOptions,
        MetricsContributorsOptions, MetricsDiscussionsOptions, MetricsFollowupOptions,
        MetricsGistsOptions, MetricsHabitsOptions, PinOptions, StatsOptions, StreakOptions,
        TrophyOptions,
    };

    /// Runs `query` through the parsers the route of `kind` uses.
    fn parse(kind: CardKind, query: &str) -> Result<(), ParamError> {
        let pairs: Vec<_> = form_urlencoded::parse(query.as_bytes())
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        let get = |name: &str| {
            pairs
                .iter()
                .rev()
                .find(|(key, value)| key == name && !value.is_empty())
                .map(|(_, value)| value.as_str())
        };
        card_options(&get)?;
        let repo = format!("repo=octocat/hello&{query}");
        match kind {
            CardKind::Graph => parse_request(&format!("username=octocat&{query}")).map(drop),
            CardKind::Languages => parse_languages_request(&repo).map(drop),
            CardKind::Overview | CardKind::Activity | CardKind::Contributors => {
                parse_repo_request(&repo, kind).map(drop)
            }
            CardKind::Pin => {
                parse_repo_request(&repo, kind)?;
                PinOptions::from_query(query).map(drop)
            }
            CardKind::Gist => GistOptions::from_query(query).map(drop),
            CardKind::Streak => StreakOptions::from_query(query).map(drop),
            CardKind::Stats => StatsOptions::from_query(query).map(drop),
            CardKind::Trophy => TrophyOptions::from_query(query).map(drop),
            CardKind::Hero => HeroOptions::from_query(query).map(drop),
            CardKind::Arcade => ArcadeOptions::from_query(query).map(drop),
            CardKind::Chat => ChatOptions::from_query(query).map(drop),
            CardKind::MetricsAchievements => AchievementsOptions::from_query(query).map(drop),
            CardKind::MetricsActivity => MetricsActivityOptions::from_query(query).map(drop),
            CardKind::MetricsCalendar => MetricsCalendarOptions::from_query(query).map(drop),
            CardKind::MetricsCode => MetricsCodeOptions::from_query(query).map(drop),
            CardKind::MetricsDiscussions => MetricsDiscussionsOptions::from_query(query).map(drop),
            CardKind::MetricsFollowup => MetricsFollowupOptions::from_query(query).map(drop),
            CardKind::MetricsGists => MetricsGistsOptions::from_query(query).map(drop),
            CardKind::MetricsHabits => MetricsHabitsOptions::from_query(query).map(drop),
            CardKind::MetricsContributors => {
                parse_repo_request(&repo, kind)?;
                MetricsContributorsOptions::from_query(query).map(drop)
            }
        }
    }

    fn check(kind: CardKind, name: &str, value: &str, accepted: bool) {
        let query = format!("{name}={value}");
        assert_eq!(
            parse(kind, &query).is_ok(),
            accepted,
            "{kind:?}: {query} should {}be accepted",
            if accepted { "" } else { "not " }
        );
    }

    fn plain(value: &Value) -> String {
        value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned)
    }

    #[test]
    fn the_parsers_accept_what_the_schema_lists() {
        for card in &CARDS {
            for option in options_of(card.kind) {
                let name = option["name"].as_str().unwrap();
                // targets and `from`/`to` are only valid together
                if option.get("required").is_some() || option["type"] == "date" {
                    continue;
                }
                for value in option["values"].as_array().into_iter().flatten() {
                    check(card.kind, name, &plain(&value["id"]), true);
                }
                if !option["default"].is_null() {
                    check(card.kind, name, &plain(&option["default"]), true);
                }
            }
        }
    }

    #[test]
    fn the_parsers_treat_wrong_values_as_the_schema_says() {
        for card in &CARDS {
            for option in options_of(card.kind) {
                let name = option["name"].as_str().unwrap();
                if option.get("required").is_some() {
                    continue;
                }
                match option["type"].as_str().unwrap() {
                    "enum" | "list" => check(card.kind, name, "nope", false),
                    "boolean" => check(card.kind, name, "nope", false),
                    "color" => check(card.kind, name, "nope", option["invalid"] == IGNORED),
                    "integer" | "number" => {
                        let strict = option["out_of_range"] == ERROR;
                        if let Some(min) = option["min"].as_f64() {
                            match option["not_both_zero"].as_str() {
                                Some(other) => {
                                    let alone = min.to_string();
                                    check(card.kind, name, &alone, other == "size_weight");
                                    let query = format!("{alone}&{other}=1");
                                    check(card.kind, name, &query, true);
                                }
                                None => check(card.kind, name, &min.to_string(), true),
                            }
                            // below zero the unsigned options do not parse at all
                            if min > 0.0 {
                                check(card.kind, name, &(min / 2.0).floor().to_string(), !strict);
                            }
                        }
                        if let Some(max) = option["max"].as_f64() {
                            check(card.kind, name, &max.to_string(), true);
                            check(card.kind, name, &(max + 1.0).to_string(), !strict);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn the_schema_has_every_option_the_parsers_document() {
        let sources = [
            (CardKind::Graph, include_str!("../card/graph/options.rs")),
            (
                CardKind::Languages,
                include_str!("../card/languages/options.rs"),
            ),
            (
                CardKind::Overview,
                include_str!("../card/overview/options.rs"),
            ),
            (
                CardKind::Activity,
                include_str!("../card/activity/options.rs"),
            ),
            (
                CardKind::Contributors,
                include_str!("../card/contributors/options.rs"),
            ),
            (CardKind::Streak, include_str!("../card/streak/options.rs")),
            (CardKind::Stats, include_str!("../card/stats/options.rs")),
            (CardKind::Pin, include_str!("../card/pin/options.rs")),
            (CardKind::Gist, include_str!("../card/gist/options.rs")),
            (CardKind::Hero, include_str!("../card/hero/options.rs")),
            (CardKind::Chat, include_str!("../card/chat/options.rs")),
            (CardKind::Arcade, include_str!("../card/arcade/options.rs")),
            (
                CardKind::MetricsAchievements,
                include_str!("../card/metrics/achievements/options.rs"),
            ),
            (
                CardKind::MetricsActivity,
                include_str!("../card/metrics/activity/options.rs"),
            ),
            (
                CardKind::MetricsCalendar,
                include_str!("../card/metrics/calendar/options.rs"),
            ),
            (
                CardKind::MetricsCode,
                include_str!("../card/metrics/code/options.rs"),
            ),
            (
                CardKind::MetricsContributors,
                include_str!("../card/metrics/contributors/options.rs"),
            ),
            (
                CardKind::MetricsDiscussions,
                include_str!("../card/metrics/discussions/options.rs"),
            ),
            (
                CardKind::MetricsFollowup,
                include_str!("../card/metrics/followup/options.rs"),
            ),
            (
                CardKind::MetricsGists,
                include_str!("../card/metrics/gists/options.rs"),
            ),
            (
                CardKind::MetricsHabits,
                include_str!("../card/metrics/habits/options.rs"),
            ),
        ];
        for (kind, source) in sources {
            let schema = options_of(kind);
            let mut found = 0;
            // the first column of the table at the top of the file
            for line in source.lines().filter(|line| line.starts_with("//! | `")) {
                let cell = line.split('|').nth(1).unwrap();
                for name in cell.split('`').skip(1).step_by(2) {
                    found += 1;
                    assert!(
                        schema.iter().any(|option| option["name"] == name),
                        "{kind:?}: the schema misses `{name}`"
                    );
                }
            }
            assert!(found > 0, "{kind:?}: no option table found");
        }
    }
}
