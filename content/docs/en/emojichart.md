---
title: "The same forms, drawn with emoji"
desc: "Second: the thirteen forms in emoji — every one of them has an emoji version, plus what emoji costs you: one glyph is two cells, colour is the only encoding, and some forms emoji simply cannot draw."
group: how
order: 2
---

<!--
Second article: emojichart — the same forms, drawn with emoji (a trend, a dot plot and a box plot cannot be done in emoji; the article says why).
First is characters (textchart), third is ASCII lines (asciigraph).
-->

The prettiest kind of text chart is emoji: drop 🟦🟩🟨 into a table cell and the colour does the talking.

But emoji costs you something. Here is what it costs, then the thirteen forms in emoji — **every one has a version, and where there is none, why**.

## What emoji costs

**One glyph takes two cells.** The same 🟦 is one cell in one terminal and two in another. Widths that disagree cannot be aligned with spaces, so:

- **emoji goes in table cells** (the table does the aligning);
- code blocks use the character version;
- an emoji row is **label · numbers · shape** — the numbers first, the shape last. Whatever width the shape takes, it cannot push another column out of line.

**Colour is the only encoding.** A colour-blind reader cannot tell 🟩 from 🟥. So every emoji version carries a legend, or a symbol.

**Some things emoji cannot draw.** A trend needs height, a dot needs to be small, a box plot needs thin lines — emoji has none of those. For those three, the emoji version is the character version, and each section says why.

## The thirteen forms in emoji

### 1. Bar


{{fig:emoji:repo-langs}}
{{fig:emoji:gonet-code-stats}}

**The cost**: a glyph is twice as wide as a character, so the emoji bar is half as many glyphs — the same visual width.

**Do not use**: in a terminal (not enough width), or when there is a single row (one emoji is two cells; with nothing to compare against, there is no shape).

### 2. Stacked bar


{{fig:emoji:release-notes}}
{{fig:emoji:gonet-share}}

**The cost**: one colour per segment, and the legend has to say which is which — colour is the only encoding here.

**Do not use**: more than five or six categories (the legend gets longer than the bar).

### 3. Sparkline


{{fig:emoji:test-duration}}
{{fig:build-times}}

**The emoji version is the character version**: a trend is carried by **height** (`▁▂▃▄▅▆▇█`), and emoji has no height. This one cannot be done in emoji.

(For the whole trend rather than one column, use the line chart — `textchart line`. That is characters too: box drawing has no emoji version.)

**What you can do**: draw one emoji per point and use the **count** for the level — but that is a different chart (a pictogram), not a trend.

### 4. Dot plot


{{fig:emoji:review-scatter}}
{{fig:scatter}}

**The emoji version is the character version**: dots have to be small and dense; an emoji is two cells wide and the plot becomes a wall.

**What you can do**: with only a dozen points, big emoji like 🔵 are easier to spot — if you accept that they get chunky.

### 5. Heatmap


{{fig:emoji:ci-duration}}
{{fig:emoji:commit-hours}}

**The cost**: emoji has no ramp of one hue, only ⬜🟦🟩🟨🟧 — a **rainbow scale**. That is the inherent price of the emoji version; the character version uses ░▒▓█, which is one hue.

**Do not use**: more than four levels (the rainbow gets worse), or with readers who are sensitive to colour.

### 6. Pictogram


{{fig:emoji:weekly-commits}}
{{fig:emoji:release-cadence}}

**The cost**: one glyph is two cells, so pick the amount so the longest row stays within five or six glyphs.

**Do not use**: in a terminal (not enough width).

### 7. State matrix


{{fig:emoji:support-matrix}}
{{fig:emoji:platform-matrix}}

**The cost**: the emoji state symbols (✅⚠️❌) are all two cells — so the columns need **no alignment at all**: every cell is two cells wide, and the column lines itself up.

**This is where emoji pays best**: a matrix or a status table is a table anyway, and emoji is exactly what a cell wants.

### 8. Text gantt


{{fig:emoji:release-plan}}
{{fig:emoji:roadmap}}

**The cost**: one emoji per time slot (two cells), so the scale label only gets two cells — "W1" fits exactly, a Chinese word fits one character.

**Do not use**: when the scale labels are long words — go back to characters.

### 9. Bullet graph


{{fig:emoji:coverage-budget}}
{{fig:emoji:gonet-ratio}}

**The cost**: the target marker inside an emoji bar is a `▏`, one cell wide, sitting among two-cell emoji — so it is half a cell narrower than its neighbours. Fine in a table cell, half a cell off in a code block.

### 10. Diverging bar


{{fig:emoji:pr-diff}}
{{fig:emoji:latency-sla}}

**The cost**: the sign is carried by **colour** (🟦 / 🟥) *and* **direction** (left or right of the zero line) — two encodings, because colour must never be the only one.

**Do not use**: for readers who cannot separate red from green — put the direction in the label too.

### 11. Funnel


{{fig:emoji:release-stages}}
{{fig:emoji:funnel}}

**The cost**: same as a bar — two cells wide, so the bar is half as many glyphs.

### 12. Box plot


{{fig:emoji:bench-latency}}
{{fig:response-times}}

**The emoji version is the character version**: a box plot is carried by **box-drawing characters** (`├─┤▮`), and emoji has no thin lines — you could only fake it with squares, and it would stop looking like a box plot at all.

**This is the one emoji should give up on**: use characters.

## A bar inside a table: where emoji shines

| language | lines | share | |
|---|---|---|---|
| Go | 18,420 | 55.7% | {{cell:repo-langs::0}} |
| TypeScript | 9,310 | 28.2% | {{cell:repo-langs::1}} |
| Shell | 2,740 | 8.3% | {{cell:repo-langs::2}} |
| Python | 1,610 | 4.9% | {{cell:repo-langs::3}} |
| docs | 980 | 3.0% | {{cell:repo-langs::4}} |

**The cell holds only the shape; the numbers have their own columns** — aligning is the table's job, so the emoji never has to worry about being two cells wide.

### 13. Quadrant

{{fig:emoji:quadrant}}

**The cost**: the symbol and the colour block say different things — the symbol marks "there is something here", the colour block says how big it is. Coloured squares are exactly right for that.

**The layout**: the labels are in two layers — the upper half above the chart, the lower half below it. Two layers, because a label beside the chart has to be padded to the widest label on that side, and wide characters make that padding wrong.

## When to go back to characters entirely

- **Terminals, logs, CI output** — not enough width; an emoji takes two cells and the bar loses half its width.
- **Code blocks** — alignment depends on spaces, and emoji widths disagree.
- **Forms that rely on one-cell alignment** (a gantt's scale, a box plot's frame) — emoji has no one-cell glyph.

## When to switch to emoji

- **Table cells** — matrices, pictograms, a bar inside a table: this is where the emoji version looks best.
- **GitHub issues, pull requests, release notes** — the table does the aligning.
- **Reading, not measuring** — when the reader wants the gist rather than the exact value, emoji is easier to pick up.

## The one line to remember

The emoji version is not a replacement for the character version — it is **the character version inside a table**: the width belongs to the table, the shape goes last, the colours come with a legend. In terminals and code blocks, characters still win.
