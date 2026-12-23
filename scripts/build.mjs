/**
 * Build the textchart.github.io pages from Markdown sources.
 *
 *   content/docs/<lang>/<slug>.md    ->  docs/<slug>/index.html
 *                                           zh/docs/<slug>/index.html
 *   content/pages/<lang>/index.md    ->  index.html / zh/index.html
 *   src/layout.html + src/style.css  ->  the chrome every page wears
 *   src/site.json                    ->  site constants (nav, groups, repo)
 *
 * Output lands in the served root (GitHub Pages serves this repo root), so
 * the Markdown sources and the build script sit next to the pages they
 * produce. robots.txt keeps /content/, /src/ and /scripts/ out of the index.
 */
import { readFileSync, writeFileSync, mkdirSync, readdirSync, statSync, copyFileSync, rmSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import matter from 'gray-matter';
import MarkdownIt from 'markdown-it';
import { createHighlighter } from 'shiki';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const SITE = process.env.TEXTCHART_SITE || 'https://textchart.github.io';
const OUT = process.env.TEXTCHART_OUT || ROOT;

const site = JSON.parse(readFileSync(join(ROOT, 'src/site.json'), 'utf8'));
const layout = readFileSync(join(ROOT, 'src/layout.html'), 'utf8');
const css = readFileSync(join(ROOT, 'src/style.css'), 'utf8');

const LANGS = {
  en: { htmlLang: 'en', ogLocale: 'en_US', alt: 'zh', dir: '', label: 'English' },
  zh: { htmlLang: 'zh-Hans', ogLocale: 'zh_CN', alt: 'en', dir: '/zh', label: '中文' },
};

const ORG = {
  '@type': 'Organization',
  '@id': `${SITE}/#app`,
  name: site.name,
  url: `${SITE}/`,
};

// ---------------------------------------------------------------- markdown

const highlighter = await createHighlighter({
  themes: ['github-dark'],
  langs: ['bash', 'yaml', 'json', 'text'],
});

const LANG_ALIAS = { sh: 'bash', shell: 'bash', console: 'bash', zsh: 'bash', yml: 'yaml' };

const md = new MarkdownIt({
  html: true,
  linkify: true,
  typographer: false,
  highlight(code, lang) {
    const l = LANG_ALIAS[lang] || lang;
    const known = highlighter.getLoadedLanguages().includes(l);
    return highlighter.codeToHtml(code, {
      lang: known ? l : 'text',
      theme: 'github-dark',
    });
  },
});

// tables scroll on their own instead of stretching the page
md.renderer.rules.table_open = () => '<div class="tablewrap"><table>';
md.renderer.rules.table_close = () => '</table></div>';

// heading anchors: ## Title -> <h2 id="title" tabindex="-1">
md.core.ruler.push('heading_anchor', (state) => {
  const seen = new Map();
  state.tokens.forEach((tok, i) => {
    if (tok.type !== 'heading_open') return;
    const inline = state.tokens[i + 1];
    const text = inline.content || '';
    let id = text.toLowerCase().trim().replace(/[^\p{L}\p{N}\s-]/gu, '').replace(/\s+/g, '-');
    const n = seen.get(id) || 0;
    seen.set(id, n + 1);
    if (n) id = `${id}-${n}`;
    tok.attrSet('id', id);
    tok.attrSet('tabindex', '-1');
  });
});

// ---------------------------------------------------------------- sources

/**
 * The site's charts are not hand-written: a page asks for a demo by name and
 * the build puts the backend's own output there. `{{demo:x}}` is the character
 * rendering, `{{draw:x}}` the SVG of the same document, `{{spec:x}}` the
 * document itself.
 */
const DEMOS = join(ROOT, 'demos');

function demoSpec(name) {
  const file = join(DEMOS, `${name}.json`);
  if (!existsSync(file)) return null;
  return JSON.parse(readFileSync(file, 'utf8'));
}

function demoOutput(name, variant = '') {
  const file = join(DEMOS, 'out', variant ? `${name}.${variant}.txt` : `${name}.txt`);
  if (!existsSync(file)) return null;
  return readFileSync(file, 'utf8').trimEnd();
}

/**
 * The draw payload of the same document. The two sides spell a few shapes
 * differently: a sparkline is draw's line, a stacked bar is draw's pie, and
 * draw's line wants its x labels named.
 */
function toDraw(spec) {
  const { type, spec: _version, ...rest } = spec;
  if (type === 'sparkline') {
    const values = rest.series?.[0]?.values ?? [];
    const labels = rest.labels ?? values.map((_, i) => String(i + 1));
    return { type: 'line', payload: { title: rest.title, labels, series: rest.series } };
  }
  if (type === 'stacked') return { type: 'pie', payload: { title: rest.title, data: rest.data } };
  if (type === 'dot') return { type: 'scatter', payload: { title: rest.title, points: rest.points } };
  return { type, payload: rest };
}

function drawUrl(name) {
  const spec = demoSpec(name);
  if (!spec) return null;
  const { type, payload } = toDraw(spec);
  const data = encodeURIComponent(JSON.stringify(payload));
  // the site has one colour scheme, so the chart comes in that scheme
  return `https://x-cmd.com/draw?type=${encodeURIComponent(type)}&scheme=light&d=${data}`;
}

/**
 * The mermaid source of the same document, generated here so it cannot drift
 * away from the numbers the other backends show.
 */
function mermaidSource(name) {
  const spec = demoSpec(name);
  if (!spec) return null;
  const title = (spec.title || name).replace(/"/g, "'");
  if (spec.type === 'sparkline') {
    const s = spec.series?.[0];
    if (!s) return null;
    const labels = spec.labels ?? s.values.map((_, i) => String(i + 1));
    const max = Math.ceil(Math.max(...s.values) * 1.2);
    return [
      'xychart-beta',
      `    title "${title}"`,
      `    x-axis [${labels.map((l) => `"${l}"`).join(', ')}]`,
      `    y-axis "min" 0 --> ${max}`,
      `    line [${s.values.join(', ')}]`,
    ].join('\n');
  }
  if (spec.type === 'bar') {
    const max = Math.ceil(Math.max(...spec.data.map((d) => d.value)) * 1.2);
    return [
      'xychart-beta',
      `    title "${title}"`,
      `    x-axis [${spec.data.map((d) => `"${d.label}"`).join(', ')}]`,
      `    y-axis "value" 0 --> ${max}`,
      `    bar [${spec.data.map((d) => d.value).join(', ')}]`,
    ].join('\n');
  }
  return null;
}

/**
 * A link to the document itself. A chart that carries no numbers needs this
 * next to it — the numbers are in the document, not in the picture.
 */
function datalink(name) {
  const spec = demoSpec(name);
  if (!spec) return null;
  return `https://github.com/textchart/textchart.github.io/blob/main/demos/${name}.json`;
}

function expand(content, lang = 'en') {
  content = content.replace(/\{\{datalink:([a-z0-9-]+)\}\}/g, (_, name) => {
    const url = datalink(name);
    if (!url) return `<!-- missing datalink: ${name} -->`;
    return `<a class="datalink" href="${url}">数据原文</a>`;
  });

  // {{fig:<backend>:<name>}}      a figure with a caption
  // {{chart:<backend>:<name>}}    the same, bare — for grids
  // {{fig:<name>::<caption>}}     a caption of your own
  return content.replace(
    /\{\{(fig|chart|capabilities)(?::(demo|emoji|cell|line|mermaid|draw|spec))?(?::([a-z0-9-]+))?(?:::([^}]+))?\}\}/g,
    (_, kind, backend, name, caption) => {
      if (kind === 'capabilities') {
        // the shared capability section, written by the demo renderer
        const file = join(DEMOS, 'out', lang === 'zh' ? 'capabilities.zh.md' : 'capabilities.md');
        if (!existsSync(file)) return '<!-- missing capability section -->';
        return readFileSync(file, 'utf8').trimEnd();
      }
      if (!name) return '';
      backend = backend || 'demo';
      // the third slot is either a caption of your own, or "mini" (the shape
      // alone, for an index of forms)
      const mini = caption === 'mini';
      const cap = mini
        ? null
        : caption || (backend === 'spec' ? null : demoSpec(name)?.title || null);

      if (backend === 'mermaid') {
        const out = mermaidSource(name);
        if (out === null) return `<!-- missing mermaid source: ${name} -->`;
        return wrap(kind, cap, `<div class="fig-body fig-body--source"><pre class="chart"><code>${esc(out)}</code></pre></div>`);
      }

      if (backend === 'draw') {
        const url = drawUrl(name);
        if (!url) return `<!-- missing draw url: ${name} -->`;
        const spec = demoSpec(name);
        const alt = esc(spec.title || name);
        return wrap(kind, cap, `<div class="fig-body fig-body--img"><img src="${url}" alt="${alt}" width="480" height="360" loading="lazy"></div>`);
      }

      if (backend === 'spec') {
        const spec = demoSpec(name);
        if (!spec) return `<!-- missing spec: ${name} -->`;
        return wrap(kind, cap, `<div class="fig-body"><pre class="chart"><code>${esc(JSON.stringify(spec, null, 2))}</code></pre></div>`);
      }

      let out = demoOutput(name, backend === 'emoji' ? 'emoji' : backend === 'cell' ? 'cell' : backend === 'line' ? 'line' : mini ? 'mini' : '');
      // a table cell holds one row of the bar — pick it by index
      if (backend === 'cell' && /^[0-9]+$/.test(caption || '')) {
        out = (out || '').split('\n')[Number(caption)] || '';
      }
      if (out === null) return `<!-- missing ${backend}: ${name} -->`;
      return wrap(kind, cap, `<div class="fig-body"><pre class="chart"><code>${esc(out)}</code></pre></div>`);
    },
  );
}

/** A chart is a figure with a caption; `chart` is the bare body. */
function wrap(kind, caption, body) {
  if (kind === 'chart') return body;
  if (!caption) return `<figure class="fig">\n  ${body}\n</figure>`;
  return `<figure class="fig">\n  <figcaption class="fig-head"><span class="fig-label">${esc(caption)}</span></figcaption>\n  ${body}\n</figure>`;
}

function isoDate(value) {
  if (!value) return '';
  if (value instanceof Date) return value.toISOString().slice(0, 10);
  return String(value).slice(0, 10);
}

function outlineOf(html) {
  return [...html.matchAll(/<h([23])[^>]*\sid="([^"]+)"[^>]*>([\s\S]*?)<\/h\1>/g)].map((m) => ({
    id: m[2],
    text: m[3].replace(/<[^>]+>/g, ''),
    level: Number(m[1]),
  }));
}

