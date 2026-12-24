---
name: practice
description: "Where a chart goes: the terminal, CI output, release notes, an issue, a README. One data document rendered four ways, the counting rules that come before the chart, and what each medium can render. Load when placing a chart into an artifact people read, or when a chart and a table end up saying the same thing twice."
metadata:
  related: "textchart"
---

# Where the chart goes

One set of statistics lands in four places when you ship: **the terminal** (the
release script prints it on the spot), **CI output**, the **release notes**, and
the **README**. Those places can render different things, so the chart is placed
differently in each. **The numbers never disagree, because all four read the
same data document.**

## First: fix the counting rules, not the chart

The rules come first, or two runs cannot be compared:

| category | what it covers | numbers |
|---|---|---|
| development | `internal/**/*.go`, `cmd/**/*.go`, excluding `_test.go` | 55 files / 10,192 lines |
| test | `**/*_test.go`, `test/` (the e2e scripts) | 62 files / 12,841 lines |
| build | `dist/` (release script, worker, config), `go.mod`, `go.sum` | 7 files / 697 lines |

Three rules that have to be written down:

- Count only **files git tracks** (`git ls-files`) — not build artifacts, not
  `node_modules/`.
- **Physical lines**, not lines-after-stripping-comments — it has to match `wc -l`.
- `vendor/` gets **its own row**, out of the main table: it holds 2.1 million
  lines, 89 times everything else put together, and putting it in the same table
  flattens the three categories into one line.

If the rules drift, comparability across versions does not exist. A chart whose
rules drift is worse than no chart: it makes people believe they are comparing
something.

## There is only one document

The counting script does not draw anything. It emits a document:

```json
{
  "spec": "textchart/v1",
  "type": "bar",
  "title": "gonet code statistics — v0.6.0",
  "data": [
    { "label": "development", "value": 10192 },
    { "label": "test", "value": 12841 },
    { "label": "build", "value": 697 }
  ]
}
```

Every place after this is a rendering of it, not a second computation.
**Disagreement is the dangerous part**: a bar saying 43% next to a table saying
10,192 lines, with no way to tell which to believe.

## The four places

| where | what it can render | what to put | why |
|---|---|---|---|
| terminal / CI output | nothing at all | **characters** (`--mode block`) | no renderer; the numbers must follow |
| release notes | SVG + tables | **emoji in a table**, or SVG | GitHub renders the table, so the emoji need not align itself |
| an issue | SVG + tables | **emoji in a table**, details folded | readers came for the conclusion |
| a README | SVG + tables | **table + character bar** | long-lived; no external images; characters never break |

**Terminal and CI** — use `--mode block` (the default); block glyphs are
monospaced and line up in a code block. **Not emoji**: a glyph is two cells
wide, so in a narrow terminal the bar bursts. The value always follows — logs
get grepped and parsed downstream, and **a log without numbers is not a log**.

**Release notes** — the safe move is an emoji bar inside a table: the table
aligns, so the emoji does not have to; the numbers sit in the columns next to
it, so a reader who wants an exact value has somewhere to get it. If you want
interaction and a scale, use SVG (draw) instead.

**An issue** — two rules of its own: an issue talks about "this version", so
put this release's numbers in it, not the running totals; and fold the long
parts away (`<details>`), so the conclusion comes first. The table is always
there; the chart is the extra.

**A README** — a README is a **long-lived document**, and that changes the
rules: do not lean on an external image host, the link breaks. Commit the SVG
or have CI generate it; if that is too much, use characters. The hidden benefit
of characters in a README: **they never break**.

## Two traps that follow from the placement

- **Draw the same fact once.** If a table already carries a bar, do not put a
  chart of the same thing on the same page — the reader reads it as two
  different facts and starts looking for the discrepancy.
- **A hosted URL is public.** Putting data in a URL puts it on the internet.
  Sensitive data gets rendered locally, never linked.

## See also

- [forms](../forms/SKILL.md) — the fourteen forms
- [the textchart skill](../SKILL.md) — the rules
