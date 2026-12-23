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

## CLI 能画的所有案例

下面每一段都是这个二进制自己画的，命令与输出一一对应。数据在 [`demos/`](demos/) 里，规格见 [`spec/`](spec/)。

### `bar` —— 横条

```console
$ textchart bar demos/repo-langs.json
Go         █████████████░░░░░░░░░░░     18,420   55.7%
TypeScript ███████░░░░░░░░░░░░░░░░░      9,310   28.2%
Shell      ██░░░░░░░░░░░░░░░░░░░░░░      2,740    8.3%
Python     █░░░░░░░░░░░░░░░░░░░░░░░      1,610    4.9%
文档       █░░░░░░░░░░░░░░░░░░░░░░░        980      3%
```

emoji 版（给表格单元格）：

```text
Go             18,420   55.7% 🟦🟦🟦🟦🟦🟦🟦⬜⬜⬜⬜⬜
TypeScript      9,310   28.2% 🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜
Shell           2,740    8.3% 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜
Python          1,610    4.9% 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜
文档              980      3% 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜
```

只出条形那一段（表格里的一格）：

```text
🟦🟦🟦🟦⬜⬜⬜⬜
🟦🟦⬜⬜⬜⬜⬜⬜
🟦⬜⬜⬜⬜⬜⬜⬜
🟦⬜⬜⬜⬜⬜⬜⬜
🟦⬜⬜⬜⬜⬜⬜⬜
```

### `stacked` —— 堆叠条

```console
$ textchart stacked demos/repo-langs-share.json
█████████████▓▓▓▓▓▓▓▒▒░▉
legend: █ Go 55.7% 18,420 · ▓ TypeScript 28.2% 9,310 · ▒ Shell 8.3% 2,740 · ░ Python 4.9% 1,610 · ▉ 文档 3% 980
```

emoji 版（给表格单元格）：

```text
🟦🟦🟦🟦🟦🟦🟦🟩🟩🟩🟨🟧🟥
legend: 🟦 Go 55.7% 18,420 · 🟩 TypeScript 28.2% 9,310 · 🟨 Shell 8.3% 2,740 · 🟧 Python 4.9% 1,610 · 🟥 文档 3% 980
```

### `sparkline` —— 迷你趋势

```console
$ textchart sparkline demos/test-duration.json
join     ▁▃▂▅▃▆▄▇▆█          5  [4.1 – 5]
splitter ▂▁▃▂▅▃▇▅█▆        5.1  [4.1 – 5.4]
tun      ▁▂▄▆█▇▅▄▄▃        5.9  [4.8 – 8.4]
e2e      ▁▂▁▄▃▆▅▇▆█       10.8  [9.4 – 10.8]
```

emoji 版与字符版相同——这一种靠高度或框线，emoji 没有对应的字形。

### `line` —— 折线

```console
$ textchart line demos/tun-latency.json
 8.34 ┤                  ╭─────────╮
 7.16 ┤             ╭────╯         ╰──────────
 5.98 ┤     ╭───────╯
 4.80 ┼─────╯
              tun 套件的测试耗时（分钟）
```

emoji 版与字符版相同——这一种靠高度或框线，emoji 没有对应的字形。

### `dot` —— 点图

```console
$ textchart dot demos/review-scatter.json
     900│                       ●
        │                        
        │               ●        
        │                        
        │         ●        ●     
        │     ●     ●            
        │  ● ●  ●                
       8│●●●                     
        └────────────────────────
         12          620
```

emoji 版与字符版相同——这一种靠高度或框线，emoji 没有对应的字形。

### `heatmap` —— 热力网格

```console
$ textchart heatmap demos/ci-duration.json
周一 ·····░▒▓▓███▓▓██▓▒▒░░···
周二 ····░▒▓███▓▓███▓▒▒░░····
周三 ····░▓██▓▓▓████▓▒▒░░····
周四 ····░▒▓██▓▓▓██▓▓▒▒░░····
周五 ·····▒▓███▓▒▓██▓▒░░░····
legend: ░ 1 · ▒ 2 · ▓ 3 · █ 4
```

emoji 版（给表格单元格）：

