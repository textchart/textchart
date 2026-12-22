---
title: "Drawing structure in ASCII: architecture on GitHub, with no renderer"
desc: "Third: architecture diagrams, trees and matrices in box-drawing characters — a character reference, how to draw each kind of structure, how to put it on GitHub, and how it splits work with mermaid."
group: how
order: 3
---

<!--
Third article: ASCII structure diagrams (architecture / trees / matrices).
First is characters for data (textchart), second is emoji (emojichart).
-->

A data chart answers "how much". A structure chart answers "**who connects to whom**". The two should not share a character set.

A data chart needs a scale and exact values, which is why it cannot live in a code block. A structure chart needs no scale — only **shape and hierarchy** — so it can sit straight in a GitHub markdown file, with no renderer at all.

Our own READMEs, issue bodies and release notes are full of them.

## A character reference

| for | characters | notes |
|---|---|---|
| boxes | `┌ ─ ┐ │ └ ┘` | light; `━ ┃ ┏ ┓ ┗ ┛` heavy; `╭ ╮ ╰ ╯` rounded |
| splits | `├ ┤ ┬ ┴ ┼` | dividers inside a box or a table |
| trees | `├─ └─ │` | directory trees, call chains |
| arrows | `→ ← ↔ ─▶ ▸ ▶` | dependency direction; `⇢` for a dashed one |
| blocks | `█ ▓ ▒ ░ ▌ ▐` | area — that is a data chart's business |
| states | `✓ ✗ ▲ ● ○ ·` | the usual set inside matrix cells |

**Width**: every box-drawing character is **one cell wide** (like a Latin letter), so it lines up. Chinese characters are **two cells wide** — a box holding Chinese needs its width counted.

## Three kinds of structure, three ways to draw them

### One, a tree: hierarchy

Directory trees, call chains, "who contains whom". The easiest to get right, because a hierarchy already is a tree's shape:

```text
ai/
├── AGENTS.md            # AI 协作纲领
├── README.md            # 人类视角的架构说明
├── story/               # 事件与工作事实
│   ├── INDEX.md
│   └── 2026/ 12/ 22/    # 年 / 月 / 日 / HH-MM-SS-slug
├── wiki/                # 抽象出的知识
└── skills/              # 技能库
    ├── index.tsv        # 技能登记表
    └── textchart/       # 文本里的可视化
```

**How**: indent two spaces per level, `└─` for the last entry and `├─` for the rest; put the comment after two spaces.

**The trap**: indent with spaces, not tabs (a tab's width depends on the editor); **past four levels a tree stops being readable** — switch to a table.

### Two, a matrix: who touches what

For "what does this project do, and what does each action actually touch". This is the real structure of **spinip** (8 verbs × 9 modules, computed from the verb branches):

```text
动词     cache cidr  prober doh   sites atomic sudo  flush service
───────────────────────────────────────────────────────────────────
info     ●     ○
check    ·     ○     ●      ○
test     ·     ·     ●      ○     ●
apply    ·     ·     ·      ·           ●      ○     ○
host     ·                              ●
clean    ·                              ●            ○
site                              ●
service                                                    ●
```

`●` main, `○` key, `·` shared. **A symbol in the cell beats a tick and a cross** — "it touches it" is not a conclusion; "what it does when it touches it" is.

**What this matrix proves**:

- **`info` cannot reach `doh` / `prober` / `atomic`** — "a bare command probes nothing and never asks for sudo" is not a matter of discipline, it is **structurally out of reach**.
- **`check` and `apply` share a branch**: `check` returns on the `untouched` path; only `apply` calls `atomic.writeHosts` (→ `sudo.run`) and flushes the resolver cache.
- **`atomic` is only on the write path**: `host` and `clean` read and clean, they do not write.

**The words in the table, the shape in the diagram** — what each cell actually does goes in a table:

| verb | main module | key coupling | shared reach |
|---|---|---|---|
| `info` | `cache.zig` reads the cache | `cidr.zig` expands preset names | — |
| `check` | `prober.zig` probes and ranks | `cidr.zig` preset table, `doh.zig` dns baseline | `cache.zig` |
| `apply` | `atomic.zig` writes hosts | `sudo.zig` elevates, once, `flush.zig` flushes the resolver cache | `prober.zig`, `doh.zig`, `cidr.zig`, `cache.zig` |

**A matrix is where ASCII is strongest**: it is a table, so it lines up by itself and it diffs by itself. **The words belong in the table, the shape in the diagram** — what each cell actually does goes in a table; the matrix keeps the shape.

**The trap**: keep the column names short; rows are verbs, columns are modules — the other way round the reader cannot follow.

The method and more examples: [code-structure-matrix](https://github.com/edwinjhlee/ai/blob/main/skills/code-structure-matrix/SKILL.md).

### Three, boxes: subsystems and dependencies

```
┌─────────┐        ┌─────────┐        ┌─────────┐
│ client  │───────▶│ worker  │───────▶│ origin  │
└─────────┘        └─────────┘        └─────────┘
      ▲                  │
      └──────────────────┘
        SVG 回传
```

**How**:

- each box is as wide as its **longest word** — count Chinese as two;
- leave **at least two cells** between boxes so the arrow fits;
- write the relationship **above or below** the arrow, never inside it;
- give a return path its own line; do not let two arrows share one.

**The trap**: **box-drawing characters can be missing from older fonts** (tofu boxes). A monospace font (SF Mono, Menlo, Consolas) avoids it.

## Putting it on GitHub

````markdown
```text
┌─────────┐        ┌─────────┐
│ client  │───────▶│ worker  │
└─────────┘        └─────────┘
```
````

- Use ` ```text `, not ` ``` ` — the latter may apply syntax highlighting and paint the box lines in colours.
- **A GitHub code block is about 100 columns wide**; past that it scrolls sideways, and a phone is narrower still. **Keep the diagram under 80 columns** and everyone can read it.
- **No emoji** in trees, matrices or boxes — an emoji is two cells wide and it pushes the box lines out of line. Emoji only where there is no frame.

## How it splits work with mermaid

| | ASCII | mermaid |
|---|---|---|
| on GitHub | you see it directly | GitHub renders it (nowhere else does) |
| needs a renderer | no | yes |
| editable | any time — it is text | edit the source |
| interactive | no | possible (not on GitHub) |
| good for | hierarchy, matrices, simple dependencies | state machines, sequences, complex topology |

**In one line**: simple structure in ASCII (it shows up everywhere), complex structure in mermaid (prettier on GitHub). **Do not switch ASCII to mermaid to look more professional** — you lose the copy anywhere else.

## When not to use ASCII

- **More than a dozen nodes** — the canvas cannot hold it and the reader cannot finish it. Reduce: split by subsystem (see [code-structure-matrix](https://github.com/edwinjhlee/ai/blob/main/skills/code-structure-matrix/SKILL.md)).
- **When you need meaning beyond direction** (sequence, state transitions, lifecycle) — use mermaid or SVG.
- **When the diagram carries numbers** — that is [textchart](/docs/textchart/), not this.

## The tool (not built yet)

draw's structure spec (`n=` nodes, `e=` edges, `b=` boundaries) draws architecture, sequence, class and ER diagrams — but it draws SVG.

**Rendering those structure specs into characters is not built yet.** When it is, this article can work like the first one: every example generated by the backend, with CI comparing the snapshots.

## The one line to remember

**Simple structure in characters, complex structure in mermaid.** The value of an ASCII diagram is not that it looks good — it is that it shows up everywhere: a README, an issue, a commit message, a terminal.
