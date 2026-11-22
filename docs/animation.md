# Animation

[← Back to README](../README.md) · [All docs](README.md)

Cards animate by default, using CSS inside the SVG. It works when the file is embedded with `<img>` or `![]()` and needs no JavaScript.

| Where | Effect |
| --- | --- |
| All cards | Panels rise and fade in one after another. |
| `activity` | Chart bars grow from the baseline in a left-to-right wave. Header day strip and contributor heat cells fade in. A ring pings around the header icon, and the trend arrows bob slowly. |
| `languages` | The stacked bar wipes in from the left, then the legend rows rise. |
| `contributors` | Rows rise in and each bar grows from the left. |
| `overview` | Tiles rise in one after another. |

## Turning it off

`animate: false` removes the animation CSS from the file entirely and writes a static card.

```yaml
with:
  animate: false
```

## Reduced motion

Viewers who turn on "reduce motion" in their system settings see the finished card with no movement.
