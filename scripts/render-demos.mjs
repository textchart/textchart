/**
 * Render every spec in demos/ with the character backend and write the result
 * to demos/out/<name>.txt.
 *
 * The committed snapshots are what the site serves; the CI job re-renders them
 * and fails if they drifted, so a page can never show a chart the backend
 * would not draw today.
 */
import { readFileSync, writeFileSync, mkdirSync, readdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const DEMOS = join(ROOT, 'demos');
const OUT = join(DEMOS, 'out');

function findBinary() {
  const candidates = [
    join(ROOT, 'backend/target/release/textchart'),
    join(ROOT, 'backend/target/debug/textchart'),
    join(ROOT, 'target/release/textchart'),
    join(ROOT, 'target/debug/textchart'),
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

mkdirSync(OUT, { recursive: true });

const specs = readdirSync(DEMOS)
  .filter((f) => f.endsWith('.json'))
  .sort();

let count = 0;
for (const file of specs) {
  const name = file.replace(/\.json$/, '');
  const out = execFileSync(bin, ['apply', join(DEMOS, file)], { encoding: 'utf8' });
  writeFileSync(join(OUT, `${name}.txt`), out.trimEnd() + '\n');
  // the shape alone, for the gallery: no value columns, no legend
  const mini = execFileSync(bin, ['apply', join(DEMOS, file), '--mini'], { encoding: 'utf8' });
  writeFileSync(join(OUT, `${name}.mini.txt`), mini.trimEnd() + '\n');
  // the same chart drawn with emoji
  const emoji = execFileSync(bin, ['apply', join(DEMOS, file), '--mode', 'emoji'], { encoding: 'utf8' });
  writeFileSync(join(OUT, `${name}.emoji.txt`), emoji.trimEnd() + '\n');
  // the bar alone, for a table cell that has its own columns
  const cell = execFileSync(bin, ['apply', join(DEMOS, file), '--mode', 'emoji', '--cell'], { encoding: 'utf8' });
  writeFileSync(join(OUT, `${name}.cell.txt`), cell.trimEnd() + '\n');
  // the same series as a line chart — the backend draws it, with the
  // asciigraph algorithm ported into it
  const spec = JSON.parse(readFileSync(join(DEMOS, file), 'utf8'));
  if (spec.series?.length) {
    const line = execFileSync(bin, ['apply', join(DEMOS, file), '--type', 'line'], { encoding: 'utf8' });
    writeFileSync(join(OUT, `${name}.line.txt`), line.trimEnd() + '\n');
  }
  count += 1;
}

// the capability section: every form, with the output the backend gives.
// one source of truth — the README and the site page both take it from here,
// so neither can promise more than the binary can do.
// the form, its name in both languages, and the fields the document needs
const FORMS = [
  ['bar', '横条', 'Bar', '`data`'],
  ['stacked', '堆叠条', 'Stacked bar', '`data`'],
  ['sparkline', '迷你趋势', 'Sparkline', '`series`'],
  ['line', '折线', 'Line', '`series`'],
  ['dot', '点图', 'Dot plot', '`points`'],
  ['heatmap', '热力网格', 'Heatmap', '`rows`'],
  ['pictogram', '象形图', 'Pictogram', '`rows`'],
  ['matrix', '状态矩阵', 'State matrix', '`rows` + `cols` + `cells`'],
  ['gantt', '文本甘特', 'Text gantt', '`tasks` + `scale`'],
  ['bullet', '子弹图', 'Bullet graph', '`rows`'],
  ['diverging', '发散条', 'Diverging bar', '`data`'],
  ['funnel', '漏斗', 'Funnel', '`data`'],
  ['boxplot', '箱线图', 'Box plot', '`rows`'],
  ['quadrant', '四象限', 'Quadrant', '`items`'],
];

const weight = (spec) =>
  (spec.series?.length ?? 0) * 10 +
  (spec.data?.length ?? 0) +
  (spec.rows?.length ?? 0) +
  (spec.tasks?.length ?? 0) +
  (spec.points?.length ?? 0) / 10;

const allSpecs = readdirSync(DEMOS)
  .filter((f) => f.endsWith('.json'))
  .map((f) => ({ file: f, spec: JSON.parse(readFileSync(join(DEMOS, f), 'utf8')) }));

const sections = [];
const sectionsZh = [];
for (const [form, nameZh, nameEn, fields] of FORMS) {
  const hits = allSpecs.filter((d) => d.spec.type === form);
  if (!hits.length) continue;
  hits.sort((a, b) => weight(b.spec) - weight(a.spec) || a.file.localeCompare(b.file));
  const demo = hits[0];
  const path = `demos/${demo.file}`;
  const plain = execFileSync(bin, ['apply', join(DEMOS, demo.file)], { encoding: 'utf8' }).trimEnd();
  const emoji = execFileSync(bin, ['apply', join(DEMOS, demo.file), '--mode', 'emoji'], {
    encoding: 'utf8',
  }).trimEnd();
  // the command is highlighted; the output is plain text — a chart is not
  // source code, and the colours would only get in the way
  const block = (name, doc) =>
    `#### \`${form}\` —— ${name}\n\n` +
      `${doc}\n\n` +
      '```console\n' +
      `$ textchart apply ${path}\n` +
      '```\n\n' +
      `<pre class="chart"><code>${plain}\n</code></pre>\n`;
  const emojiBlock = (label, same) =>
    emoji !== plain
      ? `${label}\n\n<pre class="chart"><code>${emoji}\n</code></pre>\n`
      : `${same}\n`;

  sections.push(
    block(nameEn, `The document wants: ${fields}`) +
      emojiBlock('Emoji version:', 'The emoji version is the same — this shape is carried by height or by box drawing, and emoji has no glyph for that.'),
  );
  sectionsZh.push(
    block(nameZh, `文档要什么：${fields}`) +
      emojiBlock('emoji 版：', 'emoji 版与字符版相同——这一种靠高度或框线，emoji 没有对应的字形。'),
  );
}
writeFileSync(join(OUT, 'capabilities.md'), sections.join('\n'));
writeFileSync(join(OUT, 'capabilities.zh.md'), sectionsZh.join('\n'));

console.log(`rendered ${count} demos with ${bin}`);
