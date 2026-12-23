---
title: "What your numbers can look like in characters"
desc: "First: drawing with characters. Fourteen forms, picked by the shape of your data — a ranking, a composition, a trend, a spread, a plan, a target — each with a smallest example, the rules and when not to use it."
group: how
order: 1
---

<!--
读者画像：初级=手里有一组数，想知道能画成什么样；高级=要给 agent 选形式。
价值：按"手里是什么数据"选，不用背 API。
目标：读者下次拿到数据能立刻挑出一种形式。
-->

<!--
This is the first article: textchart — drawing with characters.
The same forms in emoji are in the second: emojichart. ASCII structure
diagrams have their own: ascii-diagram.
-->

You have a set of numbers. Before you go looking for a charting library, **ask what the numbers are**: a few amounts to rank? One whole made of parts? A series over time?

Fourteen forms, grouped by the shape of the data. Every block below is the character backend's own output, not a hand-placed sample — the site build re-runs the backend, so the chart on the page is what it draws today.

> The same forms drawn **with emoji** are in the second article: [emojichart](/docs/emojichart/). ASCII structure diagrams have their own: [ascii-diagram](/docs/ascii-diagram/). The complete list of what this can draw is in [capabilities](/docs/capabilities/).

<div class="gallery">
  <a class="gallery-cell" href="#a-few-numbers-ranked">
    <p class="fig-label">Bar <span class="k">bar</span></p>
    {{chart:gonet-code-stats::mini}}
  </a>
  <a class="gallery-cell" href="#one-whole-made-of-parts">
    <p class="fig-label">Stacked bar <span class="k">stacked</span></p>
    {{chart:gonet-share::mini}}
  </a>
  <a class="gallery-cell" href="#a-series-over-time">
    <p class="fig-label">Sparkline <span class="k">sparkline</span></p>
    {{chart:build-times::mini}}
  </a>
  <a class="gallery-cell" href="#how-two-measures-relate">
    <p class="fig-label">Dot plot <span class="k">dot</span></p>
    {{chart:scatter::mini}}
  </a>
  <a class="gallery-cell" href="#a-two-dimensional-spread">
    <p class="fig-label">Heatmap <span class="k">heatmap</span></p>
    {{chart:commit-hours::mini}}
  </a>
  <a class="gallery-cell" href="#a-count">
    <p class="fig-label">Pictogram <span class="k">pictogram</span></p>
    {{chart:release-cadence::mini}}
  </a>
  <a class="gallery-cell" href="#who-supports-what">
    <p class="fig-label">State matrix <span class="k">matrix</span></p>
    {{chart:platform-matrix::mini}}
  </a>
  <a class="gallery-cell" href="#a-plan">
    <p class="fig-label">Text gantt <span class="k">gantt</span></p>
    {{chart:roadmap::mini}}
  </a>
  <a class="gallery-cell" href="#a-value-and-a-target">
    <p class="fig-label">Bullet graph <span class="k">bullet</span></p>
    {{chart:gonet-ratio::mini}}
  </a>
  <a class="gallery-cell" href="#change-with-a-sign">
    <p class="fig-label">Diverging bar <span class="k">diverging</span></p>
    {{chart:latency-sla::mini}}
  </a>
  <a class="gallery-cell" href="#a-series-of-stages">
    <p class="fig-label">Funnel <span class="k">funnel</span></p>
    {{chart:funnel::mini}}
  </a>
  <a class="gallery-cell" href="#the-spread-of-one-measure">
    <p class="fig-label">Box plot <span class="k">boxplot</span></p>
    {{chart:response-times::mini}}
  </a>
  <a class="gallery-cell" href="#lines-textchart-draws-them-itself">
    <p class="fig-label">Line <span class="k">line</span></p>
    {{chart:tun-latency::mini}}
  </a>
  <a class="gallery-cell" href="#two-measures-one-position">
    <p class="fig-label">Quadrant <span class="k">quadrant</span></p>
    {{chart:quadrant::mini}}
  </a>
</div>
## Fourteen forms, one command each

**The subcommand says which shape to draw; the document says what to draw.**

```console
$ textchart bar demos/gonet-code-stats.json      # a bar chart
$ textchart line demos/tun-latency.json          # a line chart
$ textchart sparkline demos/test-duration.json    # a sparkline table
$ textchart render demos/gonet-code-stats.json    # draw the shape in the document
```

