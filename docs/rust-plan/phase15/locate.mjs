// Phase 1.5 locator: for each candidate, find the pointer run and the src file naming it.
// Usage: node work/phase15/locate.mjs <in.tsv> <out.tsv>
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
const readAt = (va, len) => {
  for (const s of segs) if (va >= s.vaddr && va + len <= s.vaddr + s.filesz) return elf.subarray(s.off + (va - s.vaddr), s.off + (va - s.vaddr) + len);
  return null;
};
const ptrAt = (va) => { const b = readAt(va, 4); return b ? b.readUInt32BE(0) : null; };
const inExec = (va) => exec.some((s) => va >= s.vaddr && va < s.vaddr + s.filesz);

// index every .rs file text once
const files = [];
const walk = (d) => {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const p = path.join(d, e.name);
    if (e.isDirectory()) walk(p);
    else if (e.name.endsWith('.rs')) files.push({ path: p.replace(/\\/g, '/'), text: fs.readFileSync(p, 'utf8').toLowerCase() });
  }
};
walk('src');

function runOf(site) {
  let base = site;
  for (let i = 0; i < 400; i++) {
    const prev = ptrAt(base - 4);
    if (prev === null || !inExec(prev)) break;
    base -= 4;
  }
  let end = site;
  for (let i = 0; i < 400; i++) {
    const next = ptrAt(end + 4);
    if (next === null || !inExec(next)) break;
    end += 4;
  }
  return { base, slots: (end - base) / 4 + 1 };
}
function ownerOf(base) {
  const hex = base.toString(16).padStart(8, '0');
  const forms = [hex, '0x' + hex.slice(0, 4) + '_' + hex.slice(4), hex.slice(0, 4) + '_' + hex.slice(4)];
  for (const f of forms) {
    const hits = files.filter((x) => x.text.includes(f));
    if (hits.length) return hits.slice(0, 2).map((h) => h.path).join('|');
  }
  return '-';
}

const [inFile, outFile] = process.argv.slice(2);
const lines = fs.readFileSync(inFile, 'utf8').split(/\r?\n/).filter(Boolean);
const out = ['address\tword0\tpointers\trunbase\tslots\towner'];
for (const l of lines) {
  const [addr, word0, pointers, sites] = l.split('\t');
  const first = (sites || '').split(',')[0];
  if (!first) continue;
  const { base, slots } = runOf(parseInt(first, 16));
  out.push(`${addr}\t${word0}\t${pointers}\t${base.toString(16).padStart(8, '0')}\t${slots}\t${ownerOf(base)}`);
}
fs.writeFileSync(outFile, out.join('\n') + '\n');
console.error(`located ${out.length - 1} candidates -> ${outFile}`);
