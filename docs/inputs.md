# Inputs

[← Back to README](../README.md) · [All docs](README.md)

Every input of the Action. The same options exist on the command line (see [Local use and development](development.md)).

| Input | Default | Notes |
| --- | --- | --- |
| `token` | empty | See [Tokens](tokens.md). |
| `user` | current repo owner | Only needed when `repo` is a bare name. |
| `repo` | current repository | `owner/name`, or a bare name together with `user`. |
| `card` | `activity` | `activity`, `languages`, `contributors`, `overview`, `graph`, `streak`, `stats`, `pin`, `gist`, `trophy`, `hero`, `arcade`, `metrics_achievements`, `metrics_activity`, `metrics_calendar`, `metrics_code`, `metrics_contributors`, `metrics_discussions`, `metrics_followup`, `metrics_gists` or `metrics_habits`. See [Cards](README.md#cards). |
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
| `hero_options` | empty | Only for `card: hero`. A query string such as `theme=ice&portrait_color=original`. See [Hero card](cards/hero.md). |
| `hero_image` | empty | Only for `card: hero`. A PNG, JPEG, GIF or WebP file in the workspace to use instead of the profile photo. |
| `arcade_options` | empty | Only for `card: arcade`. A query string such as `game=crane&view=3d`. Set `user`. A token is required. See [Arcade card](cards/arcade.md). |
| `trophy_options` | empty | Only for `card: trophy`. A query string such as `theme=onedark&column=4`. See [Trophy card](cards/trophy.md). |
| `metrics_achievements_options` | empty | Only for `card: metrics_achievements`. A query string such as `display=compact&threshold=B`. See [Achievements card](cards/metrics/achievements.md). |
| `metrics_activity_options` | empty | Only for `card: metrics_activity`. A query string such as `limit=8&filter=push,pr`. See [Metrics activity card](cards/metrics/activity.md). |
| `metrics_calendar_options` | empty | Only for `card: metrics_calendar`. A query string such as `limit=3&scale=accent`. See [Metrics calendar card](cards/metrics/calendar.md). |
| `metrics_code_options` | empty | Only for `card: metrics_code`. A query string such as `lines=20&languages=rust`. See [Metrics code card](cards/metrics/code.md). |
| `metrics_contributors_options` | empty | Only for `card: metrics_contributors`. A query string such as `base=v1.0.0&contributions=true`. See [Metrics contributors card](cards/metrics/contributors.md). |
| `metrics_discussions_options` | empty | Only for `card: metrics_discussions`. A query string such as `categories_limit=5`. See [Metrics discussions card](cards/metrics/discussions.md). |
| `metrics_followup_options` | empty | Only for `card: metrics_followup`. A query string such as `sections=repositories,user`. See [Metrics follow-up card](cards/metrics/followup.md). |
| `metrics_gists_options` | empty | Only for `card: metrics_gists`. A query string such as `theme=dracula`. See [Metrics gists card](cards/metrics/gists.md). |
| `metrics_habits_options` | empty | Only for `card: metrics_habits`. A query string such as `charts=true`. See [Metrics coding habits card](cards/metrics/habits.md). |
| `chat_options` | empty | Only for `card: chat`. A query string such as `layout=whatsapp&theme=emerald&locale=fr`. Set `user`. See [Chat card](cards/chat.md). |
| `chat_messages` | empty | Only for `card: chat`. Lines starting with `<` (visitor) or `>` (you), 5 per side. See [Chat card](cards/chat.md). |
| `chat_file` | empty | Only for `card: chat`. Path of a JSON file with `name`, `status`, `label`, `avatar`, `messages` and `locales`. See [Chat card](cards/chat.md). |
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

A complete workflow with a schedule is in [`examples/repobeats.yml`](../examples/repobeats.yml). Every card also has its own workflow with all its options, one step each: see [`examples/`](../examples/README.md).
