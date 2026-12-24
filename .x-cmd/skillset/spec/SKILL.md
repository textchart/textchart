---
name: spec
description: "The textchart/v1 document — one JSON that several backends read. The version tag, the type field, the fields each type wants, the shared profile with x-cmd/draw's payload, the eight shapes draw has no type for, the optional fields, and what the backend refuses. Load when writing, reading or validating a spec document."
metadata:
  related: "textchart"
---

# The `textchart/v1` document

One JSON document, several backends. The document is the data; a renderer is a
choice.

```json
{
  "spec": "textchart/v1",
  "type": "bar",
  "title": "gonet code statistics — v0.6.0",
  "data": [{ "label": "development", "value": 10192 }]
}
```

- `spec` — the version. Optional; when present it must be `textchart/v1`.
- `type` — the shape. Required.
- `title` — a caption; backends that draw a title use it.

Anything the backend does not know is an error, not a shrug:

```console
$ textchart validate spec.json
ok: spec.json is a valid textchart/v1 (bar)

$ textchart render spec.json
unknown type "nope" — this backend draws: bar, stacked, sparkline, dot, heatmap, pictogram, matrix, gantt, bullet, diverging, funnel, boxplot
```

## Profile, not ownership

draw's `?d=` payload and textchart's spec overlap, but neither contains the
other: draw draws SVG for shapes that need a canvas, textchart draws characters
for shapes draw has no type for. The relationship is **profile, not ownership** —
the same document goes to both, and each backend refuses the shapes it cannot
draw, by name, instead of guessing.

| `type` | draw's type | translation |
|---|---|---|
| `bar` | `bar` | identical |
| `stacked` | `pie` | a split bar becomes a pie |
| `sparkline` | `line` | draw's line wants named x labels the spec may not have |
| `dot` | `scatter` | identical |

The other nine types — `heatmap`, `pictogram`, `matrix`, `gantt`, `bullet`,
`diverging`, `funnel`, `boxplot`, `quadrant` — have **no draw counterpart**.
Characters are their only road out.

To build the draw URL for a document: take the payload without `type` and
`spec`, translate the type, and put it in `?d=` —
`https://x-cmd.com/draw?type=bar&d=%7B%22title%22%3A...%7D`.

## Optional fields

| field | default | meaning |
|---|---|---|
| `max` | the largest value | the upper bound of the value axis |
| `unit` | a round number near `max / 8` | what one pictogram glyph stands for |
| `width` | 24 | the width of the drawn area, in cells |
| `height` | — | the rows of a quadrant grid |
| `levels` | 4 | how many shades a heatmap has — at most 4, two levels sharing a glyph makes the legend lie |
| `mode` | `block` | `block` (safe in code blocks) or `emoji` (table cells) |
| `legend` | `true` | whether to print the legend |

## The two glyph sets

`block` is made of block elements and box drawing only — every glyph is one
cell wide, so a code block lines up. `emoji` is for table cells, where the
table does the aligning and emoji widths differ from font to font.

```text
block:  development ███████████████████░░░░░     10,192   42.9%
emoji:  development 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦⬜⬜⬜⬜⬜     10,192   42.9%
```

Wide labels count as two cells: the backend measures **display width**, not
character count. A chart that ignores that leans.

## What the backend refuses

| it says | why |
|---|---|
| `unknown type "heatmap"` | it cannot draw it, so it says so and lists what it can |
| `the document has no "type"` | name the shape, or let the subcommand name it |
| `heatmap levels must be 1..=4` | two levels sharing a glyph makes the legend lie |
| `quadrant needs "items"` | it names the field it needs |

A gantt task without a fixed date is not drawn at all — the output says how
many it skipped.

## See also

- [forms](../forms/SKILL.md) — the fourteen forms and their fields
- the full specification: <https://github.com/textchart/textchart/blob/main/spec/README.md>
- example documents: <https://github.com/textchart/textchart/tree/main/demos>
