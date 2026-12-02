use std::str::FromStr;

use chrono::{Duration, TimeZone, Utc};
use repobeats::{
    card::{
        CardKind, CardOptions, CardRenderer, CardSize, CardTheme, GraphTheme, LanguagesOptions,
        PeriodDays, SvgCardRenderer, card_theme_ids, parse_card_theme, render_contributors,
        render_languages, render_overview,
    },
    domain::RepositoryName,
    model::{ActivitySnapshot, ContributorActivity, DailyActivity, RepoOverview, parse_languages},
};
use serde_json::json;

/// The svg crate puts line breaks around text content; SVG ignores them.
fn flat(svg: &str) -> String {
    svg.replace('\n', "")
}

fn repository() -> RepositoryName {
    RepositoryName::from_str("acme/widgets").unwrap()
}

fn options(theme: CardTheme) -> CardOptions {
    CardOptions {
        theme,
        ..CardOptions::default()
    }
}

fn snapshot() -> ActivitySnapshot {
    let mut recent = vec![0; 365];
    recent[360..].fill(2); // 10 contributions in the last 5 days
    let mut old = vec![0; 365];
    old[10] = 50; // lots of activity, but long ago
    let mut mid = vec![0; 365];
    mid[340] = 4;
    mid[364] = 1;
    ActivitySnapshot {
        repository: repository(),
        generated_at: Utc.with_ymd_and_hms(2026, 11, 3, 0, 0, 0).unwrap(),
        current: vec![DailyActivity::default(); 365],
        previous: vec![DailyActivity::default(); 365],
        contributors: vec![
            ContributorActivity {
                name: "old-timer".into(),
                total: 50,
                days: old,
            },
            ContributorActivity {
                name: "mid<dle>".into(),
                total: 5,
                days: mid,
            },
            ContributorActivity {
                name: "recent".into(),
                total: 10,
                days: recent,
            },
        ],
    }
}

#[test]
fn themes_parse_from_kebab_case_names() {
    for (name, theme) in [
        ("light", CardTheme::Light),
        ("dark", CardTheme::Dark),
        ("github-dimmed", CardTheme::GithubDimmed),
        ("dracula", CardTheme::Dracula),
        ("nord", CardTheme::Nord),
        ("tokyo-night", CardTheme::TokyoNight),
        ("solarized-light", CardTheme::SolarizedLight),
    ] {
        assert_eq!(
            serde_json::from_value::<CardTheme>(json!(name)).unwrap(),
            theme
        );
    }
    assert!(serde_json::from_value::<CardTheme>(json!("nope")).is_err());
    assert_eq!(CardTheme::ALL.len(), 7);
}

#[test]
fn card_kinds_parse_and_default_to_activity() {
    assert_eq!(CardKind::default(), CardKind::Activity);
    for (name, kind) in [
        ("activity", CardKind::Activity),
        ("languages", CardKind::Languages),
        ("contributors", CardKind::Contributors),
        ("overview", CardKind::Overview),
        ("graph", CardKind::Graph),
    ] {
        assert_eq!(
            serde_json::from_value::<CardKind>(json!(name)).unwrap(),
            kind
        );
    }
    assert!(serde_json::from_value::<CardKind>(json!("pie")).is_err());
}

#[test]
fn every_theme_renders_every_card_with_its_own_background() {
    let backgrounds = [
        (CardTheme::GithubDimmed, "#22272e"),
        (CardTheme::Dracula, "#282a36"),
        (CardTheme::Nord, "#2e3440"),
        (CardTheme::TokyoNight, "#1a1b26"),
        (CardTheme::SolarizedLight, "#fdf6e3"),
    ];
    let overview = RepoOverview::from_json(
        repository(),
        Utc::now(),
        &json!({"stargazers_count": 3}),
        None,
    );
    for theme in CardTheme::ALL {
        let options = options(theme);
        let cards = [
            SvgCardRenderer.render(&snapshot(), options).unwrap(),
            render_contributors(&snapshot(), options).unwrap(),
            render_languages(
                &repository(),
                &[("Rust".into(), 10)],
                options,
                &LanguagesOptions::default(),
            ),
            render_overview(&overview, options),
        ];
        for svg in cards {
            assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
        }
    }
    for (theme, color) in backgrounds {
        let svg = SvgCardRenderer.render(&snapshot(), options(theme)).unwrap();
        let svg = flat(&svg);
        assert!(svg.contains(&format!("fill=\"{color}\"")), "{theme:?}");
    }
    // Light and dark keep the original header color.
    let light = SvgCardRenderer
        .render(&snapshot(), options(CardTheme::Light))
        .unwrap();
    assert!(light.contains("fill=\"#ec4899\""));
}

