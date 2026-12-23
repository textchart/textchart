# textchart.github.io

The textchart site, the spec, and the character backend.

- https://textchart.github.io — the site
- [`spec/`](spec/) — the spec: `textchart/v1`, one JSON document, several backends
- [`backend/`](backend/) — the character backend (Rust): a spec in, characters out
- [`demos/`](demos/) — example documents, and the rendered output the site serves

## The shape of it

```
content/docs/<lang>/<slug>.md   the pages          ──▶ docs/<slug>/index.html
content/pages/<lang>/index.md   the landing page   ──▶ index.html
src/layout.html, src/style.css  the chrome
src/site.json                   nav, groups, repo
scripts/build.mjs               the only producer of the pages
scripts/render-demos.mjs        renders every spec in demos/ with the backend
backend/                        the character backend (Rust)
```

A page does not contain a chart. It asks for one by name:

```markdown
{{fig:gonet-code-stats}}        the characters, from the backend
{{fig:emoji:gonet-code-stats}}  the same, in emoji
{{fig:draw:gonet-code-stats}}   the SVG of the same document
{{fig:spec:gonet-code-stats}}   the document itself
{{fig:line:tun-latency}}        the line chart
```

The build puts the backend's real output there, so a page cannot show a chart
the backend would not draw today. CI re-renders the demos and fails if the
committed snapshots drifted.

## Build

```bash
npm install
cargo build --release --manifest-path backend/Cargo.toml
npm run demo     # demos/*.json -> demos/out/*.txt
npm run readme   # regenerate the capability section below
npm run build    # -> the site, into the repository root
```

Set `TEXTCHART_OUT` to write the site somewhere else — CI builds into `out/`
and hands that to GitHub Pages.

## Deploy

`.github/workflows/pages.yml` builds and deploys on every push to `main`.
The repository root is the source of truth; the built site is an artifact, not
a commit.

## The backend

```console
$ cargo install textchart
$ textchart bar demos/gonet-code-stats.json
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

Every form has its own subcommand — `bar`, `stacked`, `sparkline`, `line`,
`dot`, `heatmap`, `pictogram`, `matrix`, `gantt`, `bullet`, `diverging`,
`funnel`, `boxplot` — and `render` draws the shape the document asks for.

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
$ textchart bar --mode emoji demos/gonet-code-stats.json
```

The layout is the one git, docker and go use: the subcommand first, then the flags, then the file to draw.

### The forms

#### `bar` —— Bar

The document wants: `data`

```console
$ textchart bar demos/repo-langs.json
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
$ textchart stacked demos/repo-langs-share.json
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
$ textchart sparkline demos/test-duration.json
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
$ textchart line demos/tun-latency.json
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
$ textchart dot demos/review-scatter.json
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
$ textchart heatmap demos/ci-duration.json
```

<pre class="chart"><code>周一 ·····░▒▓▓███▓▓██▓▒▒░░···
周二 ····░▒▓███▓▓███▓▒▒░░····
周三 ····░▓██▓▓▓████▓▒▒░░····
周四 ····░▒▓██▓▓▓██▓▓▒▒░░····
周五 ·····▒▓███▓▒▓██▓▒░░░····
legend: ░ 1 · ▒ 2 · ▓ 3 · █ 4
</code></pre>
Emoji version:

<pre class="chart"><code>周一 ⬜⬜⬜⬜⬜🟦🟩🟨🟨🟧🟧🟧🟨🟨🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜
周二 ⬜⬜⬜⬜🟦🟩🟨🟧🟧🟧🟨🟨🟧🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜⬜
周三 ⬜⬜⬜⬜🟦🟨🟧🟧🟨🟨🟨🟧🟧🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜⬜
周四 ⬜⬜⬜⬜🟦🟩🟨🟧🟧🟨🟨🟨🟧🟧🟨🟨🟩🟩🟦🟦⬜⬜⬜⬜
周五 ⬜⬜⬜⬜⬜🟩🟨🟧🟧🟧🟨🟩🟨🟧🟧🟨🟩🟦🟦🟦⬜⬜⬜⬜
legend: 🟦 1 · 🟩 2 · 🟨 3 · 🟧 4
</code></pre>

#### `pictogram` —— Pictogram

The document wants: `rows`

```console
$ textchart pictogram demos/weekly-commits.json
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
$ textchart matrix demos/support-matrix.json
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
$ textchart gantt demos/release-plan.json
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
$ textchart bullet demos/coverage-budget.json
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
$ textchart diverging demos/pr-diff.json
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
$ textchart funnel demos/release-stages.json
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
$ textchart boxplot demos/bench-latency.json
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
$ textchart quadrant demos/quadrant.json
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

```console
$ textchart bar --mode emoji   demos/gonet-code-stats.json  # emoji glyphs
$ textchart bar --cell        demos/gonet-code-stats.json  # the bar alone
$ textchart bar --mini        demos/gonet-code-stats.json  # the shape alone
$ textchart bar --with-source demos/gonet-code-stats.json  # the chart and the data
$ textchart line --width 60 --height 10 demos/tun-latency.json
$ textchart render demos/gonet-code-stats.json             # the shape in the document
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
| `the document has no "type"` | name the shape, or use a subcommand |
| `heatmap levels must be 1..=4` | two levels sharing a glyph is a lie |
| `quadrant needs "items"` | it names the field it needs |

A gantt task without a fixed date is not drawn at all — the output says how many it skipped.

### The spec

`textchart/v1` is one JSON document that several backends read: the characters here, SVG through [draw](https://x-cmd.com/draw) (`?d=`), mermaid source. The data half is a restricted profile of draw's payload; the extension half covers the shapes draw has no type for.

- Specification: [`spec/README.md`](spec/README.md)
- Example documents: [`demos/`](demos/)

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
