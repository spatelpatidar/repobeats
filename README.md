<p align="center">
  <img alt="Repobeats" src="assets/main-logo.svg" width="50%">
</p>

# Repobeats

GitHub repository cards (activity, arcade, chat, contributors, gist, graph, hero, languages, metrics (achievements, activity, calendar, code, contributors, discussions, followup, gists, habits), overview, pin, stats, streak, trophy), generated as SVG files by a GitHub Action in your own workflow.

There is no sign-in, no GitHub App to install, no hosted service and no database. The Action runs on your runner as a prebuilt Docker image, reads the repository with a token you provide, and writes an SVG file. Your token and your repository data never go to a third party; the only network calls are to `api.github.com`.

The card shows pushes, opened and closed issues, opened and closed pull requests, the five most active contributors, and the change against the previous period of the same length.

## Cards

Generated weekly by [`showcase.yml`](.github/workflows/showcase.yml) and stored on the `output` branch. Click a card name for its options and full documentation.

### [`card: activity`](docs/cards/activity.md)

Pushes, issues, pull requests, top contributors, change against the previous period.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/spatelpatidar/repobeats/output/activity-dark.svg">
  <img alt="Activity card" src="https://raw.githubusercontent.com/spatelpatidar/repobeats/output/activity-light.svg">
</picture>

### [`card: arcade`](docs/cards/arcade.md)

The contribution calendar of a profile played as a game: a container crane (2D or 3D), a snake, a brick breaker, Pac-Man, Tetris, a car race, a fishing trip, a code forest, an aquarium or a pixel city.

<img alt="Arcade card, 3D crane" src="docs/assets/arcade-crane-3d.svg">

### [`card: chat`](docs/cards/chat.md)

A chat conversation about your profile: name and picture from GitHub, up to 5 messages from each side, 16 languages, 15 themes and six message-box layouts (default, WhatsApp, iMessage, Instagram, Telegram, Messenger).

<img alt="Chat card" src="docs/assets/chat-default.svg">

### [`card: contributors`](docs/cards/contributors.md)

Ranked contributors with a bar per person.

<img alt="Contributors card" src="https://raw.githubusercontent.com/spatelpatidar/repobeats/output/contributors-dark.svg">

### [`card: gist`](docs/cards/gist.md)

One gist with its description, language, stars and forks, with the 75 themes of github-readme-stats.

<img alt="Gist card" src="docs/assets/gist-radical.svg">

### [`card: graph`](docs/cards/graph.md)

Line graph of a GitHub profile's daily contributions (sample with made-up data).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/graph-dracula.svg">
  <img alt="Contribution graph card" src="docs/assets/graph-light.svg">
</picture>

### [`card: hero`](docs/cards/hero.md)

A profile card for a README: your photo as a mosaic of cells that follows the real image, your name as a dot-matrix banner, your bio and your city.

<img alt="Hero card" src="docs/assets/hero-ember.svg">


### [`card: languages`](docs/cards/languages.md)

Language breakdown by bytes of code.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/spatelpatidar/repobeats/output/languages-dracula.svg">
  <img alt="Languages card" src="https://raw.githubusercontent.com/spatelpatidar/repobeats/output/languages-light.svg">
</picture>

### [`card: overview`](docs/cards/overview.md)

Stars, forks, open issues, watchers, license, last push, latest release.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/spatelpatidar/repobeats/output/overview-nord.svg">
  <img alt="Overview card" src="https://raw.githubusercontent.com/spatelpatidar/repobeats/output/overview-light.svg">
</picture>

### [`card: pin`](docs/cards/pin.md)

One repository with its description, language, stars and forks, with the 75 themes of github-readme-stats.

<img alt="Pin card" src="docs/assets/pin-radical.svg">

### [`card: stats`](docs/cards/stats.md)

Stars, commits, pull requests, issues, contributions and a rank of a GitHub profile, with the 75 themes of github-readme-stats.

<img alt="Stats card" src="docs/assets/stats-radical.svg">

### [`card: streak`](docs/cards/streak.md)

Total contributions, current streak and longest streak of a GitHub profile, with the 167 themes of github-readme-streak-stats.