#[test]
fn parse_languages_sorts_by_bytes_and_ignores_junk() {
    let parsed = parse_languages(&json!({"Go": 5, "Rust": 90, "Zig": 5, "Empty": 0, "Bad": "x"}));
    assert_eq!(
        parsed,
        vec![
            ("Rust".to_owned(), 90),
            ("Go".to_owned(), 5),
            ("Zig".to_owned(), 5)
        ]
    );
    assert!(parse_languages(&json!(null)).is_empty());
}

#[test]
fn contributors_card_ranks_by_the_selected_period() {
    let svg = render_contributors(&snapshot(), options(CardTheme::Light)).unwrap();
    let svg = flat(&svg);
    // 30-day window: recent (10) > mid (5); old-timer is outside the window.
    assert!(svg.contains("2 contributors · 15 contributions · last 30 days"));
    assert!(!svg.contains("old-timer"));
    let recent = svg.find(">recent<").unwrap();
    let middle = svg.find("mid&lt;dle&gt;").unwrap();
    assert!(recent < middle);
    assert!(svg.contains("10 (66.7%)"));
    assert!(svg.contains("5 (33.3%)"));

    // A year window includes everyone, ordered by total.
    let year = CardOptions {
        period: PeriodDays::YEAR,
        ..CardOptions::default()
    };
    let svg = render_contributors(&snapshot(), year).unwrap();
    let svg = flat(&svg);
    assert!(svg.contains("3 contributors · 65 contributions · last 365 days"));
    assert!(svg.find("old-timer").unwrap() < svg.find(">recent<").unwrap());
}

#[test]
fn contributors_card_reports_empty_periods_and_short_history() {
    let mut empty = snapshot();
    empty.contributors.clear();
    let svg = render_contributors(&empty, CardOptions::default()).unwrap();
    let svg = flat(&svg);
    assert!(svg.contains("No activity in this period"));

    let mut short = snapshot();
    short.current.truncate(10);
    assert!(render_contributors(&short, CardOptions::default()).is_err());
}

#[test]
fn contributors_card_lists_at_most_ten_people() {
    let mut many = snapshot();
    many.contributors = (0..14)
        .map(|index| {
            let mut days = vec![0; 365];
            days[364] = 20 - index;
            ContributorActivity {
                name: format!("user{index:02}"),
                total: 20 - index,
                days,
            }
        })
        .collect();
    let svg = render_contributors(&many, CardOptions::default()).unwrap();
    let svg = flat(&svg);
    assert!(svg.contains("14 contributors"));
    assert!(svg.contains("user09") && !svg.contains("user10"));
}

#[test]
fn overview_card_formats_counts_and_dates() {
    let now = Utc.with_ymd_and_hms(2026, 11, 3, 12, 0, 0).unwrap();
    let body = json!({
        "description": "Fast <widgets> & more",
        "stargazers_count": 12_345,
        "forks_count": 987,
        "open_issues_count": 42,
        "subscribers_count": 1_500_000,
        "license": {"spdx_id": "MIT", "name": "MIT License"},
        "language": "Rust",
        "pushed_at": (now - Duration::days(3)).to_rfc3339(),
    });
    let overview = RepoOverview::from_json(repository(), now, &body, Some("v1.2.3".into()));
    let svg = render_overview(&overview, options(CardTheme::Nord));
    let svg = flat(&svg);

    for expected in [
        "acme/widgets",
        "Fast &lt;widgets&gt; &amp; more",
        ">12.3k<",
        ">987<",
        ">42<",
        ">1.5M<",
        ">MIT<",
        ">Rust<",
        ">3 days ago<",
        ">v1.2.3<",
    ] {
        assert!(svg.contains(expected), "missing {expected}");
    }
}

#[test]
fn overview_falls_back_gracefully_when_fields_are_missing() {
    let body = json!({"license": {"spdx_id": "NOASSERTION", "name": "Other"}});
    let overview = RepoOverview::from_json(repository(), Utc::now(), &body, None);
    assert_eq!(overview.license.as_deref(), Some("Other"));
    let svg = render_overview(&overview, CardOptions::default());
    let svg = flat(&svg);
    assert!(svg.contains(">none<"));
    assert!(svg.contains(">n/a<"));

    let none = RepoOverview::from_json(repository(), Utc::now(), &json!({}), None);
    assert!(flat(&render_overview(&none, CardOptions::default())).contains(">None<"));
}

#[test]
fn the_overview_card_scales_with_size() {
    let overview = RepoOverview::from_json(repository(), Utc::now(), &json!({}), None);
    for (size, width) in [
        (CardSize::Small, 610),
        (CardSize::Medium, 814),
        (CardSize::Large, 1221),
    ] {
        let svg = render_overview(
            &overview,
            CardOptions {
                size,
                ..CardOptions::default()
            },
        );
        let svg = flat(&svg);
        assert!(svg.contains(&format!("width=\"{width}\"")));
        assert!(svg.contains("viewBox=\"0 0 814 "));
    }
}

