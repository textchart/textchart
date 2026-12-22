---
title: "The catalog of forms"
desc: "Twelve character charts: what each one draws, what it looks like, when not to use it, and what it is called in the spec."
group: reference
order: 1
---



Twelve of them. Every block below is the backend's own output, not a hand-placed sample — the site build re-runs the character backend, so the chart on the page is what it draws today.

Each form is one shape in the spec: `{"type": "<form>", …}`.

<div class="gallery">
  <a class="gallery-cell" href="#1-bar--ranking-shares">
    <p class="fig-label">Bar <span class="k">bar</span></p>
    {{chart:gonet-code-stats::mini}}
  </a>
  <a class="gallery-cell" href="#2-stacked-bar--composition">
    <p class="fig-label">Stacked bar <span class="k">stacked</span></p>
    {{chart:gonet-share::mini}}
  </a>
  <a class="gallery-cell" href="#3-sparkline--the-most-valuable-one-in-a-table">
    <p class="fig-label">Sparkline <span class="k">sparkline</span></p>
    {{chart:build-times::mini}}
  </a>
  <a class="gallery-cell" href="#4-dot-plot--the-distribution-of-discrete-data">
    <p class="fig-label">Dot plot <span class="k">dot</span></p>
    {{chart:scatter::mini}}
  </a>
  <a class="gallery-cell" href="#5-heatmap--a-two-dimensional-spread">
    <p class="fig-label">Heatmap <span class="k">heatmap</span></p>
    {{chart:commit-hours::mini}}
  </a>
  <a class="gallery-cell" href="#6-pictogram--counting">
    <p class="fig-label">Pictogram <span class="k">pictogram</span></p>
    {{chart:release-cadence::mini}}
  </a>
  <a class="gallery-cell" href="#7-state-matrix--feature-against-platform">
    <p class="fig-label">State matrix <span class="k">matrix</span></p>
    {{chart:platform-matrix::mini}}
  </a>
  <a class="gallery-cell" href="#8-text-gantt--a-schedule">
    <p class="fig-label">Text gantt <span class="k">gantt</span></p>
    {{chart:roadmap::mini}}
  </a>
  <a class="gallery-cell" href="#9-bullet-graph--a-value-against-a-target">
    <p class="fig-label">Bullet graph <span class="k">bullet</span></p>
    {{chart:gonet-ratio::mini}}
  </a>
  <a class="gallery-cell" href="#10-diverging-bar--change-with-a-sign">
    <p class="fig-label">Diverging bar <span class="k">diverging</span></p>
    {{chart:latency-sla::mini}}
  </a>
  <a class="gallery-cell" href="#11-funnel--step-by-step-loss">
    <p class="fig-label">Funnel <span class="k">funnel</span></p>
    {{chart:funnel::mini}}
  </a>
  <a class="gallery-cell" href="#12-box-plot--a-distribution">
    <p class="fig-label">Box plot <span class="k">boxplot</span></p>
    {{chart:response-times::mini}}
  </a>
</div>
## The names

