//! The workflows in `examples/*.yml` are what other developers copy, so every option in
//! them must be one the real parsers accept, and every theme one the cards know.
use repobeats::card::{
    AchievementsOptions, MetricsActivityOptions, MetricsCalendarOptions, MetricsCodeOptions,
    MetricsContributorsOptions, MetricsDiscussionsOptions, MetricsFollowupOptions,
    MetricsGistsOptions, MetricsHabitsOptions, parse_achievements_theme,
};
use repobeats::card::{
    ArcadeOptions, CardStyle, ChatOptions, ChatTheme, GistOptions, GistTheme, GraphOptions,
    GraphTheme, HeroOptions, LanguageTheme, LanguagesOptions, PinOptions, PinTheme, StatsOptions,
    StatsTheme, StreakOptions, StreakTheme, TrophyOptions, find_hero_theme, find_trophy_theme,
    parse_activity_theme,
};
use std::{collections::HashSet, fs, path::Path};

/// One `- uses: spatelpatidar/repobeats` step, read from the text of the file.
#[derive(Debug, Default)]
struct Step {
    name: String,
    card: String,
    theme: Option<String>,
    filename: String,
    options: Vec<(String, String)>,
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    for quote in ['"', '\''] {
        if value.len() >= 2 && value.starts_with(quote) && value.ends_with(quote) {
            return value[1..value.len() - 1].replace("\\\"", "\"");
        }
    }
    value.to_string()
}

fn steps(path: &Path) -> Vec<Step> {
    let text = fs::read_to_string(path).unwrap();
    let mut steps: Vec<Step> = Vec::new();
    let mut in_repobeats_step = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            continue;
        }
        // a new step starts at "      - ..." (six spaces)
        if line.starts_with("      - ") {
            in_repobeats_step = false;
            if let Some(name) = trimmed.strip_prefix("- name:") {
                steps.push(Step {
                    name: unquote(name),
                    ..Step::default()
                });
                in_repobeats_step = true;
            }
            continue;
        }
        if !in_repobeats_step {
            continue;
        }
        let Some(step) = steps.last_mut() else {
            continue;
        };
        // keys of `with:` are indented ten spaces
        if line.starts_with("          ")
            && !line.starts_with("           ")
            && let Some((key, value)) = trimmed.split_once(':')
        {
            let value = unquote(value);
            match key {
                "card" => step.card = value,
                "theme" => step.theme = Some(value),
                "filename" => step.filename = value,
                k if k.ends_with("_options") => step.options.push((k.to_string(), value)),
                _ => {}
            }
        }
    }
    steps
}

fn parse_options(key: &str, value: &str) -> Result<(), String> {
    macro_rules! check {
        ($ty:ty) => {
            <$ty>::from_query(value)
                .map(|_| ())
                .map_err(|e| e.to_string())
        };
    }
    match key {
        "arcade_options" => check!(ArcadeOptions),
        "graph_options" => check!(GraphOptions),
        "languages_options" => check!(LanguagesOptions),
        "streak_options" => check!(StreakOptions),
        "stats_options" => check!(StatsOptions),
        "pin_options" => check!(PinOptions),
        "gist_options" => check!(GistOptions),
        "trophy_options" => check!(TrophyOptions),
        "metrics_achievements_options" => check!(AchievementsOptions),
        "metrics_activity_options" => check!(MetricsActivityOptions),
        "metrics_calendar_options" => check!(MetricsCalendarOptions),
        "metrics_code_options" => check!(MetricsCodeOptions),
        "metrics_contributors_options" => check!(MetricsContributorsOptions),
        "metrics_discussions_options" => check!(MetricsDiscussionsOptions),
        "metrics_followup_options" => check!(MetricsFollowupOptions),
        "metrics_gists_options" => check!(MetricsGistsOptions),
        "metrics_habits_options" => check!(MetricsHabitsOptions),
        "hero_options" => check!(HeroOptions),
        "chat_options" => check!(ChatOptions),
        "style_options" => check!(CardStyle),
        other => Err(format!("no parser for {other}")),
    }
}

fn theme_is_known(card: &str, theme: &str) -> bool {
    match card {
        "activity" | "contributors" | "overview" => parse_activity_theme(theme).is_some(),
        "languages" => LanguageTheme::parse(theme).is_some(),
        "graph" => GraphTheme::parse(theme).is_some(),
        "streak" => StreakTheme::parse(theme).is_some(),
        "stats" => StatsTheme::parse(theme).is_some(),
        "pin" => PinTheme::parse(theme).is_some(),
        "gist" => GistTheme::parse(theme).is_some(),
        "trophy" => find_trophy_theme(theme).is_some(),
        "metrics_achievements"
        | "metrics_activity"
        | "metrics_calendar"
        | "metrics_code"
        | "metrics_contributors"
        | "metrics_discussions"
        | "metrics_followup"
        | "metrics_gists"
        | "metrics_habits" => parse_achievements_theme(theme).is_some(),
        "hero" => find_hero_theme(theme).is_some(),
        "chat" => ChatTheme::parse(theme).is_some(),
        // arcade reads its theme from the options string
        _ => true,
    }
}

