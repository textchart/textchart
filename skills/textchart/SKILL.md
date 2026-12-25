---
name: textchart
description: "Draw charts in plain text where no renderer exists — terminals, logs, git diffs, plain-text mail, CI output. One JSON document (textchart/v1) renders as characters, as emoji in a table cell, or as SVG through x-cmd/draw; the exact values always travel with the picture. Load when the task is to put a chart, a bar, a trend, a heatmap, a plan or a structure diagram into text output."
metadata:
  related: "x-cmd/draw, code-structure-matrix"
---

# textchart — charts that survive in plain text

**No renderer, no chart.** A terminal, a log file, a git diff, a plain-text mail
and CI output cannot show SVG. Characters can: they need nothing loaded, they
are just text.

One document — `textchart/v1` — renders three ways: **characters** in a code
block, **emoji** in a table cell, **SVG** through [draw](https://x-cmd.com/draw).
The picture is never the data: the exact value travels with it.

## You do not need the CLI

**You can draw the chart yourself** — you have the rules, and the output is
text. Pick the form that fits the data, print the characters. Nothing to
install, nothing to run.

The CLI is for the other case: the same chart every time, or numbers that come
from a pipeline (a CI job, a release script, a cron job).

If you are asking an agent to draw one, hand it this:

```text
Draw this data as a character chart. The rules are in
https://textchart.github.io/skills/textchart/ — read them first.

What matters:
- pick the form by the shape of the data (a ranking → bar, a whole → stacked,
  a series over time → sparkline or line, a relation → dot, a two-dimensional
  spread → heatmap, a count → pictogram, who supports what → matrix, a plan →
  gantt, a value against a target → bullet, a signed change → diverging,
  stages → funnel, a spread → boxplot, two measures → quadrant);
- the exact values travel next to the picture — a bar has no scale;
- colour is never the only encoding — every legend, every symbol;
- emoji only inside a table cell; in a code block use one-cell glyphs only
  (▁▂▃▄▅▆▇█  █░▒▓  │─├┤  ●  ·);
- CJK is two cells wide — measure display width, not character count;
- discrete data is not connected;
- one chart answers one question — two units, two charts.

Data: <the numbers>
```

## The ways it shows up

| where it goes | what it can render | what to put |
|---|---|---|
| terminal, log, git diff, CI output | nothing at all | **characters** — block glyphs, one cell each |
| a table cell: an issue, release notes, a PR | emoji | **emoji** — the shape alone, the numbers in their own columns |
| README, blog, anywhere GitHub renders | SVG + tables | **table + character bar**, or SVG through draw |
| any structure: who connects to whom | box-drawing characters | **characters** — no scale, no numbers |

The same data reads all of them; what changes is the medium, not the numbers.
The flags that switch: `--mode block|emoji`, `--cell` (the shape alone, for a
table cell), `--mini` (the shape alone, no numbers, no legend), `--with-source`
(the chart and the document it came from).

## Before you draw

**Three steps**: ① who reads it (a person, an agent, or both) ② what the medium
can render (SVG, plain text, a terminal only) ③ pick the exit — where SVG
renders, use draw; where it cannot, use characters.

Characters are **lossy**: nobody can get a number back out of a row of squares,
so the number goes next to the picture. Three cases where characters are the
wrong answer: dozens of rows (a table), a scale the reader will interrogate
(SVG), anything interactive (SVG).

## The fourteen forms

| form | the data is | data flags | do not use it when |
|---|---|---|---|
| `bar` | a few amounts, ranked | `--item LABEL=VALUE` | the reader needs a scale, or there are more than a dozen rows |
| `stacked` | one whole made of parts | `--item LABEL=VALUE` | there are more than five or six parts, or two of them must be compared |
| `sparkline` | a series over time | `--series NAME=V1,V2,…` | there are fewer than four points, or the points are not continuous |
| `line` | a series over time, with the shape in view | `--series NAME=V1,V2,…` `--label NAME` | fewer than four points, or discrete data |
| `dot` | how two measures relate | `--point X,Y` | the data is continuous and a line would be right |
| `heatmap` | a two-dimensional spread | `--row LABEL=V1,V2,…` `--levels N` | there are more than 24 cells, or the reader wants exact values |
| `pictogram` | a count | `--item LABEL=VALUE` `--unit N` | the values differ so much that the glyphs cannot show it |
| `matrix` | who supports what | `--col NAME` `--row LABEL=STATE,STATE,…` | almost never — it is a table that happens to be a picture |
| `gantt` | a plan | `--task LABEL=START,LEN` `--scale NAME` | there are more than ten entries, or the scale is harder to read than the bars |
| `bullet` | a value against a target | `--item LABEL=VALUE,TARGET` | there is no target |
| `diverging` | change with a sign | `--item LABEL=VALUE` | all the values have the same sign |
| `funnel` | a series of stages | `--item LABEL=VALUE` | the stages are not strictly nested |
| `boxplot` | the spread of one measure | `--row LABEL=MIN,Q1,MED,Q3,MAX` | the sample is too small |
| `quadrant` | two measures, one position | `--item NAME=X,Y,VALUE` `--group NAME` | there are more than twenty items, or the reader wants exact coordinates |

A value is split at the first `=`; what is left of it is split on commas. So a
label may contain commas.

**Emoji**: thirteen of the fourteen have an emoji version — all but `line`, which
is carried by height and box drawing. Of those thirteen, three (`sparkline`,
`dot`, `boxplot`) come out exactly as the character version, so ten are the ones
that really change.

## The commands

```console
$ textchart apply   spec.json                       # the shape named in the document
$ textchart bar      --item dev=10192 --item test=12841
$ textchart heatmap  --row "12-17=0,1,2" --row "18-24=3,2,1"
$ textchart gantt    --task "design=0,1" --scale W1 --scale W2
$ textchart validate spec.json
$ textchart kinds
```

Two paths: `apply` reads a document (`--type` draws another shape from it, `-`
reads standard input); a form subcommand takes the data as flags, which is what
a script wants — no file, no temporary directory. Files only go through
`apply`; a form subcommand given a file says so and points at `apply`.

Common flags: `--mode block|emoji`, `--width N`, `--height N`, `--title TEXT`,
`--max N`, `--cell`, `--mini`, `--with-source`, `--no-legend`. `--type` belongs
to `apply` alone.

Install: `cargo install textchart` — one binary, no runtime dependencies.

## The spec

```json
{
  "spec": "textchart/v1",
  "type": "bar",
  "title": "gonet code statistics — v0.6.0",
  "data": [{ "label": "development", "value": 10192 }]
}
```

`type` decides the shape. The data half is a restricted profile of draw's `?d=`
payload; the extension half covers the shapes draw has no type for.

| textchart | draw | note |
|---|---|---|
| `bar` | `bar` | the same |
| `stacked` | `pie` | draw's side is a pie — a different shape |
| `sparkline` | `line` | draw's line wants x labels |
| `dot` | `scatter` | the same |

The other nine — `heatmap`, `pictogram`, `matrix`, `gantt`, `bullet`,
`diverging`, `funnel`, `boxplot`, `quadrant` — have **no draw counterpart**.
Characters are their only road out.

The SVG URL is a plain transformation of the same document:
`https://x-cmd.com/draw?type=<type>&d=<URL-encoded payload>`.

**Lines**: `textchart line` is the [asciigraph](https://github.com/guptarohit/asciigraph)
algorithm (MIT; the original is the JavaScript `asciichart`) ported into this
backend — the output is character-for-character the original, and a test holds
it there. **Do not hand-roll a line chart**, and do not install a second library
for one picture.

## The rules

1. **The numbers stay.** A bar has no scale, so the exact value travels with it.
2. **The data is one click away.** `--with-source` appends the document; the
   draw URL is a plain transformation of it.
3. **Colour is never the only encoding.** Every glyph set carries a legend; the
   state shapes carry a symbol as well as a shade.
4. **Discrete data is not connected.** A scatter plot is dots.
5. **A share too small to see is still a share.** A non-zero value gets a cell.
6. **Wide characters count twice.** Measure display width, not character count.
7. **Counting rules are fixed** — physical or logical lines, vendor in or out.
8. **One chart answers one question.** Two units, two charts.
9. **Draw the same fact once.** A table with a bar and a chart of the same thing
   read as two different facts.
10. **An entry without a fixed date is not drawn** — it would be made up.
11. **A hosted URL is public.** Sensitive data gets rendered locally, never linked.
12. **A hand-rolled line chart is uglier than the library, and less accurate.**

Two more the backend keeps on its own: a heatmap's shades are one hue, light to
dark, one cell wide everywhere, and **every glyph that appears is in the legend**
(a cell at level 0 draws `·`, so the legend names `· 0`); a gantt task without a
fixed date is skipped, and the output says how many it skipped.

## Worked examples

The backend's own output, so you can copy the shape and not the numbers.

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

## Structure diagrams

Not a data chart: no scale, no numbers, only shape and hierarchy. Box-drawing
characters, one cell each, under 80 columns, no emoji inside a frame.

```text
client ──▶ worker ──▶ origin
  ▲          │
  └──────────┘
```

A **tree** indents two spaces per level (`└─` last, `├─` the rest); a **matrix**
puts the verbs in the rows and the modules in the columns, with `●` main, `○`
key, `·` shared; a **box diagram** gives each box the width of its longest word
(count Chinese as two) and leaves two cells between boxes so the arrow fits.

ASCII needs no renderer and shows up everywhere; mermaid is prettier on GitHub
and nowhere else. **Simple structure in ASCII, complex structure in mermaid** —
do not switch to mermaid to look more professional, you lose the copy anywhere
else.
