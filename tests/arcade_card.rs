use chrono::{Days, NaiveDate};
use repobeats::{
    card::{ARCADE_THEMES, ArcadeOptions, CardOptions, render_arcade},
    model::ContributionCalendar,
};

const QUERIES: [&str; 23] = [
    "game=crane",
    "game=crane&view=3d",
    "game=crane&fill=columns&speed=4",
    "game=crane&pick=multiple",
    "game=crane&pick=single",
    "game=crane&pick=single&view=3d",
    "game=crane&pick=single&view=3d&fill=columns&speed=4",
    "game=snake",
    "game=bricks",
    "game=pacman",
    "game=pacman&speed=4&seed=3",
    "game=tetris",
    "game=tetris&speed=0.25&seed=3",
    "game=race",
    "game=race&speed=4",
    "game=fishing",
    "game=fishing&speed=4&seed=3",
    "game=forest",
    "game=forest&speed=4&seed=3",
    "game=aquarium",
    "game=aquarium&speed=4&seed=3",
    "game=city",
    "game=city&speed=4&seed=3",
];

fn calendar(days: u64, count: impl Fn(u64) -> u32) -> ContributionCalendar {
    let first = NaiveDate::from_ymd_opt(2025, 3, 5).unwrap();
    ContributionCalendar {
        login: "octocat".into(),
        name: None,
        days: (0..days)
            .map(|i| (first + Days::new(i), count(i)))
            .collect(),
    }
}

fn draw(data: &ContributionCalendar, query: &str, card: CardOptions) -> String {
    render_arcade(data, card, &ArcadeOptions::from_query(query).unwrap())
}

/// `keyTimes` must run from 0 to 1 without going back, or the browser drops
/// the animation.
fn assert_timelines_are_valid(svg: &str, query: &str) {
    for part in svg.split("keyTimes=\"").skip(1) {
        let times: Vec<f64> = part
            .split('"')
            .next()
            .unwrap()
            .split(';')
            .map(|time| time.parse().unwrap())
            .collect();
        assert_eq!(times.first(), Some(&0.0), "{query}");
        assert_eq!(times.last(), Some(&1.0), "{query}");
        assert!(times.windows(2).all(|pair| pair[0] <= pair[1]), "{query}");
    }
    assert!(!svg.contains("NaN"), "{query}");
}

#[test]
fn every_game_draws_full_sparse_and_empty_years() {
    let calendars = [
        calendar(365, |i| (i % 5) as u32),
        calendar(365, |_| 9),
        calendar(365, |_| 0),
        calendar(1, |_| 3),
        calendar(0, |_| 0),
    ];
    for data in &calendars {
        for query in QUERIES {
            let svg = draw(data, query, CardOptions::default());
            assert!(
                svg.starts_with("<svg") && svg.ends_with("</svg>"),
                "{query}"
            );
            assert!(svg.contains("width=\"814\""), "{query}");
            assert_timelines_are_valid(&svg, query);
        }
    }
}

#[test]
fn a_seed_always_draws_the_same_card() {
    let data = calendar(365, |i| (i % 3) as u32);
    for query in QUERIES {
        let card = CardOptions::default();
        assert_eq!(draw(&data, query, card), draw(&data, query, card));
    }
    let card = CardOptions::default();
    assert_ne!(draw(&data, "seed=1", card), draw(&data, "seed=2", card),);
}

#[test]
fn animate_false_writes_a_still_card() {
    let data = calendar(365, |i| (i % 4) as u32);
    let still = CardOptions {
        animate: false,
        ..CardOptions::default()
    };
    for query in QUERIES {
        let svg = draw(&data, query, still);
        assert!(!svg.contains("<animate"), "{query}");
    }
}

