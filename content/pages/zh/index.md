---
title: "textchart —— 数据在纯文本里照样有形状"
desc: "图不一定要是图片：需要渲染器的地方用 SVG，终端、日志、git diff、邮件里用字符画，它不需要任何东西就能成立。"
---

<section class="hero">
  <h1>图不一定要是图片<br><span class="accent">数据在纯文本里照样有形状</span></h1>
  <p class="sub">终端、日志、git diff、纯文本邮件里没有渲染器——那里用字符画，它不需要任何东西就能成立。</p>
  <div class="installbox">
    <code>git clone https://github.com/textchart/textchart.github.io</code>
    <button class="copy" data-copy="git clone https://github.com/textchart/textchart.github.io &amp;&amp; cd textchart.github.io/backend &amp;&amp; cargo build --release" data-copied="已复制">复制</button>
  </div>
  <p class="alt-install">还没发布到 crates.io / npm，现在从源码跑：<code>./target/release/textchart render ../demos/gonet-code-stats.json</code></p>
</section>

<div class="hero-points">
  <div class="point"><span class="ic">▚</span>没有渲染器的地方也能画图——字符不需要网络，也不需要浏览器。</div>
  <div class="point"><span class="ic">▚</span>一份数据文档，四个后端读它：SVG、字符、mermaid 源码、折线。</div>
  <div class="point"><span class="ic">▚</span>图旁边永远带着数——字符是有损编码，只剩形状就废了。</div>
</div>

## 同一份数据，四种后端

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

## 一条规矩，贯穿全站

**只放条形、不放数字的地方，AI 就废了。**

字符是有损编码：`🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜` 反推不出 32%。所以每一次画图，旁边都跟着精确值，或者一个能拿到数据的链接。人读形状，AI 读数字，两边都不吃亏。

## 文档
