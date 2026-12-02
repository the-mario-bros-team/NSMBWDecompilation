#!/usr/bin/env node
// Moves the game's functions out of the big per-export files into one file
// per class, following docs/rust-plan/layout-map.tsv (tools/layout-map.mjs).
//
//   node tools/reorganize.mjs [--dry]
//
// - A function moves when the name table gives it an owner class in the map.
//   A REL function with no owner moves with its neighbours when the owned
//   functions on both sides of it (by address) belong to the same class: the
//   compiler emits one source file's functions together.
// - Everything else (constants, statics, helpers, unowned functions) stays
//   in the old file, made `pub(crate)`; the new files `use` it with a glob,
//   and the old file re-exports what moved, so every existing path works.
// - The name table's `rustFile` column follows the move, and
//   docs/rust-plan/MOVED.tsv lists address, function, old and new file.
// - Owners come from the name table, else docs/rust-plan/phase1-rel-owners.tsv.
// - It can run again: functions join a class file that already exists (in
//   its `mod from_<old file>` block, at its end when it `use`s that old file,
//   else in a new `mod from_<old file>` block), the old files get only the
//   re-exports they lack, and MOVED.tsv grows. `--dry` says what would go
//   where. Each file keeps its line endings.
// - NSMBW_ROOT=<folder> runs it on a copy of the repo (tools/layout-map.mjs).
// - `--between-classes [--dry]` moves functions that are already in class files instead (see
//   `rehome` at the end): a REL function phase1-rel-owners.tsv now gives class X but that sits in
//   another class's file moves to X's file (new classes get their file, `mod` line and
//   layout-map.tsv row); a REL function that has no owner any more (not even by the neighbour rule)
//   goes back to the game file it first came from (MOVED.tsv). Each function carries its doc
//   comment and attributes; constants and helpers stay in the game files, as above. MOVED.tsv
//   and the name table follow. src/player/, src/actors/base/, layouts/ and src/game/layouts.rs
//   (and `--not-into` folders) are left alone.

import fs from 'node:fs';
import path from 'node:path';
import { GAME_FILES, baseClass, relOwners, addrKey, destOf, ROOT } from './layout-map.mjs';

const DRY = process.argv.includes('--dry');
const REHOME = process.argv.includes('--between-classes');
const TABLE = path.join(ROOT, 'docs', 'rust-plan', 'phase1-name-table.tsv');
const MOVED = path.join(ROOT, 'docs', 'rust-plan', 'MOVED.tsv');
const KEYWORDS = new Set('as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try gen'.split(' '));
const eolOf = (s) => (s.includes('\r\n') ? '\r\n' : '\n');
const lf = (s) => s.replace(/\r\n/g, '\n');
const withEol = (s, eol) => (eol === '\n' ? s : s.replace(/\n/g, eol));

const map = new Map(lf(fs.readFileSync(path.join(ROOT, 'docs', 'rust-plan', 'layout-map.tsv'), 'utf8'))
  .trim().split('\n').slice(1).map((l) => l.split('\t')));
const tableText = fs.readFileSync(TABLE, 'utf8');
const tableEol = eolOf(tableText);
const tableLines = lf(tableText).replace(/\n+$/, '').split('\n');
const header = tableLines[0].split('\t');
const rows = tableLines.slice(1).map((l) => l.split('\t'));
const COL = { module: 1, address: 2, rustFile: 4, currentName: 5, display: 7, owner: 8 };
const modOf = (c) => c && map.get(c) && map.get(c).split('/').map((p) => (KEYWORDS.has(p) ? p + '_' : p)).join('/');

// Where each moved function came from (an earlier run), for the neighbour rule.
const movedText = fs.existsSync(MOVED) ? fs.readFileSync(MOVED, 'utf8') : '';
const movedFrom = new Map();
for (const l of lf(movedText).split('\n').slice(1)) {
  const [, fn, from, to] = l.split('\t');
  if (fn) movedFrom.set(`${to}\0${fn}`, from);
}
// (a function moved again, between class files or back, is followed to its first file)
const homeOf = (r) => {
  let f = r[COL.rustFile];
  for (let k = 0; k < 8 && !GAME_FILES.has(f) && movedFrom.has(`${f}\0${r[COL.currentName]}`); k++) f = movedFrom.get(`${f}\0${r[COL.currentName]}`);
  return GAME_FILES.has(f) ? f : (movedFrom.get(`${r[COL.rustFile]}\0${r[COL.currentName]}`) || r[COL.rustFile]);
};

// Owner class per row (name table, else the REL owners table), with REL
// neighbours filled in.
const rel = relOwners();
const relStats = { rows: rel.size, matched: 0, named: 0, disagree: 0 };
const fromRel = new Set();
const cls = rows.map((r, i) => {
  const o = rel.get(`${r[COL.module]}\0${addrKey(r[COL.address])}`);
  if (o) relStats.matched++;
  if (r[COL.owner]) {
    if (o) { relStats.named++; if (baseClass(o) !== baseClass(r[COL.owner])) relStats.disagree++; }
    return baseClass(r[COL.owner]);
  }
  if (!o) return '';
  fromRel.add(i);
  return baseClass(o);
});
const byModule = {};
rows.forEach((r, i) => { if (r[COL.module] !== 'main') (byModule[r[COL.module]] ??= []).push(i); });
const inferredRows = new Set();
for (const idx of Object.values(byModule)) {
  idx.sort((a, b) => parseInt(rows[a][COL.address], 16) - parseInt(rows[b][COL.address], 16));
  for (let k = 0; k < idx.length; k++) {
    if (cls[idx[k]]) continue;
    let p = k - 1; while (p >= 0 && !cls[idx[p]]) p--;
    let n = k + 1; while (n < idx.length && !cls[idx[n]]) n++;
    if (p >= 0 && n < idx.length && cls[idx[p]] === cls[idx[n]] && homeOf(rows[idx[p]]) === homeOf(rows[idx[k]])) {
      cls[idx[k]] = cls[idx[p]];
      inferredRows.add(idx[k]);
    }
  }
}
// The original cls[] filled in place may chain; that is fine: a run of
// unowned functions between two owned ones of one class all join it.

