// Phase 1.5 text scan: prologue-shaped function starts in executable segments
// that are not in the ledger, have no fn_ body, and are not already staged.
// Usage: node work/phase15/scan-text.mjs
import fs from 'node:fs';
import path from 'node:path';

const elf = fs.readFileSync('work/dol/main.elf');
const phoff = elf.readUInt32BE(0x1c), phentsize = elf.readUInt16BE(0x2a), phnum = elf.readUInt16BE(0x2c);
const segs = [];
for (let i = 0; i < phnum; i++) {
  const o = phoff + i * phentsize;
  if (elf.readUInt32BE(o) !== 1) continue;
  segs.push({ off: elf.readUInt32BE(o + 4), vaddr: elf.readUInt32BE(o + 8), filesz: elf.readUInt32BE(o + 16), flags: elf.readUInt32BE(o + 24) });
}
const exec = segs.filter((s) => s.flags & 1);
const ledger = new Set(fs.readFileSync('ledger/functions.csv', 'utf8').split(/\r?\n/).map((l) => {
  const m = l.match(/(?:^|,)([0-9a-fA-F]{8})(?:,|$)/); return m ? m[1].toLowerCase() : null;
}).filter(Boolean));
const named = new Set(fs.readFileSync('work/phase15/src-index.txt', 'utf8').split(/\s+/).filter(Boolean));
const untabled = new Set();
const walk = (d) => {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const p = path.join(d, e.name);
    if (e.isDirectory()) walk(p);
    else if (e.name.endsWith('.rs')) {
      const t = fs.readFileSync(p, 'utf8');
      for (const m of t.matchAll(/# Original \(untabled\)[\s\S]{0,400}?0x([0-9a-fA-F]{6,8})/g)) untabled.add(m[1].toLowerCase().padStart(8, '0'));
    }
  }
};
walk('src');
const already = new Set();
for (const l of fs.readFileSync('work/phase15/candidates.tsv', 'utf8').split(/\r?\n/).filter((x) => x && !x.startsWith('address'))) already.add(l.split('\t')[0]);

const out = [];
for (const s of exec) {
  const buf = elf.subarray(s.off, s.off + s.filesz);
  for (let o = 4; o + 4 <= buf.length; o += 4) {
    const w = buf.readUInt32BE(o), prev = buf.readUInt32BE(o - 4);
    const pro = (w >>> 16) === 0x9421 || w === 0x7c0802a6 || w === 0x4e800020;
    if (!pro) continue;
    const entry = prev === 0x4e800020 || prev === 0x60000000 || prev === 0 || ((prev >>> 26) === 18) || ((prev >>> 26) === 16);
    if (!entry) continue;
    const va = s.vaddr + o;
    const a = va.toString(16).padStart(8, '0');
    if (ledger.has(a) || named.has(a) || untabled.has(a) || already.has(a)) continue;
    out.push(`${a}\t${w.toString(16).padStart(8, '0')}\t0\tunreferenced`);
  }
}
out.sort((x, y) => parseInt(x, 16) - parseInt(y, 16));
fs.writeFileSync('work/phase15/unreferenced.tsv', out.join('\n') + '\n');
fs.mkdirSync('work/phase15/refslices', { recursive: true });
let k = 0;
for (let i = 0; i < out.length; i += 28, k++) fs.writeFileSync(`work/phase15/refslices/r${String(k).padStart(2, '0')}.tsv`, out.slice(i, i + 28).join('\n') + '\n');
console.error(`# ${out.length} unreferenced prologue starts, ${k} slices`);
