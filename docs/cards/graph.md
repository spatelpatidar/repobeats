# Contribution graph card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: graph` draws the contribution graph of a **GitHub profile**, in the style of [github-readme-activity-graph](https://github.com/Ashutosh00710/github-readme-activity-graph).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/graph-dracula.svg">
  <img alt="Contribution graph card" src="../assets/graph-light.svg">
</picture>

<sub>Illustrative sample drawn from made-up data (see `examples/graph_preview.rs`), not a real profile.</sub>

One point is one day. Its value is the number on that day of the user's contribution calendar (commits, issues, pull requests and reviews, the same numbers as the green squares on the profile). It needs only a username, not a repository.

## Usage

Set `user` and put the options in `graph_options` as a query string. A token is required, see [Tokens](../tokens.md).

```yaml
- uses: spatelpatidar/repobeats@main
  with:
    card: graph
    user: spatelpatidar
    theme: dracula
    graph_options: days=31&area=true&line=ff79c6&point=ffb86c
    token: ${{ secrets.GITHUB_TOKEN }}
    filename: graph.svg
```

If `user` is empty, the owner of the repository the workflow runs in is used. Only public contributions are counted, unless the token belongs to that user and they allow private ones on their profile.

To serve the graph over HTTP and embed a URL instead, see [Graph server](../graph-server.md).

## Parameters

| Parameter | Default | Notes |
| --- | --- | --- |
| `days` | `31` | Whole number, 1 to 365, ending today (UTC). |
| `from`, `to` | | `YYYY-MM-DD`, inclusive, both required. Replace `days`. Must fall inside the last 365 days. |
| `area` | `false` | Fill under the line. |
| `grid` | `true` | Grid lines. The zero line stays. |
| `smooth` | `true` | Curved line. `false` gives straight segments. |
| `hide_title` | `false` | Remove the title row. |
| `custom_title` | `Name's Contribution Graph` | Up to 64 characters, longer is cut. The name is the profile name, else the username. |
| `labels` | `auto` | How days are written under the x axis: `auto` (the day of the month, like github-readme-activity-graph), `date` (`Nov 9`), `number` (`14`, `15`), `sideways` (dates written sideways) or `none`. Every style labels every day, so long ranges run together. |
| `hide_axis_titles` | `false` | Remove the "Days" and "Contributions" axis titles. |
| `hide_summary` | `false` | Remove the summary row at the top right, for example `520 contributions · Aug 23 – Nov 20` (the total and the date range of the plotted days). |
| `hide_border` | `false` | No border. |
| `radius` | `0` | Corner radius, 0 to 16 (larger values are set to 16). |
| `height` | `420` | 200 to 600 (out-of-range values are clamped). The width follows `size`. |
| `bg_color` | theme | Hex code with or without `#`, `transparent`, or a gradient `angle,hex,hex[,hex[,hex]]` such as `35,4158d0,c850c0`. |
| `border_color`, `color`, `title_color`, `line`, `point`, `area_color` | theme | Hex codes. `color` is the text color. |

## Rules

- Booleans accept `true`/`false`, `on`/`off`, `yes`/`no`, `1`/`0`. Invalid values are an error, not silently ignored.
- Parameters this card does not know are ignored, so `&v=2` works as a cache buster.
- The graph also takes the usual `size` and `animate` options (on the server they are query parameters too).
- `theme` is read from the graph's own theme list (`GRAPH_THEMES`). A theme added there also works on the repository cards until they get their own copy. A theme added only to the repository cards does not appear on the graph.
- The `colors` list is **not** used by this card. Use the per-part parameters above.
- Parameter names follow github-readme-activity-graph where they exist (`username`, `days`, `custom_title`, `hide_title`, `hide_axis_titles`, `hide_border`, `bg_color`, `color`, `line`, `point`, `area_color`, `area`, `radius`, `height`).
- Graph themes: `light`, `dark`, `github-dimmed`, `dracula`, `nord`, `tokyo-night`, `solarized-light`, and the themes of [github-readme-activity-graph](https://github.com/Ashutosh00710/github-readme-activity-graph) (`github`, `github-light`, `github-compact`, `github-dark`, `github-dark-dimmed`, `gruvbox`, `gotham`, `rogue`, `xcode`, `radical`, `coral`, `react`, `react-dark`, `lucent`, `chartreuse-dark`, `minimal`, `material-palenight`, `green`, `noctis-minimus`, `one-dark`, `monokai`, `elegant`, `aqua`, `synthwave-84`, `merko`, `vue`, `tokyo-day`, `high-contrast`, `cobalt`, `material`, `nightowl`, `modern-lilac`, `arctic`, `espresso`). `dracula`, `nord` and `tokyo-night` keep the colors they had here. To add one, add an entry to `GRAPH_THEMES` in `src/card/graph/theme.rs`. See [Themes and colors](../themes-and-colors.md).

## API cost

One GraphQL request for the user. It needs a token because GitHub's GraphQL API refuses anonymous requests.