function loadDocs(lang) {
  const dir = join(ROOT, 'content/docs', lang);
  if (!existsSync(dir)) return [];
  return readdirSync(dir)
    .filter((f) => f.endsWith('.md'))
    .map((f) => {
      const file = join(dir, f);
      const { data, content } = matter(readFileSync(file, 'utf8'));
      const html = md.render(expand(content, lang));
      return {
        lang,
        stem: f.replace(/\.md$/, ''),
        file,
        mtime: statSync(file).mtime,
        title: data.title || site.name,
        desc: data.desc || '',
        date: isoDate(data.date),
        group: data.group || 'guide',
        order: Number(data.order ?? 100),
        html,
        outline: outlineOf(html),
      };
    })
    .sort((a, b) => a.order - b.order || a.stem.localeCompare(b.stem));
}

const docs = { en: loadDocs('en'), zh: loadDocs('zh') };
const byStem = {
  en: new Map(docs.en.map((p) => [p.stem, p])),
  zh: new Map(docs.zh.map((p) => [p.stem, p])),
};

// ---------------------------------------------------------------- chrome

function esc(s) {
  return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

function urlFor(lang, stem) {
  return `${SITE}${LANGS[lang].dir}/docs/${stem}/`;
}

function docsUrl(lang) {
  return `${SITE}${LANGS[lang].dir}/docs/`;
}

function homeUrl(lang) {
  return `${SITE}${LANGS[lang].dir}/`;
}

const ICONS = {
  home: '<svg class="ic" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><path d="M2.5 7 8 2.5 13.5 7v6.5a1 1 0 0 1-1 1h-3V10h-4v4.5h-3a1 1 0 0 1-1-1z" stroke-linejoin="round"/></svg>',
  list: '<svg class="ic" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><path d="M5.5 4h8M5.5 8h8M5.5 12h8M2.5 4h.01M2.5 8h.01M2.5 12h.01" stroke-linecap="round"/></svg>',
};

const CHEV = '<svg class="chev" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="m6 4 4 4-4 4" stroke-linecap="round" stroke-linejoin="round"/></svg>';

/**
 * The left sidebar is the site nav tree only (mod-style: pages + collapsible
 * groups). Its shape never changes between pages, so clicking a menu entry
 * never moves the menu. The page outline lives in the right column.
 */
function sidebarHtml(lang, currentStem, currentPath) {
  const dir = LANGS[lang].dir;
  const homeHref = dir ? '/zh/' : '/';
  const docsHref = dir ? '/zh/docs/' : '/docs/';

  const n = [];
  const homeCur = currentPath === homeHref;
  n.push(`    <a class="item lvl1${homeCur ? ' current' : ''}" href="${homeHref}">${ICONS.home}${lang === 'zh' ? '首页' : 'Home'}</a>`);
  const docsCur = currentPath === docsHref;
  n.push(`    <a class="item lvl1${docsCur ? ' current' : ''}" href="${docsHref}">${ICONS.list}${lang === 'zh' ? '文档' : 'Docs'}</a>`);
  for (const g of site.groups) {
    const items = docs[lang].filter((x) => x.group === g.id);
    n.push(`    <button class="item group" data-group="${g.id}" aria-expanded="true">${CHEV}<span>${esc(g[lang])}</span></button>`);
    for (const p of items) {
      const cur = p.stem === currentStem;
      n.push(`    <a class="item lvl2${cur ? ' current' : ''}" href="${dir}/docs/${p.stem}/">${esc(p.title)}</a>`);
    }
  }
  n.push(`    <div class="sep"></div>`);
  n.push(`    <p class="grouplabel">${esc(lang === 'zh' ? '项目' : 'Project')}</p>`);
  for (const l of site.project[lang]) {
    n.push(`    <a class="item lvl1 ext" href="${l.href}">${esc(l.label)}</a>`);
  }
  return n.join('\n'); // the layout already wraps this in <nav class="side-nav">
}

/** The right column: the outline of the current page. */
function outlineHtml(outline) {
  const out = [];
  for (const h of outline || []) {
    out.push(`      <a class="item anchor${h.level === 3 ? ' sub' : ''}" href="#${h.id}">${esc(h.text)}</a>`);
  }
  return out.join('\n');
}

function navHtml(lang, currentHref) {
  return site.nav[lang]
    .map((l) => {
      const cur = l.href === currentHref ? ' aria-current="page"' : '';
      return `    <a href="${l.href}"${cur}>${esc(l.label)}</a>`;
    })
    .join('\n');
}

function fill(tpl, vars) {
  return tpl.replace(/\{\{(\w+)\}\}/g, (_, k) => (k in vars ? vars[k] : ''));
}

function page({ lang, stem, title, desc, body, jsonld, ogType, canonical, altCanonical, currentHref, currentPath, navw, sidebarOutline }) {
  const L = LANGS[lang];
  const altUrl = altCanonical || urlFor(L.alt, stem);
  const sw = site.switch[lang];
  const vars = {
    htmlLang: L.htmlLang,
    title: esc(title),
    desc: esc(desc),
    canonical: canonical || urlFor(lang, stem),
    altCanonical: altUrl,
    altHtmlLang: LANGS[L.alt].htmlLang,
    xDefaultCanonical: canonical || urlFor('en', stem),
    ogType,
    ogLocale: L.ogLocale,
    ogLocaleAlt: LANGS[L.alt].ogLocale,
    jsonld,
    body,
    sidebar: sidebarHtml(lang, stem, currentPath),
    outline: outlineHtml(sidebarOutline),
    outlineTitle: lang === 'zh' ? '本页' : 'On this page',
    product: site.product[lang],
    nav: navHtml(lang, currentHref),
    site: SITE,
    repo: site.repo,
    homeHref: L.dir ? '/zh/' : '/',
    docsHref: L.dir ? '/zh/docs/' : '/docs/',
    docsLabel: lang === 'zh' ? '文档' : 'Docs',
    switchHref: altUrl,
    switchLabel: sw.label,
    switchHreflang: sw.hreflang,
    switchAria: sw.aria,
    toggleAria: lang === 'zh' ? '展开或收起侧栏' : 'Toggle sidebar',
    skipLabel: lang === 'zh' ? '跳到正文' : 'Skip to content',
    navLabel: lang === 'zh' ? '主导航' : 'Main',
    sidebarLabel: lang === 'zh' ? '侧栏目录' : 'Sidebar',
    resizeLabel: lang === 'zh' ? '拖动调整侧栏宽度（左右方向键也可）' : 'Resize the sidebar (arrow keys work too)',
    adSlot: site.ad.slot,
    navw: String(navw || 272),
  };
  return fill(layout, vars);
}

function jsonLd(obj) {
  return JSON.stringify(obj, null, 2).replace(/</g, '\\u003c');
}

// ---------------------------------------------------------------- doc index

function docListHtml(lang, groups) {
  const L = LANGS[lang];
  const blocks = [];
  for (const g of site.groups) {
    if (groups && !groups.includes(g.id)) continue;
    const items = docs[lang].filter((p) => p.group === g.id);
    if (!items.length) continue;
    blocks.push(`  <p class="groupname">${esc(g[lang])}</p>
  <ul class="postlist">
${items
  .map(
    (p) => `    <li>
      <div class="post">
        <h2><a href="${L.dir}/docs/${p.stem}/">${esc(p.title)}</a></h2>
        <p>${esc(p.desc)}</p>
      </div>
    </li>`,
  )
  .join('\n')}
  </ul>`);
  }
  return blocks.join('\n');
}

function docIndexPage(lang) {
  const L = LANGS[lang];
  const indexOutline = site.groups.map((g) => ({ id: 'group-' + g.id, text: g[lang], level: 2 }));
  const title = lang === 'zh' ? '文档' : 'Docs';
  const desc =
    lang === 'zh'
      ? '数据在文本里怎么活下来：形式目录、选后端的顺序、实战例子与踩过的坑。'
      : 'How data survives in text: the catalog of forms, how to pick a backend, worked examples, and the traps.';
  const body = `<article class="prose">
  <h1>${esc(title)}</h1>
  <p class="meta">${docs[lang].length} ${lang === 'zh' ? '篇文档' : 'documents'} · ${esc(site.tagline[lang])}</p>
${docListHtml(lang, null)}
</article>`;
  const ld = {
    '@context': 'https://schema.org',
    '@graph': [
      ORG,
      {
        '@type': 'CollectionPage',
        '@id': `${docsUrl(lang)}#collection`,
        url: docsUrl(lang),
        name: `textchart ${title}`,
        inLanguage: lang,
        description: desc,
        publisher: { '@id': `${SITE}/#app` },
        hasPart: docs[lang].map((p) => ({
          '@type': 'TechArticle',
          '@id': `${urlFor(lang, p.stem)}#doc`,
          headline: p.title,
          description: p.desc,
          url: urlFor(lang, p.stem),
          author: { '@id': `${SITE}/#app` },
        })),
      },
    ],
  };
  return page({
    lang,
    stem: 'index',
    title,
    desc,
    body,
    jsonld: jsonLd(ld),
    ogType: 'website',
    canonical: docsUrl(lang),
    altCanonical: docsUrl(L.alt),
    currentHref: L.dir ? '/zh/docs/' : '/docs/',
    currentPath: L.dir ? '/zh/docs/' : '/docs/',
    sidebarOutline: indexOutline,
  });
}

// ---------------------------------------------------------------- articles

function docPage(lang, p) {
  const L = LANGS[lang];
  const url = urlFor(lang, p.stem);
  const list = docs[lang];
  const idx = list.findIndex((x) => x.stem === p.stem);
  const prev = idx > 0 ? list[idx - 1] : null;
  const next = idx >= 0 && idx < list.length - 1 ? list[idx + 1] : null;

  const nav = [];
  nav.push(`  <a class="back" href="${L.dir}/docs/">${lang === 'zh' ? '← 返回文档' : '← Back to the docs'}</a>`);
  if (prev) {
    nav.push(
      `  <a href="${L.dir}/docs/${prev.stem}/"><span class="k">${lang === 'zh' ? '上一篇' : 'Previous'}</span>${esc(prev.title)}</a>`,
    );
  }
  if (next) {
    nav.push(
      `  <a href="${L.dir}/docs/${next.stem}/"><span class="k">${lang === 'zh' ? '下一篇' : 'Next'}</span>${esc(next.title)}</a>`,
    );
  }

  const body = `<article class="prose">
  <p class="crumbs"><a href="${L.dir ? '/zh/' : '/'}">textchart</a> › <a href="${L.dir}/docs/">${lang === 'zh' ? '文档' : 'Docs'}</a> › ${esc(p.title)}</p>
  <h1>${esc(p.title)}</h1>
${p.html}
  <nav class="postnav" aria-label="${lang === 'zh' ? '继续读' : 'Keep reading'}">
${nav.join('\n')}
  </nav>
</article>`;

  const ld = {
    '@context': 'https://schema.org',
    '@graph': [
      ORG,
      {
        '@type': 'TechArticle',
        '@id': `${url}#doc`,
        headline: p.title,
        description: p.desc,
        datePublished: p.date || undefined,
        dateModified: p.mtime.toISOString().slice(0, 10),
        inLanguage: lang,
        url,
        author: { '@id': `${SITE}/#app` },
        publisher: { '@id': `${SITE}/#app` },
        isPartOf: { '@id': `${docsUrl(lang)}#collection` },
        mainEntityOfPage: { '@id': `${url}#doc` },
      },
      {
        '@type': 'BreadcrumbList',
        itemListElement: [
          { '@type': 'ListItem', position: 1, name: 'textchart', item: homeUrl(lang) },
          { '@type': 'ListItem', position: 2, name: lang === 'zh' ? '文档' : 'Docs', item: docsUrl(lang) },
          { '@type': 'ListItem', position: 3, name: p.title, item: url },
        ],
      },
    ],
  };

  return page({
    lang,
    stem: p.stem,
    title: p.title,
    desc: p.desc,
    body,
    jsonld: jsonLd(ld),
    ogType: 'article',
    currentHref: L.dir ? '/zh/docs/' : '/docs/',
    currentPath: L.dir ? '/zh/docs/' : '/docs/',
    sidebarOutline: p.outline,
  });
}

// ---------------------------------------------------------------- index

const landings = {};

function loadPage(lang) {
  const file = join(ROOT, 'content/pages', lang, 'index.md');
  if (!existsSync(file)) return null;
  const { data, content } = matter(readFileSync(file, 'utf8'));
  const html = md.render(expand(content, lang));
  const p = { title: data.title || site.name, desc: data.desc || '', html, outline: outlineOf(html) };
  landings[lang] = p.outline;
  return p;
}

function landingPage(lang) {
  const p = loadPage(lang);
  if (!p) return null;
  const L = LANGS[lang];
  const url = homeUrl(lang);
  const body = `<article class="prose landing">
${p.html}
${docListHtml(lang, null)}
</article>`;
  const ld = {
    '@context': 'https://schema.org',
    '@graph': [
      ORG,
      {
        '@type': 'WebSite',
        '@id': `${url}#website`,
        url,
        name: site.name,
        inLanguage: lang,
        description: p.desc,
        publisher: { '@id': `${SITE}/#app` },
      },
    ],
  };
  return page({
    lang,
    stem: '__home__',
    title: p.title,
    desc: p.desc,
    body,
    jsonld: jsonLd(ld),
    ogType: 'website',
    outline: p.outline,
    canonical: url,
    altCanonical: homeUrl(L.alt),
    currentHref: L.dir ? '/zh/' : '/',
    currentPath: L.dir ? '/zh/' : '/',
    sidebarOutline: p.outline,
  });
}

// ---------------------------------------------------------------- outputs

function write(rel, content) {
  const path = join(OUT, rel);
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, content);
}