<img alt="Streak card" src="docs/assets/streak-radical.svg">

### [`card: trophy`](docs/cards/trophy.md)

Ranked trophies for a GitHub profile, a port of github-profile-trophy with its 25 themes.

<img alt="Trophy card" src="docs/assets/trophy-default.svg">

### [`card: metrics_achievements`](docs/cards/metrics/achievements.md)

GitHub achievements of a profile with ranks, a port of the achievements plugin of lowlighter/metrics.

<img alt="Achievements card" src="docs/assets/metrics-achievements-default.svg">

### [`card: metrics_activity`](docs/cards/metrics/activity.md)

Recent activity of a GitHub user, a port of the activity plugin of lowlighter/metrics.

<img alt="Recent activity card" src="docs/assets/metrics-activity-default.svg">

### [`card: metrics_calendar`](docs/cards/metrics/calendar.md)

The contribution calendar of several years, a port of the calendar plugin of lowlighter/metrics.

<img alt="Contributions calendar card" src="docs/assets/metrics-calendar-default.svg">

### [`card: metrics_code`](docs/cards/metrics/code.md)

A snippet from a recent commit, a port of the code plugin of lowlighter/metrics.

<img alt="Code snippet card" src="docs/assets/metrics-code-default.svg">

### [`card: metrics_contributors`](docs/cards/metrics/contributors.md)

Who authored the commits of a repository, a port of the contributors plugin of lowlighter/metrics.

<img alt="Metrics contributors card" src="docs/assets/metrics-contributors-default.svg">

### [`card: metrics_discussions`](docs/cards/metrics/discussions.md)

Discussions started, comments, answers, upvotes and categories, a port of the discussions plugin of lowlighter/metrics.

<img alt="Discussions card" src="docs/assets/metrics-discussions-default.svg">

### [`card: metrics_followup`](docs/cards/metrics/followup.md)

Open, closed and merged issues and pull requests, a port of the follow-up plugin of lowlighter/metrics.

<img alt="Follow-up card" src="docs/assets/metrics-followup-default.svg">

### [`card: metrics_gists`](docs/cards/metrics/gists.md)

Gists with their files, comments, stargazers and forks, a port of the gists plugin of lowlighter/metrics.

<img alt="Gists card" src="docs/assets/metrics-gists-default.svg">

### [`card: metrics_habits`](docs/cards/metrics/habits.md)

Facts and charts about your recent commits, a port of the habits plugin of lowlighter/metrics.

<img alt="Coding habits card" src="docs/assets/metrics-habits-default.svg">

Nineteen themes are built in on the activity, contributors and overview cards, and you can set your own colors: see [Themes and colors](docs/themes-and-colors.md).

## Use it

Add a step to a workflow. It has the same shape as `lowlighter/metrics`:

```yaml
- uses: actions/checkout@v4

- name: Repobeats - respondo-grpc
  uses: spatelpatidar/repobeats@v0.3.0
  continue-on-error: true
  timeout-minutes: 10
  with:
    token: ${{ secrets.METRICS_TOKEN }}
    user: spatelpatidar
    repo: respondo-grpc
    card: activity
    theme: dracula
    filename: repobeats.respondo-grpc.svg
    output_action: none
```

`output_action: none` leaves the file in the workspace for later steps. `output_action: commit` commits and pushes it to the checked-out branch (the job needs `permissions: contents: write`). A complete workflow with a schedule is in [`examples/repobeats.yml`](examples/repobeats.yml).

Then embed the file:

```md
![Repobeats](./repobeats.respondo-grpc.svg)
```

## Documentation

### Cards

