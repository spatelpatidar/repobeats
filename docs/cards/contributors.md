# Contributors card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: contributors` ranks the people who contributed in the period, with a bar and a share for each one.

<img alt="Contributors card" src="../assets/contributors-dark.svg">

## What it shows

Up to 10 contributors for the period, each with a bar and their share of the total.

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0.3.0
  with:
    token: ${{ secrets.GITHUB_TOKEN }}
    repo: owner/name
    card: contributors
    period: 90
    theme: dark
    filename: contributors.svg
```

## Options that matter here

| Option | Notes |
| --- | --- |
| `period` | `7`, `14`, `30`, `90`, `180` or `365` days. Default `30`. |
| `theme` / `colors` | See [Themes and colors](../themes-and-colors.md). The primary color (`colors[1]`) draws the names and bars. |
| `max_pages` | Raise it on busy repositories. |

## API cost

Same as the [activity card](activity.md): commits and issues for 730 days, paged. Pass a token on busy repositories.

## Privacy note

The card contains the GitHub login (or commit author name) of each contributor. See [Tokens and privacy](../tokens.md#what-ends-up-in-the-svg).
