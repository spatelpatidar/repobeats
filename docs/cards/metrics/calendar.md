# Metrics calendar card

[← Back to README](../../../README.md) · [All docs](../../README.md)

`card: metrics_calendar` draws the contribution calendar of a GitHub user, one row
of weeks per year, a port of the calendar plugin of
[lowlighter/metrics](https://github.com/lowlighter/metrics).

<img alt="Contributions calendar, two years, default theme" src="../../assets/metrics-calendar-default.svg">

<img alt="Contributions calendar in accent shades, dracula theme" src="../../assets/metrics-calendar-dracula.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.METRICS_TOKEN }}
    user: octocat
    card: metrics_calendar
    metrics_calendar_options: limit=3
    filename: metrics_calendar.svg
    output_action: commit
```

On a server: `/metrics/calendar?username=octocat&limit=3`. Every option can be tried
on the `/metrics` page. More steps are in
[examples/metrics/calendar.yml](../../../examples/metrics/calendar.yml).

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `theme` | `light` | An [overview card theme](../../themes-and-colors.md). |
| `limit` | `1` | Years shown, newest first, 1 to 20. `0` for every year. |
| `scale` | `green` | `green` for the colors of GitHub, `accent` for shades of the theme. |
| `hide_border` | `false` | No border. |

## Token

A token is required. Private contributions are counted only as far as GitHub shows
them to the token; no repository names are on the card.

## Differences from the plugin

The shade of a day is its quarter among the busy days of that year. Each year shows its total.
Years before the first contribution are left out, `limit` stops at 20, and a
negative `limit` is not needed.
