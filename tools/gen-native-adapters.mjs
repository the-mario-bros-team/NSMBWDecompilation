#!/usr/bin/env node
// Generate native-hooks adapters for every method of the given classes, from
// the name table (docs/rust-plan/phase1-name-table.tsv) and each body's Rust
// signature. Output: crates/native-hooks/src/generated.rs (do not edit by hand).
//
//   node tools/gen-native-adapters.mjs dActor_c dEn_c ... [module:<rel> ...] [not:<class> ...]
//                                      [addr:<hex> ...] [addrs:<file> ...]
//
// `module:<rel>` (d_profileNP, d_basesNP, d_enemiesNP, d_en_bossNP) adds every
// function of that REL with a Rust body, except those of the `not:` classes.
// `addr:<hex>` adds one main-program function with no class (OS/SDK code such
// as `addr:801ed3c0`). `addrs:<file>` reads one `addr:<hex>` (or bare hex) per
// line, so a long list does not overflow the command line.
// `untabled:<dir>` adds every `pub unsafe fn fn_<hex>` in that folder whose
// doc block is `# Original (untabled)` (Phase 1.5 bodies, no name-table row).
// `out:<file>` writes to that file instead of generated.rs, so the untabled
// table is generated on its own:
//   node tools/gen-native-adapters.mjs untabled:src/subsystems out:crates/native-hooks/src/generated_untabled.rs
// They go to REL_BODIES by their location in the module's text section, and
// native-hooks switches them in when the module links.
//
// An adapter reads integer and pointer arguments from r3.. and float ones
// from f1.., in order (the EABI for these signatures), runs the body under the
// guest runtime and returns its value for r3; a float result is reported as
// f1 (`hle_os::set_native_f1`), which the checker then compares. Bodies whose
// signature has a type the adapter cannot read are left out, and so are the
// addresses listed in HAND below, which lib.rs registers itself. Bodies left
// out that have a HAND_GATED adapter are counted, not listed.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const argv = process.argv.slice(2);
const outArg = argv.find((a) => a.startsWith('out:'));
const OUT = outArg ? path.resolve(ROOT, outArg.slice(4)) : path.join(ROOT, 'crates', 'native-hooks', 'src', 'generated.rs');
const classes = new Set(argv.filter((a) => !/^(module|not|addr|addrs|untabled|out):/.test(a)));
const addrs = new Set(argv.filter((a) => a.startsWith('addr:')).map((a) => a.slice(5).toLowerCase().replace(/^0x/, '')));
for (const f of argv.filter((a) => a.startsWith('addrs:')).map((a) => a.slice(6))) {
  for (const line of fs.readFileSync(f, 'utf8').split(/\r?\n/)) {
    const a = line.trim().replace(/^addr:/, '').replace(/^0x/, '').toLowerCase();
    if (a) addrs.add(a);
  }
}
const modules = new Set(argv.filter((a) => a.startsWith('module:')).map((a) => a.slice(7)));
const except = new Set(argv.filter((a) => a.startsWith('not:')).map((a) => a.slice(4)));
// Each REL's text section (index 1) at its placeholder address: module id, start.
const REL_TEXT = {
  d_profileNP: [1, 0x805000e0],
  d_basesNP: [2, 0x806000f0],
  d_enemiesNP: [3, 0x80a000f0],
  d_en_bossNP: [4, 0x80c000f0],
};
const untabledDirs = argv.filter((a) => a.startsWith('untabled:')).map((a) => a.slice(9));
if (!classes.size && !modules.size && !addrs.size && !untabledDirs.length) {
  console.error('usage: node tools/gen-native-adapters.mjs <class>... [module:<rel>...] [not:<class>...] [addr:<hex>...]');
  process.exit(1);
}

