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

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { GAME_FILES, baseClass } from './layout-map.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const DRY = process.argv.includes('--dry');
const TABLE = path.join(ROOT, 'docs', 'rust-plan', 'phase1-name-table.tsv');
const KEYWORDS = new Set('as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try gen'.split(' '));

const map = new Map(fs.readFileSync(path.join(ROOT, 'docs', 'rust-plan', 'layout-map.tsv'), 'utf8')
  .trim().split('\n').slice(1).map((l) => l.split('\t')));
const tableText = fs.readFileSync(TABLE, 'utf8');
const tableLines = tableText.replace(/\r\n/g, '\n').trim().split('\n');
const header = tableLines[0].split('\t');
const rows = tableLines.slice(1).map((l) => l.split('\t'));
const COL = { module: 1, address: 2, rustFile: 4, currentName: 5, display: 7, owner: 8 };

// Owner class per row, with REL neighbours filled in.
const cls = rows.map((r) => (r[COL.owner] ? baseClass(r[COL.owner]) : ''));
const byModule = {};
rows.forEach((r, i) => { if (r[COL.module] !== 'main') (byModule[r[COL.module]] ??= []).push(i); });
let inferred = 0;
for (const idx of Object.values(byModule)) {
  idx.sort((a, b) => parseInt(rows[a][COL.address], 16) - parseInt(rows[b][COL.address], 16));
  for (let k = 0; k < idx.length; k++) {
    if (cls[idx[k]]) continue;
    let p = k - 1; while (p >= 0 && !cls[idx[p]]) p--;
    let n = k + 1; while (n < idx.length && !cls[idx[n]]) n++;
    if (p >= 0 && n < idx.length && cls[idx[p]] === cls[idx[n]] && rows[idx[p]][COL.rustFile] === rows[idx[k]][COL.rustFile]) {
      cls[idx[k]] = cls[idx[p]];
      inferred++;
    }
  }
}
// The original cls[] filled in place may chain; that is fine: a run of
// unowned functions between two owned ones of one class all join it.

// (file, function) -> [row index, destination module path]
const dest = new Map();
rows.forEach((r, i) => {
  if (!GAME_FILES.has(r[COL.rustFile]) || !cls[i]) return;
  const d = map.get(cls[i]);
  if (!d) return;
  const parts = d.split('/').map((p) => (KEYWORDS.has(p) ? p + '_' : p));
  dest.set(`${r[COL.rustFile]}\0${r[COL.currentName]}`, [i, parts.join('/')]);
});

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
const out = new Map(); // dest -> Map(source file -> [items])
const moved = [];
const newSources = {};
let movedCount = 0;

for (const file of GAME_FILES) {
  const full = path.join(ROOT, file);
  const raw = fs.readFileSync(full, 'utf8');
  const crlf = raw.includes('\r\n');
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
    if (mac) kept = kept.replace(/\n?$/, '\n') + `#[allow(unused_imports)]\npub(crate) use ${mac[1]};\n`;
    keep.push(kept);
  }
  if (dests.size) {
    const re = [...dests].sort().map((d) => `pub use crate::${d.replace(/\//g, '::')}::*;`).join('\n');
    keep.push(`\n// Functions moved to one file per class (docs/LAYOUT.md), re-exported so\n// their old paths keep working.\n#[allow(unused_imports)]\nmod moved {}\n${re.split('\n').map((l) => '#[allow(unused_imports)]\n' + l).join('\n')}\n`);
  }
  const text = keep.join('');
  newSources[full] = crlf ? text.replace(/\n/g, '\r\n') : text;
}

// Write the class files.
const describe = (d) => {
  const classes = [...map].filter(([, v]) => v === d.replace(/_\b/g, '')).map(([c]) => c);
  return classes;
};
const files = {};
for (const [d, bySrc] of out) {
  const owners = [...map].filter(([, v]) => v.split('/').map((p) => (KEYWORDS.has(p) ? p + '_' : p)).join('/') === d).map(([c]) => `\`${c}\``);
  const count = [...bySrc.values()].reduce((a, b) => a + b.length, 0);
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
  files[path.join(ROOT, 'src', d + '.rs')] = s;
}

// Module declarations: every folder gets a mod.rs, the top ones go in lib.rs.
const tree = new Map(); // dir -> Set(child)
for (const d of out.keys()) {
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
  const modFile = path.join(ROOT, 'src', dir, 'mod.rs');
  const existing = fs.existsSync(modFile) ? fs.readFileSync(modFile, 'utf8') : null;
  const lines = [...children].sort().filter((c) => !existing || !new RegExp(`\\bmod ${c};`).test(existing)).map((c) => `pub mod ${c};`);
  if (existing) decls[modFile] = existing.replace(/\s*$/, '\n') + lines.join('\n') + '\n';
  else decls[modFile] = `//! ${FOLDER_DOC[dir] || dir}\n\n` + lines.join('\n') + '\n';
}
const libFile = path.join(ROOT, 'src', 'lib.rs');
const lib = fs.readFileSync(libFile, 'utf8');
const top = [...tree.get('')].sort().filter((c) => !new RegExp(`\\bmod ${c};`).test(lib));

console.log(`${movedCount} functions moved (${inferred} placed by neighbours) into ${out.size} files; ${top.length} new top-level modules: ${top.join(' ')}`);
if (DRY) process.exit(0);

for (const [f, s] of Object.entries(newSources)) fs.writeFileSync(f, s);
for (const [f, s] of Object.entries(files)) {
  if (fs.existsSync(f)) throw new Error(`${f} exists`);
  fs.mkdirSync(path.dirname(f), { recursive: true });
  fs.writeFileSync(f, s);
}
for (const [f, s] of Object.entries(decls)) fs.writeFileSync(f, s);
const libEol = lib.includes('\r\n') ? '\r\n' : '\n';
fs.writeFileSync(libFile, lib.replace(/\s*$/, libEol) + top.map((c) => `pub mod ${c};`).join(libEol) + libEol);
fs.writeFileSync(TABLE, [header.join('\t'), ...rows.map((r) => r.join('\t'))].join('\n') + '\n');
fs.writeFileSync(path.join(ROOT, 'docs', 'rust-plan', 'MOVED.tsv'),
  'address\tfunction\tfrom\tto\n' + moved.map((m) => m.join('\t')).join('\n') + '\n');
