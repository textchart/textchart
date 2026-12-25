# Worked examples

**The skill's job is to let you draw the chart yourself** — no CLI, nothing
installed. These are the outputs the backend produces for these inputs, so you
can copy the shape and not the numbers.

The rules that make an output right:

- **the number travels with the picture** — a bar has no scale, so the value and
  the share sit beside it;
- **one cell per glyph** — block characters only in a code block; emoji only in a
  table cell, where the table does the aligning;
- **the label column is as wide as the widest label** — Chinese counts as two;
- **the value column is 10 wide, the share column 7**, both right-aligned, the
  value with thousands separators;
- **the shape is 24 cells wide** (12 emoji glyphs, since an emoji is two cells);
  the filled part is `round(value ÷ largest × width)` cells, and a non-zero value
  always gets at least one;
- **in emoji mode the shape goes last** — label, number, shape — so its width
  cannot push the columns after it out of line.

## One: a bar in a code block

Terminal, log, CI output. Label, bar, value, share — in that order.

Data: development 10192, test 12841, build 697.

```text
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

## Two: the same bar in a table cell

Release notes, an issue — GitHub renders the table, so the emoji only has to
show the proportion. The cell holds the shape alone; the numbers have their own
columns.

```markdown
| category | lines | share | |
|---|---|---|---|
| development | 10,192 | 42.9% | 🟦🟦🟦🟦🟦🟦⬜⬜ |
| test | 12,841 | 54.1% | 🟦🟦🟦🟦🟦🟦🟦🟦 |
| build | 697 | 2.9% | 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜ |
```

## Three: a sparkline table

One row per series: the shape, the last value, the range it covers.

Data: join 4.1 4.6 5.0 4.2, e2e 10.8 9.9 11.2 10.4.

```text
join ▁▅█▂        4.2  [4.1 – 5]
e2e  ▆▁█▄       10.4  [9.9 – 11.2]
```

The eight block glyphs, low to high: `▁▂▃▄▅▆▇█`.

## Four: a heatmap

One row per line, the whole row in one cell. The shades are one hue, light to
dark: `·` `░` `▒` `▓` `█`. **Every glyph that appears is in the legend** — a
glyph nobody can read is a glyph nobody can decode.

```text
周一 ·░▒░
周二 ░▒▓▒
周三 ▒▓▓░
legend: · 0 · ░ 1 · ▒ 2 · ▓ 3 · █ 4
```

## Five: a gantt

Each scale unit is three cells wide; a task's bar starts at its unit and runs
for its length. An entry without a fixed date is not drawn at all.

Data: design from W1 for 2 units, implementation from W3 for 2 units, test from
W5 for 2 units.

```text
     W1  W2  W3  W4  W5
设计 ███ ███
实现         ███ ███
测试                 ███
```

## Six: a bullet graph

A value against a target: the filled part is the value, the lighter part is the
rest of the way to the largest value, and the marker is the target.

```text
测试 ██████████████████▏█████   12,841  target 10,192  max 12,841
开发 ████████████████▏██░░░░░   10,192  target 9,000  max 12,841
```

## Seven: a structure diagram

Not a data chart: no scale, no numbers, only shape and hierarchy. Box-drawing
characters, one cell each, under 80 columns, no emoji inside a frame.

```text
client ──▶ worker ──▶ origin
  ▲          │
  └──────────┘
```

See [diagrams](diagrams.md) for the twelve shapes and how to draw each.
