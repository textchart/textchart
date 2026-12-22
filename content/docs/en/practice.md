---
title: "release notes, issues, READMEs: where the chart goes"
desc: "Real code statistics from a Go project, placed in four places — the terminal, CI output, release notes, an issue and a README — with characters, emoji or SVG in each."
group: practice
order: 5
---

<!--
读者画像：初级=刚发完一版，想在 release notes 或 README 里放张图；高级=要给内部平台定"图往哪放"的规矩。
价值：同一份数据，四个地方四种放法，不用每次重新想。
-->

One set of statistics lands in four places when you ship: **the terminal** (the release script prints it on the spot), **CI output**, **the release notes**, and the **README**.

Those four places can render different things, so the chart is placed differently in each. **The numbers never disagree, because all four read the same data document.**

The example is real statistics from a Go project (`gonet`): how many lines of development, test and build code. **That repository is private**, so the numbers are here and the link is not — which is a reminder of its own: before you quote real numbers, work out whether a reader can check them.

## First: fix the counting rules, not the chart

The rules come first, or two runs cannot be compared:

| category | what it covers | numbers |
|---|---|---|
| development | `internal/**/*.go`, `cmd/**/*.go`, excluding `_test.go` | 55 files / 10,192 lines |
| test | `**/*_test.go`, `test/` (the e2e scripts) | 62 files / 12,841 lines |
| build | `dist/` (release script, Cloudflare Worker, wrangler config), `go.mod`, `go.sum`, `.gitignore` | 7 files / 697 lines |

Three rules that have to be written down:

- Count only **files git tracks** (`git ls-files`) — not the `dist/out/` artifacts, not `node_modules/`.
- **Physical lines**, not lines-after-stripping-comments — it has to match `wc -l`.
- `vendor/` gets **its own row**, out of the main table: it holds 2.1 million lines, 89 times everything else put together, and putting it in the same table flattens the three categories into one line.

If the rules drift, comparability across versions does not exist.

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

Every place after this is a rendering of it, not a second computation. **Disagreement is the dangerous part**: a bar saying 43% next to a table saying 10,192 lines, with no way to tell which to believe.

---

## Case one: the terminal and CI output

**No renderer, so characters only.** This is the character version's one home.

```text
$ textchart render demos/gonet-code-stats.json
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

**Rules**:

- Use `--mode block` (the default) — block glyphs are monospaced and line up in a code block.
- **Not emoji**: a glyph is two cells wide, and its width is not even consistent; in a narrow terminal the bar bursts.
- The value always follows — logs get grepped, truncated and parsed downstream, **a log without numbers is not a log**.

---

## Case two: release notes

**GitHub renders SVG**, so a chart or a table both work here.

**The safe move is an emoji bar inside a table**:

| category | files | lines | share | |
|---|---|---|---|---|
| development | 55 | 10,192 | 42.9% | 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦 |
| test | 62 | 12,841 | 54.1% | 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦 |
| build | 7 | 697 | 2.9% | 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜ |

Aligning is the table's job, so the emoji does not have to worry about its width; **the numbers sit in the columns next to it**, so a reader who wants an exact value has somewhere to get it.

**If you want interaction and a scale**, use SVG ([draw](https://x-cmd.com/draw)):

{{fig:draw:gonet-code-stats}}

Either is fine — **but do not put two charts of the same fact on one page**; the reader reads it as two different facts.

---

## Case three: an issue

Also rendered by GitHub, but issues have two rules of their own:

1. **An issue talks about "this version"** — put this release's numbers in it, not the running totals.
2. **Fold the long parts away**: a table goes inside `<details>`, so the conclusion comes first and the detail follows.

A typical issue body:

```markdown
This release brings the test suite to 12,841 lines (54.1%) — 1.26× the development code.

| category | files | lines | share | |
|---|---|---|---|---|
| development | 55 | 10,192 | 42.9% | 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦 |
| test | 62 | 12,841 | 54.1% | 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦 |
| build | 7 | 697 | 2.9% | 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜ |

<details><summary>The rules</summary>

Only files git tracks; physical lines; vendor/ in its own row.
</details>
```

**The table is always there; the chart is the extra** — most readers of an issue came for the conclusion, and the chart is for whoever is scanning.

---

## Case four: a README

A README is a **long-lived document**, and that changes the rules:

- **Do not lean on an external image host** — the link breaks. Either commit the SVG (`docs/`) or have CI generate and commit it; if that is too much, use characters.
- **The hidden benefit of characters in a README: they never break.** No external dependency means no "the image is gone".

So the most robust README combination is **a table plus a character bar** (or just the table):

| category | files | lines | share | |
|---|---|---|---|---|
| development | 55 | 10,192 | 42.9% | `██████████░░░░░░░░░░` |
| test | 62 | 12,841 | 54.1% | `████████████████████` |
| build | 7 | 697 | 2.9% | `█░░░░░░░░░░░░░░░░░░░` |

Those three rows are the **character version** (aligned in a code block); the table above them is the **emoji version**. Same data, two placements: characters in a README (nothing to depend on), emoji in a GitHub table (the table does the aligning).

---

## The four places side by side

| where | what it can render | what to put | why |
|---|---|---|---|
| terminal / CI output | nothing at all | **characters** (`--mode block`) | no renderer; the numbers must follow |
| release notes | SVG + tables | **emoji in a table**, or SVG | GitHub renders the table, so the emoji need not align itself |
| an issue | SVG + tables | **emoji in a table**, details folded | readers came for the conclusion |
| a README | SVG + tables | **table + character bar** | long-lived; no external images; characters never break |

## The one line to remember

**All four read the same data document**, so the numbers never disagree. What goes in each depends on what that place can render: where SVG renders, use a table or SVG; where it cannot, use characters. And never draw the same fact twice.