/// Every theme in the graph's list can be asked for on the activity,
/// contributors and overview cards and parses there, so the themes taken from
/// github-readme-activity-graph work on all of them.
#[test]
fn every_graph_theme_is_accepted_and_drawn_by_the_repository_cards() {
    use repobeats::card::GRAPH_THEMES;
    let overview = RepoOverview::from_json(repository(), Utc::now(), &json!({}), None);
    for theme in GRAPH_THEMES {
        let (own, shared) = parse_card_theme(CardKind::Contributors, theme.id)
            .unwrap_or_else(|| panic!("{} is not accepted", theme.id));
        let options = CardOptions {
            theme: own,
            shared_theme: shared,
            ..CardOptions::default()
        };
        for svg in [
            SvgCardRenderer.render(&snapshot(), options).unwrap(),
            render_contributors(&snapshot(), options).unwrap(),
            render_overview(&overview, options),
        ] {
            assert!(
                svg.starts_with("<svg") || svg.contains("<svg"),
                "{}",
                theme.id
            );
        }
    }
}

/// A theme only the graph has (not in `CardTheme`) is drawn by the activity and
/// contributors cards, so a theme added to `GRAPH_THEMES` needs no card code.
#[test]
fn a_graph_only_theme_is_drawn_by_every_repository_card() {
    let sunset = GraphTheme {
        id: "sunset",
        name: "Sunset",
        background: "#2b1055",
        border: "#7597de",
        text: "#fde2e4",
        title: "#ff9a8b",
        line: "#ff6a88",
        point: "#ffd166",
        area: "#ff6a88",
    };
    let options = CardOptions {
        shared_theme: Some(sunset),
        ..CardOptions::default()
    };
    let overview = RepoOverview::from_json(
        repository(),
        Utc::now(),
        &json!({"stargazers_count": 3}),
        None,
    );
    let cards = [
        SvgCardRenderer.render(&snapshot(), options).unwrap(),
        render_contributors(&snapshot(), options).unwrap(),
    ];
    // Every card shows the background. The accent appears on the activity card
    // and the contributors card shows the background, as with any built-in theme.
    // The languages, streak and overview cards have their own themes and do
    // not follow the graph.
    let expected = ["#ff9a8b", "#2b1055"];
    for (index, (svg, color)) in cards.into_iter().zip(expected).enumerate() {
        let svg = flat(&svg);
        assert!(svg.contains("#2b1055"), "card {index}: background missing");
        assert!(svg.contains(color), "card {index}: {color} missing");
    }
    // Custom colors still replace any theme.
    let custom = CardOptions {
        colors: Some("#010203,#aabbcc,#ddeeff,#ffffff".parse().unwrap()),
        ..options
    };
    let svg = flat(&render_overview(&overview, custom));
    assert!(svg.contains("#010203") && !svg.contains("#2b1055"));
}

/// The languages card reads its own list, so a graph theme it has no copy of
/// is refused and a theme it has is drawn.
#[test]
fn the_languages_card_has_its_own_themes() {
    assert!(LanguagesOptions::from_query("theme=sunset").is_err());
    assert!(parse_card_theme(CardKind::Languages, "dracula").is_some());
    // The overview card has its own list of seven too.
    assert!(parse_card_theme(CardKind::Overview, "dracula").is_some());
    assert!(parse_card_theme(CardKind::Overview, "radical").is_none());
    let languages = [("Rust".into(), 10)];
    let draw = |query: &str| {
        flat(&render_languages(
            &repository(),
            &languages,
            CardOptions::default(),
            &LanguagesOptions::from_query(query).unwrap(),
        ))
    };
    assert!(draw("theme=dracula").contains("#282a36"));
    assert_ne!(draw("layout=donut"), draw("layout=list"));
    assert_ne!(draw("layout=bar"), draw("layout=list"));
}

#[test]
fn card_themes_parse_their_own_names_first() {
    for kind in [
        CardKind::Activity,
        CardKind::Languages,
        CardKind::Contributors,
        CardKind::Overview,
    ] {
        for theme in CardTheme::ALL {
            assert_eq!(parse_card_theme(kind, &theme.id()), Some((theme, None)));
        }
        // Same strictness as before: no case folding for the card's own names.
        assert_eq!(parse_card_theme(kind, "Dracula"), None);
        assert_eq!(parse_card_theme(kind, "nope"), None);
        for theme in CardTheme::ALL {
            assert!(card_theme_ids(kind).contains(&theme.id()));
        }
    }
    // The graph is not a repository card and reads its own list elsewhere.
    assert!(!CardKind::Graph.shares_graph_themes());
}
