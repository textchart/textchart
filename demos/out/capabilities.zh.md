### `bar` —— 横条

文档要什么：`data`

```console
$ textchart bar demos/repo-langs.json
Go         █████████████░░░░░░░░░░░     18,420   55.7%
TypeScript ███████░░░░░░░░░░░░░░░░░      9,310   28.2%
Shell      ██░░░░░░░░░░░░░░░░░░░░░░      2,740    8.3%
Python     █░░░░░░░░░░░░░░░░░░░░░░░      1,610    4.9%
文档       █░░░░░░░░░░░░░░░░░░░░░░░        980      3%
```
emoji 版：

```text
Go             18,420   55.7% 🟦🟦🟦🟦🟦🟦🟦⬜⬜⬜⬜⬜
TypeScript      9,310   28.2% 🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜
Shell           2,740    8.3% 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜
Python          1,610    4.9% 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜
文档              980      3% 🟦⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜
```

### `stacked` —— 堆叠条

文档要什么：`data`

```console
$ textchart stacked demos/repo-langs-share.json
█████████████▓▓▓▓▓▓▓▒▒░▉
legend: █ Go 55.7% 18,420 · ▓ TypeScript 28.2% 9,310 · ▒ Shell 8.3% 2,740 · ░ Python 4.9% 1,610 · ▉ 文档 3% 980
```
emoji 版：

```text
🟦🟦🟦🟦🟦🟦🟦🟩🟩🟩🟨🟧🟥
legend: 🟦 Go 55.7% 18,420 · 🟩 TypeScript 28.2% 9,310 · 🟨 Shell 8.3% 2,740 · 🟧 Python 4.9% 1,610 · 🟥 文档 3% 980
```

### `sparkline` —— 迷你趋势

文档要什么：`series`

```console
$ textchart sparkline demos/test-duration.json
join     ▁▃▂▅▃▆▄▇▆█          5  [4.1 – 5]
splitter ▂▁▃▂▅▃▇▅█▆        5.1  [4.1 – 5.4]
tun      ▁▂▄▆█▇▅▄▄▃        5.9  [4.8 – 8.4]
e2e      ▁▂▁▄▃▆▅▇▆█       10.8  [9.4 – 10.8]
```
emoji 版与字符版相同——这一种靠高度或框线，emoji 没有对应的字形。

### `line` —— 折线

文档要什么：`series`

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

文档要什么：`points`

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

文档要什么：`rows`

```console
$ textchart heatmap demos/ci-duration.json
周一 ·····░▒▓▓███▓▓██▓▒▒░░···
周二 ····░▒▓███▓▓███▓▒▒░░····
周三 ····░▓██▓▓▓████▓▒▒░░····
周四 ····░▒▓██▓▓▓██▓▓▒▒░░····
周五 ·····▒▓███▓▒▓██▓▒░░░····
legend: ░ 1 · ▒ 2 · ▓ 3 · █ 4
```
emoji 版：

```text
周一 ⬜⬜⬜⬜⬜🟦🟩🟨🟨🟧🟧🟧🟨🟨🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜
周二 ⬜⬜⬜⬜🟦🟩🟨🟧🟧🟧🟨🟨🟧🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜⬜
周三 ⬜⬜⬜⬜🟦🟨🟧🟧🟨🟨🟨🟧🟧🟧🟧🟨🟩🟩🟦🟦⬜⬜⬜⬜
周四 ⬜⬜⬜⬜🟦🟩🟨🟧🟧🟨🟨🟨🟧🟧🟨🟨🟩🟩🟦🟦⬜⬜⬜⬜
周五 ⬜⬜⬜⬜⬜🟩🟨🟧🟧🟧🟨🟩🟨🟧🟧🟨🟩🟦🟦🟦⬜⬜⬜⬜
legend: 🟦 1 · 🟩 2 · 🟨 3 · 🟧 4
```

### `pictogram` —— 象形图

文档要什么：`rows`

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
emoji 版：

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

文档要什么：`rows` + `cols` + `cells`

