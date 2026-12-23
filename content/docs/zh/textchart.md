---
title: "手里有一堆数，字符能画成哪几种样子"
desc: "第一篇：用字符画图。十四种形式，按你手里的数据是什么来挑——排行、构成、趋势、分布、计划、目标，每种给最小例子、规矩和什么时候别用。"
group: how
order: 1
---

<!--
读者画像：初级=手里有一组数，想知道能画成什么样；高级=要给 agent 选形式。
价值：按"手里是什么数据"选，不用背 12 个 API。
目标：读者下次拿到数据能立刻挑出一种形式。
-->

<!--
这是第一篇：textchart —— 用字符画。
同一批形式的 emoji 版在第二篇（emojichart），ASCII 折线图在第三篇（asciigraph）。
-->

手里有一组数，先别急着找图形库——**先问自己：这组数是什么**。是几个量比大小？一个整体由几块组成？随时间变化的一串数？

十四种形式，按数据的样子分好了。每一段都是字符后端自己的输出，不是手摆的样例——站点构建时重新跑一遍后端，页面上的图就是它今天画出来的东西。

> 同样的形式，**用 emoji 画**在第二篇：[emojichart](/zh/docs/emojichart/)。ASCII 结构图另有一篇：[ascii-diagram](/zh/docs/ascii-diagram/)。**能做什么的完整清单**在[这一页](/zh/docs/capabilities/)。

<div class="gallery">
  <a class="gallery-cell" href="#几个数比大小">
    <p class="fig-label">横条 <span class="k">bar</span></p>
    {{chart:gonet-code-stats::mini}}
  </a>
  <a class="gallery-cell" href="#一个整体由几块组成">
    <p class="fig-label">堆叠条 <span class="k">stacked</span></p>
    {{chart:gonet-share::mini}}
  </a>
  <a class="gallery-cell" href="#一串随时间变化的数">
    <p class="fig-label">迷你趋势 <span class="k">sparkline</span></p>
    {{chart:build-times::mini}}
  </a>
  <a class="gallery-cell" href="#两个量的关系">
    <p class="fig-label">点图 <span class="k">dot</span></p>
    {{chart:scatter::mini}}
  </a>
  <a class="gallery-cell" href="#二维的分布">
    <p class="fig-label">热力网格 <span class="k">heatmap</span></p>
    {{chart:commit-hours::mini}}
  </a>
  <a class="gallery-cell" href="#一堆数量">
    <p class="fig-label">象形图 <span class="k">pictogram</span></p>
    {{chart:release-cadence::mini}}
  </a>
  <a class="gallery-cell" href="#谁支持谁">
    <p class="fig-label">状态矩阵 <span class="k">matrix</span></p>
    {{chart:platform-matrix::mini}}
  </a>
  <a class="gallery-cell" href="#一个计划">
    <p class="fig-label">文本甘特 <span class="k">gantt</span></p>
    {{chart:roadmap::mini}}
  </a>
  <a class="gallery-cell" href="#一个值和一个目标">
    <p class="fig-label">子弹图 <span class="k">bullet</span></p>
    {{chart:gonet-ratio::mini}}
  </a>
  <a class="gallery-cell" href="#有正负的变化">
    <p class="fig-label">发散条 <span class="k">diverging</span></p>
    {{chart:latency-sla::mini}}
  </a>
  <a class="gallery-cell" href="#一串阶段">
    <p class="fig-label">漏斗 <span class="k">funnel</span></p>
    {{chart:funnel::mini}}
  </a>
  <a class="gallery-cell" href="#一个量的分布">
    <p class="fig-label">箱线图 <span class="k">boxplot</span></p>
    {{chart:response-times::mini}}
  </a>
  <a class="gallery-cell" href="#折线textchart-自己画">
    <p class="fig-label">折线 <span class="k">line</span></p>
    {{chart:tun-latency::mini}}
  </a>
  <a class="gallery-cell" href="#两个维度一个位置">
    <p class="fig-label">四象限 <span class="k">quadrant</span></p>
    {{chart:quadrant::mini}}
  </a>
</div>
## 十四种形式，一条命令一种

**subcmd 说画成什么形状，文档说画什么数据。**

```console
$ textchart bar demos/gonet-code-stats.json      # 横条
$ textchart line demos/tun-latency.json          # 折线
$ textchart sparkline demos/test-duration.json    # 迷你趋势
$ textchart render demos/gonet-code-stats.json    # 按文档里的 type 画
```

