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
  const out = execFileSync(bin, ['render', join(DEMOS, file)], { encoding: 'utf8' });
  writeFileSync(join(OUT, `${name}.txt`), out.trimEnd() + '\n');
  // the shape alone, for the gallery: no value columns, no legend
  const mini = execFileSync(bin, ['render', join(DEMOS, file), '--mini'], { encoding: 'utf8' });
  writeFileSync(join(OUT, `${name}.mini.txt`), mini.trimEnd() + '\n');
  // the same chart drawn with emoji
  const emoji = execFileSync(bin, ['render', join(DEMOS, file), '--mode', 'emoji'], { encoding: 'utf8' });
  writeFileSync(join(OUT, `${name}.emoji.txt`), emoji.trimEnd() + '\n');
  // the bar alone, for a table cell that has its own columns
  const cell = execFileSync(bin, ['render', join(DEMOS, file), '--mode', 'emoji', '--cell'], { encoding: 'utf8' });
  writeFileSync(join(OUT, `${name}.cell.txt`), cell.trimEnd() + '\n');
  // the same series as a line chart — the backend draws it, with the
  // asciigraph algorithm ported into it
  const spec = JSON.parse(readFileSync(join(DEMOS, file), 'utf8'));
  if (spec.series?.length) {
    const line = execFileSync(bin, ['line', join(DEMOS, file)], { encoding: 'utf8' });
    writeFileSync(join(OUT, `${name}.line.txt`), line.trimEnd() + '\n');
  }
  count += 1;
}

console.log(`rendered ${count} demos with ${bin}`);
