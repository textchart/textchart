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
  <div class="point"><span class="ic">▚</span>一份数据文档，四个后端读它：SVG、字符、mermaid 源码、折线。</div>
  <div class="point"><span class="ic">▚</span>图旁边永远带着数——字符是有损编码，只剩形状就废了。</div>
</div>

## 同一份数据，四种画法

<p class="fig-note">连续 8 次构建里 <code>tun</code> 套件的测试耗时（示例数据）。四张图读的是同一份文档。</p>

<div class="compare">
  <div class="compare-cell">
    <p class="fig-label">字符 <span class="k">textchart</span></p>
    {{chart:build-duration}}
    <p class="compare-note">只要字符。终端、日志、diff 里原样成立。</p>
  </div>
  <div class="compare-cell">
    <p class="fig-label">折线 <span class="k">asciichart</span></p>
    {{chart:asciichart:build-duration}}
    <p class="compare-note">现成的库，别手搓——手搓的既丑又不准。</p>
  </div>
  <div class="compare-cell">
    <p class="fig-label">源码 <span class="k">mermaid</span></p>
    {{chart:mermaid:build-duration}}
    <p class="compare-note">mermaid 本身就是文本，能进 PR review 看 diff。</p>
  </div>
  <div class="compare-cell">
    <p class="fig-label">SVG <span class="k">draw</span></p>
    {{chart:draw:build-duration}}
    <p class="compare-note">能交互、能刻度；数据在链接里，可逆。</p>
  </div>
</div>

<p class="fig-note">四份输出的数字是同一份：最高 8.4，最低 4.8，末尾 6.6。<strong>数据本身</strong>（能喂给所有后端的那份文档）· {{datalink:build-duration}}</p>

## 往下读

- **[[字符能画什么](/zh/docs/forms/)]] —— 手里有一堆数，能画成哪几种样子，各自适合什么数据
- **[画得对，读者才不会看错](/zh/docs/rules/)** —— 十二条真咬过人的坑，和它们各自的解法
- **[一张表，进终端也进 release notes](/zh/docs/practice/)** —— 同一个 Go 项目的真实统计怎么走三个地方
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
