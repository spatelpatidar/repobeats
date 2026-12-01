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

#[test]
fn no_days_means_no_stats() {
    let options = StreakOptions::default();
    assert!(compute_streak(&[], d("2026-12-01"), &options).is_none());
    let _ = (StreakMode::Daily, None::<StreakStats>);
}
