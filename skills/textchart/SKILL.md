---
name: textchart
description: "Draw charts as characters — for terminals, logs, git diffs, plain-text mail, CI output, where no renderer can run. Fourteen forms (bar, stacked, sparkline, line, dot, heatmap, pictogram, matrix, gantt, bullet, diverging, funnel, boxplot, quadrant), one JSON document that also renders as SVG through x-cmd/draw, and the exact output shape for each. Load when the task is to put a chart, a bar, a trend, a heatmap, a plan or a structure diagram into text output."
metadata:
  related: "x-cmd/draw, code-structure-matrix"
---

# textchart — draw charts as characters

Output is text. A terminal, a log, a git diff, a plain-text mail and CI output
cannot show SVG; characters need nothing loaded.

Pick the form that fits the data, print the characters. The examples below are
the backend's own output — copy the shape, not the numbers.

## What you can draw

- a few amounts, ranked → `bar`
- one whole made of parts → `stacked`
- a series over time → `sparkline` (a row each), `line` (the shape in view)
- how two measures relate → `dot`
- a two-dimensional spread → `heatmap`
- a count → `pictogram`
- who supports what → `matrix`
- a plan → `gantt`
- a value against a target → `bullet`
- change with a sign → `diverging`
- a series of stages → `funnel`
- the spread of one measure → `boxplot`
- two measures, one position → `quadrant`
- who connects to whom → box-drawing characters, no numbers at all

## The commands

```console
$ textchart apply   spec.json                       # the shape named in the document
$ textchart bar      --item dev=10192 --item test=12841
$ textchart heatmap  --row "12-17=0,1,2" --row "18-24=3,2,1"
$ textchart gantt    --task "design=0,1" --scale W1 --scale W2
```

Every form has its own data flags — `textchart --help` lists them all, and
`textchart <form> --help` lists one form:

```console
$ textchart --help
textchart — draw data as characters

USAGE
    textchart apply <spec.json>       draw the document (its "type" says which shape)
    textchart <form> [options]        draw with flags — the data on the command line
    textchart validate <spec.json>
    textchart kinds

FORMS AND THEIR DATA FLAGS
    bar        --item LABEL=VALUE
    stacked    --item LABEL=VALUE
    diverging  --item LABEL=VALUE
    funnel     --item LABEL=VALUE
    pictogram  --item LABEL=VALUE             --unit N
    bullet     --item LABEL=VALUE,TARGET
    sparkline  --series NAME=V1,V2,…
    line       --series NAME=V1,V2,…           --label NAME
    dot        --point X,Y
    heatmap    --row LABEL=V1,V2,…             --levels N
    matrix     --col NAME --row LABEL=STATE,STATE,…
    gantt      --task LABEL=START,LEN          --scale NAME
    boxplot    --row LABEL=MIN,Q1,MED,Q3,MAX
    quadrant   --item NAME=X,Y,VALUE           --group NAME

OPTIONS (every form)
    --mode block|emoji   block glyphs (safe in code blocks) or emoji (table cells)
    --width N            width of the drawn area, in cells
    --height N           height of a line chart, in rows
    --title TEXT         the caption
    --max N              the upper bound of the value axis
    --no-legend          leave the legend out
    --with-source        append the document, so the data is never lost
    --cell               the bar glyphs only, for a table cell that has
                        its own columns for the label and the numbers
    --mini               the shape only: no value columns, no legend
```

`cargo install textchart` — one binary, no runtime dependencies.

## The document

One JSON, several backends. The same document renders as characters and as
SVG through draw.

```json
{
  "spec": "textchart/v1",
  "type": "bar",
  "title": "gonet code statistics — v0.6.0",
  "data": [{ "label": "development", "value": 10192 }]
}
```

| textchart | draw | note |
|---|---|---|
| `bar` | `bar` | the same |
| `stacked` | `pie` | draw's side is a pie — a different shape |
| `sparkline` | `line` | draw's line wants x labels |
| `dot` | `scatter` | the same |

The other nine — `heatmap`, `pictogram`, `matrix`, `gantt`, `bullet`,
`diverging`, `funnel`, `boxplot`, `quadrant` — have no draw counterpart.
The SVG URL is a plain transformation of the document:
`https://x-cmd.com/draw?type=<type>&d=<URL-encoded payload>`.