```console
$ textchart matrix demos/support-matrix.json
           linux  darwin windows
按行统计       ✓       ✓       ✓
表格嵌条       ✓       ✓       ✗
热力网格       ✓       ✓       ✗
文本甘特       ✓       ✓       ▲
legend: ✓ ok · ▲ warn · ✗ no
```
emoji 版：

```text
           linux  darwin windows
按行统计      ✅      ✅      ✅
表格嵌条      ✅      ✅      ❌
热力网格      ✅      ✅      ❌
文本甘特      ✅      ✅      ⚠️
legend: ✅ ok · ⚠️ warn · ❌ no
```

### `gantt` —— 文本甘特

文档要什么：`tasks` + `scale`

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
emoji 版：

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

文档要什么：`rows`

```console
$ textchart bullet demos/coverage-budget.json
internal/conn    █████████████████████▏█░       94  target 90  max 100
internal/session ███████████████████▏░░░░       78  target 85  max 100
internal/tun     ███████████████▏░░░░░░░░       61  target 80  max 100
cmd              ██████████▏░░░░░░░░░░░░░       42  target 70  max 100
```
emoji 版：

```text
internal/conn          94  target 90  max 100 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦▏⬜
internal/session       78  target 85  max 100 🟦🟦🟦🟦🟦🟦🟦🟦🟦▏⬜⬜
internal/tun           61  target 80  max 100 🟦🟦🟦🟦🟦🟦🟦▏⬜⬜⬜⬜
cmd                    42  target 70  max 100 🟦🟦🟦🟦🟦▏⬜⬜⬜⬜⬜⬜
```

### `diverging` —— 发散条

文档要什么：`data`

```console
$ textchart diverging demos/pr-diff.json
internal/session.go              │████████████      412
internal/tun.go                  │█████░░░░░░░      168
internal/conn.go                 │██░░░░░░░░░░       74
cmd/root.go                     ◀│                  -37
test/session_test.go         ◀███│                 -126
dist/stats.sh                    │█░░░░░░░░░░░       21
```
emoji 版：

```text
internal/session.go       412 ⬜⬜⬜⬜⬜⬜│🟦🟦🟦🟦🟦🟦
internal/tun.go           168 ⬜⬜⬜⬜⬜⬜│🟦🟦⬜⬜⬜⬜
internal/conn.go           74 ⬜⬜⬜⬜⬜⬜│🟦⬜⬜⬜⬜⬜
cmd/root.go               -37 ⬜⬜⬜⬜⬜🟥│⬜⬜⬜⬜⬜⬜
test/session_test.go     -126 ⬜⬜⬜⬜🟥🟥│⬜⬜⬜⬜⬜⬜
dist/stats.sh              21 ⬜⬜⬜⬜⬜⬜│🟦⬜⬜⬜⬜⬜
```

### `funnel` —— 漏斗

文档要什么：`data`

```console
$ textchart funnel demos/release-stages.json
合并到 main ████████████████████████    100%
跑完全部 CI ███████████████████████   96.9%
打出产物    ███████████████████████   94.5%
签名并上传  ██████████████████████   92.2%
发布公告    ██████████████████     75%
```
emoji 版：

```text
合并到 main    100% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
跑完全部 CI   96.9% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
打出产物      94.5% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
签名并上传    92.2% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
发布公告        75% 🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦🟦
```

### `boxplot` —— 箱线图

文档要什么：`rows`

```console
$ textchart boxplot demos/bench-latency.json
/api/list   ├──██▮████─────────────┤  min 12  q1 34  med 58  q3 91  max 210
/api/fetch  ├██▮███────────────────┤  min 20  q1 61  med 120  q3 240  max 890
/api/search ├██▮████───────────────┤  min 48  q1 140  med 310  q3 720  max 2,400
/api/report ├█▮████────────────────┤  min 90  q1 280  med 620  q3 1,400  max 5,100
```
emoji 版与字符版相同——这一种靠高度或框线，emoji 没有对应的字形。

### `quadrant` —— 四象限

文档要什么：`items`

```console
$ textchart quadrant demos/quadrant.json
  热力网格 可达性矩阵 状态矩阵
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
```
emoji 版：

```text
     热力网格 可达性矩阵 状态矩阵 文本甘特   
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
```