| subcommand | form | the document wants |
|---|---|---|
| `bar` | bar | `data` |
| `stacked` | stacked bar | `data` |
| `sparkline` | sparkline | `series` |
| `line` | line chart | `series` |
| `dot` | dot plot | `points` |
| `heatmap` | heatmap | `rows` |
| `pictogram` | pictogram | `rows` |
| `matrix` | state matrix | `rows` + `cols` + `cells` |
| `gantt` | text gantt | `tasks` + `scale` |
| `bullet` | bullet graph | `rows` |
| `diverging` | diverging bar | `data` |
| `funnel` | funnel | `data` |
| `boxplot` | box plot | `rows` |
| `quadrant` | quadrant chart | `items` |

Shared options: `--mode block|emoji`, `--width N`, `--height N` (lines), `--cell` (the bar only), `--mini` (the shape only), `--with-source` (the chart and the document), `--no-legend`.



> The full field list is in [`spec/README.md`](https://github.com/textchart/textchart.github.io/blob/main/spec/README.md); runnable examples are in [`demos/`](https://github.com/textchart/textchart.github.io/tree/main/demos).

---

## A few numbers, ranked

{{fig:gonet-code-stats}}

Data: {{datalink:gonet-code-stats}}

**Use it for**: ranking, shares, who is bigger than whom.

**Rules**: a bar carries no scale, so **the value follows it**; a share too small to see still gets a cell (or the reader reads it as zero); a percentage only means something when there is more than one row.

**Do not use when**: you need a scale, interaction, or more than a dozen rows.

**A real case**: the top of a README, showing what a repository is written in — more to the reader than "written in Go".

{{fig:repo-langs}}

**Take away**: the number on the right of the bar is not decoration — it is the only exact information in the chart.

---

## One whole made of parts

{{fig:gonet-share}}

Data: {{datalink:gonet-share}}

**Use it for**: composition — "what are all these things in proportion".

**Rules**: one glyph per segment, and **the legend must name every segment** — the segments sit in order, and nobody knows which is which without it. The legend carries both the share and the absolute value.

**Do not use when**: there are more than five or six categories (the legend gets longer than the chart), or the reader wants to compare two segments in the middle.

**A real case**: a release note saying this release adds mostly, edits some, deletes little — one stacked bar says that faster than three lines.

{{fig:release-notes}}

**Take away**: where a stacked bar beats a pie — it is one line, so it fits in a table and stays aligned in a terminal.

---

## A series over time

{{fig:build-times}}

Data: {{datalink:build-times}}

**Use it for**: trends. `▁▂▃▄▅▆▇█` is eight levels of height, one glyph per point.

**Why it is worth a row of its own**: a trend would otherwise take a whole chart; a sparkline turns it into **one column of a table** — one row per object, one column per trend, so a reader compares eight lines side by side instead of flipping between eight charts.

**Rules**: the block glyphs are monospaced, so they are safe in a code block; it shows a shape only, so **the numbers get their own column** (the output carries the last value and the range; the middle values are in the source document); eight to sixteen points at most.

**Do not use when**: fewer than four points (the shape is noise), or the points are not a continuous process (do not connect discrete data).

**A real case**: the test duration of four packages in the CI log — the `tun` row is climbing, and that is the whole point.

{{fig:test-duration}}

**Take away**: one column of sparklines is worth a stack of line charts.

---

## How two measures relate

{{fig:scatter}}

Data: {{datalink:scatter}}

**Use it for**: scatter — whether two quantities have anything to do with each other.

**Rules**: **discrete data is not connected**. Drawing a line between points says something the data does not say (a slope is information). And once the lines are gone, the few verticals still look like data — so keep the axis line thin.

**Do not use when**: the data is continuous (then it wants a line).

**A real case**: PR size against review time — big changes take longer to review, obviously, but only the scatter shows how many are exceptions.

{{fig:review-scatter}}

**Take away**: a line is a claim. With no claim to make, draw points.

---

## A two-dimensional spread

{{fig:commit-hours}}

Data: {{datalink:commit-hours}}

**Use it for**: time against time, or object against dimension. The value in a cell is a **level** (0 to `levels`), not a raw count.

**Rules**:

- **Do not give every cell a column.** The glyphs are the cell boundaries; the table's rules would cut the heatmap into confetti. A whole row goes in **one cell**.
- The scale must be monotone (light to dark), no rainbow. So a heatmap **always uses the block glyphs** (`░▒▓█`) — the emoji ramp is a rainbow, and a heatmap does not use it.
- `levels` is at most 4 — four glyphs, and past that two levels would share one, which makes the legend lie. The backend refuses it.
- Do not put numbers in the cells — if you need numbers, that is another table (they are in the source document).
- More than twelve to sixteen cells in a row wraps on a narrow screen.

**Do not use when**: you really need 24 cells or more (use SVG), or the reader wants exact values (a heatmap cannot give them).

**A real case**: when CI runs during the week, to decide whether to stagger the batch jobs.

{{fig:ci-duration}}

**Take away**: a heatmap is for seeing the shape. If the reader wants numbers, give them a table.

---

## A count

{{fig:release-cadence}}

Data: {{datalink:release-cadence}}

**Use it for**: quantities. One glyph per fixed amount.

**Rules**: **the legend is mandatory**, otherwise the reader cannot tell what a glyph is worth; pick the amount so the longest row stays within ten to twelve glyphs.

**Do not use when**: the values are wildly different (a few of them blow the row up), or the reader wants a proportion rather than a count.

**A real case**: a week of commit rhythm in an issue — "busy Monday, nothing at the weekend" says more than "recently active".

{{fig:weekly-commits}}

**Take away**: a pictogram gives a feeling of "roughly this many". The exact number goes elsewhere.

---

## Who supports what

{{fig:platform-matrix}}

Data: {{datalink:platform-matrix}}

**Use it for**: support matrices, compatibility tables — things that should be tables in the first place.

**Rules**: the symbols come with a legend, and **colour is never the only encoding** — a colour-blind reader cannot tell 🟩 from 🟥.

**Do not use when**: hardly ever — but remind yourself: **this should be a table, not a chart.**

**A real case**: the support matrix pasted in an issue — one symbol per cell, and the missing platform shows up at a glance.

{{fig:support-matrix}}

**Take away**: a matrix is a table in disguise. Do not colour it.

---

## A plan

{{fig:roadmap}}

Data: {{datalink:roadmap}}

**Use it for**: where tasks sit in time.

**Rules**: the scale header and the bars share one cell width, or the ticks drift off; **an entry without a fixed date is not drawn** — drawing an undecided date as a decided one is making things up. Mark such an entry `"tentative": true` in the spec, and the backend skips it and says how many it skipped.

**Do not use when**: there are more than ten entries, or the scale is harder to read than the bars.

**A real case**: the release schedule in an issue. Note that "waiting for a third party" has no fixed date — it was skipped.

{{fig:release-plan}}

**Take away**: on a gantt, leaving one row out is safer than drawing one that lies.

---

## A value and a target

{{fig:gonet-ratio}}

Data: {{datalink:gonet-ratio}}

**Use it for**: how a value stands against a target. Less noise than a progress bar plus a goal line.

**Rules**: the target is a **marker** (`▏`), not a second bar; the target, the value and the maximum all get numbers.

**Do not use when**: there is no target (then it is just a bar).

**A real case**: each package's coverage against its target; the target is a vertical mark, not a second bar.

{{fig:coverage-budget}}

**Take away**: the target is one vertical mark, not another bar.

---

## Change with a sign

{{fig:latency-sla}}

Data: {{datalink:latency-sla}}

**Use it for**: a change against a baseline, up or down.

**Rules**: the zero line sits in the middle, and **both bars grow away from it** — a negative bar ends at the line; one pinned to the left edge reads as a smaller change than it is. The two directions are drawn differently, not only coloured differently.

**Do not use when**: every value has the same sign (the diverging shape buys you nothing — use a bar).

**A real case**: which files this PR touched and how much it added or removed — the negative bars end at the zero line, so the deletions stand out.

{{fig:pr-diff}}

**Take away**: the value of a diverging bar is on the negative side. A negative bar that does not touch the zero line was drawn for nothing.

---

## A series of stages

{{fig:funnel}}

Data: {{datalink:funnel}}

**Use it for**: how much is left at each step.

**Rules**: the percentage is **against the first step**, not against the previous one — readers assume the latter, so either say which it is or give absolute values only.

**Do not use when**: the steps are not strict subsets of each other (parallel sources, for instance).

**A real case**: where a release gets to — merge, CI, artifacts, signing, announcement. The stage it stalls at is obvious.

{{fig:release-stages}}

**Take away**: say what the percentage is a percentage *of*, or the reader will invent a denominator.

---

## The spread of one measure

{{fig:response-times}}

Data: {{datalink:response-times}}

**Use it for**: median, quartiles, extremes.

**Rules**: min / q1 / med / q3 / max all get numbers — the box itself is only a shape.

**Do not use when**: the sample is too small to have meaningful quartiles.

**A real case**: benchmark latency distributions — when the medians are close, the tail is the difference.

{{fig:bench-latency}}

**Take away**: a box plot is five numbers pressed into a shape. Give the five numbers.

---

## Two measures, one position

{{fig:quadrant}}

Data: {{datalink:quadrant}}

**Use it for**: two measures deciding a position — value × cost, impact × difficulty, frequency × price.

**The symbol and the colour block say different things**: the symbol marks "there is something here", the colour block says how big it is (the larger the value, the heavier the block).

**The labels are in two layers**: the upper half above the chart, the lower half below it.

Two layers, not four sides — a label beside the chart has to be padded to the widest label on that side, and wide characters (Chinese) make that padding wrong. Both layers start at the same edge, so there is nothing to misalign.

**Each label sits where its item is**, and moves to the next line when two of them would collide.

**Do not use when**: there are more than twenty points (the grid cannot hold them and the chart turns into mosaic), or the reader wants exact coordinates (characters have no scale).

**Take away**: what a quadrant chart is worth is the position — put each label on the side that faces it and the reader never has to hunt.

## A bar inside a table

The most common shape of all: **the table carries the exact values, the characters in the cell carry the proportion**.

| language | lines | share | |
|---|---|---|---|
| Go | 18,420 | 55.7% | {{cell:repo-langs::0}} |
| TypeScript | 9,310 | 28.2% | {{cell:repo-langs::1}} |
| Shell | 2,740 | 8.3% | {{cell:repo-langs::2}} |
| Python | 1,610 | 4.9% | {{cell:repo-langs::3}} |
| docs | 980 | 3.0% | {{cell:repo-langs::4}} |

Data: {{datalink:repo-langs}}

**Why this is the cheapest form**: a table should carry exact values anyway, and one cell adds a sense of proportion, so the reader does not have to cross-reference two places. **The cell holds only the shape; the numbers have their own columns** — an emoji is two cells wide, so the cell's width is the shape's width.

## Lines: textchart draws them itself

A line is the easiest shape to get wrong — it has to carry a **slope**, and a slope is information. We hand-rolled one once: uglier than the library, and its numbers were off.

So we **ported the asciigraph algorithm into this CLI** (MIT; the original is the JavaScript `asciichart`) — the interpolation, the grid, the box-drawing transitions, none of it rewritten. After the port the output is character-for-character the same as the original (a test holds it there).

```console
$ textchart line demos/tun-latency.json
```

{{fig:line:tun-latency}}

**And a second one** (the test duration of four packages, one line each):

{{fig:line:test-duration}}

**This is why the CLI is written in Rust**: every form is drawn by it — no Go, no npm, no extra process, one binary and one document.

**Rules**:

- **The numbers on the y axis are coordinates, not data points** — the exact values come separately (`--with-source` or a link to the document).
- **Do not draw a line under four points** (a "line" through two points is a slash with no information in it).
- **Do not connect discrete data.**
- The width is 40 by default (a line needs room to turn), and `--width N` / `--height N` adjust it.

## The last step in picking a form

1. **Exact values plus a sense of proportion: put a bar in the table** (a table should carry exact values anyway). To get the glyphs for one cell:

   ```console
   $ textchart render demos/gonet-code-stats.json --mode emoji --cell
   🟦🟦🟦🟦🟦🟦⬜⬜
   🟦🟦🟦🟦🟦🟦🟦🟦
   🟦⬜⬜⬜⬜⬜⬜⬜⬜
   ```

2. **Need interaction or a scale: use SVG.**

Draw the same fact once. A bar in a table and an SVG chart saying the same thing read as two different facts, and the reader starts looking for the discrepancy.
