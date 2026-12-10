use std::str::FromStr;

use chrono::{Duration, TimeZone, Utc};
use repobeats::{
    card::{
        ACTIVITY_THEMES, ActivityTheme, CONTRIBUTORS_THEMES, CardKind, CardOptions, CardRenderer,
        CardSize, ContributorsTheme, LanguagesOptions, OVERVIEW_THEMES, OverviewTheme, PeriodDays,
        SvgCardRenderer, activity_theme_ids, contributors_theme_ids, overview_theme_ids,
        parse_activity_theme, parse_contributors_theme, parse_overview_theme, render_contributors,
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
fn card_kinds_parse_and_default_to_activity() {
    assert_eq!(CardKind::default(), CardKind::Activity);
    for (name, kind) in [
        ("activity", CardKind::Activity),
        ("languages", CardKind::Languages),
        ("contributors", CardKind::Contributors),
        ("overview", CardKind::Overview),
        ("graph", CardKind::Graph),
        ("stats", CardKind::Stats),
        ("pin", CardKind::Pin),
    ] {
        assert_eq!(
            serde_json::from_value::<CardKind>(json!(name)).unwrap(),
            kind
        );
    }
    assert!(serde_json::from_value::<CardKind>(json!("pie")).is_err());
}

#[test]
fn every_theme_renders_its_card_with_its_own_background() {
    let overview = RepoOverview::from_json(
        repository(),
        Utc::now(),
        &json!({"stargazers_count": 3}),
        None,
    );
    let options = CardOptions::default();
    let has_background = |svg: &str, background: &str, id: &str| {
        assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"), "{id}");
        // A color written as `#rrggbb` is the fill behind the card.
        if background.starts_with('#') {
            assert!(
                flat(svg).contains(&format!("fill=\"{background}\"")),
                "{id}"
            );
        }
    };
    for theme in ACTIVITY_THEMES {
        let svg = SvgCardRenderer
            .render(&snapshot(), options, theme, ActivityTheme::default_theme())
            .unwrap();
        has_background(&svg, theme.background, theme.id);
    }
    for theme in CONTRIBUTORS_THEMES {
        let svg = render_contributors(
            &snapshot(),
            options,
            theme,
            ContributorsTheme::default_theme(),
        )
        .unwrap();
        has_background(&svg, theme.background, theme.id);
    }
    for theme in OVERVIEW_THEMES {
        let svg = render_overview(&overview, options, theme, OverviewTheme::default_theme());
        has_background(&svg, theme.background, theme.id);
    }
    // The languages card has a list of its own, drawn in its own test.
    let languages = render_languages(
        &repository(),
        &[("Rust".into(), 10)],
        options,
        &LanguagesOptions::default(),
    );
    assert!(languages.starts_with("<svg") && languages.ends_with("</svg>"));
    // Light keeps the original header color.
    let light = SvgCardRenderer
        .render(&snapshot(), options, ActivityTheme::default_theme())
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
    let svg = render_contributors(
        &snapshot(),
        CardOptions::default(),
        ContributorsTheme::default_theme(),
    )
    .unwrap();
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
    let svg = render_contributors(&snapshot(), year, ContributorsTheme::default_theme()).unwrap();
    let svg = flat(&svg);
    assert!(svg.contains("3 contributors · 65 contributions · last 365 days"));
    assert!(svg.find("old-timer").unwrap() < svg.find(">recent<").unwrap());
}

#[test]
fn contributors_card_reports_empty_periods_and_short_history() {
    let mut empty = snapshot();
    empty.contributors.clear();
    let svg = render_contributors(
        &empty,
        CardOptions::default(),
        ContributorsTheme::default_theme(),
    )
    .unwrap();
    let svg = flat(&svg);
    assert!(svg.contains("No activity in this period"));

    let mut short = snapshot();
    short.current.truncate(10);
    assert!(
        render_contributors(
            &short,
            CardOptions::default(),
            ContributorsTheme::default_theme()
        )
        .is_err()
    );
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
    let svg = render_contributors(
        &many,
        CardOptions::default(),
        ContributorsTheme::default_theme(),
    )
    .unwrap();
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
    let svg = render_overview(
        &overview,
        CardOptions::default(),
        parse_overview_theme("nord").unwrap(),
    );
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
    let svg = render_overview(
        &overview,
        CardOptions::default(),
        OverviewTheme::default_theme(),
    );
    let svg = flat(&svg);
    assert!(svg.contains(">none<"));
    assert!(svg.contains(">n/a<"));

    let none = RepoOverview::from_json(repository(), Utc::now(), &json!({}), None);
    assert!(
        flat(&render_overview(
            &none,
            CardOptions::default(),
            OverviewTheme::default_theme()
        ))
        .contains(">None<")
    );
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
            OverviewTheme::default_theme(),
        );
        let svg = flat(&svg);
        assert!(svg.contains(&format!("width=\"{width}\"")));
        assert!(svg.contains("viewBox=\"0 0 814 "));
    }
}

/// Custom colors replace the theme on the overview card.
#[test]
fn custom_colors_replace_the_overview_theme() {
    let overview = RepoOverview::from_json(
        repository(),
        Utc::now(),
        &json!({"stargazers_count": 3}),
        None,
    );
    let custom = CardOptions {
        colors: Some("#010203,#aabbcc,#ddeeff,#ffffff".parse().unwrap()),
        ..CardOptions::default()
    };
    let svg = flat(&render_overview(
        &overview,
        custom,
        OverviewTheme::default_theme(),
    ));
    assert!(svg.contains("#010203"));
}