for (const lang of ['en', 'zh']) {
  const L = LANGS[lang];
  loadPage(lang); // the landing outline is part of the sidebar tree on every page
  for (const p of docs[lang]) {
    write(`${L.dir}/docs/${p.stem}/index.html`, docPage(lang, p));
  }
  write(`${L.dir}/docs/index.html`, docIndexPage(lang));
  const landing = landingPage(lang);
  if (landing) write(`${L.dir}/index.html`, landing);
}

write('style.css', css);

// ---------------------------------------------------------------- sitemap

const sitemapEntries = [];

function entry(loc, lastmod, alts) {
  sitemapEntries.push(
    `  <url>\n    <loc>${loc}</loc>\n    <lastmod>${lastmod}</lastmod>\n` +
      alts.map((a) => `    <xhtml:link rel="alternate" hreflang="${a.hreflang}" href="${a.href}" />\n`).join('') +
      `  </url>\n`,
  );
}

const newest = (lang) => {
  const times = docs[lang].map((p) => p.mtime.getTime());
  return new Date(times.length ? Math.max(...times) : Date.now()).toISOString().slice(0, 10);
};

for (const lang of ['en', 'zh']) {
  const alts = [
    { hreflang: 'en', href: homeUrl('en') },
    { hreflang: 'zh-Hans', href: homeUrl('zh') },
    { hreflang: 'x-default', href: homeUrl('en') },
  ];
  entry(homeUrl(lang), newest(lang), alts);
  const docAlts = [
    { hreflang: 'en', href: docsUrl('en') },
    { hreflang: 'zh-Hans', href: docsUrl('zh') },
    { hreflang: 'x-default', href: docsUrl('en') },
  ];
  entry(docsUrl(lang), newest(lang), docAlts);
}

