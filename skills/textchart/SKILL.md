---
name: textchart
description: "Draw charts in plain text where no renderer exists — terminals, logs, git diffs, plain-text mail, CI output. One JSON document (textchart/v1) renders as characters, as emoji in a table cell, or as SVG through x-cmd/draw; the exact values always travel with the picture. Load when the task is to put a chart, a bar, a trend, a heatmap or a structure diagram into text output."
metadata:
  related: "x-cmd/draw, code-structure-matrix"
---

# textchart — charts that survive in plain text

**No renderer, no chart.** A terminal, a log file, a git diff, a plain-text mail
and CI output cannot show SVG. Characters can: they need nothing loaded, they
are just text.

One document — `textchart/v1` — renders as characters, as emoji, or as SVG. The
picture is never the data: the exact value travels with it.

## Decide before you draw

**Three steps**: ① who reads it ② what the medium can render (SVG, plain text, a
terminal only) ③ pick the exit — where SVG renders, use draw; where it cannot,
use characters.

Characters are **lossy**: nobody can get a number back out of a row of squares, so
the number goes next to the picture. Three cases where characters are the wrong
answer: dozens of rows (a table), a scale the reader will interrogate (SVG),
anything interactive (SVG).

## Four ways to draw, and the three costs of emoji

| mode | where it goes | how |
|---|---|---|
| characters | terminal, log, diff, mail, CI | `textchart apply spec.json` (`--mode block`) |
| emoji | table cells; release notes, issues | `textchart apply spec.json --mode emoji --cell` |
| SVG | README, blog, anywhere GitHub renders | `https://x-cmd.com/draw?type=<type>&d=<payload>` |
| structure | anywhere, no numbers | box-drawing characters — see [diagrams](references/diagrams.md) |

The same data reads all of them; what changes is the medium, not the numbers.

Emoji costs: a glyph is **two cells wide** (and not consistently), so it belongs in
a table cell where the table does the aligning; the shape goes **last** (label,
number, shape) or the columns after it lean; colour becomes the only encoding, so
it needs a legend.

**Data chart vs structure chart**: a data chart asks "how much" (needs a scale and
exact values → textchart); a structure chart asks "who connects to whom" (needs
only shape and hierarchy → box-drawing characters, no scale). Never mix the two in
one picture. See [diagrams](references/diagrams.md).

## You do not need the CLI to draw

**You can draw the chart yourself** — you have the rules, and the output is text.
Read the form you need, pick the shape that fits the data, print the characters.
The CLI is for the other case: the same chart every time, or numbers that come
from a pipeline.

## The commands

```console
$ textchart apply   spec.json    # the shape named in the document
$ textchart bar      --item dev=10192 --item test=12841   # flags, no file
$ textchart heatmap  --row "12-17=0,1,2" --row "18-24=3,2,1"
$ textchart validate spec.json
$ textchart kinds
```

Two paths: `apply` reads a document (`--type` draws another shape from it); a
form subcommand takes the data as flags, which is what a script wants. Every
form has its own data flags — `--item`, `--row`, `--series`, `--point`, `--task`.

Flags: `--mode block|emoji`, `--width N`, `--height N`, `--title TEXT`, `--max N`,
`--cell` (the bar glyphs only, for a table cell), `--mini` (the shape only),
`--with-source` (the chart plus the document), `--no-legend`.

Install: `cargo install textchart` — one binary, no runtime dependencies.

## The rules a backend keeps

1. **The numbers stay.** A bar has no scale, so the exact value travels with it.
2. **The data is one click away.** `--with-source` appends the document; the
   draw URL is a plain transformation of it.
3. **Colour is never the only encoding.** Every glyph set carries a legend.
4. **Discrete data is not connected.** A scatter plot is dots.
5. **A share too small to see is still a share.** A non-zero value gets a cell.
6. **Wide characters count twice.** Measure display width, not character count.
7. **Counting rules are fixed** — physical or logical lines, vendor in or out.
8. **One chart answers one question.** Two units, two charts.
9. **Draw the same fact once.** A table with a bar and a chart of the same
   thing read as two different facts.
10. **An entry without a fixed date is not drawn** — it would be made up.

## Where to go next

- [examples](references/examples.md) — worked cases: the data, the exact output
- [forms](references/forms.md) — the fourteen forms, picked by the shape of the data
- [spec](references/spec.md) — the `textchart/v1` document, field by field
- [diagrams](references/diagrams.md) — ASCII structure diagrams: trees, matrices, boxes
- [practice](references/practice.md) — where the chart goes: terminal, CI, release notes, issue, README

The rules written for people: <https://textchart.github.io> · the repository:
<https://github.com/textchart/textchart>