/// card name -> example file
const CARDS: [(&str, &str); 22] = [
    ("activity", "activity.yml"),
    ("contributors", "contributors.yml"),
    ("overview", "overview.yml"),
    ("languages", "languages.yml"),
    ("graph", "graph.yml"),
    ("streak", "streak.yml"),
    ("stats", "stats.yml"),
    ("pin", "pin.yml"),
    ("gist", "gist.yml"),
    ("trophy", "trophy.yml"),
    ("hero", "hero.yml"),
    ("arcade", "arcade.yml"),
    ("chat", "chat.yml"),
    ("metrics_achievements", "metrics/achievements.yml"),
    ("metrics_activity", "metrics/activity.yml"),
    ("metrics_calendar", "metrics/calendar.yml"),
    ("metrics_code", "metrics/code.yml"),
    ("metrics_contributors", "metrics/contributors.yml"),
    ("metrics_discussions", "metrics/discussions.yml"),
    ("metrics_followup", "metrics/followup.yml"),
    ("metrics_gists", "metrics/gists.yml"),
    ("metrics_habits", "metrics/habits.yml"),
];

fn example(file: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(file)
}

#[test]
fn every_card_has_its_own_example_workflow() {
    for (card, file) in CARDS {
        let path = example(file);
        assert!(path.exists(), "examples/{file} is missing for card {card}");
        let steps = steps(&path);
        assert!(steps.len() >= 5, "{file}: expected one step per option");
        for step in &steps {
            assert_eq!(
                step.card, card,
                "{file}: step '{}' uses another card",
                step.name
            );
        }
    }
    assert!(example("chat-card.yml").exists());
}

#[test]
fn every_option_in_the_examples_is_accepted_by_its_parser() {
    let mut checked = 0;
    for (_, file) in CARDS.iter().chain([("chat", "chat-card.yml")].iter()) {
        for step in steps(&example(file)) {
            for (key, value) in &step.options {
                // an option that holds JSON or messages is not a query string
                if key == "chat_messages" || key == "chat_file" {
                    continue;
                }
                parse_options(key, value).unwrap_or_else(|e| {
                    panic!("{file}: step '{}' {key}={value} -> {e}", step.name)
                });
                checked += 1;
            }
        }
    }
    assert!(checked > 100, "only {checked} options were checked");
}

#[test]
fn every_theme_in_the_examples_exists() {
    for (card, file) in CARDS {
        for step in steps(&example(file)) {
            if let Some(theme) = &step.theme {
                assert!(
                    theme_is_known(card, theme),
                    "{file}: step '{}' uses unknown theme {theme}",
                    step.name
                );
            }
        }
    }
}

#[test]
fn steps_in_one_example_never_write_the_same_file() {
    for (_, file) in CARDS {
        let mut seen = HashSet::new();
        for step in steps(&example(file)) {
            assert!(
                !step.filename.is_empty(),
                "{file}: '{}' has no filename",
                step.name
            );
            assert!(
                seen.insert(step.filename.clone()),
                "{file}: {} is written by two steps",
                step.filename
            );
        }
    }
}

/// Parsers skip names they do not know, so a typo like `hide_progres=true` would pass.
/// Every name used in an example must therefore be written in the card's documentation.
#[test]
fn every_option_name_in_the_examples_is_documented() {
    let docs = |card: &str| -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs");
        // `metrics_<name>` is documented in cards/metrics/<name>.md
        let page = card.replace("metrics_", "metrics/");
        let mut text = fs::read_to_string(root.join("cards").join(format!("{page}.md"))).unwrap();
        // shared options are described in these pages
        for shared in ["themes-and-colors.md", "cards/locales.md"] {
            text.push_str(&fs::read_to_string(root.join(shared)).unwrap());
        }
        text
    };
    for (card, file) in CARDS.iter().chain([("chat", "chat-card.yml")].iter()) {
        let docs = docs(card);
        for step in steps(&example(file)) {
            for (key, value) in &step.options {
                if key == "chat_messages" || key == "chat_file" {
                    continue;
                }
                for (name, _) in form_urlencoded::parse(value.as_bytes()) {
                    assert!(
                        docs.contains(&format!("`{name}`")),
                        "{file}: step '{}' uses {name}, which docs/cards/{card}.md does not describe",
                        step.name
                    );
                }
            }
        }
    }
}
