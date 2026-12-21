// Phase 1.5 scan: bodyless executable targets referenced by data words in main.elf.
// Usage: node work/phase15/scan.mjs [--all]
// Excludes ledger rows, fn_<addr> definitions, and # Original (untabled) addresses.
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
const data = segs.filter((s) => !(s.flags & 1));
const readAt = (va, len) => {
  for (const s of segs) if (va >= s.vaddr && va + len <= s.vaddr + s.filesz) return elf.subarray(s.off + (va - s.vaddr), s.off + (va - s.vaddr) + len);
  return null;
};
const inExec = (va) => exec.some((s) => va >= s.vaddr && va + 4 <= s.vaddr + s.filesz);

const ledger = new Set(fs.readFileSync('ledger/functions.csv', 'utf8').split(/\r?\n/).map((l) => {
  const m = l.match(/(?:^|,)([0-9a-fA-F]{8})(?:,|$)/); return m ? m[1].toLowerCase() : null;
}).filter(Boolean));
const named = new Set(fs.readFileSync('work/phase15/src-index.txt', 'utf8').split(/\s+/).filter(Boolean));

// Addresses already carrying an untabled body (semantic names included).
const untabled = new Set();
for (const dir of ['src']) {
  const walk = (d) => {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, e.name);
      if (e.isDirectory()) walk(p);
      else if (e.name.endsWith('.rs')) {
        const t = fs.readFileSync(p, 'utf8');
        for (const m of t.matchAll(/^\/\/\/ # Original \(untabled\)[\s\S]{0,400}?0x([0-9a-fA-F]{6,8})/gm)) untabled.add(m[1].toLowerCase().padStart(8, '0'));
      }
    }
  };
  walk(dir);
}

const hits = new Map();
for (const s of data) {
  const buf = elf.subarray(s.off, s.off + s.filesz);
  for (let o = 0; o + 4 <= buf.length; o += 4) {
    const va = buf.readUInt32BE(o);
    if (!inExec(va)) continue;
    const a = va.toString(16).padStart(8, '0');
    if (ledger.has(a) || named.has(a) || untabled.has(a)) continue;
    const site = (s.vaddr + o).toString(16).padStart(8, '0');
    if (!hits.has(a)) hits.set(a, { addr: a, word0: readAt(va, 4).readUInt32BE(0).toString(16).padStart(8, '0'), sites: [] });
    hits.get(a).sites.push(site);
  }
}
const rows = [...hits.values()].sort((a, b) => b.sites.length - a.sites.length || a.addr.localeCompare(b.addr));
const lines = ['address\tword0\tpointers\tfirst_sites'];
for (const r of rows) lines.push(`${r.addr}\t${r.word0}\t${r.sites.length}\t${r.sites.slice(0, 3).join(',')}`);
fs.writeFileSync('work/phase15/candidates.tsv', lines.join('\n') + '\n');
console.error(`# ${rows.length} candidate bodyless targets (${rows.filter((r) => (parseInt(r.word0, 16) >>> 16) === 0x9421).length} with stwu prologue)`);
