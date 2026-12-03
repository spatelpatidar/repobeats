# Stats card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: stats` shows the numbers of a **GitHub profile**: stars earned, commits, pull requests, issues and the repositories contributed to, with a rank from `S` to `C`. The layout, options, rank formula and the 75 themes follow the stats card of [github-readme-stats](https://github.com/anuraghazra/github-readme-stats) (MIT, see [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)).

<img alt="Stats card" src="../assets/stats-radical.svg">

<sub>Illustrative sample drawn from made-up data, not a real profile.</sub>

| Line | What it counts |
| --- | --- |
| Total Stars Earned | Stars of the repositories the user owns (the 1,000 most starred at most) |
| Total Commits | Commit contributions of the last year, of `commits_year`, or every commit with `include_all_commits` |
| Total PRs | Pull requests the user opened |
| Total Issues | Open and closed issues the user opened |
| Contributed to | Repositories the user contributed to in the last year |
| Total PRs Merged, Merged PRs Percentage, Total PRs Reviewed, Total Discussions Started, Total Discussions Answered | Optional, added with `show` |

The **rank** is the percentile from the github-readme-stats formula: commits, pull requests, issues, reviews, stars and followers are each compared with a median and weighted. The lower the percentile, the better the level: `S` (top 1%), `A+`, `A`, `A-`, `B+`, `B`, `B-`, `C+`, `C`.

## Usage

Set `user` and put the options in `stats_options` as a query string. A token is required, see [Tokens](../tokens.md).

```yaml
- uses: spatelpatidar/repobeats@main
  with:
    card: stats
    user: spatelpatidar
    theme: radical
    stats_options: show_icons=true&show=reviews&hide=issues
    token: ${{ secrets.GITHUB_TOKEN }}
    filename: stats.svg
```

On the server: `/stats?username=spatelpatidar&theme=radical`. The page at `/stats` builds the URL and has three deployment options for the result: **Markdown**, **HTML** and **GitHub Actions**. The last one gives a ready workflow for `.github/workflows/github-stats.yml` in your profile repository. It runs every day, draws `stats.svg` with this Action and commits it. For private contributions, put a token of that user in a secret named `GH_STATS_TOKEN` and use it in place of `GITHUB_TOKEN`.

The server also accepts `disable_animations=true`, the name github-readme-stats uses, next to `animate=false`.

## Options

| Option | Meaning | Default |
| --- | --- | --- |
| `theme` | One of the 75 themes, such as `radical`, `tokyonight`, `dracula`. `_` and case are forgiven (`github_dark` is `github-dark`). | `default` |
| `hide` | Lines to leave out, comma separated: `stars`, `commits`, `prs`, `issues`, `contribs` and the optional ones | none |
| `show` | Optional lines to add: `reviews`, `prs_merged`, `prs_merged_percentage`, `discussions_started`, `discussions_answered` | none |
| `show_icons` | An icon in front of each line | `false` |
| `hide_title`, `hide_border`, `hide_rank` | Leave the title, the border or the rank circle out. With every line and the rank hidden there is nothing to draw and the card is an error. | `false` |
| `include_all_commits` | Count every commit ever (a search request, which has its own rate limit) | `false` |
| `commits_year` | Count the commits of one year, 2005 or later | the last year |
| `exclude_repo` | Repositories whose stars are left out, comma separated (names are case-sensitive) | none |
| `line_height` | Pixels between two lines, 1 to 200 | 25 |
| `card_width` | Width in pixels, up to 2000. The card never gets narrower than its content needs. | fits the content |
| `text_bold` | Bold labels and values | `true` |
| `border_radius` | Corner radius, 0 to 50 | 4.5 |
| `custom_title` | Replaces the title (60 characters at most) | `<name>'s GitHub Stats` |
| `number_format` | `short` (`1.2k`) or `long` (`1234`) | `short` |
| `number_precision` | Decimals of a short number, 0 to 2. As in github-readme-stats the number then always gets the `k` (`5` is `0.0k` at 1). Also the decimals of the merged percentage. | automatic |
| `rank_icon` | `default` (the letter), `github` (the logo) or `percentile` (`Top 12.3%`) | `default` |
| `locale` | Only `en` | `en` |
| `title_color`, `ring_color`, `icon_color`, `text_color`, `bg_color`, `border_color` | Colors as hex (3, 4, 6 or 8 digits). `bg_color` also takes a gradient `35,4158d0,c850c0,ffcc70`. The ring follows the title color when `ring_color` is not set. | the theme |

A wrong value is an error with a message (`invalid hide value nope: use stars, commits, ...`), where github-readme-stats ignores it.

## Limits

- English labels only. The 40 translations of github-readme-stats are not included.
- Stars come from the first 1,000 repositories the user owns, most starred first. Forks the user owns count with their own stars.
- Private contributions and reviews show only when the token belongs to that user and the profile shows them.
- The server keeps one fetch per user, year and `include_all_commits` for `REPOBEATS_CACHE_SECONDS`, and draws every theme and `hide` / `show` / `exclude_repo` choice from it.
