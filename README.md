# textchart

**Data visualization that survives in plain text.** Terminals, logs, git diffs,
plain-text mail and CI output have no renderer — SVG never arrives there.
Characters do: they need nothing loaded, they are just text.

- https://textchart.github.io — the site
- [`spec/`](https://github.com/textchart/textchart/blob/main/spec/) — the spec: `textchart/v1`, one JSON document, several backends
- [`backend/`](https://github.com/textchart/textchart/blob/main/backend/) — the character backend (Rust): a spec in, characters out
- [`demos/`](https://github.com/textchart/textchart/blob/main/demos/) — example documents, and the rendered output
- [`skills/`](https://github.com/textchart/textchart/tree/main/skills) — the skill for agents, named after the project; mirrored at [textchart.github.io/skills](https://textchart.github.io/skills/)

## You do not need the CLI

**Most of the time an agent can draw the chart itself.** It reads the rules —
this README, or the [skill](https://textchart.github.io/skills/textchart/) —
picks the form that fits the data, and prints the characters. That is the point
of the project: the output is text, so an agent can produce it without
anything installed.

The CLI is for the other half of the job:

- **the same chart every time** — the output does not drift with the model;
- **the numbers come from a pipeline** — a CI job, a release script, a cron
  job: the data is not retyped into a prompt, it is piped in;
- **the document is the unit of work** — one JSON file that several backends
  read: characters here, SVG through [draw](https://x-cmd.com/draw).

## The prompt to copy

Hand this to the agent that has the numbers:

```text
Draw this data as a character chart. The rules are in
https://textchart.github.io/skills/textchart/ — read them first.

What matters:
- pick the form by the shape of the data: a ranking → bar, a whole → stacked,
  a series over time → sparkline or line, a relation → dot, a two-dimensional
  spread → heatmap, a count → pictogram, who supports what → matrix, a plan →
  gantt, a value against a target → bullet, a signed change → diverging,
  stages → funnel, a spread → boxplot, two measures → quadrant;
- the exact values travel next to the picture — a bar has no scale, so the
  number has to be there;
- colour is never the only encoding — every legend, every symbol;
- emoji only inside a table cell; in a code block use one-cell glyphs only
  (▁▂▃▄▅▆▇█  █░▒▓  │─├┤  ●  ·);
- CJK is two cells wide — measure display width, not character count;
- discrete data is not connected;
- one chart answers one question — two units, two charts.

Data: <the numbers>
```

## The ways it shows up

| where it goes | what it can render | what to put |
|---|---|---|
| terminal, log, git diff, CI output | nothing at all | **characters** — block glyphs, one cell each |
| a table cell: an issue, release notes, a PR | emoji | **emoji** — the shape alone, the numbers in their own columns |
| README, blog, anywhere GitHub renders | SVG + tables | **table + character bar**, or SVG through draw |
| any structure: who connects to whom | box-drawing characters | **characters** — no scale, no numbers |

The same data reads all of them; what changes is the medium, not the numbers.
The flags that switch: `--mode block|emoji`, `--cell` (the shape alone, for a
table cell), `--mini` (the shape alone, no numbers, no legend), `--with-source`
(the chart and the data it came from).

## Using the CLI anyway

```console
$ cargo install textchart
$ textchart bar --item dev=10192 --item test=12841      # flags, no file
$ textchart apply demos/gonet-code-stats.json             # a document
```

`apply` draws the document — its `type` says which shape. A form subcommand
takes the data as flags, which is what a script wants. Every form has its own
data flags:

| form | flags |
|---|---|
| `bar` `stacked` `diverging` `funnel` | `--item LABEL=VALUE` |
| `pictogram` | `--item LABEL=VALUE` `--unit N` |
| `bullet` | `--item LABEL=VALUE,TARGET` |
| `sparkline` `line` | `--series NAME=V1,V2,…` `--label NAME` |
| `dot` | `--point X,Y` |
| `heatmap` | `--row LABEL=V1,V2,…` `--levels N` |
| `matrix` | `--col NAME` `--row LABEL=STATE,STATE,…` |
| `gantt` | `--task LABEL=START,LEN` `--scale NAME` |
| `boxplot` | `--row LABEL=MIN,Q1,MED,Q3,MAX` |
| `quadrant` | `--item NAME=X,Y,VALUE` `--group NAME` |

## The repositories

| repository | what it is |
|---|---|
| `textchart/textchart` (this one) | the crate, the spec, the examples — this is what gets published |
| [textchart/textchart.github.io](https://github.com/textchart/textchart.github.io) | the site |

## Build

```bash
cargo build --release --manifest-path backend/Cargo.toml
npm install
npm run demo     # demos/*.json -> demos/out/*.txt, with the backend
npm run readme   # regenerate the capability section below
```

## Release

A tag cuts a release: `git tag v0.5.0 && git push --tags`. Two workflows watch
the tag, and both refuse to publish anything the tests or the version do not
agree with:

One workflow, `publish.yml`, does all of it:

- publishes the crate to [crates.io](https://crates.io/crates/textchart);
- builds the binaries for the four platforms and packs them as a NuGet tool
  package;
- cuts the GitHub release with the tarballs and the nupkg.

Both registries publish by trusted publishing (OIDC), so there is no token in
this repository.

## The backend

The crate lives in [`backend/`](https://github.com/textchart/textchart/blob/main/backend/). It is the whole tool: a spec in,
characters out, one binary, no runtime dependencies.

```console
$ cargo install textchart
$ textchart apply demos/gonet-code-stats.json
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

Every form has its own subcommand — `bar`, `stacked`, `sparkline`, `line`,
`dot`, `heatmap`, `pictogram`, `matrix`, `gantt`, `bullet`, `diverging`,
`funnel`, `boxplot`, `quadrant` — and `apply` draws the shape the document
asks for (`--type` draws another one).

`--mode emoji` swaps the block glyphs for emoji (for table cells), `--cell`
prints the bar alone, `--mini` prints the shape alone, `--with-source`
appends the source document, `validate` checks a spec without drawing it.

The line chart is the asciigraph algorithm, ported into `backend/src/line.rs`;
a test holds the output character-for-character against the original.

On crates.io: [`textchart`](https://crates.io/crates/textchart) — one binary, no
runtime dependencies.

<!-- BEGIN: capability -->

## Everything it can draw

```console
$ cargo install textchart
$ textchart apply demos/gonet-code-stats.json
$ textchart bar --item dev=10192 --item test=12841
```

Two paths: `apply` draws a document — its `type` says which shape. A form subcommand takes the data as flags, which is what a script wants: no file, no temporary directory. Every form has its own data flags; the table above lists them.

### The forms

#### `bar` —— Bar

The document wants: `data`

```console
$ textchart apply demos/repo-langs.json
```

<pre class="chart"><code>Go         █████████████░░░░░░░░░░░     18,420   55.7%
TypeScript ███████░░░░░░░░░░░░░░░░░      9,310   28.2%
Shell      ██░░░░░░░░░░░░░░░░░░░░░░      2,740    8.3%
Python     █░░░░░░░░░░░░░░░░░░░░░░░      1,610    4.9%
docs       █░░░░░░░░░░░░░░░░░░░░░░░        980      3%
</code></pre>
Emoji version:

<pre class="chart"><code>Go             18,420   55.7% 🟦🟦🟦🟦🟦🟦🟦⬜⬜⬜⬜⬜
TypeScript      9,310   28.2% 🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜
Shell           2,740    8.3% 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜
Python          1,610    4.9% 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜
docs              980      3% 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜
</code></pre>

#### `stacked` —— Stacked bar

The document wants: `data`

```console
$ textchart apply demos/repo-langs-share.json
```

<pre class="chart"><code>█████████████▓▓▓▓▓▓▓▒▒░▉
legend: █ Go 55.7% 18,420 · ▓ TypeScript 28.2% 9,310 · ▒ Shell 8.3% 2,740 · ░ Python 4.9% 1,610 · ▉ 文档 3% 980
</code></pre>
Emoji version:

<pre class="chart"><code>🟦🟦🟦🟦🟦🟦🟦🟩🟩🟩🟨🟧🟥
legend: 🟦 Go 55.7% 18,420 · 🟩 TypeScript 28.2% 9,310 · 🟨 Shell 8.3% 2,740 · 🟧 Python 4.9% 1,610 · 🟥 文档 3% 980
</code></pre>

#### `sparkline` —— Sparkline

The document wants: `series`

```console
$ textchart apply demos/test-duration.json
```

<pre class="chart"><code>join     ▁▃▂▅▃▆▄▇▆█          5  [4.1 – 5]
splitter ▂▁▃▂▅▃▇▅█▆        5.1  [4.1 – 5.4]
tun      ▁▂▄▆█▇▅▄▄▃        5.9  [4.8 – 8.4]
e2e      ▁▂▁▄▃▆▅▇▆█       10.8  [9.4 – 10.8]
</code></pre>
The emoji version is the same — this shape is carried by height or by box drawing, and emoji has no glyph for that.

#### `line` —— Line

The document wants: `series`

```console
$ textchart apply demos/tun-latency.json
```

<pre class="chart"><code> 8.34 ┤                  ╭─────────╮
 7.16 ┤             ╭────╯         ╰──────────
 5.98 ┤     ╭───────╯
 4.80 ┼─────╯
              tun 套件的测试耗时（分钟）
</code></pre>
The emoji version is the same — this shape is carried by height or by box drawing, and emoji has no glyph for that.

#### `dot` —— Dot plot

The document wants: `points`

```console
$ textchart apply demos/review-scatter.json
```

<pre class="chart"><code>     900│                       ●
        │                        
        │               ●        
        │                        
        │         ●        ●     
        │     ●     ●            
        │  ● ●  ●                
       8│●●●                     
        └────────────────────────
         12          620
</code></pre>
The emoji version is the same — this shape is carried by height or by box drawing, and emoji has no glyph for that.

#### `heatmap` —— Heatmap

The document wants: `rows`

```console
$ textchart apply demos/ci-duration.json
```

<pre class="chart"><code>周一 ·····░▒▓▓███▓▓██▓▒▒░░···
周二 ····░▒▓███▓▓███▓▒▒░░····
周三 ····░▓██▓▓▓████▓▒▒░░····
周四 ····░▒▓██▓▓▓██▓▓▒▒░░····
周五 ·····▒▓███▓▒▓██▓▒░░░····
legend: · 0 · ░ 1 · ▒ 2 · ▓ 3 · █ 4
</code></pre>
Emoji version:

<pre class="chart"><code>周一 ⬜⬜⬜⬜⬜🟦🟩🟨🟨🟧🟧🟧🟨🟨🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜
周二 ⬜⬜⬜⬜🟦🟩🟨🟧🟧🟧🟨🟨🟧🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜⬜
周三 ⬜⬜⬜⬜🟦🟨🟧🟧🟨🟨🟨🟧🟧🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜⬜
周四 ⬜⬜⬜⬜🟦🟩🟨🟧🟧🟨🟨🟨🟧🟧🟨🟨🟩🟩🟦🟦⬜⬜⬜⬜
周五 ⬜⬜⬜⬜⬜🟩🟨🟧🟧🟧🟨🟩🟨🟧🟧🟨🟩🟦🟦🟦⬜⬜⬜⬜
legend: ⬜ 0 · 🟦 1 · 🟩 2 · 🟨 3 · 🟧 4
</code></pre>

#### `pictogram` —— Pictogram

The document wants: `rows`

```console
$ textchart apply demos/weekly-commits.json
```

<pre class="chart"><code>周一 ███         34
周二 ████         41
周三 ███         28
周四 █████         47
周五 █████         52
周六 █          9
周日           4
legend: 1 █ = 10
</code></pre>
Emoji version:

<pre class="chart"><code>周一         34 🟩🟩🟩
周二         41 🟩🟩🟩🟩
周三         28 🟩🟩🟩
周四         47 🟩🟩🟩🟩🟩
周五         52 🟩🟩🟩🟩🟩
周六          9 🟩
周日          4 
legend: 1 🟩 = 10
</code></pre>

#### `matrix` —— State matrix

The document wants: `rows` + `cols` + `cells`

```console
$ textchart apply demos/support-matrix.json
```

<pre class="chart"><code>           linux  darwin windows
按行统计       ✓       ✓       ✓
表格嵌条       ✓       ✓       ✗
热力网格       ✓       ✓       ✗
文本甘特       ✓       ✓       ▲
legend: ✓ ok · ▲ warn · ✗ no
</code></pre>
Emoji version:

<pre class="chart"><code>           linux  darwin windows
按行统计      ✅      ✅      ✅
表格嵌条      ✅      ✅      ❌
热力网格      ✅      ✅      ❌
文本甘特      ✅      ✅      ⚠️
legend: ✅ ok · ⚠️ warn · ❌ no
</code></pre>

#### `gantt` —— Text gantt

The document wants: `tasks` + `scale`

```console
$ textchart apply demos/release-plan.json
```

<pre class="chart"><code>           W1  W2  W3  W4  W5  
设计       ███
后端           ███ ███
前端           ███ ███
文档                   ███
回归                       ███
skipped 1 entry without a fixed date
</code></pre>
Emoji version:

<pre class="chart"><code>           W1 W2 W3 W4 W5
设计       🟦 ⬜ ⬜ ⬜ ⬜
后端       ⬜ 🟦 🟦 ⬜ ⬜
前端       ⬜ 🟦 🟦 ⬜ ⬜
文档       ⬜ ⬜ ⬜ 🟦 ⬜
回归       ⬜ ⬜ ⬜ ⬜ 🟦
skipped 1 entry without a fixed date
</code></pre>

#### `bullet` —— Bullet graph

The document wants: `rows`

```console
$ textchart apply demos/coverage-budget.json
```

<pre class="chart"><code>internal/conn    █████████████████████▏█░       94  target 90  max 100
internal/session ███████████████████▏░░░░       78  target 85  max 100
internal/tun     ███████████████▏░░░░░░░░       61  target 80  max 100
cmd              ██████████▏░░░░░░░░░░░░░       42  target 70  max 100
</code></pre>
Emoji version:

<pre class="chart"><code>internal/conn          94  target 90  max 100 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦▏⬜
internal/session       78  target 85  max 100 🟦🟦🟦🟦🟦🟦🟦🟦🟦▏⬜⬜
internal/tun           61  target 80  max 100 🟦🟦🟦🟦🟦🟦🟦▏⬜⬜⬜⬜
cmd                    42  target 70  max 100 🟦🟦🟦🟦🟦▏⬜⬜⬜⬜⬜⬜
</code></pre>

#### `diverging` —— Diverging bar

The document wants: `data`

```console
$ textchart apply demos/pr-diff.json
```

<pre class="chart"><code>internal/session.go              │████████████      412
internal/tun.go                  │█████░░░░░░░      168
internal/conn.go                 │██░░░░░░░░░░       74
cmd/root.go                     ◀│                  -37
test/session_test.go         ◀███│                 -126
dist/stats.sh                    │█░░░░░░░░░░░       21
</code></pre>
Emoji version:

<pre class="chart"><code>internal/session.go       412 ⬜⬜⬜⬜⬜⬜│🟦🟦🟦🟦🟦🟦
internal/tun.go           168 ⬜⬜⬜⬜⬜⬜│🟦🟦⬜⬜⬜⬜
internal/conn.go           74 ⬜⬜⬜⬜⬜⬜│🟦⬜⬜⬜⬜⬜
cmd/root.go               -37 ⬜⬜⬜⬜⬜🟥│⬜⬜⬜⬜⬜⬜
test/session_test.go     -126 ⬜⬜⬜⬜🟥🟥│⬜⬜⬜⬜⬜⬜
dist/stats.sh              21 ⬜⬜⬜⬜⬜⬜│🟦⬜⬜⬜⬜⬜
</code></pre>

#### `funnel` —— Funnel

The document wants: `data`

```console
$ textchart apply demos/release-stages.json
```

<pre class="chart"><code>合并到 main ████████████████████████    100%
跑完全部 CI ███████████████████████   96.9%
打出产物    ███████████████████████   94.5%
签名并上传  ██████████████████████   92.2%
发布公告    ██████████████████     75%
</code></pre>
Emoji version:

<pre class="chart"><code>合并到 main    100% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
跑完全部 CI   96.9% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
打出产物      94.5% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
签名并上传    92.2% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
发布公告        75% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
</code></pre>

#### `boxplot` —— Box plot

The document wants: `rows`

```console
$ textchart apply demos/bench-latency.json
```

<pre class="chart"><code>/api/list   ├──██▮████─────────────┤  min 12  q1 34  med 58  q3 91  max 210
/api/fetch  ├██▮███────────────────┤  min 20  q1 61  med 120  q3 240  max 890
/api/search ├██▮████───────────────┤  min 48  q1 140  med 310  q3 720  max 2,400
/api/report ├█▮████────────────────┤  min 90  q1 280  med 620  q3 1,400  max 5,100
</code></pre>
The emoji version is the same — this shape is carried by height or by box drawing, and emoji has no glyph for that.

#### `quadrant` —— Quadrant

The document wants: `items`

```console
$ textchart apply demos/quadrant.json
```

<pre class="chart"><code>  热力网格 可达性矩阵 状态矩阵
                    文本甘特  
┌──────────────────────────────┐
│              │               │
│      █●      │     ░◆        │
│              │               │
│          ▒★  │   ▒■          │
│──────────────┼ ──────────────│
│              │               │
│        ▓◉    │       ░●      │
│            ░▲│               │
│              │               │
└──────────────────────────────┘
     象形图 发散条  点图
</code></pre>
Emoji version:

<pre class="chart"><code>     热力网格 可达性矩阵 状态矩阵 文本甘特   
┌─────────────────────────────────────────────┐
│                     │                       │
│         🟧●         │        🟦◆            │
│                     │                       │
│               🟩★   │     🟩■               │
│─────────────────────┼  ─────────────────────│
│                     │                       │
│            🟨◉      │           🟦●         │
│                  🟦▲│                       │
│                     │                       │
└─────────────────────────────────────────────┘
         象形图发散条          点图
</code></pre>

### The flags

| flag | what it does |
|---|---|
| `--mode block\|emoji` | block glyphs (safe in a code block) or emoji (for a table cell) |
| `--width N` | the width of the drawn area, in cells |
| `--height N` | the rows of a line chart, or of a quadrant grid |
| `--cell` | the bar glyphs only — for a table cell that has its own columns |
| `--mini` | the shape only: no value columns, no legend |
| `--with-source` | the chart and the document it came from |
| `--no-legend` | leave the legend out |
| `--title TEXT` | the caption |
| `--max N` | the upper bound of the value axis |

```console
$ textchart apply --mode emoji   demos/gonet-code-stats.json  # emoji glyphs
$ textchart apply --cell        demos/gonet-code-stats.json  # the bar alone
$ textchart apply --mini        demos/gonet-code-stats.json  # the shape alone
$ textchart apply --with-source demos/gonet-code-stats.json  # the chart and the data
$ textchart line --series "tun=4.1,4.6,5.0,4.2" --width 60 --height 10
$ textchart apply demos/gonet-code-stats.json             # the shape in the document
$ textchart validate demos/gonet-code-stats.json
$ textchart kinds
```

### What the output always does

1. **The numbers travel with the chart.** A bar has no scale, so the exact value goes with it; a sparkline shows a shape, so the last value and the range go with it.
2. **Colour is never the only encoding.** Every glyph set comes with a legend; the state shapes carry a symbol as well.
3. **Discrete data is not connected.** A scatter plot is dots; a line between them would be a claim the data does not make.
4. **A share too small to see is still a share.** A non-zero value always gets at least one cell.

### What it refuses

| it says | why |
|---|---|
| `unknown type "heatmap"` | it lists the types it can draw |
| `the document has no "type"` | name the shape — the document's `type`, or a form subcommand |
| `heatmap levels must be 1..=4` | two levels sharing a glyph is a lie |
| `quadrant needs "items"` | it names the field it needs |

A gantt task without a fixed date is not drawn at all — the output says how many it skipped.

### The spec

`textchart/v1` is one JSON document that several backends read: the characters here, SVG through [draw](https://x-cmd.com/draw) (`?d=`), mermaid source. The data half is a restricted profile of draw's payload; the extension half covers the shapes draw has no type for.

- Specification: [`spec/README.md`](https://github.com/textchart/textchart/blob/main/spec/README.md)
- Example documents: [`demos/`](https://github.com/textchart/textchart/tree/main/demos/)

<!-- END: capability -->

## What the CLI does not draw (yet)

**Structure diagrams** — architecture boxes, directory trees, reachability
matrices, state machines, sequence diagrams — are ASCII text written by hand
today. The backend has the data side (a spec, thirteen forms, one binary); the
structure side (`n=` / `e=` / `b=` turned into characters) is not built yet.

Everything the site shows as a **data** chart comes from this CLI.

## Related, in case you need them

These are separate projects, not part of textchart — each one answers a
different need, and none of them replaces a character chart.

**The same document as SVG** — [x-cmd/draw](https://github.com/x-cmd/draw).
The other half of the spec: the chart types draw knows, every parameter, and a
skill with the full list. Read it when you want the drawing, not the drawing
in a terminal.

**A chart right now, with nothing installed** — [x-cmd.com/draw](https://x-cmd.com/draw).
Hand it a document, get a chart back. One URL: no install, no local render, and
the result can be linked, embedded or explored with the numbers changed.

**A structure diagram GitHub will render for you** — [mermaid-cookbook.github.io](https://mermaid-cookbook.github.io).
37 diagram types and 72 runnable examples, a page for "which diagram should I
draw", and a list of the gotchas people measured rather than copied. Worth a
look when the shape is a state machine, a sequence or a class diagram — the
ones a character chart cannot carry.

**A link that carries the data itself** — [datalink.ac](https://datalink.ac).
The data lives in the URL: a reader opens it and sees the picture, an agent
reads the same link and gets the numbers. Useful when the link has to travel
farther than the page it came from.

textchart covers the case none of them do: a place with no renderer at all.

## License

MIT.
