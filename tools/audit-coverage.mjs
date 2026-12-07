#!/usr/bin/env node
// Phase 1.4 audit coverage: medium/low-confidence bodies in the unheld folders
// versus the bodies recorded in docs/rust-plan/audit-ledger.tsv.
import fs from 'node:fs';

const folders = ['src/world_map', 'src/ui', 'src/resource', 'src/game', 'src/menus', 'src/hud', 'src/framework', 'src/game_data', 'src/scenes', 'src/render', 'src/boot'];
const exclude = new Set(['src/game/player.rs']);

function walk(dir, out) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = dir + '/' + e.name;
    if (e.isDirectory()) walk(p, out);
    else if (e.name.endsWith('.rs')) out.push(p);
  }
  return out;
}

const bodies = [];
for (const file of walk('src', [])) {
  if (!folders.some((f) => file.startsWith(f + '/'))) continue;
  if (exclude.has(file)) continue;
  const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/);
  for (let i = 0; i < lines.length; i++) {
    const fm = lines[i].match(/^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:unsafe\s+)?(?:extern\s+"[^"]*"\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)/);
    if (!fm) continue;
    const doc = [];
    let j = i - 1;
    while (j >= 0) {
      const t = lines[j];
      if (/^\s*\/\/\//.test(t)) { doc.unshift(t.replace(/^\s*\/\/\/\s?/, '')); j--; continue; }
      if (/^\s*#\[/.test(t)) { j--; continue; }
      break;
    }
    if (!doc.length) continue;
    const text = doc.join('\n');
    const cm = text.match(/# Confidence\s*\n([\s\S]*?)(?=\n# |$)/);
    let conf = '';
    if (cm) { const c = cm[1].match(/\b(high|medium|low)\b/); if (c) conf = c[1]; }
    else { const c = text.match(/# Confidence:?\s*(high|medium|low)/); if (c) conf = c[1]; }
    if (!conf) { const c = text.match(/- Confidence:?\s*(high|medium|low)/i); if (c) conf = c[1].toLowerCase(); }
    if (conf !== 'medium' && conf !== 'low') continue;
    bodies.push({ file, line: i + 1, name: fm[1], conf });
  }
}

const ledger = fs.readFileSync('docs/rust-plan/audit-ledger.tsv', 'utf8').split(/\r?\n/).slice(2).filter(Boolean);
const settled = new Set();
for (const r of ledger) {
  const p = r.split('\t');
  if (p[0] && p[1]) settled.add(p[0] + '|' + p[1]);
}
// Bodies already settled by the 2026-12-03 lane reports (each `fn_<addr>` is a
// body explicitly decoded and verdicted in a lane report).
const laneDir = 'docs/rust-plan/audit-2026-12-03';
const laneNames = new Set();
for (const f of fs.readdirSync(laneDir).filter((x) => /^lane-.*\.md$/.test(x))) {
  const text = fs.readFileSync(laneDir + '/' + f, 'utf8');
  for (const m of text.matchAll(/\b(fn_[0-9a-f]{8})\b/g)) laneNames.add(m[1]);
}

const remaining = bodies.filter((b) => !settled.has(b.file + '|' + b.name) && !laneNames.has(b.name));
const byFolder = {};
for (const b of bodies) {
  const f = b.file.split('/').slice(0, 2).join('/');
  byFolder[f] ??= { total: 0, settled: 0 };
  byFolder[f].total++;
  if (settled.has(b.file + '|' + b.name) || laneNames.has(b.name)) byFolder[f].settled++;
}
console.log(JSON.stringify({
  inventory: bodies.length,
  settled: bodies.length - remaining.length,
  remaining: remaining.length,
  pct: bodies.length ? Math.round(((bodies.length - remaining.length) / bodies.length) * 1000) / 10 : 100,
  byFolder,
}, null, 2));
