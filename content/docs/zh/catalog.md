---
title: "形式目录"
desc: "十二种字符图的目录：每种画什么、画出来什么样、什么时候别用它，以及它在 spec 里叫什么。"
group: reference
order: 1
---



十二种。每一段都是后端自己的输出，不是手摆的样例——站点构建时重新跑一遍字符后端，页面上的图就是它今天画出来的东西。

每种形式在 spec 里是同一个形状：`{"type": "<形式>", …}`。

<div class="gallery">
  <a class="gallery-cell" href="#1-横条--排行占比">
    <p class="fig-label">横条 <span class="k">bar</span></p>
    {{chart:gonet-code-stats::mini}}
  </a>
  <a class="gallery-cell" href="#2-堆叠条--构成">
    <p class="fig-label">堆叠条 <span class="k">stacked</span></p>
    {{chart:gonet-share::mini}}
  </a>
  <a class="gallery-cell" href="#3-迷你趋势sparkline--表格里最值钱的一种">
    <p class="fig-label">迷你趋势 <span class="k">sparkline</span></p>
    {{chart:build-times::mini}}
  </a>
  <a class="gallery-cell" href="#4-点图--离散数据的分布">
    <p class="fig-label">点图 <span class="k">dot</span></p>
    {{chart:scatter::mini}}
  </a>
  <a class="gallery-cell" href="#5-热力网格--二维分布">
    <p class="fig-label">热力网格 <span class="k">heatmap</span></p>
    {{chart:commit-hours::mini}}
  </a>
  <a class="gallery-cell" href="#6-象形图--计数">
    <p class="fig-label">象形图 <span class="k">pictogram</span></p>
    {{chart:release-cadence::mini}}
  </a>
  <a class="gallery-cell" href="#7-状态矩阵--特征--平台">
    <p class="fig-label">状态矩阵 <span class="k">matrix</span></p>
    {{chart:platform-matrix::mini}}
  </a>
  <a class="gallery-cell" href="#8-文本甘特--排期">
    <p class="fig-label">文本甘特 <span class="k">gantt</span></p>
    {{chart:roadmap::mini}}
  </a>
  <a class="gallery-cell" href="#9-子弹图--值对目标">
    <p class="fig-label">子弹图 <span class="k">bullet</span></p>
    {{chart:gonet-ratio::mini}}
  </a>
  <a class="gallery-cell" href="#10-发散条--有正负的变化">
    <p class="fig-label">发散条 <span class="k">diverging</span></p>
    {{chart:latency-sla::mini}}
  </a>
  <a class="gallery-cell" href="#11-漏斗--逐级流失">
    <p class="fig-label">漏斗 <span class="k">funnel</span></p>
    {{chart:funnel::mini}}
  </a>
  <a class="gallery-cell" href="#12-箱线图--分布">
    <p class="fig-label">箱线图 <span class="k">boxplot</span></p>
    {{chart:response-times::mini}}
  </a>
</div>
## 名字对照表

