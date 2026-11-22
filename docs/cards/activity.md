# Activity card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: activity` is the default card. It shows how busy a repository has been over a period and how that compares with the period before it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/activity-dark.svg">
  <img alt="Activity card" src="../assets/activity-light.svg">
</picture>

## What it shows

- Contributions header with a day strip
- Issue ratio and pull requests opened
- Pushes
- Charts for issues, pull requests and pushes
- The five most active contributors, as a heat row
- The change against the previous period of the same length

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0.3.0
  with:
    token: ${{ secrets.GITHUB_TOKEN }}
    repo: owner/name
    card: activity
    period: 30
    theme: dracula
    filename: activity.svg
```

## Options that matter here

| Option | Notes |
| --- | --- |
| `period` | `7`, `14`, `30`, `90`, `180` or `365` days. Default `30`. |
| `theme` / `colors` | See [Themes and colors](../themes-and-colors.md). |
| `size` | `small` (610px), `medium` (814px), `large` (1221px). |
| `animate` | See [Animation](../animation.md). |
| `max_pages` | Raise it on busy repositories. See [Inputs](../inputs.md). |

## API cost

The card reads commits and issues for the last 730 days (two 365-day windows, so any period can be compared with the one before it), paged at 100 items per request. On busy repositories, pass a token and raise `max_pages` if the step reports a pagination error. See [Tokens](../tokens.md).

## All themes

This card is the one used to show every theme: see the gallery in [Themes and colors](../themes-and-colors.md#theme-gallery).