| subcmd | 形式 | 文档要什么 |
|---|---|---|
| `bar` | 横条 | `data` |
| `stacked` | 堆叠条 | `data` |
| `sparkline` | 迷你趋势 | `series` |
| `line` | 折线 | `series` |
| `dot` | 点图 | `points` |
| `heatmap` | 热力网格 | `rows` |
| `pictogram` | 象形图 | `rows` |
| `matrix` | 状态矩阵 | `rows` + `cols` + `cells` |
| `gantt` | 文本甘特 | `tasks` + `scale` |
| `bullet` | 子弹图 | `rows` |
| `diverging` | 发散条 | `data` |
| `funnel` | 漏斗 | `data` |
| `boxplot` | 箱线图 | `rows` |
| `quadrant` | 四象限 | `items` |

公共选项：`--mode block\|emoji`、`--width N`、`--height N`（折线）、`--cell`（只出条形）、`--mini`（只出形状）、`--with-source`（连数据原文一起输出）、`--no-legend`。



> 完整的字段定义在 [`spec/README.md`](https://github.com/textchart/textchart.github.io/blob/main/spec/README.md)，可运行的例子在 [`demos/`](https://github.com/textchart/textchart.github.io/tree/main/demos)。

---

## 几个数比大小

{{fig:gonet-code-stats}}

数据：{{datalink:gonet-code-stats}}

**用**：排行、占比、谁大谁小。

**规矩**：条形给不了刻度，**值必须跟在后面**；占比再小也留一格（不然读者以为那是 0）；百分比只在多行时才有意义。

**别用**：要精确刻度、要交互、或者超过十几行。

**真实场景**：README 顶上放一张「这个仓是什么语言写的」，比写「本项目使用 Go 编写」有信息量。

{{fig:repo-langs}}

**take away**：条形右边那个数不是装饰，是这张图唯一精确的信息。

---

## 一个整体由几块组成

{{fig:gonet-share}}

数据：{{datalink:gonet-share}}

**用**：构成——「这堆东西一共是什么比例」。

**规矩**：每段一个字符，**图例必须写清楚每段是谁**——堆叠条的段是按顺序排的，不看图例没人知道哪段是哪类。图例里同时给出百分比和绝对值。

**别用**：类别超过五六个（图例比图还长），或者读者要比较的是其中两段（堆叠条不适合比中间段）。

**真实场景**：release notes 里说明这一版是「加为主、改其次、删得少」——一条堆叠条比三行文字快。

{{fig:release-notes}}

**take away**：堆叠条比饼图好在哪——它是一行，能塞进表格，也能在终端里对齐。

---

## 一串随时间变化的数

{{fig:build-times}}

数据：{{datalink:build-times}}

**用**：趋势。`▁▂▃▄▅▆▇█` 八级高度，一格一个点。

**为什么值得单列**：趋势本来要占一整张图，sparkline 把它变成**表格的一列**——一行一个对象，一列一条趋势，读者能横向比较八条线，不必来回对照八张图。

**规矩**：方块字符是等宽的，代码块里安全；只表达形状，**数值另有一列**（输出里给的是末值与区间，中间各点的值在数据原文里）；一格最多 8–16 个点。

**别用**：点少于四个（形状是噪声），或者点之间不是连续过程（离散数据别连线）。

**真实场景**：CI 日志里四个包的测试耗时趋势，一眼看出 `tun` 那条在往上爬。

{{fig:test-duration}}

**take away**：一列 sparkline 抵得上一叠折线图。

---

## 两个量的关系

{{fig:scatter}}

数据：{{datalink:scatter}}

**用**：散点——两个量之间有没有关系。

**规矩**：**离散数据不连线**。点与点之间画线，是在替数据说一句它没说的话（斜率是信息）。去掉连线之后，那几根竖线看着像数据——所以连轴线也不要画粗。

**别用**：数据本身是连续的（那就该用折线）。

**真实场景**：PR 规模与评审时长的关系——大改动评审慢是显然的，但「有多少是例外」只有散点能说。

{{fig:review-scatter}}

**take away**：线是有主张的。没有主张，就只画点。

---

## 二维的分布

{{fig:commit-hours}}

数据：{{datalink:commit-hours}}

**用**：一行时间 × 一列时间，或者一行对象 × 一列维度。格子里的值是**级**（0 到 `levels`），不是原始计数。

**规矩**：

- **不要给每格一列。** emoji 方块自己就是格子的边界，表格的边线只会把热力图切碎。一整行放进**一个单元格**。
- 色阶要单调（浅→深），别用彩虹色阶。所以热力图**永远用方块字符**（`░▒▓█`），emoji 那套是彩虹，热力图不用它。
- `levels` 最多 4 —— 四个字形，级多了两个级会共用一个字形，图例就骗人了。后端会直接拒绝。
- 格子里不要再塞数字——要数字就另开一张表（数据原文里有）。
- 一行超过 12–16 格会在窄屏折行。

**别用**：真的要 24 格以上（换 SVG），或者读者要的是精确值（热力图给不了）。

**真实场景**：一周里 CI 的运行分布，用来决定要不要错峰跑批。

{{fig:ci-duration}}

**take away**：热力图是给"看形状"用的；要数字，就给它一张表。

---

## 一堆数量

{{fig:release-cadence}}

数据：{{datalink:release-cadence}}

**用**：数量。每个字符代表固定的数量。

**规矩**：**图例必须有**，否则读者不知道一格是多少；一格的量要选得让最长的一行不超过 10–12 格。

**别用**：数值差距很大（少数几个值会把格子撑爆），或者读者要的是比例而不是个数。

**真实场景**：issue 里贴一周的提交节奏——「周一多、周末几乎没有」比「最近很活跃」有信息。

{{fig:weekly-commits}}

**take away**：象形图给人一个"大概这么多"的感觉；精确值另给。

---

## 谁支持谁

{{fig:platform-matrix}}

数据：{{datalink:platform-matrix}}

**用**：支持矩阵、兼容性表这类本来就该是表格的东西。

**规矩**：符号要配图例，**颜色不能是唯一的编码**——色弱读者看不出 🟩 和 🟥 的区别。

**别用**：几乎没有——但要提醒自己：**这本来就该是表格，别用图**。

**真实场景**：issue 里贴的支持矩阵，每个格子一个符号，一眼看出哪个平台还缺。

{{fig:support-matrix}}

**take away**：矩阵是表格的伪装，别给它上色。

---

## 一个计划

{{fig:roadmap}}

数据：{{datalink:roadmap}}

**用**：任务在时间上的位置。

**规矩**：刻度表头与条形共用同一个格宽，否则刻度会飘；**没有确定日期的条目不画**——把未定日期画成确定日期是造假，所以 spec 里给这样的条目打 `"tentative": true`，后端会跳过它并在图下说明跳过了几条。

**别用**：条目超过十条，或者刻度比条目还难读。

**真实场景**：版本排期贴在 issue 里。注意「等三方回复」没有确定日期——它被跳过了。

{{fig:release-plan}}

**take away**：甘特图上少画一条，比多画一条假的安全。

---

## 一个值和一个目标

{{fig:gonet-ratio}}

数据：{{datalink:gonet-ratio}}

**用**：一个值和一个目标的关系。比「进度条 + 目标线」少一层噪声。

**规矩**：目标是一个**标记**（`▏`），不是另一根条；目标、值、上限三个数字都要给。

**别用**：没有目标值的时候（那就用横条）。

**真实场景**：各包的覆盖率对着目标线，差多少一眼看出；目标线是竖标记，不是第二条。

{{fig:coverage-budget}}

**take away**：目标线用一根竖标记，别再画一条条。

---

## 有正负的变化

{{fig:latency-sla}}

数据：{{datalink:latency-sla}}

**用**：相对基线的增减。

**规矩**：零线在中间，**正负的条都从零线往外长**——负值的条要贴着零线收尾，缩在左边缘会让人以为负得少；正负用不同方向表示，别只靠颜色。

**别用**：全是同号的时候（发散条的优势就没了，用横条）。

**真实场景**：这个 PR 改了哪些文件、加了多少删了多少——负值贴着零线收尾，才看得出删得多的那几个。

{{fig:pr-diff}}

**take away**：发散条的价值在"负的那边"，负值不贴着零线就白画了。

---

## 一串阶段

{{fig:funnel}}

数据：{{datalink:funnel}}

**用**：每一步剩下多少。

**规矩**：百分比是**相对第一级**的，不是相对上一级——读者会以为是后者，所以要么写清楚，要么只给绝对值。

**别用**：各级之间不是严格的包含关系（比如并列的几种来源）。

**真实场景**：一次发版从合并到公告的留存，卡在哪一步最明显。

{{fig:release-stages}}

**take away**：漏斗里的百分比一定写清楚分母，否则读者会自己脑补一个。

---

## 一个量的分布

{{fig:response-times}}

数据：{{datalink:response-times}}

**用**：中位数、四分位、极值。

**规矩**：min / q1 / med / q3 / max 五个数都要给——箱线图本身只给形状。

**别用**：样本太小（几个点算不出分位数）。

**真实场景**：benchmark 的延迟分布——中位数相近时，长尾才是差别。

{{fig:bench-latency}}

**take away**：箱线图是把一组数压成五个数；那五个数要给出来。

---

## 两个维度，一个位置

{{fig:quadrant}}

数据：{{datalink:quadrant}}

**用**：两个维度定一个位置——价值 × 成本、影响 × 难度、频率 × 代价。

**符号和色块各说一件事**：符号标出「这里有个东西」，色块说它有多大（值越大，颜色越重）。

**标签分上下两层**：上半部分的标签在图的**上方**，下半部分的在图的**下方**。

只分两层，不分四边——标签放在图的左边或右边，就得按那一侧最宽的标签补空格，而中文是双宽的，一补就歪。上下两层每行都从同一条边开始，没有可错的地方。

**标签按它所在的位置横着摆**，位置不够就换一行。

**别用**：点超过二十个（格子不够，图变成马赛克）；或者读者要精确坐标（字符图给不了刻度）。

**take away**：四象限图的价值是「位置」——标签放在朝向自己的一侧，读者不用来回找。

## 表格里嵌条形

最常用的一种：**表格负责精确值，格子里的字符负责比例感**。

| 语言 | 行数 | 占比 | |
|---|---|---|---|
| Go | 18,420 | 55.7% | {{cell:repo-langs::0}} |
| TypeScript | 9,310 | 28.2% | {{cell:repo-langs::1}} |
| Shell | 2,740 | 8.3% | {{cell:repo-langs::2}} |
| Python | 1,610 | 4.9% | {{cell:repo-langs::3}} |
| 文档 | 980 | 3.0% | {{cell:repo-langs::4}} |

数据：{{datalink:repo-langs}}

**为什么这样最省事**：表格本来就要给精确值，顺手加一格比例感，读者不用在两个地方之间来回对照。**格子里只放图形，数字在自己的列里**——emoji 一个两格宽，所以格子的宽度就是图形本身的宽度。

## 折线：textchart 自己画

折线是最容易画砸的一种——它要带**斜率**，而斜率是信息。我们手搓过一次：比库难看，量出来还不准。

所以我们**把 asciigraph 的算法移植进了这个 CLI**（MIT；原版是 JS 的 asciichart）——插值、网格、框线字符的转折，一行不差。移植后与原版逐字相同（有测试盯着）。

```console
$ textchart line demos/tun-latency.json
```

{{fig:line:tun-latency}}

**再画一条**（四个包的测试耗时，各一条）：

{{fig:line:test-duration}}

**这就是用 Rust 写这个 CLI 的理由**：所有形式都由它自己画——不用装 Go，不用装 npm，不起进程，一份数据一个二进制。

**规矩**：

- **y 轴的刻度是坐标，不是数据点**——精确值要另给（`--with-source` 或数据链接）。
- **点少于四个别画**（两个点的"折线"是一条斜杠，没有信息）。
- **离散数据不连线**。
- 宽度默认 40（折线需要地方拐弯），`--width N` 与 `--height N` 可调。

## 挑形式的最后一步

1. **精确值 + 比例感，用表格嵌条**（表格本来就该给精确值）。终端里想放表格，用 `--cell` 拿到那一格该有的字符：

   ```console
   $ textchart render demos/gonet-code-stats.json --mode emoji --cell
   🟦🟦🟦🟦🟦🟦⬜⬜
   🟦🟦🟦🟦🟦🟦🟦🟦
   🟦⬜⬜⬜⬜⬜⬜⬜⬜
   ```

2. **要交互或要刻度，用 SVG。**

同一个事实只画一次——表格嵌条和 SVG 图讲同一件事，读者会以为是两个事实。
