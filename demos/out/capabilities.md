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