// Registered by hand in crates/native-hooks/src/lib.rs.
const HAND = new Set(
  [...fs.readFileSync(path.join(ROOT, 'crates', 'native-hooks', 'src', 'lib.rs'), 'utf8')
    .matchAll(/register_native(?:_void)?\(0x([0-9A-F]{4})_([0-9A-F]{4})/g)]
    .map((m) => (m[1] + m[2]).toLowerCase()),
);

// Gated by hand in lib.rs's HAND_GATED: not reported as left out when the
// generator cannot read their signature.
const HAND_GATED = new Set(
  [...fs.readFileSync(path.join(ROOT, 'crates', 'native-hooks', 'src', 'lib.rs'), 'utf8')
    .matchAll(/^\s+\(0x([0-9A-F]{4})_([0-9A-F]{4}), \w+, HandKind::/gm)]
    .map((m) => (m[1] + m[2]).toLowerCase()),
);
let byHand = 0;
const skip = (addr, msg) => { if (HAND_GATED.has(addr)) byHand++; else skipped.push(msg); };

const INT = new Set(['u32', 'i32', 'usize', 'isize', 'u16', 'i16', 'u8', 'i8', 'bool']);
const FLOAT = new Set(['f32', 'f64']);
const rows = fs.readFileSync(path.join(ROOT, 'docs', 'rust-plan', 'phase1-name-table.tsv'), 'utf8')
  .trim().split('\n').slice(1).map((l) => l.split('\t'));
// Untabled bodies get a row of the same shape: [, module, address, , file, name, , display, owner].
const tabled = new Set(rows.map((r) => (r[2] || '').replace(/^0x/, '').toLowerCase()));
// Bodies renamed from fn_<addr> are listed in applied.tsv (address, name).
const appliedPath = path.join(ROOT, 'docs', 'rust-plan', 'renames', 'applied.tsv');
const renamed = new Map(!fs.existsSync(appliedPath) ? [] : fs.readFileSync(appliedPath, 'utf8')
  .trim().split(/\r?\n/).slice(1).map((l) => l.split('\t')).map(([a, n]) => [n, a.replace(/^0x/, '')]));
const untabledRel = new Set();
for (const dir of untabledDirs) {
  const base = dir.replace(/\\/g, '/').replace(/\/$/, '');
  for (const f of fs.readdirSync(path.join(ROOT, base)).filter((n) => n.endsWith('.rs')).sort()) {
    const rustFile = `${base}/${f}`;
    const src = fs.readFileSync(path.join(ROOT, rustFile), 'utf8');
    for (const m of src.matchAll(/((?:^[ \t]*(?:\/\/\/|#\[).*\r?\n)+)[ \t]*pub unsafe fn ([a-z0-9_]+)\s*\(/gm)) {
      const [, doc, name] = m;
      const addr = renamed.get(name) ?? /(?:^fn|_)(80[0-9a-f]{6})$/.exec(name)?.[1];
      if (!addr || !/# Original \(untabled\)/.test(doc) || tabled.has(addr)) continue;
      addrs.add(addr);
      // A placeholder address at or above 0x80500000 is in a REL: the last
      // module whose text starts at or below it.
      const at = parseInt(addr, 16);
      const [module = 'main'] = Object.entries(REL_TEXT).filter(([, [, start]]) => at >= start).pop() ?? [];
      if (module !== 'main') untabledRel.add(addr);
      rows.push(['', module, `0x${addr}`, '', rustFile, name, '', `untabled ${name}`, '']);
    }
  }
}

const out = [];
const regs = [];
const relRegs = [];
const skipped = [];
// Each file's public bodies by name: [whole, name, params, ->, return type].
const fileCache = {};
const bodies = (rustFile) => (fileCache[rustFile] ??= new Map(
  [...fs.readFileSync(path.join(ROOT, rustFile), 'utf8')
    .matchAll(/pub unsafe fn ([A-Za-z0-9_]+)\s*\(([^)]*)\)\s*(->\s*([^{]+?))?\s*\{/g)]
    .map((m) => [m[1], [m[0], m[2], m[3], m[4]]]),
));
for (const r of rows) {
  const [, module, address, , rustFile, currentName, , display, owner] = r;
  const addr = address.replace(/^0x/, '').toLowerCase();
  const rel = (modules.has(module) && !except.has(owner)) || untabledRel.has(addr);
  if (!rel && (module !== 'main' || !(classes.has(owner) || addrs.has(addr)))) continue;
  if (HAND.has(addr)) continue;
  const m = bodies(rustFile).get(currentName);
  if (!m) { skip(addr, `${address} ${display}: no public body ${currentName}`); continue; }
  const params = m[1].split(',').map((s) => s.trim()).filter(Boolean).map((p) => {
    const i = p.indexOf(':');
    return { name: p.slice(0, i).trim(), ty: p.slice(i + 1).trim() };
  });
  const ret = (m[3] || '()').trim();
  if (ret !== '()' && !INT.has(ret) && !FLOAT.has(ret)) { skip(addr, `${address} ${display}: returns ${ret}`); continue; }
  let g = 3, f = 1, ok = true;
  const args = params.map((p) => {
    if (INT.has(p.ty)) return p.ty === 'bool' ? `gprs[${g++}] & 0xFF != 0` : `gprs[${g++}] as ${p.ty}`;
    if (/^\*(mut|const) /.test(p.ty)) return `gprs[${g++}] as usize as ${p.ty}`;
    if (FLOAT.has(p.ty)) return `fprs[${f++}][0] as ${p.ty}`;
    ok = false;
    return '';
  });
  if (!ok || g > 11 || f > 9) { skip(addr, `${address} ${display}: arguments (${m[1].replace(/\s+/g, ' ')})`); continue; }
  const mod = rustFile.replace(/^src\//, '').replace(/\.rs$/, '').replace(/\//g, '::');
  const call = `nsmbw::${mod}::${currentName}(${args.join(', ')})`;
  const body = ret === '()' ? `${call};\n        0`
    : FLOAT.has(ret) ? `hle_os::set_native_f1(${call} as f64);\n        0`
    : ret === 'bool' ? `u32::from(${call})` : `${call} as u32`;
  const kind = ret === '()' ? 'Kind::Void' : FLOAT.has(ret) ? 'Kind::Float' : 'Kind::Word';
  const fname = `n_${addr}`;
  out.push(
    `/// \`${display}\` (\`${address}\`).\n` +
    `unsafe fn ${fname}(\n    runtime: &mut (dyn GuestRuntime + 'static),\n    gprs: &[u32; 32],\n    fprs: &[[f64; 2]; 32],\n) -> u32 {\n` +
    `    let _ = (gprs, fprs);\n    nsmbw::platform::with_guest_runtime(runtime, || {\n        ${body}\n    })\n}\n`,
  );
  const hex = `0x${addr.slice(0, 4).toUpperCase()}_${addr.slice(4).toUpperCase()}`;
  if (rel) {
    const [id, start] = REL_TEXT[module];
    relRegs.push(`    (${hex}, ${id}, 0x${(parseInt(addr, 16) - start).toString(16).toUpperCase()}, ${fname}, ${kind}),`);
  } else {
    regs.push(`    (${hex}, ${fname}, ${kind}),`);
  }
}

const text =
  `//! Generated by \`node tools/gen-native-adapters.mjs ${argv.join(' ')}\`: do not edit.\n` +
  `//! One adapter per method of those classes with a Rust body (see the tool).\n\n` +
  `#![allow(clippy::unnecessary_cast)]\n\n` +
  `use guest_cpu::GuestRuntime;\nuse hle_os::NativeBody;\n\n` +
  out.join('\n') +
  `\n/// What a function returns, so the checker compares the right register.\n` +
  `#[derive(Clone, Copy)]\npub enum Kind {\n    /// A word in r3.\n    Word,\n    /// Nothing.\n    Void,\n    /// A float in f1.\n    Float,\n}\n\n` +
  `/// Address, adapter, and what the function returns.\n` +
  `pub const BODIES: &[(u32, NativeBody, Kind)] = &[\n${regs.join('\n')}\n];\n\n` +
  `/// REL functions: placeholder address (\`docs/REL.md\`), module id, offset in\n` +
  `/// the module's text section (index 1), adapter, and what it returns.\n` +
  `pub const REL_BODIES: &[(u32, u32, u32, NativeBody, Kind)] = &[\n${relRegs.join('\n')}\n];\n`;
fs.writeFileSync(OUT, text);
console.log(`${regs.length} adapters, ${relRegs.length} REL adapters, ${byHand} by hand (HAND_GATED), ${skipped.length} left out`);
for (const s of skipped) console.log('  left out: ' + s);
