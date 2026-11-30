// Finds Rust `call0(X)` / `call0_r(X)` / `call0_ret(X)` calls to a constant
// address where the original sets `r3` just before its `bl X`, i.e. a call
// that drops an argument (usually `this`).
//
// usage: node tools/audit-call0-r3.js <main.elf>
//
// `main.elf` comes from `node tools/dol2elf.mjs`. A finding is a lead, not a
// verdict: check the listing (`node tools/disasm-ppc.js <main.elf> <addr>`).
// Functions are matched by their `fn_<address>` name or their
// `Ghidra: FUN_x at 0x... (N bytes)` doc line.
const fs = require('fs');
const path = require('path');

const elf = process.argv[2];
if (!elf) {
  console.error('usage: node tools/audit-call0-r3.js <main.elf>');
  process.exit(1);
}
const repo = path.resolve(__dirname, '..');

// Load the repo's decoder without running its main loop.
let src = fs.readFileSync(path.join(__dirname, 'disasm-ppc.js'), 'utf8');
src = src.slice(0, src.indexOf('for (const a of addrs)'));
src = src.replace('const path = process.argv[2];', 'const path = ELF;').replace(/const addrs = [^\n]*\n/, '');
const mod = new Function('require', 'process', 'ELF', src + '\nreturn { dec, readAt };')(require, process, elf);

const files = [];
(function walk(d) {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const p = path.join(d, e.name);
    if (e.isDirectory()) walk(p);
    else if (p.endsWith('.rs')) files.push(p);
  }
})(path.join(repo, 'src'));

const constRe = /const ([A-Z][A-Z0-9_]*): (?:usize|u32) = 0x([0-9A-Fa-f_]+);/g;
const globalConst = new Map();
const text = new Map();
for (const f of files) {
  const t = fs.readFileSync(f, 'utf8');
  text.set(f, t);
  for (const m of t.matchAll(constRe)) {
    if (!globalConst.has(m[1])) globalConst.set(m[1], parseInt(m[2].replace(/_/g, ''), 16));
  }
}

function resolve(expr, local) {
  expr = expr.trim().replace(/ as (u32|usize)$/, '');
  let m = /^0x([0-9A-Fa-f_]+)$/.exec(expr);
  if (m) return parseInt(m[1].replace(/_/g, ''), 16);
  m = /^([A-Z][A-Z0-9_]*)$/.exec(expr);
  if (m) return local.get(m[1]) ?? globalConst.get(m[1]);
  return undefined;
}

// Integer instructions whose first operand is the destination. The decoder
// prints FPRs as `rN` too, so float loads and arithmetic are excluded.
const writesR3 = (t) => /^(?!st|cmp|b|mt|psq|dc|ic|lf|f)\S+ r3,/.test(t);
const isBranch = (w) => {
  const op = w >>> 26;
  return op === 18 || op === 16 || (op === 19 && [16, 528].includes((w >>> 1) & 0x3ff));
};

// Whether the function at `addr` reads `r3` before it writes it (an argument).
// Follows both sides of conditional branches and unconditional branches, up to
// 64 instructions per path; anything it can't follow (an indirect branch, an
// unreadable word) counts as a read, so the answer errs towards reporting.
const usesR3 = new Map();
function readsR3(addr) {
  if (usesR3.has(addr)) return usesR3.get(addr);
  usesR3.set(addr, true); // recursion guard: assume used meanwhile
  const result = pathReadsR3(addr, new Set(), 0);
  usesR3.set(addr, result);
  return result;
}