```text
周一 ⬜⬜⬜⬜⬜🟦🟩🟨🟨🟧🟧🟧🟨🟨🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜
周二 ⬜⬜⬜⬜🟦🟩🟨🟧🟧🟧🟨🟨🟧🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜⬜
周三 ⬜⬜⬜⬜🟦🟨🟧🟧🟨🟨🟨🟧🟧🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜⬜
周四 ⬜⬜⬜⬜🟦🟩🟨🟧🟧🟨🟨🟨🟧🟧🟨🟨🟩🟩🟦🟦⬜⬜⬜⬜
周五 ⬜⬜⬜⬜⬜🟩🟨🟧🟧🟧🟨🟩🟨🟧🟧🟨🟩🟦🟦🟦⬜⬜⬜⬜
legend: 🟦 1 · 🟩 2 · 🟨 3 · 🟧 4
```

### `pictogram` —— 象形图

```console
$ textchart pictogram demos/weekly-commits.json
周一 ███         34
周二 ████         41
周三 ███         28
周四 █████         47
周五 █████         52
周六 █          9
周日           4
legend: 1 █ = 10
```

emoji 版（给表格单元格）：

```text
周一         34 🟩🟩🟩
周二         41 🟩🟩🟩🟩
周三         28 🟩🟩🟩
周四         47 🟩🟩🟩🟩🟩
周五         52 🟩🟩🟩🟩🟩
周六          9 🟩
周日          4 
legend: 1 🟩 = 10
```

### `matrix` —— 状态矩阵

```console
$ textchart matrix demos/support-matrix.json
           linux  darwin windows
按行统计       ✓       ✓       ✓
表格嵌条       ✓       ✓       ✗
热力网格       ✓       ✓       ✗
文本甘特       ✓       ✓       ▲
legend: ✓ ok · ▲ warn · ✗ no
```

emoji 版（给表格单元格）：

```text
           linux  darwin windows
按行统计      ✅      ✅      ✅
表格嵌条      ✅      ✅      ❌
热力网格      ✅      ✅      ❌
文本甘特      ✅      ✅      ⚠️
legend: ✅ ok · ⚠️ warn · ❌ no
```

### `gantt` —— 文本甘特

```console
$ textchart gantt demos/release-plan.json
           W1  W2  W3  W4  W5  
设计       ███
后端           ███ ███
前端           ███ ███
文档                   ███
回归                       ███
skipped 1 entry without a fixed date
```

emoji 版（给表格单元格）：

```text
           W1 W2 W3 W4 W5
设计       🟦 ⬜ ⬜ ⬜ ⬜
后端       ⬜ 🟦 🟦 ⬜ ⬜
前端       ⬜ 🟦 🟦 ⬜ ⬜
文档       ⬜ ⬜ ⬜ 🟦 ⬜
回归       ⬜ ⬜ ⬜ ⬜ 🟦
skipped 1 entry without a fixed date
```

### `bullet` —— 子弹图

```console
$ textchart bullet demos/coverage-budget.json
internal/conn    █████████████████████▏█░       94  target 90  max 100
internal/session ███████████████████▏░░░░       78  target 85  max 100
internal/tun     ███████████████▏░░░░░░░░       61  target 80  max 100
cmd              ██████████▏░░░░░░░░░░░░░       42  target 70  max 100
```

emoji 版（给表格单元格）：

```text
internal/conn          94  target 90  max 100 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦▏⬜
internal/session       78  target 85  max 100 🟦🟦🟦🟦🟦🟦🟦🟦🟦▏⬜⬜
internal/tun           61  target 80  max 100 🟦🟦🟦🟦🟦🟦🟦▏⬜⬜⬜⬜
cmd                    42  target 70  max 100 🟦🟦🟦🟦🟦▏⬜⬜⬜⬜⬜⬜
```

### `diverging` —— 发散条

```console
$ textchart diverging demos/pr-diff.json
internal/session.go              │████████████      412
internal/tun.go                  │█████░░░░░░░      168
internal/conn.go                 │██░░░░░░░░░░       74
cmd/root.go                     ◀│                  -37
test/session_test.go         ◀███│                 -126
dist/stats.sh                    │█░░░░░░░░░░░       21
```

