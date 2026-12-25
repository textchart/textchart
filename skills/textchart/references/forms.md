# The fourteen forms

**The document says what to draw; the subcommand says how to pass it.**
`textchart apply spec.json` draws the shape named in the document's `type`,
`textchart apply --type bar spec.json` forces another shape.
A form subcommand takes the data as flags instead of a file — that is the path
a script takes:

| form | data flags |
|---|---|
| `bar` `stacked` `diverging` `funnel` | `--item LABEL=VALUE` |
| `pictogram` | `--item LABEL=VALUE` `--unit N` |
| `bullet` | `--item LABEL=VALUE,TARGET` |
| `sparkline` `line` | `--series NAME=V1,V2,…` `--label NAME` |
| `dot` | `--point X,Y` |
| `heatmap` | `--row LABEL=V1,V2,…` `--levels N` |
| `matrix` | `--col NAME` `--row LABEL=STATE,STATE,…` |
| `gantt` | `--task LABEL=START,LEN` `--scale NAME` |
| `boxplot` | `--row LABEL=MIN,Q1,MED,Q3,MAX` |
| `quadrant` | `--item NAME=X,Y,VALUE` `--group NAME` |

| subcommand | the data is | the document wants | do not use it when |
|---|---|---|---|
| `bar` | a few amounts, ranked | `data` | the reader needs a scale, or there are more than a dozen rows |
| `stacked` | one whole made of parts | `data` | there are more than five or six parts, or two of them must be compared |
| `sparkline` | a series over time | `series` | there are fewer than four points, or the points are not continuous |
| `line` | a series over time, with the shape in view | `series` | fewer than four points, or discrete data |
| `dot` | how two measures relate | `points` | the data is continuous and a line would be right |
| `heatmap` | a two-dimensional spread | `rows` | there are more than 24 cells, or the reader wants exact values |
| `pictogram` | a count | `rows` | the values differ so much that the glyphs cannot show it |
| `matrix` | who supports what | `rows` + `cols` + `cells` | almost never — it is a table that happens to be a picture |
| `gantt` | a plan | `tasks` + `scale` | there are more than ten entries, or the scale is harder to read than the bars |
| `bullet` | a value against a target | `rows` | there is no target |
| `diverging` | change with a sign | `data` | all the values have the same sign |
| `funnel` | a series of stages | `data` | the stages are not strictly nested |
| `boxplot` | the spread of one measure | `rows` | the sample is too small |
| `quadrant` | two measures, one position | `items` | there are more than twenty items, or the reader wants exact coordinates |

## Reading the fields

Every form takes `label` and `value` unless noted:

- `bar`, `stacked`, `diverging`, `funnel` — `data`: `{ "label": "development", "value": 10192 }`
- `sparkline`, `line` — `series`: `{ "name": "join", "values": [4.1, 4.6] }`, plus optional `labels`
- `dot` — `points`: `[[1, 12], [2, 30]]`
- `heatmap` — `rows`: `{ "label": "12-17", "values": [0, 1, 2] }`, plus `levels` (at most 4)
- `pictogram` — `rows`: `{ "label": "12-17", "value": 12 }`, plus `unit` (what one glyph is worth)
- `matrix` — `rows`: `{ "label": "statistics" }`, `cols`: `["linux"]`, `cells`: `[["ok"]]`
- `gantt` — `tasks`: `{ "label": "design", "start": 0, "len": 1 }`, plus `scale`: `["W1", "W2"]`
- `bullet` — `rows`: `{ "label": "tests", "value": 12841, "target": 10192 }`
- `boxplot` — `rows`: `{ "label": "/api", "min": 12, "q1": 34, "med": 58, "q3": 91, "max": 210 }`
- `quadrant` — `items`: `{ "name": "heatmap", "x": 0.18, "y": 0.82, "value": 90 }`, plus optional `groups` naming the four quadrants

A gantt task without a fixed date carries `"tentative": true` — the backend skips it
and says how many it skipped. Drawing an undecided date as a decided one is
making things up.

## The bar inside a table

The commonest form: **the table carries the exact values, the characters in one
cell carry the proportion**. The cell holds the shape only; label and numbers
have their own columns.

```console
$ textchart apply spec.json --mode emoji --cell
🟦🟦🟦🟦🟦🟦⬜⬜
```

This is the cheapest form there is: a table should carry exact values anyway,
and one cell adds a sense of proportion.

## Lines

A line carries a **slope**, and a slope is information. textchart's `line` is
the [asciigraph](https://github.com/guptarohit/asciigraph) algorithm ported into
the CLI — the output is character-for-character the original, and a test holds
it there. **Do not hand-roll a line chart**; do not install a second library
for one picture either.

- The numbers on the y axis are **coordinates, not data points** — the exact
  values come separately (`--with-source`, or a link to the document).
- **Do not draw a line under four points.**
- The width is 40 by default; `--width N` and `--height N` adjust it.

## The last step in picking a form

1. **Exact values plus a sense of proportion** → a bar in the table.
2. **A scale or interaction** → SVG through draw.
3. Draw the same fact once: a bar in a table and an SVG chart of the same thing
   read as two different facts, and the reader starts hunting for the discrepancy.

## See also

- [spec](spec.md) — the document, field by field
- [practice](practice.md) — where the chart goes
