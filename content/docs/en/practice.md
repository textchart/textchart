---
title: "In practice: one statistics table, three places"
desc: "A real project's code statistics: the counting script emits a spec, and the terminal, the release notes and the table each take what they need."
group: guide
order: 2
---

# In practice: one statistics table, three places

The example is real statistics from a Go project (`gonet`): how many lines of development, test and build code. **That repository is private**, so the numbers are here and the link is not — which is a reminder of its own: before you quote real numbers, work out whether a reader can check them.

## First: fix the counting rules, not the chart

The rules come first, or two runs cannot be compared:

| category | what it covers | numbers |
|---|---|---|
| development | `internal/**/*.go`, `cmd/**/*.go`, excluding `_test.go` | 55 files / 10,192 lines |
| test | `**/*_test.go`, `test/` (the e2e scripts) | 62 files / 12,841 lines |
| build | `dist/`, `go.mod`, `go.sum`, `.gitignore` | 7 files / 697 lines |

Three rules that have to be written down:

- Count only **files git tracks** (`git ls-files`) — not the `dist/out/` artifacts, not `node_modules/`.
- **Physical lines**, not lines-after-stripping-comments — it has to match `wc -l`.
- `vendor/` gets **its own row**, out of the main table: it holds 2.1 million lines, 89 times everything else put together, and putting it in the same table flattens the three categories into one line.

If the rules drift, comparability across versions does not exist.

## Second: emit a spec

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

That document is **the only fact**. Every place after this is a rendering of it, not a second computation.

## Third: three places, each taking what it needs

**The terminal** (the release script prints it on the spot) — the character backend:

{{demo:gonet-code-stats}}

Data: {{datalink:gonet-code-stats}}

**The release notes** (GitHub renders it) — the same document as SVG:

{{draw:gonet-code-stats}}

**The table** (the one in the README) — the exact values are always there:

| category | files | lines | share |
|---|---|---|---|
| development | 55 | 10,192 | 42.9% |
| test | 62 | 12,841 | 54.1% |
| build | 7 | 697 | 2.9% |
| total (this repo) | 124 | 23,730 | 100% |

The numbers agree in all three places because they read the same document. **Disagreement is the dangerous part**: a bar saying 43% next to a table saying 10,192 lines, with no way to tell which to believe.

## Fourth: draw the composition too

"What is the whole made of" comes up more often than "rank them" — one stacked bar is enough:

{{demo:gonet-share}}

Data: {{datalink:gonet-share}}

## A by-product: trends

Keep a snapshot per release (`docs/stats/v0.6.0.md`), and after a few releases there is a series. The same script can then emit a sparkline spec:

{{demo:build-times}}

(The numbers above illustrate the shape. A real trend waits for the snapshots to pile up.)

## What this section is really about

**Do not let every place draw its own chart.**

When every place draws its own, the terminal draws one, the release notes draw one, the README draws one, and the three slowly drift apart: the numbers stop matching and nobody can say which one is real. The price of a shared spec is one backend; every extra place is then one more output of it.