/// The languages card reads its own list, so a graph theme it has no copy of
/// is refused and a theme it has is drawn.
#[test]
fn the_languages_card_has_its_own_themes() {
    assert!(LanguagesOptions::from_query("theme=sunset").is_err());
    // The overview card has its own list of seven too.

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

/// Each repository card reads its own list: its own names, strictly, and
/// nothing from the graph's list.
#[test]
fn repository_cards_parse_their_own_names_only() {
    fn check<T: 'static>(
        themes: &'static [T],
        id: fn(&T) -> &'static str,
        parse: fn(&str) -> Option<&'static T>,
        ids: fn() -> String,
    ) {
        for theme in themes {
            assert_eq!(parse(id(theme)).map(id), Some(id(theme)));
            assert!(ids().contains(id(theme)));
        }
        // No case folding for the card's own names, and no graph-only theme.
        assert!(parse("Dracula").is_none());
        assert!(parse("nope").is_none());
        assert!(parse("radical").is_none());
    }
    check(
        ACTIVITY_THEMES,
        |theme| theme.id,
        parse_activity_theme,
        activity_theme_ids,
    );
    check(
        CONTRIBUTORS_THEMES,
        |theme| theme.id,
        parse_contributors_theme,
        contributors_theme_ids,
    );
    check(
        OVERVIEW_THEMES,
        |theme| theme.id,
        parse_overview_theme,
        overview_theme_ids,
    );
}

fn styled(query: &str) -> CardOptions {
    CardOptions {
        style: repobeats::card::CardStyle::from_query(query).unwrap(),
        ..CardOptions::default()
    }
}

/// The colors of the parts (the Advanced options) replace those of the theme
/// on the three cards that share them.
#[test]
fn the_colors_of_the_parts_replace_the_theme_on_the_shared_cards() {
    let query = "bg_color=010203&title_color=aa0001&text_color=aa0002&muted_color=aa0003\
                 &panel_color=aa0004&border_color=aa0005&primary_color=aa0006\
                 &secondary_color=aa0007&tertiary_color=aa0008";
    let overview = RepoOverview::from_json(
        repository(),
        Utc::now(),
        &json!({"stargazers_count": 3, "description": "d"}),
        None,
    );
    let cards = [
        (
            "activity",
            SvgCardRenderer
                .render(&snapshot(), styled(query), ActivityTheme::default_theme())
                .unwrap(),
        ),
        (
            "contributors",
            render_contributors(
                &snapshot(),
                styled(query),
                ContributorsTheme::default_theme(),
            )
            .unwrap(),
        ),
        (
            "overview",
            render_overview(&overview, styled(query), OverviewTheme::default_theme()),
        ),
    ];
    for (name, svg) in cards {
        let svg = flat(&svg);
        // only the overview card draws plain body text, so it has no `text` color
        let used = if name != "overview" {
            vec!["#010203", "#aa0001", "#aa0003", "#aa0004", "#aa0005"]
        } else {
            vec![
                "#010203", "#aa0001", "#aa0002", "#aa0003", "#aa0004", "#aa0005",
            ]
        };
        for color in used {
            assert!(svg.contains(color), "{name} lacks {color}");
        }
        assert!(!svg.contains("<linearGradient id=\"bg\""), "{name}");
    }
    // the series and tiles take the primary, secondary and tertiary colors
    let overview = flat(&render_overview(
        &overview_for_tiles(),
        styled(query),
        OverviewTheme::default_theme(),
    ));
    for color in ["#aa0006", "#aa0007", "#aa0008"] {
        assert!(overview.contains(color), "overview lacks {color}");
    }
    let activity = flat(
        &SvgCardRenderer
            .render(&snapshot(), styled(query), ActivityTheme::default_theme())
            .unwrap(),
    );
    for color in ["#aa0006", "#aa0007", "#aa0008"] {
        assert!(activity.contains(color), "activity lacks {color}");
    }
}

fn overview_for_tiles() -> RepoOverview {
    RepoOverview::from_json(
        repository(),
        Utc::now(),
        &json!({"stargazers_count": 3}),
        None,
    )
}

#[test]
fn a_gradient_background_is_declared_and_used_on_the_shared_cards() {
    let query = "bg_color=35,4158d0,c850c0,ffcc70";
    let overview = overview_for_tiles();
    let cards = [
        flat(
            &SvgCardRenderer
                .render(&snapshot(), styled(query), ActivityTheme::default_theme())
                .unwrap(),
        ),
        flat(
            &render_contributors(
                &snapshot(),
                styled(query),
                ContributorsTheme::default_theme(),
            )
            .unwrap(),
        ),
        flat(&render_overview(
            &overview,
            styled(query),
            OverviewTheme::default_theme(),
        )),
    ];
    for svg in cards {
        assert!(svg.contains("<linearGradient id=\"bg\" gradientTransform=\"rotate(35)\""));
        let start = svg.find("<linearGradient id=\"bg\"").unwrap();
        let end = start + svg[start..].find("</linearGradient>").unwrap();
        assert_eq!(svg[start..end].matches("<stop ").count(), 3);
        assert!(svg.contains("fill=\"url(#bg)\""));
    }
}

#[test]
fn an_unset_style_changes_nothing() {
    let overview = overview_for_tiles();
    assert_eq!(
        render_overview(&overview, styled(""), OverviewTheme::default_theme()),
        render_overview(
            &overview,
            CardOptions::default(),
            OverviewTheme::default_theme()
        )
    );
}
