---
title: "Draw it so nobody reads it wrong"
desc: "Twelve traps that have actually bitten us — width, colour, connecting lines, counting rules, dates — each with the fix, so you do not walk into it twice."
group: how
order: 4
---



A character chart is one column wide and one line tall. No scale, no colour, no second chance — **get one detail wrong and the reader draws a wrong conclusion.**

All twelve of these have bitten us. They are here not to look thorough, but so that next time we do not step on them again. Each one comes with the fix.

## 1. Emoji are not the same width in a monospace font

The same 🟦 can be one cell in one terminal and two in another. **A bar aligned with spaces leans as soon as one emoji is wider than the others.**

So: **put bars in table cells** (the table does the aligning), and **keep code blocks to glyphs that are one cell wide** — the block elements and box drawing (`▁▂▃▄▅▆▇█`, `█░▒▓`, `│─├┤`), plus the `●` of a dot plot and the `·` of a heatmap. They all take one cell in a monospace font.

The character backend has two modes; that rule, in code:

```text
block:  开发 ███████████████████░░░░░     10,192   42.9%
emoji:  开发 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦⬜⬜⬜⬜⬜     10,192   42.9%
```

`block` for code blocks. `emoji` for a table cell, and it wants `--cell` — the bar glyphs only, so the label and the numbers get their own table columns:

```console
$ textchart render demos/gonet-code-stats.json --mode emoji --cell
🟦🟦🟦🟦🟦🟦⬜⬜
```

## 2. Chinese characters are twice as wide

In a monospace font a CJK character takes **two cells**. Three of them are as wide as `abc`. **Measuring width in characters gives you a leaning chart, every time.**

The backend measures **display width**, not character count, so Chinese and English labels line up:

```text
开发 ███████████████████░░░░░     10,192   42.9%
abc  ███████████████████░░░░░     10,192   42.9%
```

Tree descriptions and Chinese labels in gantt charts have bitten us here.

## 3. Colour cannot be the only encoding

A colour-blind reader cannot tell 🟩 from 🟥. Give every state a **symbol** or a **value**:

```text
🟩 1.01  healthy
🟥 0.20  degraded
```

Or use symbols outright: `✓ ok · ▲ warn · ✗ no`. Anything coloured comes with a legend.

**One colour per chart** — that is what a bar does (one 🟦 for the whole chart). A different colour per row is decoration nobody can decode; readers assume the colour means something. A chart where each segment has its own colour (a stacked bar) must carry a legend saying which segment is which.

## 4. The exact value needs its own column

A bar carries a proportion; a sparkline carries a shape. **A bar with no numbers beside it is useless to an agent** — it reads a row of squares and has to guess.

This is not a matter of taste. It is a matter of survival.

## 5. Discrete data is not connected

Dot plots and rug plots hold discrete data. A line between the points says something the data does not say (a slope is information). And once the lines are gone, the few verticals still look like data — so keep the axis line thin.

## 6. A heatmap does not get a column per cell

The glyphs are the cell boundaries; the table's rules would cut the heatmap into confetti. **A whole row goes into one cell.**

We have been bitten by this: the heatmap turned into a pile of little boxes, and the reader saw a table, not a heatmap.

## 7. An entry without a fixed date does not go into a gantt

Drawing an undecided date as a decided one is **making things up**. If the plan has a "waiting for the API" entry, it stays outside the gantt.

## 8. The counting rules have to be fixed

Physical lines or logical lines? Does `vendor/` count? Only files git tracks, or the whole working tree?

**Comparability across versions depends on the rules not moving.** A chart whose rules drift is worse than no chart: it makes people believe they are comparing something.

## 9. One chart answers one question

Lines and files in one chart are two units, and the reader cannot compare them. **Two charts.**

## 10. A hosted URL is public

Putting data in a URL puts it on the internet. Sensitive data gets rendered locally, never linked.

## 11. Draw the same fact once

If a table already carries a bar, do not put a chart of the same thing on the same page. The reader reads it as two different facts and starts looking for the discrepancy.

## 12. A hand-rolled line chart is uglier than the library, and less accurate

We hand-wrote an ASCII line chart once. It was uglier than asciichart and its numbers were off. **Do not hand-roll a line chart.**

Lines have a settled algorithm — [asciigraph](https://github.com/guptarohit/asciigraph) (Go, MIT; the original is the JavaScript `asciichart`). textchart **ported that algorithm into its own Rust backend** (`textchart line`), and the output is character-for-character the original.

**So "do not hand-roll" means: do not invent a line algorithm, use that one** — not "install two libraries".

---

## The one line to remember

Every fault of a character chart comes from the same thing: **it is lossy**. So the only question is: **can the reader get the number they need out of this chart?**

If not, add a number. If you cannot add one, use SVG instead.
