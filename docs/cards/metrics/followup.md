# Metrics follow-up card

[← Back to README](../../../README.md) · [All docs](../../README.md)

`card: metrics_followup` shows how many issues and pull requests are open, closed
or merged, a port of the follow-up plugin of
[lowlighter/metrics](https://github.com/lowlighter/metrics).

<img alt="Follow-up card with both sections, default look" src="../../assets/metrics-followup-default.svg">

<img alt="Follow-up card in depth, dracula theme" src="../../assets/metrics-followup-dracula.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.METRICS_TOKEN }}
    user: your-login
    card: metrics_followup
    filename: metrics_followup.svg
    output_action: commit
```

On a server: `/metrics/followup?username=your-login`. Every option can be tried on the
`/metrics` page. More steps are in
[examples/metrics/followup.yml](../../../examples/metrics/followup.yml). The card needs a token.

## Options

| Option | Default | Meaning |
| --- | --- | --- |
| `theme` | `light` | `light` is the look of the plugin, without background or border. Another [overview card theme](../../themes-and-colors.md) colors it. |
| `sections` | `repositories` | `repositories` (on the user's repositories), `user` (opened by the user) or both. |
| `indepth` | `false` | Split the repository numbers into those from the community and from collaborators. |
| `archived` | `true` | Count archived repositories. |
| `hide_border` | `false` | No border. |

## What is read

The `repositories` section reads up to 500 repositories the user or organization
owns, forks left out, 100 per request. Drafts and skipped are only counted with
`indepth`, which searches the 20 repositories pushed to last that have issues or
pull requests, one request each. The card says when it left repositories out.

Collaborators are those GitHub lists for the token, which needs push access to
the repository; otherwise, and always on a server, only the owner counts as one.
On a server only public repositories are counted. The Action and the CLI count
what the token can see.

## Differences from the plugin

A single repository cannot be picked. `indepth` covers 20 repositories, its
numbers do not overlap (a draft is not also "open", a skipped issue not also
"closed"), and "From communities" holds what people from outside opened.