| form | `type` in the spec | draw has one |
|---|---|---|
| [Bar](#1-bar--ranking-shares) | `bar` | yes (`bar`) |
| [Stacked bar](#2-stacked-bar--composition) | `stacked` | yes (`pie` — but a pie is not a bar) |
| [Sparkline](#3-sparkline--the-most-valuable-one-in-a-table) | `sparkline` | yes (`line`) |
| [Dot plot](#4-dot-plot--the-distribution-of-discrete-data) | `dot` | yes (`scatter`) |
| [Heatmap](#5-heatmap--a-two-dimensional-spread) | `heatmap` | no |
| [Pictogram](#6-pictogram--counting) | `pictogram` | no |
| [State matrix](#7-state-matrix--feature-against-platform) | `matrix` | no |
| [Text gantt](#8-text-gantt--a-schedule) | `gantt` | no |
| [Bullet graph](#9-bullet-graph--a-value-against-a-target) | `bullet` | no |
| [Diverging bar](#10-diverging-bar--change-with-a-sign) | `diverging` | no |
| [Funnel](#11-funnel--step-by-step-loss) | `funnel` | no |
| [Box plot](#12-box-plot--a-distribution) | `boxplot` | no |

The full field list is in [`spec/README.md`](https://github.com/textchart/textchart.github.io/blob/main/spec/README.md); runnable examples are in [`demos/`](https://github.com/textchart/textchart.github.io/tree/main/demos).

---

## 1. Bar — ranking, shares <span class="chip-type">bar</span>

{{fig:gonet-code-stats}}

Data: {{datalink:gonet-code-stats}}

**Draws**: how big one quantity is against another.

**Rules**: a bar carries no scale, so **the value follows it**; a share too small to see still gets a cell (or the reader reads it as zero); a percentage only means something when there is more than one row.

**Do not use when**: you need a scale, interaction, or more than a dozen rows.

---

## 2. Stacked bar — composition <span class="chip-type">stacked</span>

{{fig:gonet-share}}

Data: {{datalink:gonet-share}}

**Draws**: what one whole is made of, in one bar.

**Rules**: one glyph per segment, and **the legend must name every segment** — the segments sit in order, and nobody knows which is which without it. The legend carries both the share and the absolute value.

**Do not use when**: there are more than five or six categories (the legend gets longer than the chart), or the reader wants to compare two segments in the middle.

---

## 3. Sparkline — the most valuable one in a table <span class="chip-type">sparkline</span>

{{fig:build-times}}

Data: {{datalink:build-times}}

**Draws**: a trend. `▁▂▃▄▅▆▇█` is eight levels of height, one glyph per point.

**Why it is worth a row of its own**: a trend would otherwise take a whole chart; a sparkline turns it into **one column of a table** — one row per object, one column per trend, so a reader compares eight lines side by side instead of flipping between eight charts.

**Rules**: the block glyphs are monospaced, so they are safe in a code block; it shows a shape only, so **the numbers get their own column** (the output carries the last value and the range; the middle values are in the source document); eight to sixteen points at most.

**Do not use when**: fewer than four points (the shape is noise), or the points are not a continuous process (do not connect discrete data).

---

## 4. Dot plot — the distribution of discrete data <span class="chip-type">dot</span>

{{fig:scatter}}

Data: {{datalink:scatter}}

**Draws**: how two quantities relate, as points.

**Rules**: **discrete data is not connected**. Drawing a line between points says something the data does not say (a slope is information). And once the lines are gone, the few verticals still look like data — so keep the axis line thin.

**Do not use when**: the data is continuous (then it wants a line).

---

## 5. Heatmap — a two-dimensional spread <span class="chip-type">heatmap</span>

{{fig:commit-hours}}

Data: {{datalink:commit-hours}}

**Draws**: time against time, or object against dimension. The value in a cell is a **level** (0 to `levels`), not a raw count.

**Rules**:

- **Do not give every cell a column.** The glyphs are the cell boundaries; the table's rules would cut the heatmap into confetti. A whole row goes in **one cell**.
- The scale must be monotone (light to dark), no rainbow. So a heatmap **always uses the block glyphs** (`░▒▓█`) — the emoji ramp is a rainbow, and a heatmap does not use it.
- `levels` is at most 4 — four glyphs, and past that two levels would share one, which makes the legend lie. The backend refuses it.
- Do not put numbers in the cells — if you need numbers, that is another table (they are in the source document).
- More than twelve to sixteen cells in a row wraps on a narrow screen.

**Do not use when**: you really need 24 cells or more (use SVG), or the reader wants exact values (a heatmap cannot give them).

---

## 6. Pictogram — counting <span class="chip-type">pictogram</span>

{{fig:release-cadence}}

Data: {{datalink:release-cadence}}

**Draws**: a quantity, one glyph per fixed amount.

**Rules**: **the legend is mandatory**, otherwise the reader cannot tell what a glyph is worth; pick the amount so the longest row stays within ten to twelve glyphs.

**Do not use when**: the values are wildly different (a few of them blow the row up), or the reader wants a proportion rather than a count.

---

## 7. State matrix — feature against platform <span class="chip-type">matrix</span>

{{fig:platform-matrix}}

Data: {{datalink:platform-matrix}}

**Draws**: support matrices, compatibility tables — things that should be tables in the first place.

**Rules**: the symbols come with a legend, and **colour is never the only encoding** — a colour-blind reader cannot tell 🟩 from 🟥.

**Do not use when**: hardly ever — but remind yourself: **this should be a table, not a chart.**

---

## 8. Text gantt — a schedule <span class="chip-type">gantt</span>

{{fig:roadmap}}

Data: {{datalink:roadmap}}

**Draws**: where tasks sit in time.

**Rules**: the scale header and the bars share one cell width, or the ticks drift off; **an entry without a fixed date is not drawn** — drawing an undecided date as a decided one is making things up. Mark such an entry `"tentative": true` in the spec, and the backend skips it and says how many it skipped.

**Do not use when**: there are more than ten entries, or the scale is harder to read than the bars.

---

## 9. Bullet graph — a value against a target <span class="chip-type">bullet</span>

{{fig:gonet-ratio}}

Data: {{datalink:gonet-ratio}}

**Draws**: how a value stands against a target. Less noise than a progress bar plus a goal line.

**Rules**: the target is a **marker** (`▏`), not a second bar; the target, the value and the maximum all get numbers.

**Do not use when**: there is no target (then it is just a bar).

---

## 10. Diverging bar — change with a sign <span class="chip-type">diverging</span>

{{fig:latency-sla}}

Data: {{datalink:latency-sla}}

**Draws**: a change against a baseline, up or down.

**Rules**: the zero line sits in the middle, and **both bars grow away from it** — a negative bar ends at the line; one pinned to the left edge reads as a smaller change than it is. The two directions are drawn differently, not only coloured differently.

**Do not use when**: every value has the same sign (the diverging shape buys you nothing — use a bar).

---

## 11. Funnel — step by step loss <span class="chip-type">funnel</span>

{{fig:funnel}}

Data: {{datalink:funnel}}

**Draws**: how much is left at each step.

**Rules**: the percentage is **against the first step**, not against the previous one — readers assume the latter, so either say which it is or give absolute values only.

**Do not use when**: the steps are not strict subsets of each other (parallel sources, for instance).

---

## 12. Box plot — a distribution <span class="chip-type">boxplot</span>

{{fig:response-times}}

Data: {{datalink:response-times}}

**Draws**: median, quartiles, extremes.

**Rules**: min / q1 / med / q3 / max all get numbers — the box itself is only a shape.

**Do not use when**: the sample is too small to have meaningful quartiles.

---

## Two habits that hold up

1. **Exact values plus a sense of proportion: put a bar in the table** (a table should carry exact values anyway). To get the glyphs for one cell:

   ```console
   $ textchart render demos/gonet-code-stats.json --mode emoji --cell
   🟦🟦🟦🟦🟦🟦⬜⬜
   🟦🟦🟦🟦🟦🟦🟦🟦
   🟦⬜⬜⬜⬜⬜⬜⬜⬜
   ```

2. **Need interaction or a scale: use SVG.**

Draw the same fact once. A bar in a table and an SVG chart saying the same thing read as two different facts, and the reader starts looking for the discrepancy.
