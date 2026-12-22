---
title: "How data survives in text"
desc: "A chart needs a renderer. Terminals, logs, diffs and mail have none. How data gets through those, and how to pick the way out."
group: guide
order: 1
---

# How data survives in text

## The question is not "can you draw it" but "can it get there"

An SVG chart needs a renderer and a network. READMEs, issues, pull requests, releases, blogs have both, so SVG is the easy answer.

A lot of places have neither: terminal output, logs, git diffs, plain-text mail, CI output, commit messages. There an SVG chart is not "ugly", it is **unreachable** — the link breaks, the renderer is not there, the diff is a line of noise.

So the real question is not "can characters draw a chart". It is: **once a dataset arrives somewhere without a renderer, how does it stay alive?**

## Two ways out, one reversible and one lossy

| | datalink | characters |
|---|---|---|
| where the data is | in the link (the URL's parameters are the data) | next to the shape (a bar, a sparkline) |
| reversible? | yes: the link gives you the data | no: `🟦🟦🟦⬜⬜` does not decode back into 32% |
| what a person reads | the picture | the shape and the proportion |
| what an agent reads | the data in its context | the numbers next to it, or the link |

A datalink is a **reversible chain**: the data is in the link, a person sees the rendered picture, an agent reads the data in its context. Characters are **lossy**: they carry the shape only.

Lossy is not a defect — in a terminal it is already the best carrier there is. The defect is **carrying the shape without carrying the data**. So there is one hard rule:

> **A character chart must carry its source data next to it, or a link that gets you the data.**

That rule turns "the exact value needs its own column" from a matter of taste into a matter of survival: a bar has no scale, and neither does `🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜`.

## How to build a datalink

A datalink is a link that carries the data. The simplest form is to encode the
data as JSON into the URL's parameters:

```
https://x-cmd.com/draw?type=bar&d=<URL-encoded JSON>
```

`d=` **is** the data, so the link is reversible: whoever has the link has the
data.

One thing to know: **draw only speaks its own chart types.** Of the twelve
textchart forms, only four turn into a draw link, and two of them change shape
on the way:

| textchart | draw | note |
|---|---|---|
| `bar` | `bar` | the same |
| `stacked` | `pie` | a pie on draw's side — a different shape |
| `sparkline` | `line` | draw's line wants x labels; without them, the numbers stand in |
| `dot` | `scatter` | the same |

The other eight (heatmap, pictogram, matrix, gantt, bullet, diverging, funnel,
boxplot) have **no draw counterpart** — characters are the only road out, which
is exactly why the character backend exists.

## How to pick the way out

Three steps, not "what forms are there":

1. **Who is this data for** — a person, an agent, or both.
2. **What can this medium render** — SVG? plain text? a terminal and nothing else?
3. **Pick the way out** — if a link fits, use a datalink (plus SVG); if it does not, use a character backend.

Only after that do you choose a form: bars, sparklines, heatmaps, pictograms. That is the [catalog](/docs/catalog/).

## One real landing

`gonet` shows a code statistics table on every release: how many lines of development, test and build code. The table has to appear in two places —

- **the local terminal** (the release script prints it): characters only.
- **the release notes** (GitHub renders it): SVG or characters.

The move is to have one counting script emit one **spec document**, and let each place take what it needs:

```
counting script ──▶ spec.json ──┬──▶ textchart backend ──▶ a line in the terminal
                                ├──▶ draw URL ────────────▶ the chart in the release notes
                                └──▶ the table itself ────▶ the exact values, in both
```

The spec is the data. The terminal gets characters, the release notes get SVG, and the numbers agree because they read the same document.

## When not to draw at all

Some things are worse drawn:

- **When you need interaction** (change a value, tune a parameter, inspect a detail) — characters cannot, use SVG.
- **When you need a real scale** — characters only give a proportion, and readers read proportions as scales.
- **Tens of rows** — a character chart fills the screen; a table is the better answer.
- **Several dimensions** — one cell carries one dimension; past two, change the chart type.

The other way round, **a bar inside a table is almost always worth it**: a table should carry exact values anyway, and a bar gives it a sense of proportion, so the reader does not have to cross-reference two places.
