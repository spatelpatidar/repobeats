# Metrics coding habits card

[← Back to README](../../../README.md) · [All docs](../../README.md)

`card: metrics_habits` shows facts and charts about your recent commits, a port of
the habits plugin of [lowlighter/metrics](https://github.com/lowlighter/metrics).

<img alt="Coding habits card with charts, default look" src="../../assets/metrics-habits-default.svg">

<img alt="Coding habits card with charts, dracula theme" src="../../assets/metrics-habits-dracula.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.METRICS_TOKEN }}
    user: your-login
    card: metrics_habits
    filename: metrics_habits.svg
    output_action: commit
```

On a server: `/metrics/habits?username=your-login&charts=true`. Every option can be tried on the
`/metrics` page. More steps are in
[examples/metrics/habits.yml](../../../examples/metrics/habits.yml). A token is recommended: without one, GitHub allows only 60 requests an hour.

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `theme` | `light` | `light` is the look of the plugin, without background or border. Another [overview card theme](../../themes-and-colors.md) colors it. |
| `facts` | `true` | Indentation, characters per line, busiest hour and day. |
| `charts` | `false` | Activity per hour of day, per day of week and per language. |
| `trim` | `false` | Drop the empty hours at both ends of the hour chart. |
| `days` | `14` | Age of the pushes, 1 to 30. |
| `from` | `200` | Events read, 1 to 1000. GitHub keeps 300. |
| `skipped` | empty | Repositories left out, comma separated. |
| `languages_limit` | `8` | Languages shown, 0 to 8. `0` shows all. |
| `languages_threshold` | `0%` | Only languages with a larger share are shown. |
| `utc_offset` | `0` | Hours from UTC for the hour and day, -12 to 14. |
| `authoring` | empty | Names or emails that also count as your commits. |
| `visibility` | `public` | Action and CLI: `all` also reads private repositories the token may read. |
| `hide_border` | `false` | No border. |

## What is read

Your push events of the last `days`, then the commits behind them, newest first,
with at most 60 requests. Merge commits and commits of other people are left out,
as are lock files, vendored and minified files. No code, file name or repository
name is drawn, only counts. On a server only repositories that are public now are
read, at most 30 of them. A server render can take up to about 90 requests; it is
cached like the other cards.

## Differences from the plugin

- GitHub no longer lists commits in push events, so they are fetched per push, and
  "computed from last N commits" counts the commits read.
- Language shares come from file extensions and the lines added, not from
  linguist. Data and prose files (JSON, YAML, TOML, SQL, Markdown) are not counted.
- A file counts as indented with tabs or spaces by most of its added lines.
- Only the `classic` charts are drawn (no `charts_type`).
- `utc_offset` replaces the timezone setting of the plugin.
- Organizations are not supported.
