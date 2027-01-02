# Metrics gists card

[← Back to README](../../../README.md) · [All docs](../../README.md)

`card: metrics_gists` shows how many gists a user has, with their files, comments,
stargazers and forks, a port of the gists plugin of
[lowlighter/metrics](https://github.com/lowlighter/metrics).

<img alt="Gists card, default look" src="../../assets/metrics-gists-default.svg">

<img alt="Gists card, dracula theme" src="../../assets/metrics-gists-dracula.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.METRICS_TOKEN }}
    user: your-login
    card: metrics_gists
    filename: metrics_gists.svg
    output_action: commit
```

On a server: `/metrics/gists?username=your-login`. Every option can be tried on the
`/metrics` page. More steps are in
[examples/metrics/gists.yml](../../../examples/metrics/gists.yml). The card needs a token.

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `theme` | `light` | `light` is the look of the plugin, without background or border. Another [overview card theme](../../themes-and-colors.md) colors it. |
| `hide_border` | `false` | No border. |

## What is read

Up to 1,000 gists, 100 per request. The number of gists includes forks of other
people's gists; files, comments, stargazers and forks leave them out, as the
plugin does. On a server only public gists are counted. The Action and the CLI
count what the token can see, so your own token adds your secret gists to the
numbers. Nothing but the numbers is drawn.
