// Phase 1.5 picker: list bodyless targets in a main.dol pointer table.
// Usage: node work/phase15/pick.mjs <table hex> <slots> [firstSlot] [lastSlot]
import fs from 'node:fs';

const elf = fs.readFileSync('work/dol/main.elf');
const phoff = elf.readUInt32BE(0x1c), phentsize = elf.readUInt16BE(0x2a), phnum = elf.readUInt16BE(0x2c);
const segs = [];
for (let i = 0; i < phnum; i++) {
  const o = phoff + i * phentsize;
  if (elf.readUInt32BE(o) !== 1) continue;
  segs.push({ off: elf.readUInt32BE(o + 4), vaddr: elf.readUInt32BE(o + 8), filesz: elf.readUInt32BE(o + 16), flags: elf.readUInt32BE(o + 24) });
}
const readAt = (va, len) => {
  for (const s of segs) if (va >= s.vaddr && va + len <= s.vaddr + s.filesz) return elf.subarray(s.off + (va - s.vaddr), s.off + (va - s.vaddr) + len);
  return null;
};
const inExec = (va) => segs.some((s) => (s.flags & 1) && va >= s.vaddr && va < s.vaddr + s.filesz);
const ledger = new Set(fs.readFileSync('ledger/functions.csv', 'utf8').split(/\r?\n/).map((l) => {
  const m = l.match(/(?:^|,)([0-9a-fA-F]{8})(?:,|$)/); return m ? m[1].toLowerCase() : null;
}).filter(Boolean));
const src = fs.readFileSync('work/phase15/src-index.txt', 'utf8').split(/\s+/).filter(Boolean);
const named = new Set(src.map((s) => s.toLowerCase().replace(/^fn_/, '')));
const [tableArg, slotsArg, firstArg, lastArg] = process.argv.slice(2);
const table = parseInt(tableArg, 16), slots = parseInt(slotsArg, 10);
const first = firstArg ? parseInt(firstArg, 10) : 0, last = lastArg ? parseInt(lastArg, 10) : slots - 1;
const words = readAt(table, slots * 4);
if (!words) { console.error('table unmapped', tableArg); process.exit(1); }
const out = [];
for (let i = first; i <= last; i++) {
  const va = words.readUInt32BE(i * 4);
  if (!inExec(va)) continue;
  const addr = va.toString(16).padStart(8, '0');
  if (ledger.has(addr) || named.has(addr)) continue;
  const w = readAt(va, 4);
  out.push(`${i}\t0x${addr}\t${w ? w.readUInt32BE(0).toString(16).padStart(8, '0') : '????????'}`);
}
console.log('slot\taddress\tword0');
console.log(out.join('\n'));
console.log(`# ${out.length} bodyless targets in ${tableArg} slots ${first}..${last}`);
