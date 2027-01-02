# Third-party notices

## github-readme-stats

The theme list in `src/card/languages/theme.rs` and the layouts, sizes and options of the languages card (`src/card/languages/render.rs`, `src/card/languages/options.rs`) are adapted from the top-languages card of [github-readme-stats](https://github.com/anuraghazra/github-readme-stats), used under the MIT License. The stats card in `src/card/stats/` follows its stats card the same way: the layout and options (`render.rs`, `options.rs`), the rank formula (`rank.rs`), the icons (`icons.rs`), the GraphQL numbers (`data.rs`) and the 75 themes (`theme.rs`). The pin card in `src/card/pin/` follows its pin card (`/api/pin`) the same way: the layout and options (`render.rs`, `options.rs`), the icons (`icons.rs`), the 75 themes (`theme.rs`), the badge translations for the languages it has (`locale.rs`, from `repoCardLocales`) and the language colors (`language_colors.json`, from `languageColors.json`). The gist card in `src/card/gist/` follows its gist card (`/api/gist`) the same way: the layout and options (`render.rs`, `options.rs`), the icons (`icons.rs`) and the 75 themes (`theme.rs`). Most titles and "no data" lines in `src/card/languages/locale.rs` are from its `langCardLocales`:

```
MIT License

Copyright (c) 2020 Anurag Hazra

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## github-readme-activity-graph

The graph themes in `src/card/graph/theme.rs` that are not in the first seven entries are taken from the theme list of [github-readme-activity-graph](https://github.com/Ashutosh00710/github-readme-activity-graph), used under the MIT License:

```
MIT License

Copyright (c) 2020 Ashutosh Dwivedi

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## github-readme-streak-stats

The streak card in `src/card/streak/` follows [github-readme-streak-stats](https://github.com/DenverCoder1/github-readme-streak-stats): its streak rules, its layout, its options and its 167 themes (`src/card/streak/theme.rs`), used under the MIT License:

```
MIT License

Copyright (c) 2020 Jonah Lawrence

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## emoji-name-map

The emoji table in `src/card/pin/emoji.rs` (shortcode to emoji, 1,829 names) is the data of [emoji-name-map](https://github.com/IonicaBizau/emoji-name-map) 2.0.3, the package github-readme-stats uses for its pin card, used under the MIT License:

```
The MIT License (MIT)

Copyright (c) 2016-25 Ionică Bizău <bizauionica@gmail.com> (https://ionicabizau.net)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## github-profile-trophy

The trophy card in `src/card/trophy/` is a port of [github-profile-trophy](https://github.com/ryo-ma/github-profile-trophy): the trophies and ranks (`list.rs`), the numbers and GraphQL request (`data.rs`), the layout and options (`render.rs`, `options.rs`), the drawings (`icons.rs`) and the themes (`theme.rs`), used under the MIT License:

```
Copyright (c) 2020 ryo-ma

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
```

## lowlighter/metrics

The cards in `src/card/metrics/` are ports of plugins of [lowlighter/metrics](https://github.com/lowlighter/metrics), used under the MIT License. For the achievements card: the ranks and wording (`rules.rs`), the badge icons (`icons.rs`), the requests (`queries/`) and the layout (`render.rs`). For the activity card: the events read and their wording (`data.rs`) and the layout (`render.rs`); its icons (`icons.rs`) are [Octicons](https://github.com/primer/octicons), MIT License, Copyright (c) GitHub Inc. For the calendar card: the layout (`render.rs`) and its Octicons icon. For the code card: how a snippet is picked (`data.rs`), the layout (`render.rs`) and its Octicons icon. For the contributors card: how commits and categories are counted (`data.rs`), the layout (`render.rs`) and its Octicons icon. For the discussions and follow-up cards: what is counted and asked of GitHub, the layouts (`render.rs`) and their Octicons icons (`icons.rs`). For the gists and coding habits cards: what is counted (`data.rs`), the layouts and their Octicons icons.

```
MIT License

Copyright (c) 2020-present lowlighter

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
