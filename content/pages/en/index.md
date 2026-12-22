---
title: "textchart — data keeps its shape in plain text"
desc: "A chart does not have to be a picture: SVG where there is a renderer, characters in terminals, logs, diffs and mail, where nothing needs to load."
---

<section class="hero">
  <h1>A chart does not have to be a picture<br><span class="accent">Data keeps its shape in plain text</span></h1>
  <p class="sub">Terminals, logs, git diffs and plain-text mail have no renderer — there you draw with characters, and it holds up with nothing loaded.</p>
  <div class="installbox">
    <code>git clone https://github.com/textchart/textchart.github.io</code>
    <button class="copy" data-copy="git clone https://github.com/textchart/textchart.github.io &amp;&amp; cd textchart.github.io/backend &amp;&amp; cargo build --release" data-copied="Copied">Copy</button>
  </div>
  <p class="alt-install">Not on crates.io or npm yet — run it from the source: <code>./target/release/textchart render ../demos/gonet-code-stats.json</code></p>
</section>

<div class="hero-points">
  <div class="point"><span class="ic">▚</span>You can draw where there is no renderer — characters need no network and no browser.</div>
  <div class="point"><span class="ic">▚</span>One data document, four backends reading it: SVG, characters, mermaid source, a line.</div>
  <div class="point"><span class="ic">▚</span>The numbers always travel next to the chart — characters are lossy, and a shape alone is useless.</div>
</div>

## One dataset, four backends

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

## One rule runs through all of it

**A bar with no numbers next to it is useless to an agent.**

Characters are a lossy encoding: `🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜` does not decode back into 32%. So every drawing here carries its exact values, or a link that gets you the data. People read the shape, agents read the numbers, and neither has to guess.

## The docs
