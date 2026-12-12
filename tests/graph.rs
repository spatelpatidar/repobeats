use chrono::{Duration, NaiveDate};
use repobeats::{
    card::{
        ACTIVITY_THEMES, Background, CONTRIBUTORS_THEMES, CardOptions, GRAPH_THEMES, GraphError,
        GraphOptions, GraphRange, GraphTheme, LabelMode, OVERVIEW_THEMES, graph_dates,
        render_graph, render_graph_error,
    },
    domain::parse_username,
    model::ContributionCalendar,
    params::ParamError,
};
use serde_json::json;

fn flat(svg: &str) -> String {
    svg.replace('\n', "")
}

/// The `d` attribute of the data line.
fn line_path(svg: &str) -> &str {
    let end = svg.find("class=\"ct-line\"").expect("no line");
    let start = svg[..end].rfind("d=\"").unwrap() + 3;
    &svg[start..start + svg[start..].find('"').unwrap()]
}

/// No `NaN` or infinity in the drawing. The style block is skipped because it
/// legitimately contains the word `infinite`.
fn assert_finite(svg: &str) {
    let drawing = svg.split("</style>").nth(1).expect("no style block");
    assert!(
        !drawing.contains("NaN") && !drawing.contains("inf"),
        "{drawing}"
    );
}

fn day(month: u32, n: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, month, n).unwrap()
}

fn today() -> NaiveDate {
    day(11, 13)
}

/// 365 days ending today. The last five days have 1, 2, 3, 4, 5 contributions.
fn calendar() -> ContributionCalendar {
    let days = (0..365)
        .map(|back| {
            let date = today() - Duration::days(364 - back);
            let count = if back >= 360 { (back - 359) as u32 } else { 0 };
            (date, count)
        })
        .collect();
    ContributionCalendar {
        login: "octocat".into(),
        name: Some("The Octocat".into()),
        days,
    }
}

/// Like `render`, without the axis titles, so only date labels are counted.
fn render_plain(query: &str) -> String {
    render(&format!("{query}&hide_axis_titles=true"))
}

fn options(query: &str) -> GraphOptions {
    GraphOptions::from_query(query).unwrap()
}

fn render(query: &str) -> String {
    flat(
        &render_graph(
            &calendar(),
            today(),
            CardOptions::default(),
            &options(query),
        )
        .unwrap(),
    )
}

#[test]
fn defaults() {
    let defaults = options("");
    assert_eq!(defaults.range, GraphRange::Last(31));
    assert!(defaults.grid && defaults.smooth && !defaults.area);
    assert_eq!(defaults.height, 420);
}

#[test]
fn parses_every_parameter() {
    let parsed = options(
        "days=14&area=true&grid=off&smooth=0&hide_title=yes&hide_border=1\
         &custom_title=Hello%20there&radius=8&height=400&bg_color=transparent\
         &border_color=%23ff0000&color=FFF&title_color=abc123&line=58a6ff&point=f78166&area_color=00ff00",
    );
    assert_eq!(parsed.range, GraphRange::Last(14));
    assert!(
        parsed.area && !parsed.grid && !parsed.smooth && parsed.hide_title && parsed.hide_border
    );
    assert_eq!(parsed.title.as_deref(), Some("Hello there"));
    assert_eq!((parsed.radius, parsed.height), (8, 400));
    assert_eq!(parsed.colors.background, Some(Background::Transparent));
    assert!(parsed.colors.border.is_some() && parsed.colors.text.is_some());
    assert!(parsed.colors.line.is_some() && parsed.colors.area.is_some());
}

#[test]
fn radius_and_height_are_clamped() {
    let parsed = options("radius=99&height=5000");
    assert_eq!((parsed.radius, parsed.height), (16, 600));
    assert_eq!(options("height=1").height, 200);
}

#[test]
fn empty_and_unknown_parameters_are_ignored() {
    let parsed = options("days=&v=2&unknown=x&area=&username=octocat&theme=");
    assert_eq!(parsed, GraphOptions::default());
}

#[test]
fn bad_values_are_rejected() {
    for query in [
        "days=0",
        "days=366",
        "days=abc",
        "days=-1",
        "area=maybe",
        "line=zzz",
        "line=12345",
        "bg_color=url(x)",
        "from=2026-13-01&to=2026-12-01",
        "radius=-1",
        "height=tall",
    ] {
        assert!(
            GraphOptions::from_query(query).is_err(),
            "{query} should fail"
        );
    }
}

