use repobeats::card::{
    CardOptions, STATS_THEMES, StatsOptions, UserStats, parse_repositories_page, render_stats,
};
use serde_json::json;

/// What GitHub's GraphQL API returns for the first request, made up.
fn user() -> UserStats {
    let data = json!({ "user": {
        "name": "The Octocat",
        "login": "octocat",
        "commits": { "totalCommitContributions": 812 },
        "reviews": { "totalPullRequestReviewContributions": 36 },
        "repositoriesContributedTo": { "totalCount": 14 },
        "pullRequests": { "totalCount": 124 },
        "mergedPullRequests": { "totalCount": 101 },
        "openIssues": { "totalCount": 9 },
        "closedIssues": { "totalCount": 41 },
        "followers": { "totalCount": 230 },
        "repositoryDiscussions": { "totalCount": 3 },
        "repositoryDiscussionComments": { "totalCount": 11 },
        "repositories": {
            "totalCount": 3,
            "nodes": [
                { "name": "hello-world", "stargazers": { "totalCount": 2400 } },
                { "name": "spoon-knife", "stargazers": { "totalCount": 800 } },
                { "name": "scratch", "stargazers": { "totalCount": 5 } }
            ],
            "pageInfo": { "hasNextPage": false, "endCursor": null }
        }
    }});
    UserStats::from_graphql(&data).unwrap()
}

fn card(query: &str) -> String {
    let options = StatsOptions::from_query(query).unwrap();
    let data = user().summarize(&options.exclude_repo, options.include_all_commits);
    render_stats(&data, CardOptions::default(), &options).unwrap()
}

#[test]
fn the_card_shows_the_numbers_and_the_rank() {
    let svg = card("");
    assert!(svg.contains("The Octocat&#39;s GitHub Stats"), "{svg}");
    assert!(svg.contains("data-testid=\"stars\"") && svg.contains(">3.2k<"));
    assert!(svg.contains("data-testid=\"commits\"") && svg.contains(">812<"));
    assert!(svg.contains("data-testid=\"prs\"") && svg.contains(">124<"));
    assert!(svg.contains("data-testid=\"issues\"") && svg.contains(">50<"));
    assert!(svg.contains("data-testid=\"contribs\"") && svg.contains(">14<"));
    assert!(svg.contains("data-testid=\"level-rank-icon\""));
}

#[test]
fn excluded_repositories_leave_their_stars_out() {
    let svg = card("exclude_repo=hello-world&number_format=long");
    assert!(svg.contains(">805<"), "{svg}");
}

#[test]
fn the_optional_lines_show_on_request() {
    let svg = card(
        "show=reviews,prs_merged,prs_merged_percentage,discussions_started,discussions_answered&number_format=long",
    );
    assert!(svg.contains("data-testid=\"reviews\"") && svg.contains(">36<"));
    assert!(svg.contains("data-testid=\"prs_merged\"") && svg.contains(">101<"));
    assert!(svg.contains(">81.45 %<"), "{svg}");
    assert!(svg.contains("data-testid=\"discussions_started\"") && svg.contains(">3<"));
    assert!(svg.contains("data-testid=\"discussions_answered\"") && svg.contains(">11<"));
}

#[test]
fn every_theme_draws_a_card() {
    assert_eq!(STATS_THEMES.len(), 75);
    for theme in STATS_THEMES {
        let svg = card(&format!("theme={}&show_icons=true", theme.id));
        assert!(svg.starts_with("<svg"), "{}", theme.id);
        assert!(svg.contains(&format!("theme: {}", theme.id)));
        assert!(svg.ends_with("</svg>"));
    }
}

#[test]
fn a_user_with_nothing_still_gets_a_card() {
    let data = json!({ "user": {
        "name": null, "login": "newbie",
        "repositories": { "totalCount": 0, "nodes": [],
            "pageInfo": { "hasNextPage": false, "endCursor": null } }
    }});
    let stats = UserStats::from_graphql(&data).unwrap();
    let options = StatsOptions::default();
    let svg = render_stats(
        &stats.summarize(&[], false),
        CardOptions::default(),
        &options,
    )
    .unwrap();
    assert!(svg.contains("newbie&#39;s GitHub Stats"));
    assert!(svg.contains("data-testid=\"level-rank-icon\">C<"));
}

#[test]
fn a_page_of_repositories_is_read() {
    let data = json!({ "user": { "repositories": {
        "nodes": [
            { "name": "a", "stargazers": { "totalCount": 3 } },
            { "name": "b", "stargazers": { "totalCount": 1 } }
        ],
        "pageInfo": { "hasNextPage": true, "endCursor": "next" }
    }}});
    let page = parse_repositories_page(&data).unwrap();
    assert_eq!(page.repositories.len(), 2);
    assert_eq!(page.next.as_deref(), Some("next"));
    assert!(page.wants_more());
}
