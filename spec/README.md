# The textchart spec — `textchart/v1`

One JSON document. Several backends. The document is the data; a renderer is a
choice.

## Why there is no single authority

draw's `?d=` payload and textchart's spec overlap, but neither contains the
other: draw draws SVG for shapes that only make sense with a canvas, and
textchart draws characters for shapes draw has no type for (heatmaps,
pictograms, matrices, gantt charts, box plots, funnels, diverging bars, bullet
graphs).

So the relationship is **profile, not ownership**:

```
draw's ?d= payload  ──►  textchart renders the subset it can  ──►  characters
        │
        └──────────►  draw renders it  ──►  SVG
```

The same data document goes to both. The `type` field says which shape it is;
each backend refuses the shapes it cannot draw, by name, instead of guessing.

## The document

```json
{
  "spec": "textchart/v1",
  "type": "bar",
  "title": "gonet 代码统计 —— v0.6.0",
  "data": [{ "label": "开发", "value": 10192 }]
}
```

- `spec` — the version. Optional; when present it must be `textchart/v1`.
- `type` — the shape. Required.
- `title` — a caption. Optional; backends that draw a title use it.

Anything a backend does not know is an error, not a shrug:

```console
$ textchart validate spec.json
ok: spec.json is a valid textchart/v1 (bar)

$ textchart apply spec.json
unknown type "nope" — this backend draws: bar, stacked, sparkline, dot, heatmap, pictogram, matrix, gantt, bullet, diverging, funnel, boxplot
```

## The types

### Shared with draw

These four use draw's own shapes, so they turn into a draw link with a
one-line translation.

| `type` | shape | draw's type | notes |
|---|---|---|---|
| `bar` | horizontal bars | `bar` | one row per item, value and share travel with the bar |
| `stacked` | one bar, split by share | `pie` | a legend names every share, with the absolute value |
| `sparkline` | one row per series | `line` | `▁▂▃▄▅▆▇█`, one glyph per point |
| `dot` | scatter plot | `scatter` | discrete points, nothing connected |

The draw column is a translation, not an identity: `stacked` becomes a pie on
draw's side, and draw's line wants x labels the spec may not have. The other
eight types have no draw counterpart at all — characters are their only road
out.

```json
{ "type": "bar", "data": [{ "label": "开发", "value": 10192 }] }
{ "type": "stacked", "data": [{ "label": "开发", "value": 10192 }] }
{ "type": "sparkline", "series": [{ "name": "join", "values": [4.1, 4.6] }] }
{ "type": "dot", "points": [[1, 12], [2, 30]] }
```

### textchart's own

draw has no type for these, so they are the extension half of the spec. A
backend that cannot draw one refuses it by name.

| `type` | shape | notes |
|---|---|---|
| `heatmap` | two-dimensional distribution | one row per line, never one cell per column |
| `pictogram` | counts | a legend says what one glyph is worth |
| `matrix` | feature × platform | `✓` / `▲` / `✗`, always with a legend |
| `gantt` | schedule | a scale header; an entry without a fixed date is skipped, not drawn |
| `bullet` | value against a target | the target is a marker inside the bar |
| `diverging` | signed change | the zero line sits in the middle |
| `funnel` | stages | each stage a share of the first |
| `boxplot` | distribution | min, quartiles, median, max |
| `quadrant` | two measures, one position | items with `x`/`y` and an optional `value` |

```json
{ "type": "heatmap", "levels": 4, "rows": [{ "label": "12-17", "values": [0, 1, 2] }] }
{ "type": "pictogram", "unit": 10, "rows": [{ "label": "12-17", "value": 12 }] }
{ "type": "matrix", "cols": ["linux"], "rows": [{ "label": "统计" }], "cells": [["ok"]] }
{ "type": "gantt", "scale": ["W1", "W2"], "tasks": [{ "label": "设计", "start": 0, "len": 1 }] }
{ "type": "bullet", "rows": [{ "label": "测试", "value": 12841, "target": 10192 }] }
{ "type": "diverging", "data": [{ "label": "tls", "value": -84 }] }
{ "type": "funnel", "data": [{ "label": "访问", "value": 10000 }] }
{ "type": "boxplot", "rows": [{ "label": "/api", "min": 12, "q1": 34, "med": 58, "q3": 91, "max": 210 }] }
{ "type": "quadrant", "items": [{ "name": "A", "x": 0.2, "y": 0.8, "value": 40 }] }
```

### The quadrant chart