#[test]
fn the_github_themes_use_githubs_colors() {
    let data = calendar(365, |i| (i % 9) as u32);
    let card = CardOptions::default();
    for (theme, colors) in [
        ("github", ["#9be9a8", "#216e39", "#0e4429", "#39d353"]),
        (
            "github-halloween",
            ["#ffee4a", "#03001c", "#631c03", "#fddf68"],
        ),
    ] {
        let svg = draw(&data, &format!("theme={theme}"), card);
        for color in colors {
            assert!(svg.contains(color), "{theme} {color}");
        }
        // empty plus four levels, like GitHub, on the calendar and in the legend
        assert!(
            !svg.contains(r#"<g class="blk"><rect class="l5""#),
            "{theme}"
        );
        assert_eq!(svg.matches(r#"width="15" height="15""#).count(), 5);
    }
}

#[test]
fn every_theme_is_accepted_and_the_login_is_escaped() {
    let mut data = calendar(30, |_| 1);
    data.login = "<a&b>".into();
    for theme in &ARCADE_THEMES {
        let svg = draw(
            &data,
            &format!("theme={}", theme.id),
            CardOptions::default(),
        );
        assert!(svg.contains(theme.palette.bg), "{}", theme.id);
        assert!(svg.contains("&lt;a&amp;b&gt;") && !svg.contains("<a&b>"));
    }
}

#[test]
fn single_pick_stacks_one_block_per_level_and_ends_on_the_real_colour() {
    // counts 1..=40 so every level of the theme shows up
    let data = calendar(120, |i| 1 + (i % 40) as u32);
    for view in ["flat", "3d"] {
        let whole = draw(
            &data,
            &format!("game=crane&view={view}&pick=multiple"),
            CardOptions::default(),
        );
        let single = draw(
            &data,
            &format!("game=crane&view={view}&pick=single"),
            CardOptions::default(),
        );
        let blocks = |svg: &str| svg.matches("class=\"blk\"").count();
        // one block per day when a whole day is carried, several when stacked
        assert_eq!(blocks(&whole), 120, "{view}");
        assert!(blocks(&single) > blocks(&whole), "{view}");
        assert_timelines_are_valid(&single, view);
        // the finished card is the same calendar, so the top level is the same
        let still = |query: &str| {
            draw(
                &data,
                query,
                CardOptions {
                    animate: false,
                    ..CardOptions::default()
                },
            )
        };
        assert_eq!(
            still(&format!("game=crane&view={view}&pick=single")),
            still(&format!("game=crane&view={view}&pick=multiple")),
            "{view}"
        );
    }
}

#[test]
fn single_pick_never_carries_more_blocks_than_contributions() {
    // one contribution a day is one block a day, whatever the level cuts say
    let data = calendar(30, |_| 1);
    let whole = draw(&data, "game=crane&pick=multiple", CardOptions::default());
    let single = draw(&data, "game=crane&pick=single", CardOptions::default());
    assert_eq!(
        whole.matches("class=\"blk\"").count(),
        single.matches("class=\"blk\"").count()
    );
}

/// One day of every kind of year the games must survive.
fn busy_year() -> ContributionCalendar {
    calendar(365, |i| 1 + ((i * 7) % 23) as u32)
}

#[test]
fn pacman_has_four_ghosts_and_leaves_the_calendar_intact() {
    let data = busy_year();
    let svg = draw(&data, "game=pacman", CardOptions::default());
    assert_eq!(svg.matches("#ffd60a").count(), 1, "one Pac-Man");
    for ghost in ["#ff4d4d", "#ffb8de", "#22d3ee", "#ffb347"] {
        assert_eq!(
            svg.matches(&format!("fill=\"{ghost}\"")).count(),
            1,
            "{ghost}"
        );
    }
    // every active day is a dot to eat
    assert_eq!(svg.matches("class=\"blk\"").count(), 365);
}

#[test]
fn tetris_drops_whole_pieces_above_the_calendar() {
    let data = busy_year();
    let svg = draw(&data, "game=tetris", CardOptions::default());
    // four blocks per piece, so the number of blocks is a multiple of four
    let blocks = svg
        .matches("width=\"17\" height=\"17\" rx=\"3\" fill=\"#")
        .count();
    assert!(blocks > 0 && blocks.is_multiple_of(4), "{blocks} blocks");
    assert!(svg.contains("<animateTransform"));
    // no active days, no pieces
    let empty = draw(&calendar(365, |_| 0), "game=tetris", CardOptions::default());
    assert!(!empty.contains("width=\"17\" height=\"17\" rx=\"3\" fill=\"#"));
}

#[test]
fn the_busiest_weekday_wins_the_race() {
    // 2025-03-05 is a Wednesday, so every 7th day (i % 7 == 2) is a Friday
    let friday = |i: u64| if i % 7 == 2 { 20 } else { 1 };
    let svg = draw(&calendar(365, friday), "game=race", CardOptions::default());
    assert!(
        svg.contains("1st: Fri"),
        "{}",
        &svg[svg.find("1st").unwrap_or(0)..][..20]
    );
    // seven cars
    assert_eq!(svg.matches("rx=\"4.5\"").count(), 7);
    // a year without activity is a photo finish
    let svg = draw(&calendar(365, |_| 0), "game=race", CardOptions::default());
    assert!(svg.contains("photo finish"));
}

#[test]
fn fishing_catches_every_fish_and_the_sea_refills() {
    let data = busy_year();
    let svg = draw(&data, "game=fishing", CardOptions::default());
    // one fish per active day, each one with its own swimming
    assert_eq!(svg.matches("class=\"blk\"").count(), 365);
    assert!(svg.contains("sea-clip"));
    // the boat has a hook for every level
    let nothing = draw(
        &calendar(365, |_| 0),
        "game=fishing",
        CardOptions::default(),
    );
    assert_eq!(nothing.matches("class=\"blk\"").count(), 0);
    assert_timelines_are_valid(&nothing, "game=fishing, empty year");
}

#[test]
fn only_the_crane_has_a_3d_view() {
    for game in [
        "snake", "bricks", "pacman", "tetris", "race", "fishing", "forest", "aquarium",
    ] {
        let error = ArcadeOptions::from_query(&format!("game={game}&view=3d")).unwrap_err();
        assert!(error.to_string().contains("crane"), "{game}");
    }
}

#[test]
fn every_game_follows_the_theme() {
    let data = busy_year();
    for game in [
        "pacman", "tetris", "race", "fishing", "forest", "aquarium", "city",
    ] {
        for theme in &ARCADE_THEMES {
            let svg = draw(
                &data,
                &format!("game={game}&theme={}", theme.id),
                CardOptions::default(),
            );
            assert!(svg.contains(theme.palette.bg), "{game} {}", theme.id);
            assert_timelines_are_valid(&svg, &format!("{game} {}", theme.id));
        }
    }
}

/// Hundreds of contributions a day must not push a card out of shape.
#[test]
fn very_busy_years_still_draw_sane_cards() {
    let calendars = [
        calendar(365, |_| 500),
        calendar(365, |i| (i * 37 % 1000) as u32),
        calendar(365, |i| if i == 100 { 100_000 } else { (i % 3) as u32 }),
        calendar(365, |_| u32::MAX),
    ];
    for data in &calendars {
        for query in QUERIES {
            let svg = draw(data, query, CardOptions::default());
            assert!(svg.ends_with("</svg>"), "{query}");
            assert!(!svg.contains("NaN") && !svg.contains("inf\""), "{query}");
            // GitHub stops showing images over 5 MB
            assert!(svg.len() < 3_000_000, "{query}: {} bytes", svg.len());
            assert_timelines_are_valid(&svg, query);
        }
    }
}

#[test]
fn a_city_tower_stops_at_forty_floors_and_shows_the_number() {
    let data = calendar(30, |i| if i == 10 { 137 } else { 2 });
    let svg = draw(&data, "game=city", CardOptions::default());
    assert!(svg.contains(">137</text>"));
    assert!(svg.contains("137 contributions on"));
    // forty floors of 4.4 is the tallest roof
    assert!(svg.contains("M0 -176.0l14.3"));
    assert!(!svg.contains("M0 -180.4l14.3 11.5l15.9 -4.4l"));
}
