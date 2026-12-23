---
title: "When characters are not enough, and what to use instead"
desc: "The three hard limits of a character chart: it is lossy, it has no scale, twenty values overflow it. Where it is the only option, where to use SVG instead, and why the answer keeps coming back to draw."
group: limits
order: 6
---

<!--
这一章是全文最后一章：讲 textchart 的问题，以及更好的方案（draw）。
目标：读者在"能渲染 SVG"的地方别硬用字符图；并且知道两者读的是同一份数据。
-->

A character chart is not for everything. It has three hard limits, and each one is the price of being *characters* — not something done badly, but what it is.

## Limit one: it is lossy

`🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜` does not decode back into 32%. A character chart can only ever give a sense of proportion, never a number.

So every drawing needs its exact values beside it, or a link that gets you the data. **If you cannot do that, do not use a character chart** — that is not a chart that saves effort, it is a chart that lies.

## Limit two: no scale, no interaction

A bar has no axis. A dot plot has no zoom. A heatmap cannot tell you the exact value of one cell.

When a reader asks "at which minute did this line jump?", a character chart cannot answer.

## Limit three: twenty values overflow it

The width is fixed: a terminal is 80 columns, a log line is a few characters wide. Ten values fit. Twenty start wrapping, scrolling, getting cut off.

## Where it is the only option: the medium has no renderer

Terminal output, logs, git diffs, plain-text mail, CI output, commit messages — there, SVG is not "a bit slower", it is **unreachable**: the link breaks, the diff comes out as binary noise.

That is the one place a character chart belongs.

## Where to use something else

| Where you are | Use |
|---|---|
| README / issue / PR / release / blog | SVG ([draw](https://x-cmd.com/draw)) — GitHub renders it for you |
| You need interaction: change a value, tune a parameter, explore | SVG (draw) |
| You need a real scale | SVG (draw) |
| Tens of rows | a table, not a chart |
| Terminal / log / diff / mail / CI | characters (textchart) |

## The better option: draw

[draw](https://x-cmd.com/draw) reads **the same data document** — `?d=` is the data itself — and gives you SVG (or PNG, or an explore mode where you can change the numbers).

- Repository: [x-cmd/draw](https://github.com/x-cmd/draw)
- Its skill carries the full list of chart types and parameters

So textchart and draw are **not either/or**: one data document, two exits. Characters in the terminal, SVG in the release notes, and the numbers agree because they read the same document.

```console
$ textchart render demos/gonet-code-stats.json
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

Give the same document to draw and you get a chart with a scale you can click:

{{fig:draw:gonet-code-stats}}

> Data: {{datalink:gonet-code-stats}}

### How to build a datalink

A datalink is a link that carries the data. The simplest form is to encode the
data as JSON into the URL's parameters:

```
https://x-cmd.com/draw?type=bar&d=<URL-encoded JSON>
```

`d=` **is** the data, so the link is reversible: whoever has the link has the
data.

One thing to know: draw only speaks its own chart types. Of the twelve
textchart forms, only four turn into a draw link, and two of them change shape
on the way:

| textchart | draw | note |
|---|---|---|
| `bar` | `bar` | the same |
| `stacked` | `pie` | a pie on draw's side — a different shape |
| `sparkline` | `line` | draw's line wants x labels; without them, the numbers stand in |
| `dot` | `scatter` | the same |

The other eight (heatmap, pictogram, matrix, gantt, bullet, diverging, funnel,
boxplot) have **no draw counterpart** — characters are their only road out,
which is exactly why the character backend exists.

## Which one: three steps

1. **Who is this data for** — a person, an agent, or both.
2. **What can this medium render** — SVG? plain text? a terminal and nothing else?
3. **Where SVG renders, use draw; where it does not, use textchart.**

## Related, in case you need them

These are separate projects — each answers a different need.

**The same document as SVG** — [x-cmd/draw](https://github.com/x-cmd/draw). The other half of the spec: the chart types draw knows, every parameter, and a skill with the full list. Read it when you want the drawing rather than the drawing-in-a-terminal.

**A chart right now, with nothing installed** — [x-cmd.com/draw](https://x-cmd.com/draw). Hand it a document, get a chart back: one URL, no install, no local render, and the result can be linked, embedded or explored with the numbers changed.

**A structure diagram GitHub will render for you** — [mermaid-cookbook.github.io](https://mermaid-cookbook.github.io). 37 diagram types and 72 runnable examples, a page for "which diagram should I draw", and a list of the gotchas people measured rather than copied. Worth a look when the shape is a state machine, a sequence or a class diagram — the ones a character chart cannot carry.

**A link that carries the data itself** — [datalink.ac](https://datalink.ac). The data lives in the URL: a reader opens it and sees the picture, an agent reads the same link and gets the numbers. Useful when the link has to travel farther than the page it came from.

textchart covers the case none of them do: a place with no renderer at all.

## The one line to remember

A character chart is not a cheap substitute for SVG. It is the answer for a
**different medium**. Look at the medium first, then pick the renderer — get
that order wrong and neither one comes out right.