#[test]
fn date_range_needs_both_ends_in_order() {
    assert_eq!(
        GraphOptions::from_query("from=2026-11-01").unwrap_err(),
        ParamError::Missing("to")
    );
    assert_eq!(
        GraphOptions::from_query("to=2026-11-01").unwrap_err(),
        ParamError::Missing("from")
    );
    assert!(matches!(
        GraphOptions::from_query("from=2026-11-05&to=2026-11-01"),
        Err(ParamError::Conflict(_))
    ));
    let parsed = options("days=5&from=2026-11-01&to=2026-11-03");
    assert_eq!(
        parsed.range,
        GraphRange::Between {
            from: day(11, 1),
            to: day(11, 3)
        }
    );
}

#[test]
fn dates_come_from_days_or_the_range() {
    assert_eq!(
        graph_dates(&options("days=7"), today()),
        Ok((day(11, 7), day(11, 13)))
    );
    assert_eq!(
        graph_dates(&options("from=2026-11-01&to=2026-11-03"), today()),
        Ok((day(11, 1), day(11, 3)))
    );
    // 365 days back from 2026-11-13 is 2025-11-14.
    assert!(graph_dates(&options("from=2025-11-14&to=2026-11-13"), today()).is_ok());
    for query in [
        "from=2025-11-13&to=2026-11-13",
        "from=2026-11-10&to=2026-11-14",
    ] {
        assert!(matches!(
            graph_dates(&options(query), today()),
            Err(GraphError::OutsideWindow { .. })
        ));
    }
}

#[test]
fn draws_the_daily_counts() {
    let svg = render("days=5");
    // The point for each day carries its count.
    for (date, count) in [("Nov 9", 1), ("Nov 11", 3), ("Nov 13", 5)] {
        assert!(svg.contains(&format!("<title>{date}: {count}</title>")));
    }
    assert_eq!(points(&svg), 5);
}

/// Labels written under the axis, one text element each.
fn axis_labels(svg: &str) -> usize {
    let plain = svg
        .split("<text")
        .filter(|text| {
            text.contains("class=\"sans label\"")
                && !text.contains("text-anchor=\"end\"")
                && !text.contains("text-anchor=\"middle\"")
        })
        .count();
    plain + svg.matches("class=\"sans micro\"").count()
}

fn grid_lines(svg: &str) -> usize {
    svg.matches("class=\"ct-grid\"").count()
}

/// Grid lines that run up and down: all but the one for each value tick.
fn vertical_grid_lines(svg: &str) -> usize {
    grid_lines(svg) - value_ticks(svg).len()
}

fn points(svg: &str) -> usize {
    svg.matches("class=\"ct-point\"").count()
}

#[test]
fn every_day_is_labeled_with_its_day_of_the_month() {
    // Like the reference: one label under every day, however many days there are.
    for days in [14, 31, 60, 90, 365] {
        let svg = render_plain(&format!("days={days}"));
        assert_eq!(axis_labels(&svg), days, "{days} days");
    }
    let month = render_plain("days=31");
    for number in ["14", "30", "31", "1", "13"] {
        assert!(month.contains(&format!(">{number}</text>")), "{number}");
    }
}

#[test]
fn grid_lines_and_points_are_daily() {
    for days in [1, 14, 31, 90, 365] {
        let svg = render_plain(&format!("days={days}"));
        assert_eq!(vertical_grid_lines(&svg), days, "grid, {days} days");
        assert_eq!(points(&svg), days, "points, {days} days");
    }
    assert_finite(&render_plain("days=365"));
}

#[test]
fn axis_titles_are_drawn_and_can_be_hidden() {
    let svg = render("days=31");
    assert!(svg.contains(">Days</text>") && svg.contains(">Contributions</text>"));
    // The vertical title is written sideways, the horizontal one is not.
    assert!(svg.contains("rotate(-90, 20.00"));
    let plain = render("days=31&hide_axis_titles=true");
    assert!(!plain.contains(">Days</text>") && !plain.contains(">Contributions</text>"));
    assert!(options("hide_axis_titles=1").hide_axis_titles);
    assert!(!options("").hide_axis_titles);
    for query in ["days=14", "days=60", "days=90", "days=365", "height=200"] {
        assert_finite(&render(query));
    }
}