// (file, function) -> [row index, destination module path]
const dest = new Map();
// `--from a.rs,b.rs`: move only out of these files; `--not-into dir,dir`: leave functions whose
// class file is under these folders (another worker's) where they are.
const arg = (k) => { const i = process.argv.indexOf(k); return i > 0 ? process.argv[i + 1].split(',') : null; };
const FROM = arg('--from');
const NOT_INTO = arg('--not-into') || [];
rows.forEach((r, i) => {
  if (!GAME_FILES.has(r[COL.rustFile]) || !cls[i]) return;
  if (FROM && !FROM.includes(r[COL.rustFile])) return;
  const d = modOf(cls[i]);
  if (!d || NOT_INTO.some((n) => d === n || d.startsWith(n + '/'))) return;
  dest.set(`${r[COL.rustFile]}\0${r[COL.currentName]}`, [i, d]);
});
const inferred = [...inferredRows].filter((i) => dest.has(`${rows[i][COL.rustFile]}\0${rows[i][COL.currentName]}`)).length;

// REL owners for functions that already left the game files for another class.
const elsewhere = [];
for (const i of fromRel) {
  const r = rows[i];
  const d = modOf(cls[i]);
  if (!GAME_FILES.has(r[COL.rustFile]) && d && r[COL.rustFile] !== `src/${d}.rs` && r[COL.rustFile] !== `src/${d}/mod.rs`) {
    elsewhere.push(`${r[COL.address]} ${r[COL.currentName]}: in ${r[COL.rustFile]}, rel-owners says ${cls[i]} (src/${d}.rs)`);
  }
}
const unplaced = [...fromRel].filter((i) => GAME_FILES.has(rows[i][COL.rustFile]) && !modOf(cls[i])).map((i) => cls[i]);

// ---------------------------------------------------------------------------
// Top-level item splitter (strings, chars, lifetimes, nested comments).

function splitItems(t) {
  const items = [];
  let i = 0, depth = 0, start = 0;
  const n = t.length;
  const push = (end) => { items.push(t.slice(start, end)); start = end; };
  while (i < n) {
    const c = t[i];
    if (c === '/' && t[i + 1] === '/') { while (i < n && t[i] !== '\n') i++; continue; }
    if (c === '/' && t[i + 1] === '*') {
      let d = 1; i += 2;
      while (i < n && d) { if (t[i] === '/' && t[i + 1] === '*') { d++; i += 2; } else if (t[i] === '*' && t[i + 1] === '/') { d--; i += 2; } else i++; }
      continue;
    }
    if (c === '"' || (c === 'b' && t[i + 1] === '"' && !/[A-Za-z0-9_]/.test(t[i - 1] || ''))) {
      if (c === 'b') i++;
      i++;
      while (i < n && t[i] !== '"') { if (t[i] === '\\') i++; i++; }
      i++;
      continue;
    }
    if (c === '\'') {
      if (t[i + 1] === '\\') { i += 2; while (i < n && t[i] !== '\'') i++; i++; continue; }
      if (t[i + 2] === '\'') { i += 3; continue; }
      i++; continue; // lifetime
    }
    if (c === '{' || c === '(' || c === '[') { depth++; i++; continue; }
    if (c === '}' || c === ')' || c === ']') {
      depth--; i++;
      if (depth === 0 && c === '}') {
        let j = i; while (j < n && (t[j] === ' ' || t[j] === '\t')) j++;
        if (t[j] === ';') i = j + 1;
        // only a `}` that ends an item: not one inside `const X: T = S { .. };`
        if (t[j] !== ';' && !endsWithExpr(t, start, i)) { let e = i; while (e < n && t[e] !== '\n') e++; push(Math.min(e + 1, n)); i = start; }
        else if (t[j] === ';') { let e = i; while (e < n && t[e] !== '\n') e++; push(Math.min(e + 1, n)); i = start; }
      }
      continue;
    }
    if (c === ';' && depth === 0) { i++; let e = i; while (e < n && t[e] !== '\n') e++; push(Math.min(e + 1, n)); i = start; continue; }
    i++;
  }
  if (start < n) items.push(t.slice(start));
  return items;
}

// A `}` at depth 0 inside an initializer (`= Foo { .. }` followed by more).
function endsWithExpr(t, start, i) {
  const head = stripTrivia(t.slice(start, i));
  return /^(pub(\([^)]*\))?\s+)?(const|static)\b/.test(head) && !/;\s*$/.test(t.slice(start, i));
}

