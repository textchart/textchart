---
title: "textchart — data keeps its shape in plain text"
desc: "A chart does not have to be a picture: SVG where there is a renderer, characters in terminals, logs, diffs and mail, where nothing needs to load."
---

# A chart does not have to be a picture

**The same data can be drawn four ways. The numbers are only written once.**

Where there is a renderer and a network, use SVG. A terminal, a log, a git diff, a plain-text mail has no renderer — there you draw with characters, and it holds up with nothing loaded.

## You can use it today

```bash
git clone https://github.com/textchart/textchart.github.io
cd textchart.github.io/backend
cargo build --release
./target/release/textchart render ../demos/gonet-code-stats.json
```

```text
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

The input is a JSON document (a **spec**), the output is characters. `--mode emoji --cell` for a table cell, `--with-source` to carry the data along with the picture.

> Not published to crates.io or npm yet (the names are taken), so run it from the source for now.

## One dataset, four backends

Below is the test duration of the `tun` suite over eight consecutive builds (sample data).

**textchart — characters**

{{demo:build-duration}}

**asciichart — a line**

{{asciichart:build-duration}}

**mermaid — source**

{{mermaid:build-duration}}

**draw — SVG**

{{draw:build-duration}}

All four read the same numbers: a high of 8.4, a low of 4.8, 6.6 at the end. The characters give the shape, asciichart gives the line, mermaid gives source you can review in a pull request, draw gives a chart you can re-parameterise.

**The data itself** — the one document every backend reads · {{datalink:build-duration}}

## One rule runs through all of it

**A bar with no numbers next to it is useless to an agent.**

Characters are a lossy encoding: `🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜` does not decode back into 32%. So every drawing here carries its exact values, or a link that gets you the data. People read the shape, agents read the numbers, and neither has to guess.

## The docs