#[test]
fn labels_option_picks_the_style() {
    for (value, mode) in [
        ("auto", LabelMode::Auto),
        ("date", LabelMode::Date),
        ("DATES", LabelMode::Date),
        ("number", LabelMode::Number),
        ("days", LabelMode::Number),
        ("sideways", LabelMode::Sideways),
        ("rotated", LabelMode::Sideways),
        ("none", LabelMode::None),
    ] {
        assert_eq!(options(&format!("labels={value}")).labels, mode, "{value}");
    }
    assert_eq!(options("").labels, LabelMode::Auto);
    assert!(GraphOptions::from_query("labels=weekly").is_err());
}

#[test]
fn each_label_style_is_drawn() {
    let numbers = render_plain("days=31&labels=number");
    assert_eq!(axis_labels(&numbers), 31);
    assert!(numbers.contains(">14</text>") && numbers.contains(">13</text>"));
    let dates = render_plain("days=14&labels=date");
    assert_eq!(axis_labels(&dates), 14);
    assert!(dates.contains(">Nov 9</text>") && dates.contains(">Nov 13</text>"));
    let sideways = render_plain("days=31&labels=sideways");
    assert_eq!(axis_labels(&sideways), 31);
    assert_eq!(sideways.matches("transform=\"rotate(-90").count(), 31);
    // No labels: the grid is still daily.
    let none = render_plain("days=31&labels=none");
    assert_eq!(axis_labels(&none), 0);
    assert_eq!(vertical_grid_lines(&none), 31);
    // `auto` is the default, and writes the day numbers.
    assert_eq!(render("days=31"), render("days=31&labels=auto"));
    assert_eq!(render("days=31"), render("days=31&labels=number"));
    for mode in ["date", "number", "sideways", "none"] {
        for days in [1, 7, 31, 90, 365] {
            assert_finite(&render(&format!("days={days}&labels={mode}")));
        }
    }
}

/// The numbers written on the value axis, top first.
fn value_ticks(svg: &str) -> Vec<u32> {
    let mut ticks = svg
        .split("<text")
        .skip(1)
        .filter(|text| text.contains("text-anchor=\"end\""))
        .filter_map(|text| {
            let content = text.split("</text>").next()?;
            content.rsplit('>').next()?.parse::<u32>().ok()
        })
        .collect::<Vec<_>>();
    ticks.sort_unstable_by(|a, b| b.cmp(a));
    ticks
}

fn render_with_peak(peak: u32, query: &str) -> String {
    let mut busy = calendar();
    busy.days.last_mut().unwrap().1 = peak;
    flat(&render_graph(&busy, today(), CardOptions::default(), &options(query)).unwrap())
}

#[test]
fn value_axis_follows_the_reference() {
    // Default height 420 leaves a 270 unit plot.
    let query = "days=5&labels=none&hide_axis_titles=true";
    // Peak 20: every second number, like github-readme-activity-graph.
    assert_eq!(
        value_ticks(&render_with_peak(20, query)),
        (0..=10).rev().map(|n| n * 2).collect::<Vec<_>>()
    );
    // Peak 15 tops out at 16, in steps of 2.
    let fifteen = value_ticks(&render_with_peak(15, query));
    assert_eq!((fifteen.first(), fifteen.len()), (Some(&16), 9));
    // Peak 5: every number from 0 to 5.
    assert_eq!(
        value_ticks(&render_with_peak(5, query)),
        vec![5, 4, 3, 2, 1, 0]
    );
    // A big peak gets round steps, not a tick per number.
    let big = value_ticks(&render_with_peak(1_234, query));
    assert_eq!(big, vec![1_250, 1_000, 750, 500, 250, 0]);
    // A short graph has less room, so fewer ticks for the same data.
    let short = value_ticks(&render_with_peak(20, &format!("{query}&height=200")));
    assert_eq!(short, vec![20, 10, 0]);
}

#[test]
fn grid_can_be_turned_off() {
    assert_eq!(grid_lines(&render("days=31&grid=false")), 0);
}

#[test]
fn date_range_selects_those_days() {
    let svg = render("from=2026-11-10&to=2026-11-12");
    assert_eq!(points(&svg), 3);
    assert!(svg.contains("<title>Nov 10: 2</title>") && svg.contains("<title>Nov 12: 4</title>"));
    assert!(!svg.contains("<title>Nov 9:") && !svg.contains("<title>Nov 13:"));
}

