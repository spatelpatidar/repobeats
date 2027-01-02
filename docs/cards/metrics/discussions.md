# Metrics discussions card

[← Back to README](../../../README.md) · [All docs](../../README.md)

`card: metrics_discussions` shows the discussions a user started, their comments,
answers and upvotes, and the categories they post in, a port of the discussions
plugin of [lowlighter/metrics](https://github.com/lowlighter/metrics).

<img alt="Discussions card, default look" src="../../assets/metrics-discussions-default.svg">

<img alt="Discussions card, dracula theme" src="../../assets/metrics-discussions-dracula.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.METRICS_TOKEN }}
    user: your-login
    card: metrics_discussions
    filename: metrics_discussions.svg
    output_action: commit
```

On a server: `/metrics/discussions?username=your-login`. Every option can be tried on the
`/metrics` page. More steps are in
[examples/metrics/discussions.yml](../../../examples/metrics/discussions.yml). The card needs a token.

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `theme` | `light` | `light` is the look of the plugin, without background or border. Another [overview card theme](../../themes-and-colors.md) colors it. |
| `categories` | `true` | Show the categories. |
| `categories_limit` | `0` | Categories shown, 0 to 100. `0` shows all. |
| `hide_border` | `false` | No border. |

## What is read

Up to 1,000 discussions and 1,000 comments, 100 per request; with more, the card
says so. On a server only what is in public repositories is counted. The Action
and the CLI count what the token can see, so a token with access to private
repositories adds their numbers and category names to the card.

## Differences from the plugin

`categories_limit` is written with an underscore (the dot works too), and reading
stops after 1,000 of each.