function pathReadsR3(pc, seen, depth) {
  if (depth > 8) return true;
  for (let n = 0; n < 64; n++, pc += 4) {
    if (seen.has(pc)) return false; // a loop back to code already checked
    seen.add(pc);
    let w;
    try { w = mod.readAt(pc, 4).readUInt32BE(0); } catch { return true; }
    const op = w >>> 26;
    if (w === 0x4e800020) return false; // returns without reading r3
    if (op === 18) {
      const dst = (pc + (((w & 0x3fffffc) << 6) >> 6)) >>> 0;
      if ((w & 1) === 0) { pc = dst - 4; continue; } // b: follow it
      // The compiler's register save helpers (`_savegpr_14`..) store r14-r31.
      if (dst >= 0x802dcd40 && dst < 0x802dcdd0) continue;
      // A call: r3 is an argument if the callee reads it, else its result.
      return readsR3(dst);
    }
    if (op === 16) {
      const dst = (pc + (((w & 0xfffc) << 16) >> 16)) >>> 0;
      if (pathReadsR3(dst, new Set(seen), depth + 1)) return true;
      continue; // and the fall-through
    }
    if (isBranch(w)) return true; // bcctr / conditional bclr: can't follow
    if (w === 0x44000002) continue; // sc: no register operands
    // mfmsr / mfspr / mftb / mfcr write rD and read no GPR; the decoder prints
    // them as X31_n.
    if (op === 31 && [19, 83, 339, 371].includes((w >>> 1) & 0x3ff)) {
      if (((w >>> 21) & 31) === 3) return false;
      continue;
    }
    const t = mod.dec(w, pc);
    const ops = t.replace(/^\S+\s*/, '').split(',').map((s) => s.trim());
    const regs = ops.map((o) => (/\((r\d+)\)$/.exec(o) || [null, o])[1]);
    const store = /^(st|cmp|mt|tw|dc|ic)/.test(t);
    const sources = store ? regs : regs.slice(1);
    if (sources.includes('r3')) return true;
    if (!store && regs[0] === 'r3' && !/^(lf|f|psq)/.test(t)) return false;
  }
  return true;
}

const out = [];
for (const [f, t] of text) {
  const local = new Map();
  for (const m of t.matchAll(constRe)) local.set(m[1], parseInt(m[2].replace(/_/g, ''), 16));
  const lines = t.split('\n');
  let orig = null;
  let size = 0;
  let fnName = '';
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    let m = /Ghidra: `FUN_[0-9a-f]+` at `0x([0-9A-Fa-f]+)` \((\d+) bytes\)/.exec(l);
    if (m) { orig = parseInt(m[1], 16); size = +m[2]; continue; }
    m = /^pub(\(crate\))? (unsafe )?fn (\w+)|^(unsafe )?fn (\w+)/.exec(l);
    if (m) {
      fnName = m[3] || m[5];
      const a = /^fn_([0-9a-f]{8})$/.exec(fnName);
      if (a) { orig = parseInt(a[1], 16); if (!size) size = 0x400; }
      continue;
    }
    if (/^}/.test(l)) { orig = null; size = 0; continue; }
    if (!orig) continue;
    for (const c of l.matchAll(/\b(?:platform::)?call0(?:_r|_ret)?\(([^()]*(?:\([^()]*\))?[^()]*)\)/g)) {
      const target = resolve(c[1], local);
      if (target === undefined || !readsR3(target)) continue;
      let buf;
      try { buf = mod.readAt(orig, Math.min(size || 0x400, 0x2000)); } catch { continue; }
      for (let o = 0; o + 4 <= buf.length; o += 4) {
        const w = buf.readUInt32BE(o);
        if ((w >>> 26) !== 18 || (w & 1) === 0) continue;
        const dst = (orig + o + (((w & 0x3fffffc) << 6) >> 6)) >>> 0;
        if (dst !== target) continue;
        let setter = null;
        for (let k = o - 4; k >= 0 && k >= o - 40; k -= 4) {
          const wk = buf.readUInt32BE(k);
          if (isBranch(wk)) break;
          const txt = mod.dec(wk, orig + k);
          if (writesR3(txt)) { setter = `${(orig + k).toString(16)}: ${txt}`; break; }
        }
        if (setter) {
          out.push(`${path.relative(repo, f)}:${i + 1} ${fnName}: call0 of ${target.toString(16)}; ` +
            `the original's bl at ${(orig + o).toString(16)} sets r3 (${setter})`);
        }
      }
    }
  }
}
console.log(out.join('\n'));
console.error(`${out.length} findings`);
