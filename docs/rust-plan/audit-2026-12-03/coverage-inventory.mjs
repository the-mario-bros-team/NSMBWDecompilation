// Build the definitive inventory of medium/low-confidence function bodies.
import fs from 'node:fs';
import path from 'node:path';

const root = 'C:/Users/WitherULTRA7/wii-decomp/nmsbw-rust';
const base = 'C:/Users/WitherULTRA7/wii-decomp/nmsbw-rust';
const repo = 'C:/Users/WitherULTRA7/wii-decomp/nmsbw-rust';
const dirs = [
  'src/world_map', 'src/ui', 'src/resource', 'src/game', 'src/menus',
  'src/hud', 'src/framework', 'src/game_data', 'src/scenes', 'src/render',
  'src/boot',
];
const exclude = new Set(['src/game/player.rs']);

function walk(dir, out) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name).replace(/\\/g, '/');
    if (e.isDirectory()) walk(p, out);
    else if (e.name.endsWith('.rs')) out.push(p);
  }
}

const files = [];
for (const d of dirs) walk(d, files);

const rows = [];
for (const file of files) {
  if (exclude.has(file)) continue;
  const lines = fs.readFileSync(file, 'utf8').split(/\r?\n/);
  for (let i = 0; i < lines.length; i++) {
    const fm = lines[i].match(/^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?(?:unsafe\s+)?(?:extern\s+"[^"]*"\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)/);
    if (!fm) continue;
    const name = fm[1];
    // Doc block immediately above, allowing attribute lines between.
    const doc = [];
    let j = i - 1;
    while (j >= 0) {
      const t = lines[j];
      if (/^\s*\/\/\//.test(t)) { doc.unshift(t.replace(/^\s*\/\/\/\s?/, '')); j--; continue; }
      if (/^\s*#\[/.test(t) || /^\s*#!\[/.test(t)) { j--; continue; }
      break;
    }
    if (!doc.length) continue;
    const text = doc.join('\n');
    const cm = text.match(/# Confidence\s*\n([\s\S]*?)(?=\n# |$)/);
    let conf = '';
    if (cm) {
      const c = cm[1].match(/\b(high|medium|low)\b/);
      if (c) conf = c[1];
    } else {
      const c = text.match(/# Confidence:?\s*(high|medium|low)/);
      if (c) conf = c[1];
    }
    if (conf !== 'medium' && conf !== 'low') continue;

    // Claimed original address.
    let addr = '';
    const om = text.match(/# Original[^\n]*\n([\s\S]*?)(?=\n# |$)/);
    const sec = om ? om[1] : text;
    const pats = [
      /-\s*Ghidra:.*?\bat\s+0x([0-9A-Fa-f]{6,8})/,
      /-\s*Address:\s*`?0x([0-9A-Fa-f]{6,8})/,
      /-\s*Extent:\s*`?0x([0-9A-Fa-f]{6,8})/,
      /-\s*Original:\s*`?0x([0-9A-Fa-f]{6,8})/,
    ];
    for (const p of pats) {
      const m = sec.match(p);
      if (m) { addr = m[1].toUpperCase(); break; }
    }
    if (!addr) {
      const m = sec.match(/0x([0-9A-Fa-f]{6,8})/);
      if (m) addr = m[1].toUpperCase();
    }
    if (!addr) {
      const nm = name.match(/^fn_([0-9a-f]{8})$/i);
      if (nm) addr = nm[1].toUpperCase();
    }
    const folder = file.split('/').slice(0, 2).join('/');
    rows.push({ file, line: i + 1, name, addr, conf, folder });
  }
}

fs.writeFileSync('work/audit/coverage-inventory.json', JSON.stringify(rows, null, 0));
const byFolder = {};
for (const r of rows) {
  byFolder[r.folder] ??= { total: 0, medium: 0, low: 0, addr: 0, noaddr: 0 };
  byFolder[r.folder].total++;
  byFolder[r.folder][r.conf]++;
  if (r.addr) byFolder[r.folder].addr++; else byFolder[r.folder].noaddr++;
}
console.log(JSON.stringify(byFolder, null, 2));
console.log('TOTAL', rows.length, 'with addr', rows.filter(r => r.addr).length);
