# textchart — the character backend

Reads a spec document, writes characters. See [`../spec/README.md`](../spec/README.md)
for the spec, and [the site](https://textchart.github.io) for the same rules
written for people.

```console
$ cargo install textchart
$ textchart bar ../demos/gonet-code-stats.json
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

| option | what it does |
|---|---|
| `--mode block\|emoji` | block glyphs (safe in a code block) or emoji (for a table cell) |

The layout follows git, docker and go: the subcommand first, then the flags,
then the file to draw — `textchart bar --mode emoji spec.json`.
| `--width N` | the width of the drawn area, in cells |
| `--cell` | print the bar glyphs only — the label and the numbers get their own table columns |
| `--mini` | print the shape only: no value columns, no legend |
| `--no-legend` | leave the legend out |
| `--with-source` | append the source document, so the data is never lost |

`validate` checks a spec without drawing it; `kinds` lists the shapes it draws.

## What it refuses

- a type it cannot draw, by name;
- a spec version it does not speak;
- a heatmap with more levels than the glyph set has shades — two levels
  sharing a glyph is a lie;
- a task without a fixed date in a gantt — that entry is skipped, not drawn.

## Tests

```console
$ cargo test
```
