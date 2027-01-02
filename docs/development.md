# Local use and development

[← Back to README](../README.md) · [All docs](README.md)

## Run it locally

```bash
cargo build --release
GITHUB_TOKEN=ghp_xxx ./target/release/repobeats --repo owner/name --card languages --theme nord --filename card.svg

# custom colors: background, primary, secondary, text, tertiary (optional)
./target/release/repobeats --repo owner/name --colors "#0b1020,#ff4d8d,#4dd2ff,#eef1ff,#ffd166"
```

Every option is also available as a `REPOBEATS_<NAME>` environment variable (`REPOBEATS_REPO`, `REPOBEATS_CARD`, `REPOBEATS_PERIOD`, ...). `GITHUB_API_URL` is honored, so GitHub Enterprise Server works.

## How it works

- `src/collector.rs` reads commits and issues/pull requests for the last 730 days (two full 365-day windows, so any period can be compared with the one before it), plus languages, repository details and the latest release.
- `src/model.rs` buckets activity per day, ranks contributors and parses repository details.
- `src/card/colors.rs` parses the `colors` list and derives the extra shades.
- `src/card/render.rs` holds what the activity, contributors and overview cards share: `Palette`, the panel, base and animation CSS. `src/card/render/extra.rs` draws the contributors card and holds the helpers the contributors and overview cards share.
- `src/card/fill.rs` holds `Fill` and `Gradient`, the `bg_color` value shared by every card (hex, `transparent` or a gradient). `src/card/style.rs` holds `CardStyle`, the per-part colors (Advanced options) of the activity, contributors and overview cards, applied by `Palette::styled`. The graph and languages cards read their own color parameters but use `Fill` for the background. Each card page (`src/card/<card>/page.html`) has an Advanced section (`COLOR_PROPS` in its script lists the parameters it offers).
- `src/card/activity/` holds the activity card: `theme.rs` (`ACTIVITY_THEMES`), `options.rs` (reads `theme`) and `render.rs` (`render`, `SvgCardRenderer`). The CLI, the Action and the server (`/activity`) draw it. To add an activity theme, add an entry to `ACTIVITY_THEMES`.
- `src/card/overview/` holds the overview card: `theme.rs` (`OVERVIEW_THEMES`), `options.rs` (reads `theme`) and `render.rs`. It uses the panel, fonts and helpers from `render.rs` and `render/extra.rs`. To add an overview theme, add an entry to `OVERVIEW_THEMES`.
- `src/card/streak/` holds the whole streak card: `theme.rs` (`STREAK_THEMES`), `options.rs`, `stats.rs` (the streak rules, no network) and `render.rs`. `Collector::streak_contributions` reads one GraphQL request per year the user has contributions in. A new card can follow this layout: one folder with its themes, options and renderer.
- `src/card/stats/` holds the whole stats card: `theme.rs` (`STATS_THEMES`, 75 themes), `options.rs` (`StatsOptions`), `data.rs` (the GraphQL requests, `UserStats` and the numbers of one card), `rank.rs` (the rank formula), `icons.rs` and `render.rs`. `Collector::user_stats` sends the requests: one for the counts and the first 100 repositories, more pages while the repositories still have stars, and a search request when `include_all_commits` is set. To add a stats theme, add one entry to `STATS_THEMES`.
- `src/card/pin/` holds the whole pin card: `theme.rs` (`PIN_THEMES`, 75 themes, default `default-repocard`), `options.rs` (`PinOptions`), `data.rs` (`PinData`, read from one `GET /repos/{owner}/{repo}` by `Collector::pin`, and the language colors in `language_colors.json`), `emoji.rs` (`:rocket:` style shortcodes), `icons.rs` and `render.rs`. To add a pin theme, add one entry to `PIN_THEMES`.
- `src/card/gist/` holds the whole gist card: `theme.rs` (`GIST_THEMES`, 75 themes, default `default`), `options.rs` (`GistOptions`), `data.rs` (`GistData`, read from `GET /gists/{id}` by `Collector::gist`, plus the stars and forks from one GraphQL request when there is a token), `icons.rs` and `render.rs`. It reuses the emoji table, language colors and locale list of `src/card/pin/`. To add a gist theme, add one entry to `GIST_THEMES`.
- `src/card/trophy/` holds the whole trophy card: `theme.rs` (`TROPHY_THEMES`), `options.rs`, `data.rs` (the GraphQL request and the numbers), `list.rs` (ranks, trophies and filters), `icons.rs` and `render.rs`. `Collector::trophy` sends the request.
- `src/card/metrics/` holds the cards ported from lowlighter/metrics, one folder each (`achievements/`: `data.rs`, `queries/`, `rules.rs`, `icons.rs`, `options.rs`, `theme.rs`, `render.rs`, `server.rs`; `activity/`: `data.rs`, `icons.rs`, `options.rs`, `render.rs`, `server.rs`; `calendar/`: `data.rs`, `options.rs`, `render.rs`, `server.rs`; `code/`: `data.rs`, `safety.rs`, `options.rs`, `render.rs`, `server.rs`; `contributors/`: `data.rs`, `glob.rs`, `options.rs`, `render.rs`, `server.rs`; `discussions/` and `followup/`: `data.rs`, `icons.rs`, `options.rs`, `render.rs`, `server.rs`, with `look.rs` shared; `gists/` and `habits/` have the same files). `mod.rs` lists every card for the dropdown, and `page.html` with `server.rs` is the one `/metrics` page. A new card gets a folder, is marked `ready` in that list, and builds its form from its `options()`. Their tests are in `tests/metrics/`.
- `src/card/languages/` holds the whole languages card: `options.rs` parses its parameters, `theme.rs` has its own themes (`LANGUAGE_THEMES`) and `render.rs` draws its five layouts the way github-readme-stats does. `Collector::user_languages` reads all of a user's repositories with one paged GraphQL query.
- `src/card/graph/` holds the whole graph card: `options.rs` parses its parameters, `theme.rs` has its own themes (`GRAPH_THEMES`) and `render.rs` draws the graph. `src/params.rs` holds the parsing helpers shared with the server.
- `src/server/partials/header.html` and `src/server/partials/footer.html` are the top bar and the footer (markup, styles and the light/dark switch) shared by every page. A page holds the comment `<!-- @header NAME -->` (`NAME` is its route, `graph` for the home page) and `<!-- @footer -->`, and `compose` in `src/server/main.rs` fills them in once, the first time the page is served. To add a link to the top bar or change the footer, edit the partial: every page follows. A new card page goes in `src/card/<card>/page.html`, served by the `server.rs` next to it; it needs the two comments and a link in `header.html`.
- `src/main.rs` is the command line the Action calls. `src/server/` is the optional server (`--features server`): `main.rs`, `api_access.rs` (keys and rate limit), `options_schema.rs` (option helpers) and `partials/`; each card adds its routes and page with `src/card/<card>/server.rs` and `page.html`.

## Development checks

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features server -- -D warnings
cargo test
```

## More

- [CONTRIBUTING.md](../CONTRIBUTING.md): pull request steps
- [BUILD_AND_TEST.md](../BUILD_AND_TEST.md): if you are new to Rust
- [Releases](releases.md)
