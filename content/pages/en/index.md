---
title: "textchart — charts in terminals, logs and diffs, without a renderer"
desc: "An SVG chart needs a renderer and a network; CI output, commit messages and plain-text mail have neither. Characters need nothing — they are just text."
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
  <h1>Where there is no renderer<br><span class="accent">you can still draw the data</span></h1>
  <p class="sub">An SVG chart needs a renderer and a network — and CI output, commit messages and plain-text mail have neither. Characters need nothing: they are just text.</p>
</section>

<div class="hero-points">
  <div class="point"><span class="ic">▚</span>Terminals, logs, git diffs and plain-text mail — you can chart in them without installing anything.</div>
  <div class="point"><span class="ic">▚</span>Twelve forms: rankings, compositions, trends, spreads, plans, targets — all characters.</div>
  <div class="point"><span class="ic">▚</span>The numbers always travel next to the chart — characters are lossy, and a shape alone is useless.</div>
</div>

## All of these are characters

<p class="fig-note">No images, no SVG, no renderer — every line is text. Open one for the rules it has to follow.</p>

<div class="gallery">
  <a class="gallery-cell" href="/docs/textchart/#a-few-numbers-ranked">
    <p class="fig-label">Bar <span class="k">bar</span></p>
    {{chart:gonet-code-stats::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#one-whole-made-of-parts">
    <p class="fig-label">Stacked bar <span class="k">stacked</span></p>
    {{chart:gonet-share::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#a-series-over-time">
    <p class="fig-label">Sparkline <span class="k">sparkline</span></p>
    {{chart:build-times::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#how-two-measures-relate">
    <p class="fig-label">Dot plot <span class="k">dot</span></p>
    {{chart:scatter::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#a-two-dimensional-spread">
    <p class="fig-label">Heatmap <span class="k">heatmap</span></p>
    {{chart:commit-hours::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#a-count">
    <p class="fig-label">Pictogram <span class="k">pictogram</span></p>
    {{chart:release-cadence::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#who-supports-what">
    <p class="fig-label">State matrix <span class="k">matrix</span></p>
    {{chart:platform-matrix::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#a-plan">
    <p class="fig-label">Text gantt <span class="k">gantt</span></p>
    {{chart:roadmap::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#a-value-and-a-target">
    <p class="fig-label">Bullet graph <span class="k">bullet</span></p>
    {{chart:gonet-ratio::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#change-with-a-sign">
    <p class="fig-label">Diverging bar <span class="k">diverging</span></p>
    {{chart:latency-sla::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#a-series-of-stages">
    <p class="fig-label">Funnel <span class="k">funnel</span></p>
    {{chart:funnel::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#the-spread-of-one-measure">
    <p class="fig-label">Box plot <span class="k">boxplot</span></p>
    {{chart:response-times::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#lines-textchart-draws-them-itself">
    <p class="fig-label">Line <span class="k">line</span></p>
    {{chart:tun-latency::mini}}
  </a>
  <a class="gallery-cell" href="/docs/textchart/#two-measures-one-position">
    <p class="fig-label">Quadrant <span class="k">quadrant</span></p>
    {{chart:quadrant::mini}}
  </a>
</div>

<p class="fig-note">Each of the fourteen has its own temper and its own taboos: <strong>what your numbers can look like</strong> · {{datalink:gonet-code-stats}}</p>

## One real chart

<p class="fig-note">Real statistics from one Go release. The number on the right is not decoration — it is the only exact information in the chart.</p>

{{fig:gonet-code-stats}}

## Read on

- **[Everything textchart can do](/docs/capabilities/)** — fourteen forms, seven flags, the output conventions, what it refuses: on one page
- **[What your numbers can look like in characters](/docs/textchart/)** — first: fourteen forms, picked by the shape of your data
- **[The same forms, drawn with emoji](/docs/emojichart/)** — second: every form in emoji, and what emoji costs
- **[Drawing structure in ASCII](/docs/ascii-diagram/)** — third: architecture diagrams, trees and matrices in box-drawing characters
- **[Draw it so nobody reads it wrong](/docs/rules/)** — twelve traps that have bitten us, and the fix for each
- **[release notes, issues, READMEs: where the chart goes](/docs/practice/)** — one dataset, four places
- **[When characters are not enough](/docs/limits/)** — where it stops working, and what to use there instead

## Use it now

```bash
cargo install textchart
textchart bar demos/gonet-code-stats.json
```

```text
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

> On crates.io (`crates.io/crates/textchart`): one binary, no runtime dependencies.

## The docs
