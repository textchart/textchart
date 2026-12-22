---
title: "Do not hand-roll a line chart: asciigraph and asciichart go straight into markdown"
desc: "Third: the ready-made ASCII line chart libraries — Go's asciigraph (with a CLI) and npm's asciichart — how to use them, what they look like in markdown, and when to reach for them."
group: how
order: 3
---

<!--
Third article: asciigraph — ASCII line charts.
First is characters (textchart), second is emoji (emojichart).
-->

Want a line chart? **Do not hand-roll it.** We hand-wrote an ASCII line chart once: uglier than the library, and its numbers were off. There are ready-made libraries; two commands and you have a chart.

## Two libraries

| | library | good for |
|---|---|---|
| **Go** | [guptarohit/asciigraph](https://github.com/guptarohit/asciigraph) — has a CLI, zero dependencies | anywhere: one binary, pipe numbers in, get a chart |
| **npm** | [asciichart](https://www.npmjs.com/package/asciichart) — the original in JS; asciigraph is a port | when you are already in a Node project |

> **The trap**: the `asciichart` on crates.io is an **empty shell** — version 0.1.0 is a single `2 + 2 == 4` test. Do not install it for a Rust project.

## Go: one binary, the chart comes out of a pipe

```console
$ go install github.com/guptarohit/asciigraph/cmd/asciigraph@latest
```

The input is **one number per line** (not one line of numbers):

```console
$ printf '4.8\n5.3\n6.1\n7.2\n8.4\n7.8\n7.1\n6.6\n' \
    | asciigraph -c "tun suite duration (minutes)" -w 44 -h 8
```

```text
 8.36 ┤                       ╭──╮
 7.91 ┤                     ╭─╯  ╰───╮
 7.47 ┤                   ╭─╯        ╰───╮
 7.02 ┤                ╭──╯              ╰────╮
 6.58 ┤              ╭─╯                      ╰───
 6.13 ┤           ╭──╯
 5.69 ┤        ╭──╯
 5.24 ┤   ╭────╯
 4.80 ┼───╯
          tun suite duration (minutes)
```

The flags that matter: `-w` width in columns, `-h` height in rows, `-c` caption, `-o` how many columns to leave for the y-axis labels, `-p` precision of the y-axis labels, `-sc` one colour per series, `-g spectrum` colour the points by value.

## npm: a few lines

```js
import asciichart from 'asciichart';

console.log(asciichart.plot([4.8, 5.3, 6.1, 7.2, 8.4, 7.8, 7.1, 6.6]));
```

```text
       8.40 ┤   ╭─╮
       7.20 ┤  ╭╯ ╰─
       6.00 ┤ ╭╯
       4.80 ┼─╯
```

That is the library this site uses: `plot(series, {offset, height, width, format})`, with colours per series.

## In markdown it is just a code block

Pure ASCII, so **it lines up in any monospace font** — no renderer, no network:

````markdown
```text
       8.40 ┤   ╭─╮
       7.20 ┤  ╭╯ ╰─
       6.00 ┤ ╭╯
       4.80 ┼─╯
```
````

That is where it beats emoji: an emoji glyph is two cells wide and its width is not even consistent; an ASCII character is one cell, everywhere.

## When to use it

- **A series over time, and you want the shape** — the turning points, the slope, the cycle, the fall. A line is the only form that can carry a slope.
- **Enough points** — five or six at least; a "line" through two points is a slash with no information in it.
- **It has to go into markdown or a code block** — pure ASCII, no font quibbles.

## When not to

- **You need exact values** — the numbers on the y-axis are **coordinates**, not data points. Put the values on their own line.
- **The data is discrete** — do not connect a series that is not a continuous process (see the [rules](/docs/rules/)).
- **Very few points** — below three, a line of numbers or a sparkline is less work.
- **You need interaction or a scale** — use SVG.

## How it differs from textchart's sparkline

| | asciigraph | textchart's sparkline |
|---|---|---|
| shape | a chart of its own | **one column** of a table |
| use | one thing, on its own | one row per object, many compared at once |
| how many | one series | a dozen series side by side |

One column of sparklines is worth a stack of line charts — **but if there is a single series and it is the main thing, use asciigraph**: it has axes.

## The one line to remember

Use a library for lines, never your own code; pure ASCII drops into markdown as it is. When you are comparing many series side by side, go back to textchart's sparkline.
