# Inputs

[← Back to README](../README.md) · [All docs](README.md)

Every input of the Action. The same options exist on the command line (see [Local use and development](development.md)).

| Input | Default | Notes |
| --- | --- | --- |
| `token` | empty | See [Tokens](tokens.md). |
| `user` | current repo owner | Only needed when `repo` is a bare name. |
| `repo` | current repository | `owner/name`, or a bare name together with `user`. |
| `card` | `activity` | `activity`, `languages`, `contributors`, `overview`, `graph`, `streak`, `stats`, `pin`, `gist` or `trophy`. See [Cards](README.md#cards). |
| `theme` | the card's first theme (`light`; `github` on the graph) | `light`, `dark`, `github-dimmed`, `dracula`, `nord`, `tokyo-night`, `solarized-light`, `aurora`, `neon-nights`, `sunset`, `emerald`, `ultraviolet`, `cyber-lime`, `crimson`, `gold-rush`, `bubblegum`, `mint-fresh`, `sky-pop`, `citrus`. See [Themes and colors](themes-and-colors.md). |
| `colors` | empty | 4 or 5 hex codes. Replaces `theme`. See [Custom colors](themes-and-colors.md#custom-colors). |
| `animate` | `true` | `false` writes a static card. See [Animation](animation.md). |
| `size` | `medium` | Width: `small` (610px), `medium` (814px), `large` (1221px). Height follows the card. |
| `period` | `30` | `7`, `14`, `30`, `90`, `180` or `365` days. Used by `activity` and `contributors`. |
| `streak_options` | empty | Only for `card: streak`. A query string such as `theme=radical&mode=weekly&exclude_days=Sat,Sun`. Set `user`. A token is required. See [Streak card](cards/streak.md). |
| `stats_options` | empty | Only for `card: stats`. A query string such as `theme=radical&show_icons=true&show=reviews&hide=issues`. Set `user`. A token is required. See [Stats card](cards/stats.md). |
| `pin_options` | empty | Only for `card: pin`. A query string such as `theme=radical&show_owner=true`. Set `repo`. No token is needed for a public repository. See [Pin card](cards/pin.md). |
| `gist_id` | empty | Only for `card: gist`. The id of a public gist, the hex string at the end of its URL. See [Gist card](cards/gist.md). |
| `gist_options` | empty | Only for `card: gist`. A query string such as `theme=radical&show_owner=true`. A token adds the star count, which the REST API does not give. See [Gist card](cards/gist.md). |
| `trophy_options` | empty | Only for `card: trophy`. A query string such as `theme=onedark&column=4`. See [Trophy card](cards/trophy.md). |
| `languages_options` | empty | Only for `card: languages`. A query string such as `layout=compact&langs_count=8`. Set `user` and no `repo` for all of a user's repositories. See [Languages card](cards/languages.md). |
| `style_options` | empty | Only for `activity`, `contributors` and `overview`. A query string of per-part colors such as `bg_color=35,4158d0,c850c0&title_color=ffffff&primary_color=ff0066`. See [Advanced colors](themes-and-colors.md#advanced-colors). |
| `graph_options` | empty | Only for `card: graph` (set `user`, no `repo`). A query string such as `days=31&area=true`. See [Contribution graph](cards/graph.md). |
| `filename` | `repobeats.svg` | Path relative to the workspace. Parent folders are created. |
| `max_pages` | `50` | API pages (100 items each) read per list. Raise it for very busy repositories. |
| `output_action` | `none` | `none` or `commit`. |
| `commit_message` | `chore: update repobeats card` | Used with `commit`. |

## Output actions

- `output_action: none` leaves the file in the workspace for later steps.
- `output_action: commit` commits and pushes it to the checked-out branch. The job needs `permissions: contents: write`.

A complete workflow with a schedule is in [`examples/repobeats.yml`](../examples/repobeats.yml).
