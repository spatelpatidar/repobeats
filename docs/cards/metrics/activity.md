# Metrics activity card

[← Back to README](../../../README.md) · [All docs](../../README.md)

`card: metrics_activity` draws the recent activity of a GitHub user, a port of the
activity plugin of [lowlighter/metrics](https://github.com/lowlighter/metrics).
It is not the [`activity` card](../activity.md), which is about one repository.

<img alt="Recent activity card, default theme" src="../../assets/metrics-activity-default.svg">

<img alt="Recent activity card with timestamps, dracula theme" src="../../assets/metrics-activity-dracula.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.METRICS_TOKEN }}
    user: octocat
    card: metrics_activity
    metrics_activity_options: limit=8&filter=push,pr
    filename: metrics_activity.svg
    output_action: commit
```

On a server: `/metrics/activity?username=octocat`. Every option can be tried on the
`/metrics` page. More steps are in [examples/metrics/activity.yml](../../../examples/metrics/activity.yml).

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `theme` | `light` | An [overview card theme](../../themes-and-colors.md). |
| `limit` | `5` | Events shown, 1 to 20. |
| `days` | `14` | Oldest event in days, 0 for any age. |
| `filter` | `all` | Comma separated: `push`, `pr`, `issue`, `review`, `comment`, `release`, `ref/create`, `ref/delete`, `fork`, `star`, `wiki`, `member`, `public`. |
| `timestamps` | `false` | When each event happened, in UTC. |
| `skipped` | | Repositories to leave out, `name` or `owner/name`. |
| `ignored` | | Users to leave out, such as bots. |
| `hide_border` | `false` | No border. |
| `visibility` | `public` | Action and CLI only. `all` adds private events the token can read. |

## Private repositories

Only public events are drawn. With `visibility=all` the names of private
repositories, commit messages and titles can end up on the card, and everyone who
sees your README sees them. The website ignores this option.

## What GitHub gives

- GitHub keeps only the newest events (at most 300), so `days=0` does not reach far back.
- Its events no longer list the commits of a push or the title of a pull request.
  The card asks for them once per push or pull request it shows. When that fails,
  for example on a deleted branch, the entry says less.
- A token is not required, but without one GitHub allows only 60 requests an hour.

## Differences from the plugin

`limit` stops at 20 instead of 1000, `load` is not needed, `visibility` starts at
`public`, organizations and repository mode are not supported, and comments are
shown as plain text.
