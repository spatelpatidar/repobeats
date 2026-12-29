# `card: metrics_achievements`

[← Back to README](../../../README.md) · [All docs](../../README.md)

GitHub achievements of a user, ranked S, A, B or C. A port of the achievements plugin of [lowlighter/metrics](https://github.com/lowlighter/metrics).

<img alt="Achievements card, default theme" src="../../assets/metrics-achievements-default.svg">

<img alt="Achievements card, compact layout, dracula theme" src="../../assets/metrics-achievements-compact-dracula.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.METRICS_TOKEN }}
    user: octocat
    card: metrics_achievements
    metrics_achievements_options: display=compact&threshold=B
    filename: metrics_achievements.svg
```

Server: `/metrics/achievements?username=octocat`. Without `username` it opens the `/metrics` page. A full workflow is in [`examples/metrics/achievements.yml`](../../../examples/metrics/achievements.yml).

## Options

| Option | Values | Default |
| --- | --- | --- |
| `theme` | the [overview card themes](../../themes-and-colors.md) | `light` |
| `display` | `detailed`, `compact` | `detailed` |
| `threshold` | `S`, `A`, `B`, `C`, `X` (all, also locked) | `C` |
| `secrets` | show secret achievements | `true` |
| `limit` | 0 to 100, 0 is all | `0` |
| `only` | names, comma separated | |
| `ignored` | names, comma separated | |
| `hide_border` | `true`, `false` | `false` |

Names: developer, forker, contributor, manager, reviewer, packager, gister, worker, stargazer, follower, influencer, maintainer, inspirer, polyglot, member, sponsor, deployer, chatter, helper, verified, automator, octonaut.

## Token

A token is required. `manager` needs `read:project`, `packager` needs `read:packages`, `worker` needs `read:org`. A badge the token cannot read is left out.

## Differences from metrics

- Users only, not organizations.
- No unlock dates.
- `explorer` and `infographile` are not included: the first needs a github.com web page, the second is about the metrics project.
- Forks, languages and deployments are counted over the 100 most recently pushed public repositories.