emoji 版（给表格单元格）：

```text
internal/session.go       412 ⬜⬜⬜⬜⬜⬜│🟦🟦🟦🟦🟦🟦
internal/tun.go           168 ⬜⬜⬜⬜⬜⬜│🟦🟦⬜⬜⬜⬜
internal/conn.go           74 ⬜⬜⬜⬜⬜⬜│🟦⬜⬜⬜⬜⬜
cmd/root.go               -37 ⬜⬜⬜⬜⬜🟥│⬜⬜⬜⬜⬜⬜
test/session_test.go     -126 ⬜⬜⬜⬜🟥🟥│⬜⬜⬜⬜⬜⬜
dist/stats.sh              21 ⬜⬜⬜⬜⬜⬜│🟦⬜⬜⬜⬜⬜
```

### `funnel` —— 漏斗

```console
$ textchart funnel demos/release-stages.json
合并到 main ████████████████████████    100%
跑完全部 CI ███████████████████████   96.9%
打出产物    ███████████████████████   94.5%
签名并上传  ██████████████████████   92.2%
发布公告    ██████████████████     75%
```

emoji 版（给表格单元格）：

```text
合并到 main    100% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
跑完全部 CI   96.9% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
打出产物      94.5% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
签名并上传    92.2% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
发布公告        75% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
```

### `boxplot` —— 箱线图

```console
$ textchart boxplot demos/bench-latency.json
/api/list   ├──██▮████─────────────┤  min 12  q1 34  med 58  q3 91  max 210
/api/fetch  ├██▮███────────────────┤  min 20  q1 61  med 120  q3 240  max 890
/api/search ├██▮████───────────────┤  min 48  q1 140  med 310  q3 720  max 2,400
/api/report ├█▮████────────────────┤  min 90  q1 280  med 620  q3 1,400  max 5,100
```

emoji 版与字符版相同——这一种靠高度或框线，emoji 没有对应的字形。

### `quadrant` —— 四象限

```console
$ textchart quadrant demos/quadrant.json
                 可达性矩阵               
             热力网格                    
       ┌──────────────────────────────┐
      │              │               │
      │      █●      │     ░◆        │ 文本甘特
      │              │               │
      │          ▒★  │   ▒■          │ 状态矩阵
      │──────────────┼ ──────────────│
      │              │               │
象形图│        ▓◉    │       ░●      │
发散条│            ░▲│               │
      │              │               │
       └──────────────────────────────┘
                             点图
```

emoji 版（给表格单元格）：

```text
                      可达性矩阵                         
                热力网格                                
       ┌─────────────────────────────────────────────┐
      │                     │                       │
      │         🟧●         │        🟦◆            │ 文本甘特
      │                     │                       │
      │               🟩★   │     🟩■               │ 状态矩阵
      │─────────────────────┼  ─────────────────────│
      │                     │                       │
象形图│            🟨◉      │           🟦●         │
发散条│                  🟦▲│                       │
      │                     │                       │
       └─────────────────────────────────────────────┘
                                        点图
```

### 公共选项

```console
$ textchart bar demos/gonet-code-stats.json --mode emoji   # emoji 字形
$ textchart bar demos/gonet-code-stats.json --cell        # 只出条形
$ textchart bar demos/gonet-code-stats.json --mini        # 只出形状
$ textchart bar demos/gonet-code-stats.json --with-source # 图 + 数据原文
$ textchart line demos/tun-latency.json --width 60 --height 10
$ textchart render demos/gonet-code-stats.json            # 按文档里的 type 画
$ textchart validate demos/gonet-code-stats.json
$ textchart kinds
```

<!-- END: capability -->

## What the CLI does not draw (yet)

**Structure diagrams** — architecture boxes, directory trees, reachability
matrices, state machines, sequence diagrams — are ASCII text written by hand
today. The backend has the data side (a spec, thirteen forms, one binary); the
structure side (`n=` / `e=` / `b=` turned into characters) is not built yet.

Everything the site shows as a **data** chart comes from this CLI.

## License

MIT.