#[test]
fn days_missing_from_the_calendar_count_as_zero() {
    let mut sparse = calendar();
    sparse.days.retain(|(date, _)| *date != day(11, 12));
    let svg =
        flat(&render_graph(&sparse, today(), CardOptions::default(), &options("days=5")).unwrap());
    assert!(svg.contains("<title>Nov 12: 0</title>"));
}

#[test]
fn single_day_draws_without_a_curve() {
    let svg = render("days=1");
    assert_eq!(points(&svg), 1);
    assert!(!line_path(&svg).contains('C') && !line_path(&svg).contains('L'));
    assert_finite(&svg);
}

#[test]
fn empty_activity_still_has_a_scale() {
    let mut empty = calendar();
    empty.days.iter_mut().for_each(|(_, count)| *count = 0);
    let svg = flat(&render_graph(&empty, today(), CardOptions::default(), &options("")).unwrap());
    assert!(value_ticks(&svg).len() >= 2);
    assert_finite(&svg);
}

#[test]
fn out_of_window_requests_fail() {
    let graph = options("from=2026-11-10&to=2026-11-20");
    assert!(matches!(
        render_graph(&calendar(), today(), CardOptions::default(), &graph),
        Err(GraphError::OutsideWindow { .. })
    ));
}

#[test]
fn title_uses_the_name_then_the_login() {
    assert!(render("days=5").contains("The Octocat's Contribution Graph"));
    let mut anonymous = calendar();
    anonymous.name = None;
    let svg = flat(
        &render_graph(
            &anonymous,
            today(),
            CardOptions::default(),
            &options("days=5"),
        )
        .unwrap(),
    );
    assert!(svg.contains("octocat's Contribution Graph"), "{svg}");
}

#[test]
fn switches_change_the_output() {
    assert!(render("days=5&area=true").contains("class=\"ct-area\""));
    assert!(!render("days=5").contains("class=\"ct-area\""));
    assert!(!render("days=5&hide_title=true").contains("Octocat"));
    let straight = render("days=5&smooth=false");
    assert!(line_path(&straight).contains('L') && !line_path(&straight).contains('C'));
    let curved = render("days=5");
    assert!(line_path(&curved).contains('C') && !line_path(&curved).contains('L'));
    assert!(curved.contains("@keyframes dash") && curved.contains("@keyframes blink"));
    let static_svg = flat(
        &render_graph(
            &calendar(),
            today(),
            CardOptions {
                animate: false,
                ..CardOptions::default()
            },
            &options("days=5"),
        )
        .unwrap(),
    );
    assert!(!static_svg.contains("@keyframes"));
}

