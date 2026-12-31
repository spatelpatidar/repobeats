use chrono::NaiveDate;
use repobeats::card::{
    CardOptions, METRICS_CARDS, MetricsCalendarData, MetricsCalendarOptions,
    render_metrics_calendar,
};

fn day(year: i32, month: u32, day: u32, count: u32) -> (NaiveDate, u32) {
    (NaiveDate::from_ymd_opt(year, month, day).unwrap(), count)
}

fn options(query: &str) -> MetricsCalendarOptions {
    MetricsCalendarOptions::from_query(query).unwrap()
}

#[test]
fn splits_the_days_into_years_newest_first() {
    let days = [
        day(2023, 3, 1, 2),
        day(2025, 1, 1, 1000),
        day(2025, 1, 2, 3),
    ];
    let data = MetricsCalendarData::new("octo", &days, 2023, 2025);
    let years: Vec<_> = data
        .years
        .iter()
        .map(|year| (year.year, year.total))
        .collect();
    assert_eq!(years, [(2025, 1003), (2024, 0), (2023, 2)]);

    let svg = render_metrics_calendar(&data, CardOptions::default(), &options(""));
    assert!(svg.contains("1,003 contributions"), "{svg}");
    // the busy day is darker than the quiet one
    assert!(svg.contains("#216e39") && svg.contains("#40c463"));
    let accent = render_metrics_calendar(&data, CardOptions::default(), &options("scale=accent"));
    assert!(!accent.contains("#216e39"));
}

#[test]
fn keeps_the_last_week_of_a_long_year_inside_the_card() {
    // 2000 starts on a Saturday and is a leap year: it touches 54 weeks
    let data = MetricsCalendarData::new("octo", &[day(2000, 12, 31, 1)], 2000, 2000);
    let svg = render_metrics_calendar(&data, CardOptions::default(), &options(""));
    assert!(svg.contains(r#"<rect x="652""#), "{svg}");
    assert!(svg.contains(r#"width="680""#));
}

#[test]
fn reads_and_refuses_options() {
    assert_eq!(options("").limit, 1);
    assert_eq!(options("limit=0").limit, 0);
    for query in ["limit=21", "limit=-1", "scale=red"] {
        assert!(
            MetricsCalendarOptions::from_query(query).is_err(),
            "{query}"
        );
    }
}

#[test]
fn is_listed_as_ready() {
    assert!(
        METRICS_CARDS
            .iter()
            .any(|card| card.id == "calendar" && card.ready)
    );
}
