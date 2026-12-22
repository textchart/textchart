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
  <div class="point"><span class="ic">▚</span>One data document, four backends reading it: SVG, characters, mermaid source, a line.</div>
  <div class="point"><span class="ic">▚</span>The numbers always travel next to the chart — characters are lossy, and a shape alone is useless.</div>
</div>

## One dataset, four ways to draw it

<p class="fig-note">The test duration of the <code>tun</code> suite over eight consecutive builds (sample data). All four read the same document.</p>

<div class="compare">
  <div class="compare-cell">
    <p class="fig-label">Characters <span class="k">textchart</span></p>
    {{chart:build-duration}}
    <p class="compare-note">Characters only. Holds up in a terminal, a log, a diff.</p>
  </div>
  <div class="compare-cell">
    <p class="fig-label">A line <span class="k">asciichart</span></p>
    {{chart:asciichart:build-duration}}
    <p class="compare-note">An existing library — hand-rolled lines are uglier and less accurate.</p>
  </div>
  <div class="compare-cell">
    <p class="fig-label">Source <span class="k">mermaid</span></p>
    {{chart:mermaid:build-duration}}
    <p class="compare-note">mermaid is text already, so it can be reviewed in a pull request.</p>
  </div>
  <div class="compare-cell">
    <p class="fig-label">SVG <span class="k">draw</span></p>
    {{chart:draw:build-duration}}
    <p class="compare-note">Interactive, with a scale; the data is in the link, so it is reversible.</p>
  </div>
</div>

<p class="fig-note">All four read the same numbers: a high of 8.4, a low of 4.8, 6.6 at the end. <strong>The data itself</strong> — the one document every backend reads · {{datalink:build-duration}}</p>

## Read on

- **[What your numbers can look like](/docs/forms/)** — twelve character charts, picked by the shape of your data
- **[Draw it so nobody reads it wrong](/docs/rules/)** — twelve traps that have bitten us, and the fix for each
- **[One table, into the terminal and the release notes](/docs/practice/)** — real statistics from a Go project, through three places
- **[When characters are not enough](/docs/limits/)** — where it stops working, and what to use there instead

## Use it now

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

> Not on crates.io or npm yet — run it from the source for now.

## The docs
