/**
 * Generate the README's capability section: every form the CLI can draw, with
 * the output the CLI actually produces.
 *
 * The section is written between two markers, so it can be regenerated and
 * compared — a page that promises a chart the CLI cannot draw is a bug.
 */
import { readFileSync, writeFileSync, readdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const DEMOS = join(ROOT, 'demos');
const README = join(ROOT, 'README.md');

const BEGIN = '<!-- BEGIN: capability -->';
const END = '<!-- END: capability -->';

function findBinary() {
  const candidates = [
    join(ROOT, 'backend/target/release/textchart'),
    join(ROOT, 'backend/target/debug/textchart'),
  ];
  for (const c of candidates) if (existsSync(c)) return c;
  return null;
}

const bin = findBinary();
if (!bin) {
  console.error('no textchart binary found — build it first:');
  console.error('  cargo build --release --manifest-path backend/Cargo.toml');
  process.exit(1);
}

const parts = [];
parts.push('## Everything it can draw');
parts.push('');
parts.push('```console');
parts.push('$ cargo install textchart');
parts.push('$ textchart apply demos/gonet-code-stats.json');
parts.push('$ textchart bar --item dev=10192 --item test=12841');
parts.push('```');
parts.push('');
parts.push('Two paths: `apply` draws a document — its `type` says which shape. A form subcommand takes the data as flags, which is what a script wants: no file, no temporary directory. Every form has its own data flags; the table above lists them.');
parts.push('');
parts.push('### The forms');
parts.push('');
parts.push(
  readFileSync(join(DEMOS, 'out', 'capabilities.md'), 'utf8').trimEnd(),
);
parts.push('');
parts.push('### The flags');
parts.push('');
parts.push('| flag | what it does |');
parts.push('|---|---|');
parts.push('| `--mode block\\|emoji` | block glyphs (safe in a code block) or emoji (for a table cell) |');
parts.push('| `--width N` | the width of the drawn area, in cells |');
parts.push('| `--height N` | the rows of a line chart, or of a quadrant grid |');
parts.push('| `--cell` | the bar glyphs only — for a table cell that has its own columns |');
parts.push('| `--mini` | the shape only: no value columns, no legend |');
parts.push('| `--with-source` | the chart and the document it came from |');
parts.push('| `--no-legend` | leave the legend out |');
parts.push('| `--title TEXT` | the caption |');
parts.push('| `--max N` | the upper bound of the value axis |');
parts.push('');
parts.push('```console');
parts.push('$ textchart apply --mode emoji   demos/gonet-code-stats.json  # emoji glyphs');
parts.push('$ textchart apply --cell        demos/gonet-code-stats.json  # the bar alone');
parts.push('$ textchart apply --mini        demos/gonet-code-stats.json  # the shape alone');
parts.push('$ textchart apply --with-source demos/gonet-code-stats.json  # the chart and the data');
parts.push('$ textchart line --series "tun=4.1,4.6,5.0,4.2" --width 60 --height 10');
parts.push('$ textchart apply demos/gonet-code-stats.json             # the shape in the document');
parts.push('$ textchart validate demos/gonet-code-stats.json');
parts.push('$ textchart kinds');
parts.push('```');
parts.push('');
parts.push('### What the output always does');
parts.push('');
parts.push('1. **The numbers travel with the chart.** A bar has no scale, so the exact value goes with it; a sparkline shows a shape, so the last value and the range go with it.');
parts.push('2. **Colour is never the only encoding.** Every glyph set comes with a legend; the state shapes carry a symbol as well.');
parts.push('3. **Discrete data is not connected.** A scatter plot is dots; a line between them would be a claim the data does not make.');
parts.push('4. **A share too small to see is still a share.** A non-zero value always gets at least one cell.');
parts.push('');
parts.push('### What it refuses');
parts.push('');
parts.push('| it says | why |');
parts.push('|---|---|');
parts.push('| `unknown type "heatmap"` | it lists the types it can draw |');
parts.push('| `the document has no "type"` | name the shape — the document\'s `type`, or a form subcommand |');
parts.push('| `heatmap levels must be 1..=4` | two levels sharing a glyph is a lie |');
parts.push('| `quadrant needs "items"` | it names the field it needs |');
parts.push('');
parts.push('A gantt task without a fixed date is not drawn at all — the output says how many it skipped.');
parts.push('');
parts.push('### The spec');
parts.push('');
parts.push('`textchart/v1` is one JSON document that several backends read: the characters here, SVG through [draw](https://x-cmd.com/draw) (`?d=`), mermaid source. The data half is a restricted profile of draw\'s payload; the extension half covers the shapes draw has no type for.');
parts.push('');
parts.push('- Specification: [`spec/README.md`](https://github.com/textchart/textchart/blob/main/spec/README.md)');
parts.push('- Example documents: [`demos/`](https://github.com/textchart/textchart/tree/main/demos/)');
parts.push('');

const section = parts.join('\n');
const readme = readFileSync(README, 'utf8');
const begin = readme.indexOf(BEGIN);
const end = readme.indexOf(END);
if (begin === -1 || end === -1) {
  console.error('the README has no capability markers');
  process.exit(1);
}
const next =
  readme.slice(0, begin + BEGIN.length) + '\n\n' + section + '\n' + readme.slice(end);
writeFileSync(README, next);
console.log('README capability section written');