#[test]
fn colors_and_theme_apply() {
    let svg = render(
        "days=5&bg_color=010203&line=0a0b0c&point=0d0e0f&border_color=ff0000&hide_title=true",
    );
    for color in ["#010203", "#0a0b0c", "#0d0e0f", "#ff0000"] {
        assert!(svg.contains(color), "missing {color}");
    }
    assert!(render("days=5&hide_border=true").contains(r#"stroke="none""#));
    let dark = render("days=5&theme=radical");
    assert!(dark.contains("#141321"));
}

/// The opening tag of the title text.
fn title_tag(svg: &str) -> &str {
    let class = svg.find(r#"class="sans header""#).expect("no title");
    let start = svg[..class].rfind("<text").unwrap();
    &svg[start..start + svg[start..].find('>').unwrap()]
}

#[test]
fn title_color_falls_back_to_color_then_the_theme() {
    // Like github-readme-activity-graph: `title_color`, then `color`, then the
    // theme. github-light has a black title, so `color` must win over it.
    let themed = render("days=5&theme=github-light&color=38bdf8");
    assert!(
        title_tag(&themed).contains("#38bdf8"),
        "{}",
        title_tag(&themed)
    );

    let explicit = render("days=5&theme=github-light&color=38bdf8&title_color=a855f7");
    assert!(
        title_tag(&explicit).contains("#a855f7"),
        "{}",
        title_tag(&explicit)
    );

    let plain = render("days=5&theme=github-light");
    assert!(
        title_tag(&plain).contains("#000000"),
        "{}",
        title_tag(&plain)
    );
}

#[test]
fn every_graph_theme_renders_with_its_own_colors() {
    for theme in GRAPH_THEMES {
        let svg = render(&format!("days=5&theme={}", theme.id));
        assert!(
            svg.contains(&format!("repobeats graph theme: {}", theme.id)),
            "{}",
            theme.id
        );
        for color in [theme.background, theme.text, theme.title] {
            if color != "transparent" {
                assert!(svg.contains(color), "{} is missing {color}", theme.id);
            }
        }
    }
    assert_eq!(GraphTheme::default(), GRAPH_THEMES[0]);
}

#[test]
fn unknown_graph_themes_are_rejected_and_the_error_lists_the_graph_themes() {
    let error = GraphOptions::from_query("theme=neon")
        .unwrap_err()
        .to_string();
    assert!(error.contains("neon"), "{error}");
    for theme in GRAPH_THEMES {
        assert!(error.contains(theme.id), "{error}");
    }
}

#[test]
fn a_color_parameter_still_wins_over_the_graph_theme() {
    let svg = render("days=5&theme=radical&bg_color=010203");
    assert!(svg.contains("#010203"));
    assert!(!svg.contains("#141321"));
}

#[test]
fn text_is_escaped_and_shortened() {
    let svg = render("days=5&custom_title=%3Cscript%3Ealert(1)%3C/script%3E%26%22x");
    assert!(!svg.contains("<script"));
    assert!(svg.contains("&lt;script&gt;"));
    let long = render(&format!("days=5&custom_title={}", "a".repeat(500)));
    assert!(!long.contains(&"a".repeat(100)));

    let mut hostile = calendar();
    hostile.name = Some("<img src=x onerror=alert(1)>".into());
    let svg = flat(
        &render_graph(
            &hostile,
            today(),
            CardOptions::default(),
            &options("days=5"),
        )
        .unwrap(),
    );
    assert!(!svg.contains("<img") && svg.contains("&lt;img"));
}

#[test]
fn error_card_escapes_the_message() {
    let svg = render_graph_error("bad <img src=x onerror=alert(1)> value");
    assert!(!svg.contains("<img"));
    assert!(svg.contains("&lt;img"));
}

fn graphql_body() -> serde_json::Value {
    json!({"user": {
        "login": "octocat",
        "name": "  The Octocat ",
        "contributionsCollection": {"contributionCalendar": {"weeks": [
            {"contributionDays": [
                {"date": "2026-11-08", "contributionCount": 0},
                {"date": "2026-11-07", "contributionCount": 4}
            ]},
            {"contributionDays": [
                {"date": "2026-11-09", "contributionCount": 12}
            ]}
        ]}}
    }})
}

#[test]
fn reads_the_graphql_calendar() {
    let calendar = ContributionCalendar::from_graphql(&graphql_body()).unwrap();
    assert_eq!(calendar.login, "octocat");
    assert_eq!(calendar.name.as_deref(), Some("The Octocat"));
    // Sorted oldest first even though the response was not.
    assert_eq!(
        calendar.days,
        vec![(day(11, 7), 4), (day(11, 8), 0), (day(11, 9), 12)]
    );
}

#[test]
fn unknown_users_and_odd_responses_give_none() {
    assert!(ContributionCalendar::from_graphql(&json!({"user": null})).is_none());
    assert!(ContributionCalendar::from_graphql(&json!({})).is_none());
    let mut bad = graphql_body();
    bad["user"]["contributionsCollection"]["contributionCalendar"]["weeks"][0]["contributionDays"]
        [0]["date"] = json!("yesterday");
    assert!(ContributionCalendar::from_graphql(&bad).is_none());
    let mut no_name = graphql_body();
    no_name["user"]["name"] = json!(null);
    assert_eq!(
        ContributionCalendar::from_graphql(&no_name).unwrap().name,
        None
    );
}

#[test]
fn usernames_are_validated() {
    assert_eq!(parse_username(" octocat "), Ok("octocat".to_owned()));
    assert_eq!(parse_username("a-b-1"), Ok("a-b-1".to_owned()));
    for bad in ["", "-a", "a-", "a b", "a/b", "a\"b", &"a".repeat(40)] {
        assert!(parse_username(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn theme_colors_list_every_graph_color() {
    let expected = [
        "bg_color",
        "border_color",
        "title_color",
        "color",
        "line",
        "point",
        "area_color",
    ];
    // The graph's own themes and the repository cards' themes name their
    // colors alike, so one page script draws both.
    for theme in GRAPH_THEMES {
        let colors = theme.colors();
        let names: Vec<_> = colors.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, expected);
        assert!(colors.iter().all(|(_, value)| !value.is_empty()));
    }
    let repository_cards = ACTIVITY_THEMES
        .iter()
        .map(|theme| theme.colors())
        .chain(CONTRIBUTORS_THEMES.iter().map(|theme| theme.colors()))
        .chain(OVERVIEW_THEMES.iter().map(|theme| theme.colors()));
    for colors in repository_cards {
        let names: Vec<_> = colors.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, expected);
        assert!(colors.iter().all(|(_, value)| !value.is_empty()));
    }
}

/// The text of the summary row, if the card has one.
fn summary(svg: &str) -> Option<String> {
    let start = svg.find("class=\"sans summary\"")?;
    let rest = &svg[start..];
    let begin = rest.find('>')? + 1;
    Some(rest[begin..rest.find("</text>")?].to_owned())
}

#[test]
fn summary_row_shows_the_total_and_the_date_range() {
    // days=5 ends today (Nov 13) and counts 1, 2, 3, 4 and 5.
    assert_eq!(
        summary(&render("days=5")).as_deref(),
        Some("15 contributions · Nov 9 – Nov 13")
    );
    // A range spanning two years writes the years.
    let long = summary(&render("days=365")).unwrap();
    assert!(long.contains("'25") && long.contains("'26"), "{long}");
    // The row follows the plotted range, not the whole calendar.
    assert_eq!(
        summary(&render("from=2026-11-10&to=2026-11-12")).as_deref(),
        Some("9 contributions · Nov 10 – Nov 12")
    );
}

#[test]
fn summary_row_handles_one_day_and_big_totals() {
    assert_eq!(
        summary(&render_with_peak(1, "days=1")).as_deref(),
        Some("1 contribution · Nov 13")
    );
    assert_eq!(
        summary(&render_with_peak(1_234, "days=1")).as_deref(),
        Some("1,234 contributions · Nov 13")
    );
    assert_eq!(
        summary(&render_with_peak(0, "days=1")).as_deref(),
        Some("0 contributions · Nov 13")
    );
}

#[test]
fn summary_row_can_be_hidden_and_never_changes_the_graph() {
    assert!(options("hide_summary=true").hide_summary);
    assert!(!options("").hide_summary);
    let with = render("days=31");
    let without = render("days=31&hide_summary=true");
    assert!(summary(&with).is_some() && summary(&without).is_none());
    // Everything else is the same: only the summary text is gone.
    let strip = |svg: &str| {
        let start = svg.find("<text class=\"sans summary\"").unwrap_or(0);
        let end = start + svg[start..].find("</text>").map_or(0, |end| end + 7);
        format!("{}{}", &svg[..start], &svg[end..])
    };
    assert_eq!(strip(&with), without);
}

#[test]
fn summary_row_moves_under_a_long_title() {
    let long = "A very long custom title that fills most of the card width";
    let svg = render(&format!(
        "days=31&custom_title={}",
        long.replace(' ', "%20")
    ));
    let start = svg.find("class=\"sans summary\"").unwrap();
    let row =
        &svg[svg[..start].rfind("<text").unwrap()..start + svg[start..].find("</text>").unwrap()];
    // Centered under the title instead of at the right.
    assert!(
        row.contains("text-anchor=\"middle\"") && row.contains("y=\"64.0\""),
        "{row}"
    );
    // A short title shares the row, with the summary at the right edge.
    let short = render("days=31");
    let start = short.find("class=\"sans summary\"").unwrap();
    let row = &short
        [short[..start].rfind("<text").unwrap()..start + short[start..].find("</text>").unwrap()];
    assert!(
        row.contains("text-anchor=\"end\"") && row.contains("y=\"42.0\""),
        "{row}"
    );
    assert_finite(&svg);
}

#[test]
fn bg_color_can_be_a_gradient() {
    let svg = render("days=5&bg_color=35,4158d0,c850c0");
    assert!(svg.contains("<linearGradient id=\"gradient\" gradientTransform=\"rotate(35)\""));
    assert!(svg.contains("fill=\"url(#gradient)\""));
    assert!(!render("days=5").contains("<linearGradient"));
    assert!(render("days=5&bg_color=transparent").contains("fill=\"transparent\""));
}
