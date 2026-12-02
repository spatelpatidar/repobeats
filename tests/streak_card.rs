use chrono::NaiveDate;
use repobeats::card::{
    CardOptions, STREAK_THEMES, StreakMode, StreakOptions, StreakStats, compute_streak,
    render_streak,
};

fn d(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
}

fn days() -> Vec<(NaiveDate, u32)> {
    // 2026-11-20 to 2026-12-01, with one gap on the 24th
    (0..12)
        .map(|n| {
            let date = d("2026-11-20") + chrono::Days::new(n);
            (date, if n == 4 { 0 } else { 3 })
        })
        .collect()
}

fn card(query: &str) -> String {
    let options = StreakOptions::from_query(query).unwrap();
    let today = d("2026-12-01");
    let stats = compute_streak(&days(), today, &options).unwrap();
    render_streak("octocat", &stats, today, CardOptions::default(), &options)
}

#[test]
fn the_card_shows_the_three_numbers() {
    let svg = card("");
    assert!(svg.contains(">33<"), "total: {svg}");
    assert!(svg.contains(">7<"), "current streak");
    assert!(svg.contains("Total Contributions") && svg.contains("Current Streak"));
    assert!(svg.contains("Longest Streak"));
}

#[test]
fn every_theme_draws_a_card() {
    assert_eq!(STREAK_THEMES.len(), 167);
    for theme in STREAK_THEMES {
        let svg = card(&format!("theme={}", theme.id));
        assert!(svg.starts_with("<svg"), "{}", theme.id);
        assert!(svg.contains(&format!("theme: {}", theme.id)));
    }
}

#[test]
fn weekly_mode_counts_weeks() {
    let svg = card("mode=weekly");
    assert!(svg.contains("Week Streak"));
}

#[test]
fn hidden_columns_leave_no_text() {
    let svg = card("hide_total_contributions=true&hide_longest_streak=true");
    assert!(!svg.contains("Total Contributions"));
    assert!(!svg.contains("Longest Streak"));
    assert!(svg.contains("Current Streak"));
}

#[test]
fn text_from_the_query_is_escaped() {
    let svg = card("date_format=%22%3E%3Cscript%3E");
    assert!(!svg.contains("<script>"));
}

/// The options the page at `/streak` builds: the date format picker, the weekday
/// buttons and the colors of the Advanced options.
#[test]
fn the_options_of_the_page_are_drawn() {
    // Each preset of the date format picker, and how it writes 2026-11-20 (a date
    // of this year, so the part in [] is left out).
    for (format, first_day) in [
        ("M j[, Y]", "Nov 20"),
        ("j M[ Y]", "20 Nov"),
        ("[Y ]M j", "Nov 20"),
        ("j/n[/Y]", "20/11"),
        ("n/j[/Y]", "11/20"),
        ("[Y.]n.j", "11.20"),
    ] {
        let query = form_urlencoded::Serializer::new(String::new())
            .append_pair("date_format", format)
            .finish();
        let svg = card(&query);
        assert!(svg.contains(&format!("{first_day} - Present")), "{format}");
    }

    // Weekday buttons, and the color of each part of the card.
    let svg = card(
        "exclude_days=Sun,Sat&ring=eb5454&fire=0f0&currStreakNum=red&sideNums=123456&dates=00000000&excludeDaysLabel=ff8800",
    );
    assert!(svg.contains("Excluding Sun, Sat"));
    assert!(svg.contains("stroke='#eb5454'"), "ring");
    assert!(svg.contains("fill='#00ff00'"), "fire");
    assert!(svg.contains("fill='red'"), "currStreakNum");
    assert!(svg.contains("fill='#123456'"), "sideNums");
    assert!(svg.contains("fill='transparent'"), "dates");
    assert!(svg.contains("fill='#ff8800'"), "excludeDaysLabel");

    // A gradient background of an angle and two colors, as the page writes it.
    for angle in ["45", "-45", "360"] {
        let svg = card(&format!("background={angle},ff0000,00ff00"));
        assert!(svg.contains(&format!("rotate({angle})")), "{angle}");
        assert!(svg.contains("stop-color='#ff0000'") && svg.contains("stop-color='#00ff00'"));
        assert!(svg.contains("fill='url(#gradient)'"));
    }
}

#[test]
fn no_days_means_no_stats() {
    let options = StreakOptions::default();
    assert!(compute_streak(&[], d("2026-12-01"), &options).is_none());
    let _ = (StreakMode::Daily, None::<StreakStats>);
}
