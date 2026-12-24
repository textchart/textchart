---
name: diagrams
description: "ASCII structure diagrams — trees, reachability matrices, boxes and layered views, drawn in box-drawing characters. No scale and no numbers, only shape and hierarchy, so they drop straight into a README, an issue or a commit message. Load when the question is who connects to whom rather than how much."
metadata:
  related: "textchart, code-structure-matrix"
---

# ASCII structure diagrams

A data chart answers "how much". A structure chart answers "**who connects to
whom**". The two must not share a character set: a data chart needs a scale and
exact values, a structure chart needs only shape and hierarchy — so it can sit
in a plain markdown file, on GitHub, with no renderer at all.

| for | characters |
|---|---|
| boxes | `┌ ─ ┐ │ └ ┘` (light), `━ ┃ ┏ ┓ ┗ ┛` (heavy), `╭ ╮ ╰ ╯` (rounded) |
| splits | `├ ┤ ┬ ┴ ┼` |
| trees | `├─ └─ │` |
| arrows | `→ ← ↔ ─▶ ▸ ▶`, `⇢` dashed |
| states | `✓ ✗ ▲ ● ○ ·` |

Every box-drawing character is **one cell wide**, so it lines up. Chinese
characters are **two cells wide** — a box holding Chinese needs its width
counted.

## Three kinds of structure

### A tree: hierarchy

```text
ai/
├── AGENTS.md            # AI collaboration charter
├── README.md            # the architecture, for humans
├── story/               # events and working facts
│   ├── INDEX.md
│   └── 2026/ 12/ 22/    # year / month / day / HH-MM-SS-slug
└── skills/              # the skill library
    ├── index.tsv        # the skill register
    └── textchart/       # charts in plain text
```

**How**: indent two spaces per level, `└─` for the last entry and `├─` for the
rest; put the comment after two spaces.

**The traps**: indent with spaces, not tabs (a tab's width depends on the
editor); **past four levels a tree stops being readable** — switch to a table.

### A matrix: who touches what

For "what does this project do, and what does each action actually touch".

```text
verb      cache cidr  prober doh   sites atomic sudo  flush service
───────────────────────────────────────────────────────────────────
info      ●     ○
check     ·     ○     ●      ○
test      ·     ·     ●      ○     ●
apply     ·     ·     ·      ·           ●      ○     ○
host      ·                              ●
clean     ·                              ●            ○
```

`●` main, `○` key, `·` shared. **A symbol in the cell beats a tick and a
cross** — "it touches it" is not a conclusion; "what it does when it touches it"
is.

**The words go in the table, the shape stays in the diagram**: what each cell
actually does is a table row; the matrix keeps the shape.

**The trap**: keep the column names short, and put the **verbs in the rows and
the modules in the columns** — the other way round the reader cannot follow.

### Boxes: subsystems and dependencies

```text
┌─────────┐        ┌─────────┐        ┌─────────┐
│ client  │───────▶│ worker  │───────▶│ origin  │
└─────────┘        └─────────┘        └─────────┘
      ▲                  │
      └──────────────────┘
```

**How**: each box is as wide as its **longest word** (count Chinese as two);
leave **at least two cells** between boxes so the arrow fits; write the
relationship **above or below** the arrow, never inside it; give a return path
its own line.

**The trap**: box-drawing characters can be missing from older fonts (tofu
boxes). A monospace font (SF Mono, Menlo, Consolas) avoids it.

## Putting it on GitHub

- Use ` ```text `, not ` ``` ` — the latter may apply syntax highlighting and
  paint the box lines in colours.
- **Keep the diagram under 80 columns.** A GitHub code block is about 100 wide
  and scrolls sideways past that; a phone is narrower still.
- **No emoji** in trees, matrices or boxes — an emoji is two cells wide and it
  pushes the box lines out of line. Emoji only where there is no frame.

## How it splits work with mermaid

ASCII needs no renderer and shows up everywhere; mermaid is prettier on GitHub
and nowhere else. **Simple structure in ASCII, complex structure in mermaid** —
state machines, sequences, complex topology. Do not switch ASCII to mermaid to
look more professional: you lose the copy anywhere else.

## When not to use ASCII

- **More than a dozen nodes** — the canvas cannot hold it and the reader cannot
  finish it. Reduce: split it by subsystem.
- **When you need meaning beyond direction** (sequence, state transitions,
  lifecycle) — use mermaid or SVG.
- **When the diagram carries numbers** — that is a data chart, not this.

## See also

- [textchart](../SKILL.md) — the data charts, the other half of the family
- the method behind the matrix: <https://github.com/edwinjhlee/ai/blob/main/skills/code-structure-matrix/SKILL.md>
