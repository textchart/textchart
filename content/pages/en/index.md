---
title: "textchart — data keeps its shape in plain text"
desc: "A chart does not have to be a picture: SVG where there is a renderer, characters in terminals, logs, diffs and mail, where nothing needs to load."
---

# A chart does not have to be a picture

**The same data can be drawn four ways. The numbers are only written once.**

Where there is a renderer and a network, use SVG. A terminal, a log, a git diff, a plain-text mail has no renderer — there you draw with characters, and it holds up with nothing loaded.

## One dataset, four backends

Below is the test duration of the `tun` suite over eight consecutive builds (sample data).

**textchart — characters**

{{demo:build-duration}}

**asciichart — a line**

{{asciichart:build-duration}}

**mermaid — source**

```mermaid
xychart-beta
    title "tun suite duration (minutes)"
    x-axis ["1", "2", "3", "4", "5", "6", "7", "8"]
    y-axis "minutes" 0 --> 9
    line [4.8, 5.3, 6.1, 7.2, 8.4, 7.8, 7.1, 6.6]
```

**draw — SVG**

{{draw:build-duration}}

All four read the same numbers: a high of 8.4, a low of 4.8, 6.6 at the end. The characters give the shape, asciichart gives the line, mermaid gives source you can review in a pull request, draw gives a chart you can re-parameterise.

**The data itself** — the one document every backend reads

{{spec:build-duration}}

## One rule runs through all of it

**A bar with no numbers next to it is useless to an agent.**

Characters are a lossy encoding: `🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜` does not decode back into 32%. So every drawing here carries its exact values, or a link that gets you the data. People read the shape, agents read the numbers, and neither has to guess.

## The docs