for (const stem of new Set([...byStem.en.keys(), ...byStem.zh.keys()])) {
  const alts = [];
  if (byStem.en.has(stem)) alts.push({ hreflang: 'en', href: urlFor('en', stem) });
  if (byStem.zh.has(stem)) alts.push({ hreflang: 'zh-Hans', href: urlFor('zh', stem) });
  alts.push({ hreflang: 'x-default', href: urlFor('en', stem) });
  for (const lang of ['en', 'zh']) {
    const p = byStem[lang].get(stem);
    if (!p) continue;
    entry(urlFor(lang, stem), p.mtime.toISOString().slice(0, 10), alts);
  }
}

write(
  'sitemap.xml',
  `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${sitemapEntries.join('')}</urlset>
`,
);

write(
  'robots.txt',
  `User-agent: *
Disallow: /content/
Disallow: /src/
Disallow: /scripts/
Disallow: /spec/
Disallow: /backend/
Disallow: /demos/
Allow: /llms.txt

User-agent: GPTBot
Allow: /

User-agent: ClaudeBot
Allow: /

Sitemap: ${SITE}/sitemap.xml
`,
);

if (existsSync(join(ROOT, 'src/llms.txt'))) {
  copyFileSync(join(ROOT, 'src/llms.txt'), join(OUT, 'llms.txt'));
}

// drop pages whose source is gone
for (const lang of ['en', 'zh']) {
  const L = LANGS[lang];
  const dir = join(OUT, `${L.dir}/docs`);
  if (!existsSync(dir)) continue;
  for (const item of readdirSync(dir, { withFileTypes: true })) {
    if (!item.isDirectory()) continue;
    if (!byStem[lang].has(item.name)) {
      rmSync(join(dir, item.name), { recursive: true, force: true });
      console.log(`removed stale ${L.dir}/docs/${item.name}`);
    }
  }
}

console.log(`built ${docs.en.length} en + ${docs.zh.length} zh docs -> ${OUT}`);