## The rules that change the output

1. **The numbers travel with the picture.** A bar has no scale, so the exact
   value and the share sit beside it.
2. **Colour is never the only encoding.** Every glyph set carries a legend; the
   state shapes carry a symbol as well as a shade.
3. **Discrete data is not connected.** A scatter plot is dots.
4. **A share too small to see is still a share.** A non-zero value gets a cell.
5. **One cell per glyph.** In a code block use block glyphs only
   (`▁▂▃▄▅▆▇█  █░▒▓  │─├┤  ●  ·`); emoji is two cells wide, so it belongs in
   a table cell — and it goes **last** (label, number, shape) so the columns
   after it do not lean.
6. **Chinese is two cells wide.** Measure display width, not character count.
7. **Draw the same fact once.** A table with a bar and a chart of the same
   thing read as two different facts.
8. **An entry without a fixed date is not drawn** — it would be made up.

A heatmap's shades are one hue, light to dark, and **every glyph that appears
is in the legend** (a cell at level 0 draws `·`, so the legend names `· 0`).
A gantt task without a fixed date is skipped, and the output says how many.

## Examples

**A bar in a code block** — label, bar, value, share. The bar is 24 cells wide,
the filled part is `round(value ÷ largest × 24)` cells (at least one for a
non-zero value); the label column is as wide as the widest label; the value is
right-aligned in 10 columns, the share in 7.

```text
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

**The same bar in a table cell** — the shape alone; the numbers have their own
columns, so the table does the aligning.

```markdown
| category | lines | share | |
|---|---|---|---|
| development | 10,192 | 42.9% | 🟦🟦🟦🟦🟦🟦⬜⬜ |
| test | 12,841 | 54.1% | 🟦🟦🟦🟦🟦🟦🟦🟦 |
| build | 697 | 2.9% | 🟦⬜⬜⬜⬜⬜⬜⬜ |
```

**A sparkline table** — the shape, the last value, the range it covers. The
eight block glyphs, low to high: `▁▂▃▄▅▆▇█`.

```text
join     ▁▃▂▅▃▆▄▇▆█          5  [4.1 – 5]
splitter ▂▁▃▂▅▃▇▅█▆        5.1  [4.1 – 5.4]
tun      ▁▂▄▆█▇▅▄▄▃        5.9  [4.8 – 8.4]
e2e      ▁▂▁▄▃▆▅▇▆█       10.8  [9.4 – 10.8]
```

**A heatmap** — the whole row in one cell; one hue, light to dark.

```text
周一 ·····░▒▓▓███▓▓██▓▒▒░░···
周二 ····░▒▓███▓▓███▓▒▒░░····
周三 ····░▓██▓▓▓████▓▒▒░░····
周四 ····░▒▓██▓▓▓██▓▓▒▒░░····
周五 ·····▒▓███▓▒▓██▓▒░░░···
legend: · 0 · ░ 1 · ▒ 2 · ▓ 3 · █ 4
```

**A gantt** — each scale unit is three cells wide; a task's bar starts at its
unit and runs for its length.

```text
       W1  W2  W3  W4
设计   ███
开发       ███ ███
回归               ███
skipped 1 entry without a fixed date
```

**A bullet graph** — the value, the rest of the way to the largest value, and
the target marker.

```text
测试行数 ███████████████▏█████░░░   12,841  target 10,192  max 15,000
```

**A structure diagram** — no scale, no numbers, only shape and hierarchy.
Box-drawing characters, one cell each, under 80 columns, no emoji inside a
frame. A tree indents two spaces per level (`└─` last, `├─` the rest); a matrix
puts the verbs in the rows and the modules in the columns (`●` main, `○` key,
`·` shared); a box takes the width of its longest word (Chinese counts as two)
and leaves two cells between boxes so the arrow fits.

```text
client ──▶ worker ──▶ origin
  ▲          │
  └──────────┘
```

ASCII needs no renderer and shows up everywhere; mermaid is prettier on GitHub
and nowhere else. Simple structure in ASCII, complex structure in mermaid.

**Lines**: `textchart line` is the asciigraph algorithm (MIT) ported into this
backend — the output is character-for-character the original. Do not hand-roll
a line chart.