```json
{
  "spec": "textchart/v1",
  "type": "quadrant",
  "title": "价值 × 成本",
  "groups": [{ "name": "值得做" }, { "name": "先放着" }, { "name": "省掉" }, { "name": "再想想" }],
  "items": [
    { "name": "热力网格", "x": 0.18, "y": 0.82, "value": 90 }
  ]
}
```

- `x` — 0 at the left edge, 1 at the right; `y` — 0 at the bottom, 1 at the top.
- `value` — how big the item is; the colour block shows it (darker means bigger).
- `groups` — the names of the four quadrants (they are not drawn yet).
- `width` / `height` — the size of the grid, in columns and rows (15 × 9 by default).
- **The labels are in two layers**: the upper half above the chart, the lower
  half below it. Two layers, not four sides — a label beside the chart has to
  be padded to the widest label on that side, and wide characters make that
  padding wrong.

## Options

Every option is optional; the defaults are the ones the examples use.

| field | default | meaning |
|---|---|---|
| `max` | the largest value | the upper bound of the value axis |
| `unit` | a round number near `max / 8` | what one pictogram glyph stands for |
| `height` | — | the rows of a quadrant grid (the rows of a line chart come from `--height`) |
| `levels` | 4 | how many shades a heatmap has — at most 4, the glyph set has four shades and two levels sharing a glyph is a lie |
| `width` | 24 | the width of the drawn area, in cells |
| `mode` | `block` | `block` (safe in code blocks) or `emoji` (table cells) |
| `legend` | `true` | whether to print the legend |

## The two glyph sets

`block` is made of block elements and box drawing only — every glyph the same
width, so a code block lines up. `emoji` is for table cells, where the table
does the aligning and emoji widths differ from font to font.

```text
block:  开发 ███████████████████░░░░░     10,192   42.9%
emoji:  开发 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦⬜⬜⬜⬜⬜     10,192   42.9%
```

Wide labels count as two cells. The backend measures display width, not
character count — a Chinese label is two columns wide, and a chart that
ignores that is a chart that leans.

## The rules a backend keeps

1. **The numbers stay.** A bar has no scale, so the exact value travels with
   it. A sparkline shows a shape, so the last value and the range travel with
   it.
2. **The data is one click away.** `textchart apply spec.json --with-source`
   appends the source document, and the draw URL for the same document is a
   plain transformation of it.
3. **Colour is never the only encoding.** Every glyph set comes with a legend,
   and the state shapes carry a symbol (`✓` `▲` `✗`) as well as a shade.
4. **Discrete data is not connected.** A scatter plot is dots; a line between
   them would be a claim the data does not make.
5. **A share too small to see is still a share.** A non-zero value always gets
   at least one cell.

## What the backend refuses

- a type it cannot draw, by name;
- a spec version it does not speak;
- a heatmap with more levels than the glyph set has shades;
- a task without a fixed date in a gantt — that entry is skipped, and the
  output says how many it skipped.

## The CLI

```console
$ textchart apply demos/gonet-code-stats.json
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%

$ textchart apply demos/gonet-code-stats.json --mode emoji
$ textchart apply demos/gonet-code-stats.json --mode emoji --cell   # just the bar, for a table cell
$ textchart apply demos/gonet-code-stats.json --mini               # the shape only: no numbers, no legend
$ textchart apply demos/gonet-code-stats.json --with-source         # the chart and the document
$ textchart apply demos/gonet-code-stats.json --type line           # another shape, from the same document
$ textchart validate demos/gonet-code-stats.json
$ textchart kinds
```

The same document, without a file — this is the path a script takes:

```console
$ textchart bar --item dev=10192 --item test=12841
$ textchart heatmap --row "12-17=0,1,2" --row "18-24=3,2,1" --levels 4
$ textchart gantt --task "design=0,1" --scale W1 --scale W2
```

Every form has its own data flags, because every form has its own shape.

`--cell` prints the bar glyphs and nothing else, so the label and the numbers
can sit in their own table columns — which is the "bar inside a table" form
the whole site is built around.

A form subcommand takes the data as flags instead of a file, which is what a
script wants — no temporary document. The data flags differ per form
(`--item`, `--row`, `--series`, `--point`, `--task`); `textchart <form> --help`
lists them.

`--mini` prints the shape and nothing else: no value columns, no legend. It is
what an index of forms wants — the numbers belong to the section below, not to
the thumbnail.

## See also

- [The site](https://textchart.github.io) — the same rules, written for people
- [`x-cmd/draw`](https://github.com/x-cmd/draw) — the SVG backend of the same
  document
