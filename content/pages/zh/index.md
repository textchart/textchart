---
title: "textchart —— 终端、日志、diff 里也能把数据画出来"
desc: "SVG 图要渲染器，也要网络，而 CI 输出、提交信息、纯文本邮件里两样都没有。字符图不需要任何东西——它就是字。"
---

<!--
读者画像
  初级：刚发完一版，想在 release notes 或 CI 日志里放张图的后端工程师。
        会写 Go/Python，听说过 sparkline，没听说过 textchart，预算 5 分钟。
  高级：写 agent skill、做内部工具平台的人，要一份 agent 能离线读懂、能落地的规范。
我们给的价值
  没有渲染器的地方也能画图，而且数据不丢。
这篇文章的目标
  让读者在"终端/日志/diff"这种介质里，第一反应是画字符图而不是放弃画图。
马上要触及的人
  刚发完一版、想在 release notes 里放张图的人。
-->

<section class="hero">
  <h1>没有渲染器的地方<br><span class="accent">也能把数据画出来</span></h1>
  <p class="sub">SVG 图要渲染器，也要网络——而 CI 输出、提交信息、纯文本邮件里两样都没有。字符图不需要任何东西：它就是字。</p>
</section>

<div class="hero-points">
  <div class="point"><span class="ic">▚</span>终端、日志、git diff、纯文本邮件——这些地方不用装任何东西就能看图。</div>
  <div class="point"><span class="ic">▚</span>十二种形式：排行、构成、趋势、分布、计划、目标——都是字符。</div>
  <div class="point"><span class="ic">▚</span>图旁边永远带着数——字符是有损编码，只剩形状就废了。</div>
</div>

## 下面这些，全是字符

<p class="fig-note">没有图片、没有 SVG、没有渲染器——每一条都是字。点开看每种形式的规矩。</p>

<div class="gallery">
  <a class="gallery-cell" href="/zh/docs/forms/#几个数比大小">
    <p class="fig-label">横条 <span class="k">bar</span></p>
    {{chart:gonet-code-stats::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#一个整体由几块组成">
    <p class="fig-label">堆叠条 <span class="k">stacked</span></p>
    {{chart:gonet-share::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#一串随时间变化的数">
    <p class="fig-label">迷你趋势 <span class="k">sparkline</span></p>
    {{chart:build-times::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#两个量的关系">
    <p class="fig-label">点图 <span class="k">dot</span></p>
    {{chart:scatter::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#二维的分布">
    <p class="fig-label">热力网格 <span class="k">heatmap</span></p>
    {{chart:commit-hours::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#一堆数量">
    <p class="fig-label">象形图 <span class="k">pictogram</span></p>
    {{chart:release-cadence::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#谁支持谁">
    <p class="fig-label">状态矩阵 <span class="k">matrix</span></p>
    {{chart:platform-matrix::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#一个计划">
    <p class="fig-label">文本甘特 <span class="k">gantt</span></p>
    {{chart:roadmap::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#一个值和一个目标">
    <p class="fig-label">子弹图 <span class="k">bullet</span></p>
    {{chart:gonet-ratio::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#有正负的变化">
    <p class="fig-label">发散条 <span class="k">diverging</span></p>
    {{chart:latency-sla::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#一串阶段">
    <p class="fig-label">漏斗 <span class="k">funnel</span></p>
    {{chart:funnel::mini}}
  </a>
  <a class="gallery-cell" href="/zh/docs/forms/#一个量的分布">
    <p class="fig-label">箱线图 <span class="k">boxplot</span></p>
    {{chart:response-times::mini}}
  </a>
</div>

<p class="fig-note">这十二种各有各的脾气与禁忌：<strong>手里有一堆数，能画成哪几种样子</strong> · {{datalink:gonet-code-stats}}</p>

## 一张真的图

<p class="fig-note">某个 Go 项目的一次发版统计（真实数据）。右边那个数不是装饰——它才是这张图唯一精确的信息。</p>

{{fig:gonet-code-stats}}

## 往下读

- **[手里有一堆数，字符能画成哪几种样子](/zh/docs/textchart/)** —— 第一篇：十二种形式，按你手里的数据来挑
- **[同一批形式，用 emoji 画](/zh/docs/emojichart/)** —— 第二篇：每一种形式的 emoji 版，与 emoji 的代价
- **[折线图别手搓：asciigraph](/zh/docs/asciigraph/)** —— 第三篇：ASCII 折线图的现成库
- **[画得对，读者才不会看错](/zh/docs/rules/)** —— 十二条真咬过人的坑，和它们各自的解法
- **[release notes、issue、README：图分别该放哪](/zh/docs/practice/)** —— 实战：同一份数据的四个去处
- **[什么时候字符图不够用](/zh/docs/limits/)** —— 它的边界在哪，那里该换成什么

## 现在就用

```bash
git clone https://github.com/textchart/textchart.github.io
cd textchart.github.io/backend && cargo build --release
./target/release/textchart render ../demos/gonet-code-stats.json
```

```text
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

> 还没发布到 crates.io / npm，现在从源码跑。

## 文档
