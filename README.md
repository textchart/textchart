# textchart.github.io

The textchart site, the spec, and the character backend.

- https://textchart.github.io — the site
- [`spec/`](spec/) — the spec: `textchart/v1`, one JSON document, several backends
- [`backend/`](backend/) — the character backend (Rust): a spec in, characters out
- [`demos/`](demos/) — example documents, and the rendered output the site serves

## The shape of it

```
content/docs/<lang>/<slug>.md   the pages          ──▶ docs/<slug>/index.html
content/pages/<lang>/index.md   the landing page   ──▶ index.html
src/layout.html, src/style.css  the chrome
src/site.json                   nav, groups, repo
scripts/build.mjs               the only producer of the pages
scripts/render-demos.mjs        renders every spec in demos/ with the backend
backend/                        the character backend (Rust)
```

A page does not contain a chart. It asks for one by name:

```markdown
{{demo:gonet-code-stats}}       the characters, from the backend
{{draw:gonet-code-stats}}       the SVG of the same document
{{spec:gonet-code-stats}}       the document itself
{{asciichart:gonet-code-stats}} the line chart, from the npm library
```

The build puts the backend's real output there, so a page cannot show a chart
the backend would not draw today. CI re-renders the demos and fails if the
committed snapshots drifted.

## Build

```bash
npm install
cargo build --release --manifest-path backend/Cargo.toml
npm run demo     # demos/*.json -> demos/out/*.txt
npm run build    # -> the site, into the repository root
```

Set `TEXTCHART_OUT` to write the site somewhere else — CI builds into `out/`
and hands that to GitHub Pages.

## Deploy

`.github/workflows/pages.yml` builds and deploys on every push to `main`.
The repository root is the source of truth; the built site is an artifact, not
a commit.

## The backend

```console
$ cargo test --manifest-path backend/Cargo.toml
$ cargo run --manifest-path backend/Cargo.toml -- bar demos/gonet-code-stats.json
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

Every form has its own subcommand — `bar`, `stacked`, `sparkline`, `line`,
`dot`, `heatmap`, `pictogram`, `matrix`, `gantt`, `bullet`, `diverging`,
`funnel`, `boxplot` — and `render` draws the shape the document asks for.

`--mode emoji` swaps the block glyphs for emoji (for table cells), `--cell`
prints the bar alone, `--mini` prints the shape alone, `--with-source`
appends the source document, `validate` checks a spec without drawing it.

The line chart is the asciigraph algorithm, ported into `backend/src/line.rs`;
a test holds the output character-for-character against the original.

## License

MIT.
