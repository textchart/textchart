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

const NAMES = {
  bar: '横条',
  stacked: '堆叠条',
  sparkline: '迷你趋势',
  line: '折线',
  dot: '点图',
  heatmap: '热力网格',
  pictogram: '象形图',
  matrix: '状态矩阵',
  gantt: '文本甘特',
  bullet: '子弹图',
  diverging: '发散条',
  funnel: '漏斗',
  boxplot: '箱线图',
  quadrant: '四象限',
};

const ORDER = Object.keys(NAMES);

const specs = readdirSync(DEMOS)
  .filter((f) => f.endsWith('.json'))
  .map((f) => ({ file: f, spec: JSON.parse(readFileSync(join(DEMOS, f), 'utf8')) }))
  .filter((d) => ORDER.includes(d.spec.type));

// one demo per form: the richest one, in a stable order
function weight(d) {
  const s = d.spec;
  return (
    (s.series?.length ?? 0) * 10 +
    (s.data?.length ?? 0) +
    (s.rows?.length ?? 0) +
    (s.tasks?.length ?? 0) +
    (s.points?.length ?? 0) / 10
  );
}
const picked = [];
for (const type of ORDER) {
  const hits = specs.filter((d) => d.spec.type === type);
  if (!hits.length) continue;
  hits.sort((a, b) => weight(b) - weight(a) || a.file.localeCompare(b.file));
  picked.push(hits[0]);
}

function run(args) {
  return execFileSync(bin, args, { encoding: 'utf8' }).trimEnd();
}

const parts = [];
parts.push('## CLI 能画的所有案例');
parts.push('');
parts.push('下面每一段都是这个二进制自己画的，命令与输出一一对应。数据在 [`demos/`](demos/) 里，规格见 [`spec/`](spec/)。');
parts.push('');

for (const { file, spec } of picked) {
  const name = file.replace(/\.json$/, '');
  const form = spec.type;
  parts.push(`### \`${form}\` —— ${NAMES[form]}`);
  parts.push('');
  parts.push('```console');
  parts.push(`$ textchart ${form} demos/${file}`);
  parts.push(run([form, join(DEMOS, file)]));
  parts.push('```');
  parts.push('');
  const block = run([form, join(DEMOS, file)]);
  const emoji = run([form, join(DEMOS, file), '--mode', 'emoji']);
  if (emoji === block) {
    parts.push('emoji 版与字符版相同——这一种靠高度或框线，emoji 没有对应的字形。');
    parts.push('');
  } else {
    parts.push('emoji 版（给表格单元格）：');
    parts.push('');
    parts.push('```text');
    parts.push(emoji);
    parts.push('```');
    parts.push('');
  }
  if (form === 'bar') {
    parts.push('只出条形那一段（表格里的一格）：');
    parts.push('');
    parts.push('```text');
    parts.push(run([form, join(DEMOS, file), '--mode', 'emoji', '--cell']));
    parts.push('```');
    parts.push('');
  }
}

parts.push('### 公共选项');
parts.push('');
parts.push('```console');
parts.push('$ textchart bar --mode emoji   demos/gonet-code-stats.json  # emoji 字形');
parts.push('$ textchart bar --cell        demos/gonet-code-stats.json  # 只出条形');
parts.push('$ textchart bar --mini        demos/gonet-code-stats.json  # 只出形状');
parts.push('$ textchart bar --with-source demos/gonet-code-stats.json  # 图 + 数据原文');
parts.push('$ textchart line --width 60 --height 10 demos/tun-latency.json');
parts.push('$ textchart render demos/gonet-code-stats.json             # 按文档里的 type 画');
parts.push('$ textchart validate demos/gonet-code-stats.json');
parts.push('$ textchart kinds');
parts.push('```');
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
console.log(`README capability section: ${picked.length} forms`);