// The item's text without its leading comments, attributes and blank lines.
function stripTrivia(s) {
  let k = 0;
  for (;;) {
    const m = s.slice(k).match(/^(\s+|\/\/[^\n]*\n?|\/\*[\s\S]*?\*\/|#!?\[[^\]]*(\[[^\]]*\][^\]]*)*\])/);
    if (!m || !m[0]) break;
    k += m[0].length;
  }
  return s.slice(k);
}

const fnName = (body) => {
  const m = body.match(/^(pub(\([^)]*\))?\s+)?(const\s+)?(unsafe\s+)?(extern\s+"[^"]*"\s+)?fn\s+([A-Za-z0-9_]+)/);
  return m ? m[6] : null;
};

// Make an item at least `pub(crate)` (only plain items; `impl` and macros not).
function crateVisible(item) {
  let body = stripTrivia(item);
  const at = item.length - body.length;
  // Fields and methods the moved functions use: `pub(crate)` as well.
  if (/^(pub(\([^)]*\))?\s+)?struct\b/.test(body)) {
    body = body.replace(/^(\s+)(?!pub\b)([a-z_][a-z0-9_]*\s*:)/gm, '$1pub(crate) $2');
    const tuple = body.match(/^((?:pub(?:\([^)]*\))?\s+)?struct\s+\w+(?:<[^>]*>)?\s*)\(([\s\S]*)\)(\s*;[\s\S]*)$/);
    if (tuple) {
      // split the fields at depth-0 commas (`[u8; 8]` holds a `;`)
      const parts = []; let d = 0, cur = '';
      for (const ch of tuple[2]) {
        if ('([<'.includes(ch)) d++; else if (')]>'.includes(ch)) d--;
        if (ch === ',' && d === 0) { parts.push(cur); cur = ''; } else cur += ch;
      }
      parts.push(cur);
      body = `${tuple[1]}(${parts.map((f) => (f.trim() && !/^\s*pub\b/.test(f) ? f.replace(/^(\s*)/, '$1pub(crate) ') : f)).join(',')})${tuple[3]}`;
    }
    item = item.slice(0, at) + body;
  } else if (/^impl\b/.test(body) && !/^impl\b[^{]*\sfor\s/.test(body)) {
    body = body.replace(/^(\s+)(?!pub\b)((?:const\s+)?(?:unsafe\s+)?fn\s)/gm, '$1pub(crate) $2');
    return item.slice(0, at) + body;
  }
  if (/^pub\b/.test(body)) return item;
  if (/^(const|static|fn|unsafe\s+fn|extern\s+"|struct|enum|type|use|union)\b/.test(body)) {
    return item.slice(0, at) + 'pub(crate) ' + body;
  }
  return item;
}

// ---------------------------------------------------------------------------

const modPath = (file) => 'crate::' + file.replace(/^src\//, '').replace(/\.rs$/, '').replace(/\/mod$/, '').replace(/\//g, '::');

// A destination's file (`src/<d>.rs`, or `src/<d>/mod.rs`), and whether it is
// one this tool wrote (its first line `//! <classes>: N functions.`).
function destFile(d) {
  const f = path.join(ROOT, 'src', d + '.rs');
  const m = path.join(ROOT, 'src', d, 'mod.rs');
  return !fs.existsSync(f) && fs.existsSync(m) ? m : f;
}
const isOurs = (s) => /^\/\/! [^\n]*: \d+ functions?\.\r?\n/.test(s);
// What an old file re-exports for a destination: the whole class file, or for
// a file made by hand only the block that holds its functions.
function reexportOf(d, src) {
  const f = destFile(d);
  if (fs.existsSync(f) && !isOurs(fs.readFileSync(f, 'utf8'))) return `crate::${d.replace(/\//g, '::')}::from_${path.basename(src, '.rs')}`;
  return `crate::${d.replace(/\//g, '::')}`;
}
const out = new Map(); // dest -> Map(source file -> [items])
const moved = [];
const newSources = {};
const reexports = {}; // old file -> re-export lines added
const eolOfSource = {};
let movedCount = 0;
const escRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const usesAtTop = (parts, src) => parts.some((p) => new RegExp(`^use\\s+${escRe(modPath(src))}::\\*;`).test(stripTrivia(p)));

if (REHOME) {
  rehome();
  process.exit(0);
}

for (const file of GAME_FILES) {
  const full = path.join(ROOT, file);
  const raw = fs.readFileSync(full, 'utf8');
  const crlf = raw.includes('\r\n');
  eolOfSource[file] = crlf ? '\r\n' : '\n';
  const t = raw.replace(/\r\n/g, '\n');
  const items = splitItems(t);
  if (items.join('') !== t) throw new Error(`split lost text in ${file}`);
  const keep = [];
  const dests = new Set();
  let first = true;
  for (let item of items) {
    // the file's own header (`//!`, `#![..]`) stays on top
    if (first) {
      first = false;
      const m = item.match(/^((\s*(\/\/![^\n]*|#!\[[^\n]*\])\n)+)/);
      if (m) { keep.push(m[1]); item = item.slice(m[1].length); }
    }
    const body = stripTrivia(item);
    const name = fnName(body);
    const hit = name && dest.get(`${file}\0${name}`);
    if (hit) {
      const [row, d] = hit;
      const vis = /^pub\b/.test(body) ? item : item.slice(0, item.length - body.length) + 'pub(crate) ' + body;
      if (!out.has(d)) out.set(d, new Map());
      const bySrc = out.get(d);
      if (!bySrc.has(file)) bySrc.set(file, []);
      bySrc.get(file).push(vis);
      dests.add(d);
      rows[row][COL.rustFile] = `src/${d}.rs`;
      moved.push([rows[row][COL.address], name, file, `src/${d}.rs`]);
      movedCount++;
      continue;
    }
    let kept = crateVisible(item);
    const mac = body.match(/^macro_rules!\s*([A-Za-z0-9_]+)/);
    // (an earlier run already added the `use` after it)
    if (mac && !new RegExp(`\\bpub\\(crate\\) use ${mac[1]};`).test(t)) kept = kept.replace(/\n?$/, '\n') + `#[allow(unused_imports)]\npub(crate) use ${mac[1]};\n`;
    keep.push(kept);
  }
  // Re-exports for the destinations this file doesn't re-export yet.
  const re = [...dests].sort().map((d) => `pub use ${reexportOf(d, file)}::*;`).filter((l) => !t.includes(l));
  if (re.length) {
    reexports[file] = re;
    const lines = re.map((l) => '#[allow(unused_imports)]\n' + l).join('\n') + '\n';
    if (/^mod moved \{\}$/m.test(t)) {
      if (!keep.join('').endsWith('\n')) keep.push('\n');
      keep.push(lines);
    } else {
      keep.push(`\n// Functions moved to one file per class (docs/LAYOUT.md), re-exported so\n// their old paths keep working.\n#[allow(unused_imports)]\nmod moved {}\n${lines}`);
    }
  }
  // (a file nothing moves out of is left as it is)
  const text = keep.join('');
  if (dests.size && text !== t) newSources[full] = crlf ? text.replace(/\n/g, '\r\n') : text;
}

// Write the class files.
const describe = (d) => {
  const classes = [...map].filter(([, v]) => v === d.replace(/_\b/g, '')).map(([c]) => c);
  return classes;
};
const files = {};
const report = []; // [dest file, functions, what happens]

// Adds one old file's functions to an existing class file's text (LF).
// `ours`: a file this tool wrote; in one made by hand the functions always go
// in a `pub(crate) mod from_<src>` block, which is all the old file re-exports.
function addTo(f, s, src, items, ours) {
  const m = 'from_' + path.basename(src, '.rs');
  const parts = splitItems(s);
  if (parts.join('') !== s) throw new Error(`split lost text in ${f}`);
  // its `mod from_<src> { .. }` block
  const k = parts.findIndex((p) => new RegExp(`^(pub(\\([^)]*\\))?\\s+)?mod\\s+${m}\\s*\\{`).test(stripTrivia(p)));
  if (k >= 0) {
    let p = parts[k];
    if (!/\}\s*$/.test(p)) throw new Error(`${f}: couldn't find the end of mod ${m}`);
    const body = stripTrivia(p);
    if (!ours && /^mod\s/.test(body)) p = p.slice(0, p.length - body.length) + 'pub(crate) ' + body;
    const close = p.lastIndexOf('}');
    let head = p.slice(0, close);
    if (!head.endsWith('\n')) head += '\n';
    parts[k] = head + items.join('') + p.slice(close);
    return [parts.join(''), `existing file, into its mod ${m}`];
  }
  const end = s.replace(/\s*$/, '\n');
  // a single-source file that `use`s this old file at the top
  if (ours && usesAtTop(parts, src)) {
    return [end + '\n' + items.join(''), `existing file, at its end (it uses ${modPath(src)})`];
  }
  // otherwise a block of its own
  if (new RegExp(`\\b${m}\\b`).test(s)) throw new Error(`${f}: \`${m}\` is already there but isn't a \`mod ${m} { }\` block; place these by hand`);
  const allowed = /^#!\[allow\([^)]*\bunused_imports\b/m.test(s);
  return [end + `\n${allowed ? '' : '#[allow(unused_imports)]\n'}pub use ${m}::*;\n\n/// The functions that came from \`${src}\`.\n${ours ? '' : 'pub(crate) '}mod ${m} {\n` +
    `${allowed ? '' : '    #![allow(unused_imports)]\n'}    use ${modPath(src)}::*;\n\n${items.join('')}}\n`, `existing ${ours ? '' : 'hand-made '}file, new mod ${m} block`];
}

// The tool's own header: `//! <classes>: N functions.` and `//! Moved from ...`.
function bumpHeader(s, added, srcs) {
  s = s.replace(/^(\/\/! [^\n]*?: )(\d+) functions?\.\n/, (_, a, n) => {
    const c = Number(n) + added;
    return `${a}${c} function${c === 1 ? '' : 's'}.\n`;
  });
  return s.replace(/^(\/\/! Moved from )(`[^\n]*`)( \(docs\/LAYOUT\.md\); constants\n)/m, (all, a, list, b) => {
    const more = srcs.filter((f) => !list.includes(`\`${f}\``));
    return more.length ? a + [list, ...more.map((f) => `\`${f}\``)].join(', ') + b : all;
  });
}

for (const [d, bySrc] of out) {
  const count = [...bySrc.values()].reduce((a, b) => a + b.length, 0);
  const f = destFile(d);
  if (fs.existsSync(f)) {
    const raw = fs.readFileSync(f, 'utf8');
    let s = lf(raw);
    const ours = isOurs(s);
    const how = [];
    // the old file it already `use`s at the top first, so those stay together
    const top = splitItems(s);
    const srcs = [...bySrc].sort((a, b) => usesAtTop(top, b[0]) - usesAtTop(top, a[0]));
    for (const [src, items] of srcs) {
      const [t, h] = addTo(f, s, src, items, ours);
      s = t;
      how.push(bySrc.size > 1 ? `${h} (${items.length} from ${src})` : h);
    }
    files[f] = withEol(ours ? bumpHeader(s, count, [...bySrc.keys()]) : s, eolOf(raw));
    report.push([f, count, how.join('; ')]);
    continue;
  }
  const owners = [...map].filter(([, v]) => v.split('/').map((p) => (KEYWORDS.has(p) ? p + '_' : p)).join('/') === d).map(([c]) => `\`${c}\``);
  let s = `//! ${owners.join(', ') || d}: ${count} function${count === 1 ? '' : 's'}.\n//!\n` +
    `//! Moved from ${[...bySrc.keys()].map((f) => `\`${f}\``).join(', ')} (docs/LAYOUT.md); constants\n` +
    `//! and helpers they share are still there, \`use\`d below.\n\n#![allow(unused_imports)]\n\n`;
  if (bySrc.size === 1) {
    const [[src, items]] = [...bySrc];
    s += `use ${modPath(src)}::*;\n\n` + items.join('');
  } else {
    for (const [src, items] of bySrc) {
      const m = 'from_' + path.basename(src, '.rs');
      s += `pub use ${m}::*;\n\n/// The functions that came from \`${src}\`.\nmod ${m} {\n    use ${modPath(src)}::*;\n\n${items.join('')}}\n\n`;
    }
  }
  files[f] = withEol(s, eolOfSource[[...bySrc.keys()][0]]);
  report.push([f, count, 'new file']);
}

const { decls, top, lib, libFile } = declarations(out.keys());

// Module declarations: every folder gets a mod.rs, the top ones go in lib.rs.
function declarations(dests) {
const tree = new Map(); // dir -> Set(child)
for (const d of dests) {
  const parts = d.split('/');
  for (let k = 0; k < parts.length; k++) {
    const dir = parts.slice(0, k).join('/');
    if (!tree.has(dir)) tree.set(dir, new Set());
    tree.get(dir).add(parts[k]);
  }
}
const FOLDER_DOC = {
  actors: 'Actors: the base classes every object in a course shares.',
  'actors/base': 'The actor base chain: `fBase_c` -> `dBase_c` -> `dBaseActor_c` -> `dActor_c` -> `dActorState_c` -> `dEn_c`, and the state machinery.',
  bosses: 'Bosses: Bowser, Bowser Jr., the Koopalings, Kamek, their demos and projectiles.',
  enemies: 'Enemies, one file per enemy (`daEn*` classes).',
  'enemies/common': 'What enemies share: stomps and combos, carrying, freezing, the enemy manager.',
  objects: 'Course objects that are not enemies.',
  'objects/blocks': 'Blocks: ? blocks, brick blocks, rotating, POW, switch-linked blocks.',
  'objects/coins': 'Coins: normal, red, blue, star coins and the coin counters.',
  'objects/items': 'Items: power-ups, fruit, keys, the stock item.',
  'objects/lifts': 'Lifts and moving platforms.',
  'objects/pipes': 'Pipes and cannons.',
  player: 'The player: Mario, Luigi and the Toads, their models and power-ups.',
  'player/yoshi': 'Yoshi.',
  world_map: 'The world map: map actors, routes, course select.',
  scenes: 'Scenes: boot, title, stage, world map, game over, results.',
  stage: 'The course itself: collision, scrolling, backgrounds, water, masks, switches, effects.',
  hud: 'The in-course display: score, timer, course clear, messages.',
  menus: 'Menus and windows: file select, pause, yes/no, warnings, mini-games.',
  game_data: 'Saves, course files, game keys and replays.',
  framework: 'Game-side framework: drawing, resources, fonts, models and other shared services.',
  audio: 'Audio.',
};
const decls = {};
for (const [dir, children] of tree) {
  if (dir === '') continue;
  // `src/<dir>/mod.rs`, or `src/<dir>.rs` if the folder is declared that way
  let modFile = path.join(ROOT, 'src', dir, 'mod.rs');
  if (!fs.existsSync(modFile) && fs.existsSync(path.join(ROOT, 'src', dir + '.rs'))) modFile = path.join(ROOT, 'src', dir + '.rs');
  const existing = fs.existsSync(modFile) ? fs.readFileSync(modFile, 'utf8') : null;
  const lines = [...children].sort().filter((c) => !existing || !new RegExp(`\\bmod ${c};`).test(existing)).map((c) => `pub mod ${c};`);
  if (!lines.length) continue;
  if (existing) {
    const eol = eolOf(existing);
    decls[modFile] = existing.replace(/\s*$/, eol) + lines.join(eol) + eol;
  } else decls[modFile] = `//! ${FOLDER_DOC[dir] || dir}\n\n` + lines.join('\n') + '\n';
}
const libFile = path.join(ROOT, 'src', 'lib.rs');
const lib = fs.readFileSync(libFile, 'utf8');
const top = [...(tree.get('') || [])].sort().filter((c) => !new RegExp(`\\bmod ${c};`).test(lib));
return { decls, top, lib, libFile };
}

console.log(`${movedCount} functions moved (${inferred} placed by neighbours, ${[...dest.values()].filter(([i]) => fromRel.has(i)).length} by rel-owners) into ${out.size} files; ${top.length} new top-level modules: ${top.join(' ')}`);
if (rel.size) {
  console.log(`rel-owners: ${relStats.rows} rows, ${relStats.matched} found in the name table, ${relStats.named} already named there (${relStats.disagree} with another class: the name table wins)`);
}
if (unplaced.length) console.log(`! ${unplaced.length} functions in the game files have a rel-owners class with no module in layout-map.tsv (rerun tools/layout-map.mjs?): ${[...new Set(unplaced)].slice(0, 10).join(' ')}${new Set(unplaced).size > 10 ? ' ...' : ''}`);
if (elsewhere.length) console.log(`! ${elsewhere.length} functions already moved to another class's file than rel-owners says (left where they are):\n  ${elsewhere.slice(0, DRY ? 50 : 10).join('\n  ')}${elsewhere.length > (DRY ? 50 : 10) ? '\n  ...' : ''}`);
if (DRY) {
  for (const [f, n, how] of report.sort((a, b) => a[0].localeCompare(b[0]))) console.log(`  ${String(n).padStart(4)}  ${path.relative(ROOT, f).replace(/\\/g, '/')}  ${how}`);
  for (const [f, re] of Object.entries(reexports)) console.log(`  ${f}: ${re.length} re-export${re.length === 1 ? '' : 's'} added`);
  for (const f of Object.keys(decls)) console.log(`  ${path.relative(ROOT, f).replace(/\\/g, '/')}: module declarations added`);
  process.exit(0);
}

for (const [f, s] of Object.entries(newSources)) fs.writeFileSync(f, s);
for (const [f, s] of Object.entries(files)) {
  fs.mkdirSync(path.dirname(f), { recursive: true });
  fs.writeFileSync(f, s);
}
for (const [f, s] of Object.entries(decls)) fs.writeFileSync(f, s);
const libEol = lib.includes('\r\n') ? '\r\n' : '\n';
if (top.length) fs.writeFileSync(libFile, lib.replace(/\s*$/, libEol) + top.map((c) => `pub mod ${c};`).join(libEol) + libEol);
fs.writeFileSync(TABLE, [header.join('\t'), ...rows.map((r) => r.join('\t'))].join(tableEol) + tableEol);
const movedEol = movedText ? eolOf(movedText) : '\n';
const movedHead = movedText ? movedText.replace(/(\r?\n)+$/, '') : 'address\tfunction\tfrom\tto';
if (moved.length) fs.writeFileSync(MOVED, movedHead + movedEol + moved.map((m) => m.join('\t')).join(movedEol) + movedEol);

// ---------------------------------------------------------------------------
// --between-classes: REL functions already in class files (an earlier run) whose owner in
// phase1-rel-owners.tsv changed, or that lost it.

function rehome() {
  const PROTECTED = ['src/player/', 'src/actors/base/', 'layouts/', 'src/game/layouts.rs'];
  const guarded = (f) => PROTECTED.some((p) => f.startsWith(p)) || NOT_INTO.some((n) => f === `src/${n}.rs` || f.startsWith(`src/${n}/`));
  const kw = (d) => d.split('/').map((p) => (KEYWORDS.has(p) ? p + '_' : p)).join('/');
  const atHome = (f, d) => f === `src/${d}.rs` || f === `src/${d}/mod.rs`;
  const rel2 = (f) => path.relative(ROOT, f).replace(/\\/g, '/');
  // Classes not in layout-map.tsv yet get tools/layout-map.mjs's path (a clash is left out).
  const newMap = new Map();
  const usedPaths = new Set([...map.values()]);
  const modFor = (c) => {
    if (modOf(c)) return modOf(c);
    if (newMap.has(c)) return kw(newMap.get(c));
    const d = destOf(c);
    if (!d || usedPaths.has(d)) return null;
    newMap.set(c, d);
    usedPaths.add(d);
    return kw(d);
  };

  const plan = [];
  const skipped = [];
  rows.forEach((r, i) => {
    if (r[COL.module] === 'main' || r[COL.owner]) return;
    const f = r[COL.rustFile];
    if (!f || GAME_FILES.has(f) || !f.startsWith('src/')) return;
    const at = `${r[COL.address]} ${r[COL.currentName]}`;
    const o = rel.get(`${r[COL.module]}\0${addrKey(r[COL.address])}`);
    const home = homeOf(r);
    if (o) {
      const c = baseClass(o);
      const d = modFor(c);
      if (!d) { skipped.push(`${at}: in ${f}, rel-owners says ${c}, which has no path (a clash in layout-map.tsv)`); return; }
      if (atHome(f, d)) return;
      if (guarded(f) || guarded(`src/${d}.rs`)) { skipped.push(`${at}: ${f} -> src/${d}.rs touches a folder left alone`); return; }
      if (!GAME_FILES.has(home)) { skipped.push(`${at}: in ${f}, no game file it came from in MOVED.tsv`); return; }
      plan.push({ i, at, name: r[COL.currentName], from: f, back: false, d, cls: c, home });
    } else if (!cls[i]) {
      if (!GAME_FILES.has(home) || home === f) { skipped.push(`${at}: in ${f} with no owner, and MOVED.tsv has no game file for it`); return; }
      if (guarded(f) || guarded(home)) { skipped.push(`${at}: ${f} -> ${home} touches a file left alone`); return; }
      plan.push({ i, at, name: r[COL.currentName], from: f, back: true, g: home, home });
    } else if (!atHome(f, modOf(cls[i]) || '')) {
      skipped.push(`${at}: in ${f}; only the neighbour rule gives it a class (${cls[i]}), left where it is`);
    }
  });

  // Text of each file touched, LF, with its line ending.
  const texts = new Map();
  const text = (f) => {
    if (!texts.has(f)) {
      const full = path.join(ROOT, f);
      const raw = fs.existsSync(full) ? fs.readFileSync(full, 'utf8') : null;
      texts.set(f, { raw, s: raw === null ? null : lf(raw), eol: raw ? eolOf(raw) : null });
    }
    return texts.get(f);
  };
  // Takes the named functions (with their comments and attributes) out of a file's text,
  // looking inside `mod { }` blocks too.
  function take(s, names, block) {
    const parts = splitItems(s);
    if (parts.join('') !== s) throw new Error('split lost text');
    const got = new Map();
    for (let k = 0; k < parts.length; k++) {
      const body = stripTrivia(parts[k]);
      const name = fnName(body);
      if (name && names.has(name)) {
        got.set(name, { item: parts[k], block });
        parts[k] = '';
        continue;
      }
      const m = body.match(/^(pub(\([^)]*\))?\s+)?mod\s+([A-Za-z0-9_]+)\s*\{/);
      if (m) {
        const p = parts[k];
        const open = p.indexOf('{', p.length - body.length);
        const close = p.lastIndexOf('}');
        const inner = take(p.slice(open + 1, close), names, m[3]);
        if (inner.got.size) {
          parts[k] = p.slice(0, open + 1) + inner.s + p.slice(close);
          for (const [n, v] of inner.got) got.set(n, v);
        }
      }
    }
    return { s: parts.join(''), got };
  }
  const withNl = (item) => (item.endsWith('\n') ? item : item + '\n');

  const done = [];
  const bySource = new Map();
  for (const p of plan) bySource.set(p.from, [...(bySource.get(p.from) || []), p]);
  const emptied = [];
  for (const [f, ps] of bySource) {
    const t = text(f);
    if (t.s === null) { for (const p of ps) skipped.push(`${p.at}: ${f} isn't there`); continue; }
    const { s, got } = take(t.s, new Set(ps.map((p) => p.name)), null);
    for (const p of ps) {
      if (!got.has(p.name)) { skipped.push(`${p.at}: not found in ${f}`); continue; }
      p.item = withNl(got.get(p.name).item);
      done.push(p);
    }
    const n = ps.filter((p) => p.item).length;
    t.s = isOurs(s) ? bumpHeader(s, -n, []) : s;
    const left = (t.s.match(/^\/\/! [^\n]*?: (\d+) functions?\./) || [])[1];
    if (left === '0') emptied.push(f);
  }

  // Into class files.
  const toClass = new Map(); // d -> Map(home -> [items])
  for (const p of done.filter((q) => !q.back)) {
    if (!toClass.has(p.d)) toClass.set(p.d, new Map());
    const bySrc = toClass.get(p.d);
    bySrc.set(p.home, [...(bySrc.get(p.home) || []), p.item]);
  }
  const how = [];
  const created = [];
  const allMap = new Map([...map, ...newMap]);
  for (const [d, bySrc] of toClass) {
    const f = rel2(destFile(d));
    const t = text(f);
    const count = [...bySrc.values()].reduce((a, b) => a + b.length, 0);
    if (t.s !== null) {
      const ours = isOurs(t.s);
      const top = splitItems(t.s);
      let s = t.s;
      const hs = [];
      for (const [src, items] of [...bySrc].sort((a, b) => usesAtTop(top, b[0]) - usesAtTop(top, a[0]))) {
        const [s2, h] = addTo(f, s, src, items, ours);
        s = s2;
        hs.push(bySrc.size > 1 ? `${h} (${items.length} from ${src})` : h);
      }
      t.s = ours ? bumpHeader(s, count, [...bySrc.keys()]) : s;
      how.push([f, count, hs.join('; ')]);
    } else {
      const owners = [...allMap].filter(([, v]) => kw(v) === d).map(([c]) => `\`${c}\``);
      let s = `//! ${owners.join(', ') || d}: ${count} function${count === 1 ? '' : 's'}.\n//!\n` +
        `//! Moved from ${[...bySrc.keys()].map((g) => `\`${g}\``).join(', ')} (docs/LAYOUT.md); constants\n` +
        `//! and helpers they share are still there, \`use\`d below.\n\n#![allow(unused_imports)]\n\n`;
      if (bySrc.size === 1) {
        const [[src, items]] = [...bySrc];
        s += `use ${modPath(src)}::*;\n\n` + items.join('');
      } else {
        for (const [src, items] of bySrc) {
          const m = 'from_' + path.basename(src, '.rs');
          s += `pub use ${m}::*;\n\n/// The functions that came from \`${src}\`.\nmod ${m} {\n    use ${modPath(src)}::*;\n\n${items.join('')}}\n\n`;
        }
      }
      t.s = s;
      t.eol = text([...bySrc.keys()][0]).eol;
      created.push(d);
      how.push([f, count, 'new file']);
    }
  }

  // Back into the game files, before their block of re-exports.
  const toGame = new Map();
  for (const p of done.filter((q) => q.back)) toGame.set(p.g, [...(toGame.get(p.g) || []), p.item]);
  for (const [g, items] of toGame) {
    const t = text(g);
    const mark = t.s.indexOf('\n// Functions moved to one file per class');
    t.s = mark >= 0 ? t.s.slice(0, mark + 1) + items.join('') + t.s.slice(mark + 1) : t.s.replace(/\s*$/, '\n') + '\n' + items.join('');
    how.push([g, items.length, 'back into its game file']);
  }

  // Re-exports: each game file re-exports the class files its functions are in now.
  const reAdded = {};
  const need = new Map();
  for (const p of done.filter((q) => !q.back)) need.set(p.home, new Set([...(need.get(p.home) || []), p.d]));
  for (const [g, ds] of need) {
    const t = text(g);
    const re = [...ds].sort().map((d) => `pub use ${created.includes(d) ? `crate::${d.replace(/\//g, '::')}` : reexportOf(d, g)}::*;`).filter((l) => !t.s.includes(l));
    if (!re.length) continue;
    reAdded[g] = re;
    const lines = re.map((l) => '#[allow(unused_imports)]\n' + l).join('\n') + '\n';
    if (/^mod moved \{\}$/m.test(t.s)) t.s = t.s.replace(/\n*$/, '\n') + lines;
    else t.s += `\n// Functions moved to one file per class (docs/LAYOUT.md), re-exported so\n// their old paths keep working.\n#[allow(unused_imports)]\nmod moved {}\n${lines}`;
  }

  // Paths that name a moved function through a module that won't have it.
  const names = new Map(done.map((p) => [p.name, p]));
  const badRefs = [];
  const scan = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, e.name);
      if (e.isDirectory()) { if (e.name !== 'target' && e.name !== 'node_modules' && !e.name.startsWith('.')) scan(full); continue; }
      if (!e.name.endsWith('.rs')) continue;
      const s = fs.readFileSync(full, 'utf8');
      for (const m of s.matchAll(/((?:[A-Za-z_][A-Za-z0-9_]*::)+)(fn_8[0-9a-f]{7})\b/g)) {
        const p = names.get(m[2]);
        if (!p) continue;
        const pre = m[1].replace(/::$/, '');
        const g = pre.match(/(?:^|::)game::([a-z_]+)$/);
        const dest = p.back ? p.g : `src/${p.d}.rs`;
        const ok = (g && `src/game/${g[1]}.rs` === p.home) || pre.endsWith(dest.replace(/^src\//, '').replace(/\.rs$/, '').replace(/\//g, '::'));
        if (!ok) badRefs.push(`${p.at}: ${rel2(full)} names it as ${pre}::${m[2]}`);
      }
    }
  };
  scan(path.join(ROOT, 'src'));
  if (fs.existsSync(path.join(ROOT, 'crates'))) scan(path.join(ROOT, 'crates'));

  const { decls, top, lib, libFile } = declarations(created);
  const nBack = done.filter((p) => p.back).length;
  console.log(`between classes: ${done.length - nBack} functions to another class's file (${created.length} new files: ${created.join(' ')}), ${nBack} back into their game files; ${newMap.size} classes added to layout-map.tsv`);
  if (skipped.length) console.log(`! ${skipped.length} left where they are:\n  ${skipped.join('\n  ')}`);
  if (badRefs.length) console.log(`! ${badRefs.length} paths name a moved function through a module that won't have it (fix by hand):\n  ${badRefs.join('\n  ')}`);
  if (emptied.length) console.log(`! files left with no functions: ${emptied.join(' ')}`);
  if (DRY) {
    for (const [f, n, h] of how.sort((a, b) => a[0].localeCompare(b[0]))) console.log(`  ${String(n).padStart(4)}  ${f}  ${h}`);
    for (const [f, ps] of [...bySource].sort()) console.log(`  -${String(ps.filter((p) => p.item).length).padStart(3)}  ${f}`);
    for (const [g, re] of Object.entries(reAdded)) console.log(`  ${g}: ${re.length} re-export${re.length === 1 ? '' : 's'} added (${re.join(' ')})`);
    for (const f of Object.keys(decls)) console.log(`  ${rel2(f)}: module declarations added`);
    for (const [c, d] of newMap) console.log(`  layout-map.tsv: ${c}\t${d}`);
    for (const p of done) console.log(`  ${p.at}  ${p.from} -> ${p.back ? p.g : `src/${p.d}.rs`}`);
    return;
  }
  for (const [f, t] of texts) {
    if (t.s === null || t.s === lf(t.raw || '')) continue;
    fs.mkdirSync(path.dirname(path.join(ROOT, f)), { recursive: true });
    fs.writeFileSync(path.join(ROOT, f), withEol(t.s, t.eol || '\n'));
  }
  for (const [f, s] of Object.entries(decls)) fs.writeFileSync(f, s);
  const libEol = lib.includes('\r\n') ? '\r\n' : '\n';
  if (top.length) fs.writeFileSync(libFile, lib.replace(/\s*$/, libEol) + top.map((c) => `pub mod ${c};`).join(libEol) + libEol);
  if (newMap.size) {
    const mf = path.join(ROOT, 'docs', 'rust-plan', 'layout-map.tsv');
    const raw = fs.readFileSync(mf, 'utf8');
    const all = new Map([...map, ...newMap]);
    const lines = [...all].sort((a, b) => a[1].localeCompare(b[1]) || a[0].localeCompare(b[0])).map(([c, d]) => `${c}\t${d}`);
    fs.writeFileSync(mf, ['class\tmodule', ...lines].join(eolOf(raw)) + eolOf(raw));
  }
  for (const p of done) {
    const to = p.back ? p.g : `src/${p.d}.rs`;
    rows[p.i][COL.rustFile] = to;
    moved.push([rows[p.i][COL.address], p.name, p.from, to]);
  }
  fs.writeFileSync(TABLE, [header.join('\t'), ...rows.map((r) => r.join('\t'))].join(tableEol) + tableEol);
  const movedEol = movedText ? eolOf(movedText) : '\n';
  const movedHead = movedText ? movedText.replace(/(\r?\n)+$/, '') : 'address\tfunction\tfrom\tto';
  if (moved.length) fs.writeFileSync(MOVED, movedHead + movedEol + moved.map((m) => m.join('\t')).join(movedEol) + movedEol);
}