| 形式 | spec 的 `type` | draw 有没有对应 |
|---|---|---|
| [横条](#1-横条--排行占比) | `bar` | 有（`bar`） |
| [堆叠条](#2-堆叠条--构成) | `stacked` | 有（`pie`，但那是饼图，不是条） |
| [迷你趋势](#3-迷你趋势sparkline--表格里最值钱的一种) | `sparkline` | 有（`line`） |
| [点图](#4-点图--离散数据的分布) | `dot` | 有（`scatter`） |
| [热力网格](#5-热力网格--二维分布) | `heatmap` | 没有 |
| [象形图](#6-象形图--计数) | `pictogram` | 没有 |
| [状态矩阵](#7-状态矩阵--特征--平台) | `matrix` | 没有 |
| [文本甘特](#8-文本甘特--排期) | `gantt` | 没有 |
| [子弹图](#9-子弹图--值对目标) | `bullet` | 没有 |
| [发散条](#10-发散条--有正负的变化) | `diverging` | 没有 |
| [漏斗](#11-漏斗--逐级流失) | `funnel` | 没有 |
| [箱线图](#12-箱线图--分布) | `boxplot` | 没有 |

完整的字段定义在 [`spec/README.md`](https://github.com/textchart/textchart.github.io/blob/main/spec/README.md)；可运行的例子在 [`demos/`](https://github.com/textchart/textchart.github.io/tree/main/demos)。

---

## 1. 横条 —— 排行、占比 <span class="chip-type">bar</span>

{{fig:gonet-code-stats}}

数据：{{datalink:gonet-code-stats}}

**画什么**：几个量之间的大小关系。

**规矩**：条形给不了刻度，**值必须跟在后面**；占比再小也留一格（不然读者以为那是 0）；百分比只在多行时才有意义。

**什么时候别用**：要精确刻度、要交互、或者超过十几行。

---

## 2. 堆叠条 —— 构成 <span class="chip-type">stacked</span>

{{fig:gonet-share}}

数据：{{datalink:gonet-share}}

**画什么**：一个整体由什么组成，一条给全部。

**规矩**：每段一个字符，**图例必须写清楚每段是谁**——堆叠条的段是按顺序排的，不看图例没人知道哪段是哪类。图例里同时给出百分比和绝对值。

**什么时候别用**：类别超过五六个（图例比图还长），或者读者要比较的是其中两段（堆叠条不适合比中间段）。

---

## 3. 迷你趋势（sparkline）—— 表格里最值钱的一种 <span class="chip-type">sparkline</span>

{{fig:build-times}}

数据：{{datalink:build-times}}

**画什么**：趋势。`▁▂▃▄▅▆▇█` 八级高度，一格一个点。

**为什么值得单列**：趋势本来要占一整张图，sparkline 把它变成**表格的一列**——一行一个对象，一列一条趋势，读者能横向比较八条线，不必来回对照八张图。

**规矩**：方块字符是等宽的，代码块里安全；只表达形状，**数值另有一列**（输出里给的是末值与区间，中间各点的值在数据原文里）；一格最多 8–16 个点。

**什么时候别用**：点少于四个（形状是噪声），或者点之间不是连续过程（离散数据别连线）。

---

## 4. 点图 —— 离散数据的分布 <span class="chip-type">dot</span>

{{fig:scatter}}

数据：{{datalink:scatter}}

**画什么**：两个量之间的关系，散点。

**规矩**：**离散数据不连线**。点与点之间画线，是在替数据说一句它没说的话（斜率是信息）。去掉连线之后，那几根竖线看着像数据——所以连轴线也不要画粗。

**什么时候别用**：数据本身是连续的（那就该用折线）。

---

## 5. 热力网格 —— 二维分布 <span class="chip-type">heatmap</span>

{{fig:commit-hours}}

数据：{{datalink:commit-hours}}

**画什么**：一行时间 × 一列时间，或者一行对象 × 一列维度。格子里的值是**级**（0 到 `levels`），不是原始计数。

**规矩**：

- **不要给每格一列。** emoji 方块自己就是格子的边界，表格的边线只会把热力图切碎。一整行放进**一个单元格**。
- 色阶要单调（浅→深），别用彩虹色阶。所以热力图**永远用方块字符**（`░▒▓█`），emoji 那套是彩虹，热力图不用它。
- `levels` 最多 4 —— 四个字形，级多了两个级会共用一个字形，图例就骗人了。后端会直接拒绝。
- 格子里不要再塞数字——要数字就另开一张表（数据原文里有）。
- 一行超过 12–16 格会在窄屏折行。

**什么时候别用**：真的要 24 格以上（换 SVG），或者读者要的是精确值（热力图给不了）。

---

## 6. 象形图 —— 计数 <span class="chip-type">pictogram</span>

{{fig:release-cadence}}

数据：{{datalink:release-cadence}}

**画什么**：数量。每个字符代表固定的数量。

**规矩**：**图例必须有**，否则读者不知道一格是多少；一格的量要选得让最长的一行不超过 10–12 格。

**什么时候别用**：数值差距很大（少数几个值会把格子撑爆），或者读者要的是比例而不是个数。

---

## 7. 状态矩阵 —— 特征 × 平台 <span class="chip-type">matrix</span>

{{fig:platform-matrix}}

数据：{{datalink:platform-matrix}}

**画什么**：支持矩阵、兼容性表这类本来就该是表格的东西。

**规矩**：符号要配图例，**颜色不能是唯一的编码**——色弱读者看不出 🟩 和 🟥 的区别。

**什么时候别用**：几乎没有——但要提醒自己：**这本来就该是表格，别用图**。

---

## 8. 文本甘特 —— 排期 <span class="chip-type">gantt</span>

{{fig:roadmap}}

数据：{{datalink:roadmap}}

**画什么**：任务在时间上的位置。

**规矩**：刻度表头与条形共用同一个格宽，否则刻度会飘；**没有确定日期的条目不画**——把未定日期画成确定日期是造假，所以 spec 里给这样的条目打 `"tentative": true`，后端会跳过它并在图下说明跳过了几条。

**什么时候别用**：条目超过十条，或者刻度比条目还难读。

---

## 9. 子弹图 —— 值对目标 <span class="chip-type">bullet</span>

{{fig:gonet-ratio}}

数据：{{datalink:gonet-ratio}}

**画什么**：一个值和一个目标的关系。比「进度条 + 目标线」少一层噪声。

**规矩**：目标是一个**标记**（`▏`），不是另一根条；目标、值、上限三个数字都要给。

**什么时候别用**：没有目标值的时候（那就用横条）。

---

## 10. 发散条 —— 有正负的变化 <span class="chip-type">diverging</span>

{{fig:latency-sla}}

数据：{{datalink:latency-sla}}

**画什么**：相对基线的增减。

**规矩**：零线在中间，**正负的条都从零线往外长**——负值的条要贴着零线收尾，缩在左边缘会让人以为负得少；正负用不同方向表示，别只靠颜色。

**什么时候别用**：全是同号的时候（发散条的优势就没了，用横条）。

---

## 11. 漏斗 —— 逐级流失 <span class="chip-type">funnel</span>

{{fig:funnel}}

数据：{{datalink:funnel}}

**画什么**：每一步剩下多少。

**规矩**：百分比是**相对第一级**的，不是相对上一级——读者会以为是后者，所以要么写清楚，要么只给绝对值。

**什么时候别用**：各级之间不是严格的包含关系（比如并列的几种来源）。

---

## 12. 箱线图 —— 分布 <span class="chip-type">boxplot</span>

{{fig:response-times}}

数据：{{datalink:response-times}}

**画什么**：中位数、四分位、极值。

**规矩**：min / q1 / med / q3 / max 五个数都要给——箱线图本身只给形状。

**什么时候别用**：样本太小（几个点算不出分位数）。

---

## 选形式的两条经验

1. **精确值 + 比例感，用表格嵌条**（表格本来就该给精确值）。终端里想放表格，用 `--cell` 拿到那一格该有的字符：

   ```console
   $ textchart render demos/gonet-code-stats.json --mode emoji --cell
   🟦🟦🟦🟦🟦🟦⬜⬜
   🟦🟦🟦🟦🟦🟦🟦🟦
   🟦⬜⬜⬜⬜⬜⬜⬜⬜
   ```

2. **要交互或要刻度，用 SVG。**

同一个事实只画一次——表格嵌条和 SVG 图讲同一件事，读者会以为是两个事实。