| Card | Shows |
| --- | --- |
| [`activity`](docs/cards/activity.md) | Contributions, issue ratio, pull requests, pushes, charts, top contributors, change against the previous period. |
| [`contributors`](docs/cards/contributors.md) | Up to 10 contributors for the period, with a bar and share per person. |
| [`languages`](docs/cards/languages.md) | The languages of one repository, or of all of a user's repositories, in five layouts with the github-readme-stats themes. |
| [`overview`](docs/cards/overview.md) | Stars, forks, open issues, watchers, license, language, last push, latest release. |
| [`graph`](docs/cards/graph.md) | Contribution graph of a GitHub profile over 1 to 365 days. |
| [`streak`](docs/cards/streak.md) | Total contributions, current streak and longest streak of a GitHub profile, in days or weeks. |
| [`stats`](docs/cards/stats.md) | Stars, commits, pull requests, issues, contributions and a rank of a GitHub profile, with the github-readme-stats themes. |
| [`pin`](docs/cards/pin.md) | One repository with its description, language, stars and forks, with the github-readme-stats themes. |
| [`gist`](docs/cards/gist.md) | One gist with its description, language, stars and forks, with the github-readme-stats themes. |
| [`trophy`](docs/cards/trophy.md) | Ranked trophies for a GitHub profile, with the github-profile-trophy themes. |
| [`hero`](docs/cards/hero.md) | A profile card: the photo as a mosaic that follows the real image, the name as a dot banner, the bio and the city. |
| [`arcade`](docs/cards/arcade.md) | The contribution calendar as a container crane (2D or 3D), snake, brick breaker, Pac-Man, Tetris, car race, fishing game, code forest, aquarium or pixel city. |
| [`metrics_achievements`](docs/cards/metrics/achievements.md) | GitHub achievements with ranks, from lowlighter/metrics. |
| [`metrics_activity`](docs/cards/metrics/activity.md) | Recent activity of a GitHub user, from lowlighter/metrics. |
| [`metrics_calendar`](docs/cards/metrics/calendar.md) | Contribution calendar of a GitHub user, from lowlighter/metrics. |
| [`metrics_code`](docs/cards/metrics/code.md) | A code snippet from a recent commit, from lowlighter/metrics. |
| [`metrics_contributors`](docs/cards/metrics/contributors.md) | Who authored the commits of a repository, from lowlighter/metrics. |
| [`metrics_discussions`](docs/cards/metrics/discussions.md) | Discussion numbers of a user, from lowlighter/metrics. |
| [`metrics_followup`](docs/cards/metrics/followup.md) | State of issues and pull requests, from lowlighter/metrics. |
| [`metrics_gists`](docs/cards/metrics/gists.md) | Gist numbers of a user, from lowlighter/metrics. |
| [`metrics_habits`](docs/cards/metrics/habits.md) | Coding habits of a user, from lowlighter/metrics. |
| [`chat`](docs/cards/chat.md) | A chat conversation about a profile: GitHub name and picture, 5 + 5 messages, locales, themes, WhatsApp / iMessage / Instagram / Telegram / Messenger layouts. |

### Guides

| Guide | What is in it |
| --- | --- |
| [Inputs](docs/inputs.md) | Every Action input, with defaults. |
| [Themes and colors](docs/themes-and-colors.md) | Theme gallery and the custom `colors` list. |
| [Animation](docs/animation.md) | What animates, and how to turn it off. |
| [Tokens and privacy](docs/tokens.md) | Which token to use, and what ends up in the SVG. |
| [Graph server](docs/graph-server.md) | Serve the contribution graph over HTTP. |
| [Releases](docs/releases.md) | How versions, tags and Docker images are published. |
| [Local use and development](docs/development.md) | CLI, source layout and checks. |

The same list, as a page: [docs/README.md](docs/README.md). To contribute, see [CONTRIBUTING.md](CONTRIBUTING.md) and [BUILD_AND_TEST.md](BUILD_AND_TEST.md).

## Changes from the hosted version

The original project was a web service with GitHub OAuth sign-in, a GitHub App with admin verification, a database and a cache. All of that is removed. The activity card renderer and the activity model are unchanged apart from new themes.

## License

MIT. This project is a clean-room implementation and is not affiliated with Axiom.

The theme list and the look of the languages card come from [github-readme-stats](https://github.com/anuraghazra/github-readme-stats) (MIT), and the stats, pin and gist cards with their themes likewise, and the streak card and its themes from [github-readme-streak-stats](https://github.com/DenverCoder1/github-readme-streak-stats) (MIT). Its copyright notice is in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

The trophy card and its themes are ported from [github-profile-trophy](https://github.com/ryo-ma/github-profile-trophy) (MIT).
