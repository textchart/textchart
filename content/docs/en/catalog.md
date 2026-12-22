---
title: "The catalog of forms"
desc: "Twelve character charts: what each one draws, what it looks like, and when not to use it."
group: reference
order: 1
---

# The catalog of forms

Twelve of them. Every block below is the backend's own output, not a hand-placed sample — the site build re-runs the character backend, so the chart on the page is what it draws today.

Each form is one shape in the spec: `{"type": "<form>", …}`. The full definition is in [`spec/README.md`](https://github.com/textchart/textchart.github.io/tree/main/spec).

---

## 1. Bar — ranking, shares

{{demo:gonet-code-stats}}

**Draws**: how big one quantity is against another.

**Rules**: a bar carries no scale, so **the value follows it**; a share too small to see still gets a cell (or the reader reads it as zero); a percentage only means something when there is more than one row.

**Do not use when**: you need a scale, interaction, or more than a dozen rows.

---

## 2. Stacked bar — composition

{{demo:gonet-share}}

**Draws**: what one whole is made of, in one bar.

**Rules**: one glyph per segment, and **the legend must name every segment** — the segments sit in order, and nobody knows which is which without it.

**Do not use when**: there are more than five or six categories (the legend gets longer than the chart), or the reader wants to compare two segments in the middle.

---

## 3. Sparkline — the most valuable one in a table

{{demo:build-times}}

**Draws**: a trend. `▁▂▃▄▅▆▇█` is eight levels of height, one glyph per point.

**Why it is worth a row of its own**: a trend would otherwise take a whole chart; a sparkline turns it into **one column of a table** — one row per object, one column per trend, so a reader compares eight lines side by side instead of flipping between eight charts.

**Rules**: the block glyphs are monospaced, so they are safe in a code block; it shows a shape only, so **the numbers get their own column**; eight to sixteen points at most.

**Do not use when**: fewer than four points (the shape is noise), or the points are not a continuous process (do not connect discrete data).

---

## 4. Dot plot — the distribution of discrete data

{{demo:scatter}}

**Draws**: how two quantities relate, as points.

**Rules**: **discrete data is not connected**. Drawing a line between points says something the data does not say (a slope is information). And once the lines are gone, the few verticals still look like data — so keep the axis line thin.

**Do not use when**: the data is continuous (then it wants a line).

---

## 5. Heatmap — a two-dimensional spread

{{demo:commit-hours}}

**Draws**: time against time, or object against dimension.

**Rules**:

- **Do not give every cell a column.** The glyphs are the cell boundaries; the table's rules would cut the heatmap into confetti. A whole row goes in **one cell**.
- The scale must be monotone (light to dark). No rainbow.
- Do not put numbers in the cells — if you need numbers, that is another table.
- More than twelve to sixteen cells in a row wraps on a narrow screen.

**Do not use when**: you really need 24 cells or more (use SVG), or the reader wants exact values (a heatmap cannot give them).

---

## 6. Pictogram — counting

{{demo:release-cadence}}

**Draws**: a quantity, one glyph per fixed amount.

**Rules**: **the legend is mandatory**, otherwise the reader cannot tell what a glyph is worth; pick the amount so the longest row stays within ten to twelve glyphs.

**Do not use when**: the values are wildly different (a few of them blow the row up), or the reader wants a proportion rather than a count.

---

## 7. State matrix — feature against platform

{{demo:platform-matrix}}

**Draws**: support matrices, compatibility tables — things that should be tables in the first place.

**Rules**: the symbols come with a legend, and **colour is never the only encoding** — a colour-blind reader cannot tell 🟩 from 🟥.

**Do not use when**: hardly ever — but remind yourself: **this should be a table, not a chart.**

---

## 8. Text gantt — a schedule

{{demo:roadmap}}

**Draws**: where tasks sit in time.

**Rules**: the scale header must line up; **an entry without a fixed date does not go into a gantt** — drawing an undecided date as a decided one is making things up.

**Do not use when**: there are more than ten entries, or the scale is harder to read than the bars.

---

## 9. Bullet graph — a value against a target

{{demo:gonet-ratio}}

**Draws**: how a value stands against a target. Less noise than a progress bar plus a goal line.

**Rules**: the target is a **marker** (`▏`), not a second bar; the target, the value and the maximum all get numbers.

**Do not use when**: there is no target (then it is just a bar).

---

## 10. Diverging bar — change with a sign

{{demo:latency-sla}}

**Draws**: a change against a baseline, up or down.

**Rules**: the zero line sits in the middle; the two directions are drawn differently, not only coloured differently.

**Do not use when**: every value has the same sign (the diverging shape buys you nothing — use a bar).

---

## 11. Funnel — step by step loss

{{demo:funnel}}

**Draws**: how much is left at each step.

**Rules**: the percentage is **against the first step**, not against the previous one — readers assume the latter, so either say which it is or give absolute values only.

**Do not use when**: the steps are not strict subsets of each other (parallel sources, for instance).

---

## 12. Box plot — a distribution

{{demo:response-times}}

**Draws**: median, quartiles, extremes.

**Rules**: min / q1 / med / q3 / max all get numbers — the box itself is only a shape.

**Do not use when**: the sample is too small to have meaningful quartiles.

---

## Two habits that hold up

1. **Exact values plus a sense of proportion: put a bar in the table** (a table should carry exact values anyway).
2. **Need interaction or a scale: use SVG.**

Draw the same fact once. A bar in a table and an SVG chart saying the same thing read as two different facts, and the reader starts looking for the discrepancy.
