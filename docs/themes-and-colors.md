# Themes and colors

[← Back to README](../README.md) · [All docs](README.md)

Every card takes either a built-in `theme` or a custom `colors` list. The contribution graph has its own theme list (`GRAPH_THEMES` in `src/card/graph/theme.rs`), the pin card has the same 75 in its own copy (`PIN_THEMES` in `src/card/pin/theme.rs`, default `default-repocard`, roles `title`, `icon`, `text`, `background`, `border`), the gist card has its own 75 (`GIST_THEMES` in `src/card/gist/theme.rs`, default `default`, same roles), the stats card has its own 75 (`STATS_THEMES` in `src/card/stats/theme.rs`, the list of github-readme-stats, with the roles `title`, `icon`, `text`, `background`, `border`), the streak card has its own 167 (`STREAK_THEMES` in `src/card/streak/theme.rs`, the list of github-readme-streak-stats, with the roles `background`, `border`, `stroke`, `ring`, `fire`, `currStreakNum`, `sideNums`, `currStreakLabel`, `sideLabels`, `dates`), the languages card has its own (`LANGUAGE_THEMES` in `src/card/languages/theme.rs`, the theme list of github-readme-stats: `radical`, `tokyonight`, `shadow-red`, `github-dark` and about 70 more), and the activity, contributors and overview cards share another (`CardTheme`). A graph theme is not offered on the languages card; add a theme to `LANGUAGE_THEMES` to give it one. Until the other repository cards have their own copy of a theme, it also offers every graph theme its list lacks, so a theme added to `GRAPH_THEMES` appears on all cards with no other code change. A repository card draws such a theme with panels, muted text and series colors derived from the theme's background, text, `title` and `line` colors, the way a custom `colors` list is. The graph list also holds the themes of github-readme-activity-graph (34 more, such as `radical`, `gruvbox`, `github-dark` and `synthwave-84`), so those appear on the activity, contributors and overview cards as well. A name both lists have (`dark`, `dracula`, `nord`, `tokyo-night`, `solarized-light`, `github-dimmed`, `light`) keeps the card's own colors.

## Theme gallery

Set `theme:` to one of the names below. All examples are the [activity card](cards/activity.md).

<table>
  <tr>
    <td width="50%" align="center">
      <img alt="light theme" width="100%" src="assets/activity-light.svg"><br>
      <sub><code>light</code> (default)</sub>
    </td>
    <td width="50%" align="center">
      <img alt="dark theme" width="100%" src="assets/activity-dark.svg"><br>
      <sub><code>dark</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img alt="github-dimmed theme" width="100%" src="assets/activity-github-dimmed.svg"><br>
      <sub><code>github-dimmed</code></sub>
    </td>
    <td width="50%" align="center">
      <img alt="dracula theme" width="100%" src="assets/activity-dracula.svg"><br>
      <sub><code>dracula</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img alt="nord theme" width="100%" src="assets/activity-nord.svg"><br>
      <sub><code>nord</code></sub>
    </td>
    <td width="50%" align="center">
      <img alt="tokyo-night theme" width="100%" src="assets/activity-tokyo-night.svg"><br>
      <sub><code>tokyo-night</code></sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img alt="solarized-light theme" width="100%" src="assets/activity-solarized-light.svg"><br>
      <sub><code>solarized-light</code></sub>
    </td>
    <td width="50%"></td>
  </tr>
</table>

## Custom colors

`colors` takes 4 or 5 hex codes. The position in the list decides what each color is used for, and the list replaces `theme`.

| Index | Role | Used for |
| --- | --- | --- |
| `[0]` | background | Card background. `transparent` is allowed here only. Panel fill, borders and highlights are mixed from it. |
| `[1]` | primary | Titles, header icon and day strip, the Issues series, top contributor names, bars and heat cells, first overview tiles. |
| `[2]` | secondary | The Pull Requests series. |
| `[3]` | text | Values and labels. Muted text (deltas, subtitles) is this color mixed into the background. |
| `[4]` | tertiary, optional | The Pushes series. When omitted it is the primary color with its hue turned 120 degrees. |

```yaml
- uses: spatelpatidar/repobeats@v0.3.0
  with:
    repo: spatelpatidar/respondo-grpc
    colors: "0b1020,ff4d8d,4dd2ff,eef1ff,ffd166"   # bg, primary, secondary, text, tertiary
```

### Accepted forms

`#rrggbb` or `#rgb`, with or without the `#`, separated by commas or spaces, or a JSON array.

> In a workflow file, leave out the `#` or quote the value, because YAML reads an unquoted `#` as the start of a comment.

### Checking the mapping

Every generated SVG starts with a comment that records the mapping, so you can check which position ended up where:

```
<!-- repobeats colors: [0] background=#0b1020, [1] primary=#ff4d8d, [2] secondary=#4dd2ff, [3] text=#eef1ff, [4] tertiary=#ffd166 -->
```

### What stays fixed

- The green and red of trend arrows (a light or dark variant is picked from your background).
- The GitHub language colors on the [languages card](cards/languages.md).

### Errors

An invalid list stops the run with a message naming the position, for example ``colors[1] (primary) is `#12345`: use #rgb or #rrggbb``.

### Graph card

The [graph card](cards/graph.md) does not use `colors`. It has its own per-part parameters (`bg_color`, `line`, `point`, ...).

## Advanced colors

Every card has an Advanced section on its page. It sets the background and the color of single parts, on top of a theme. Nothing set means the theme is used as is.

`bg_color` takes a hex color, `transparent`, or a gradient `angle,hex,hex[,hex[,hex]]` with 2 to 4 colors, for example `bg_color=35,4158d0,c850c0`. The angle is a whole number from -360 to 360.

| Card | Per-part parameters |
| --- | --- |
| activity, contributors, overview | `bg_color`, `border_color`, `panel_color`, `title_color`, `text_color`, `muted_color`, `primary_color`, `secondary_color`, `tertiary_color` |
| graph | `bg_color`, `border_color`, `color`, `title_color`, `line`, `point`, `area_color` |
| languages | `title_color`, `text_color`, `bg_color`, `border_color` |
| streak, stats, pin, gist | see their card pages |

On activity, contributors and overview, `primary_color`, `secondary_color` and `tertiary_color` color the series and tiles (issues, pull requests, pushes, contributors and the like). In the action they go in `style_options`, on the command line in `--style-options`, and on the server in the URL. A bad value stops the run with a message that names the parameter.
