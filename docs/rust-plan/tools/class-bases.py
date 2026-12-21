# Phase 1.2: class sizes and base classes from main.dol and the four RELs.
#
# Evidence used (all decoded from the binaries; names only from RootCubed's
# symbols and the name table):
#   * `<X>_classInit()` (profile build): `li r3,SIZE`, `bl operator new`, then
#     the first `bl` with r3 = the new object. If the callee is X's own
#     constructor, SIZE is X's size. If X's constructor is inlined, the callee
#     is the base constructor and the inlined code stores vtables at +0x60
#     (one store = the callee's class is X's direct base; more = inlined
#     intermediate classes in between).
#   * `X::__ct` (named constructors in main.dol): the first `bl` made while r3
#     still holds `this` (skipping __save_gpr/__restore_gpr) is the base
#     constructor.
# usage: python docs/rust-plan/tools/class-bases.py <elf-dir> <symbols.tsv> <out.tsv>
#   <elf-dir>: main.elf and the four REL ELFs from `node tools/rel2elf.mjs`
#   <symbols.tsv>: RootCubed's E1 symbols (address, mangled, demangled)
import csv
import os
import re
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))) + '/'
D = os.path.join(sys.argv[1], '')
MODULES = ['main', 'd_profileNP', 'd_basesNP', 'd_enemiesNP', 'd_en_bossNP']

segs = []
for m in MODULES:
    data = open(D + m + '.elf', 'rb').read()
    phoff, = struct.unpack('>I', data[28:32])
    phentsize, phnum = struct.unpack('>HH', data[42:46])
    for i in range(phnum):
        t, off, vaddr, _, filesz, _, flags, _ = struct.unpack('>8I', data[phoff + i * phentsize: phoff + (i + 1) * phentsize])
        if t == 1 and filesz:
            segs.append((vaddr, filesz, data, off, m))


def word(a):
    for v, n, data, off, _ in segs:
        if v <= a < v + n:
            return struct.unpack('>I', data[off + a - v: off + a - v + 4])[0]
    return None


def module_of(a):
    for v, n, _, _, m in segs:
        if v <= a < v + n:
            return m
    return '?'


# names: RootCubed symbols for main; the name table (analysis addresses) for all
name = {}
for line in open(sys.argv[2], encoding='utf-8'):
    p = line.rstrip('\n').split('\t')
    if len(p) >= 3:
        name[int(p[0], 16)] = (p[1], p[2])
with open(ROOT + 'docs/rust-plan/phase1-name-table.tsv', encoding='utf-8') as f:
    for r in csv.DictReader(f, delimiter='\t'):
        a = int(r['address'], 16)
        if a not in name and r['chosenName']:
            name[a] = (r['chosenName'], r['chosenDisplay'] or r['chosenName'])

ctor_of = {a: d.split('::__ct')[0] for a, (m, d) in name.items() if m.startswith('__ct__')}
NEW = {a for a, (m, d) in name.items() if m.startswith('__nw__')}
classinit = {}
for a, (m, d) in name.items():
    mm = re.match(r'^(\w+)_classInit\b', d) or re.match(r'^(\w+)_classInit\b', m)
    if mm:
        classinit[mm.group(1)] = a
SAVE = (0x802DCD40, 0x802DCDD8)


def sx(v, bits):
    return v - (1 << bits) if v & (1 << (bits - 1)) else v


LOGICAL31 = {444, 28, 124, 316, 60, 412, 476, 284, 24, 536, 792, 824, 922, 954, 26}
NOWRITE31 = {151, 183, 215, 247, 407, 439, 662, 918, 150, 0, 32, 4, 86, 54, 278, 470, 982, 1014}


def step(a, w, this, const):
    """Update the `this` register set and known constants for one instruction.
    Returns ('bl', target) / ('end', None) / ('vt', value) / None."""
    op = w >> 26
    rd, ra, rb = (w >> 21) & 31, (w >> 16) & 31, (w >> 11) & 31
    if w == 0x4E800020 or w == 0x4E800420:
        return ('end', None)
    if op == 18:
        tgt = (a + sx(w & 0x03FFFFFC, 26)) & 0xFFFFFFFF
        if w & 1:
            return ('bl', tgt)
        return ('end', None)
    if op == 36 and (w & 0xFFFF) == 0x60 and ra in this:  # stw rS,0x60(this)
        return ('vt', const.get(rd))
    if op == 31:
        xo = (w >> 1) & 0x3FF
        if xo == 444 and rd == rb:  # mr ra,rs
            (this.add if rd in this else this.discard)(ra)
            if rd in const:
                const[ra] = const[rd]
            else:
                const.pop(ra, None)
            return None
        dst = ra if xo in LOGICAL31 else (None if xo in NOWRITE31 else rd)
    elif op == 14:
        if ra == 0:
            this.discard(rd)
            const[rd] = sx(w & 0xFFFF, 16) & 0xFFFFFFFF
            return None
        if (w & 0xFFFF) == 0 and ra in this:
            this.add(rd)
            return None
        v = const.get(ra)
        this.discard(rd)
        if v is not None:
            const[rd] = (v + sx(w & 0xFFFF, 16)) & 0xFFFFFFFF
        else:
            const.pop(rd, None)
        return None
    elif op == 15:
        this.discard(rd)
        if ra == 0:
            const[rd] = (w & 0xFFFF) << 16
        else:
            const.pop(rd, None)
        return None
    elif op == 24:  # ori
        this.discard(ra)
        if rd in const:
            const[ra] = const[rd] | (w & 0xFFFF)
        else:
            const.pop(ra, None)
        return None
    elif op in (7, 8, 12, 13, 32, 33, 34, 35, 40, 41, 42, 43, 46):
        dst = rd
    elif op in (20, 21, 23, 25, 26, 27, 28, 29):
        dst = ra
    else:
        dst = None
    if dst is not None:
        this.discard(dst)
        const.pop(dst, None)
    return None


def first_this_call(start, this):
    """First bl with r3 in `this` (save/restore helpers skipped)."""
    const = {}
    a = start
    for _ in range(800):
        w = word(a)
        if w is None:
            return None
        s = step(a, w, this, const)
        if s and s[0] == 'bl':
            if SAVE[0] <= s[1] < SAVE[1]:
                pass
            elif 3 in this:
                return a, s[1]
            else:
                for r in range(3, 13):
                    this.discard(r)
                    const.pop(r, None)
        elif s and s[0] == 'end':
            return None
        a += 4
    return None


def vt_stores_after(start, this):
    """vtable values stored at this+0x60 from `start` to the function end."""
    const, out, a = {}, [], start
    for _ in range(800):
        w = word(a)
        if w is None:
            break
        s = step(a, w, this, const)
        if s and s[0] == 'vt':
            out.append((a, s[1]))
        elif s and s[0] == 'end':
            break
        elif s and s[0] == 'bl' and not (SAVE[0] <= s[1] < SAVE[1]):
            for r in range(3, 13):
                if r != 3:
                    this.discard(r)
                const.pop(r, None)
        a += 4
    return out


def classinit_scan(a):
    const, this, last_li = {}, set(), None
    for _ in range(400):
        w = word(a)
        if w is None:
            return None
        if (w >> 26) == 14 and ((w >> 16) & 31) == 0 and ((w >> 21) & 31) == 3:
            last_li = (a, sx(w & 0xFFFF, 16))
        s = step(a, w, this, const)
        if s and s[0] == 'bl' and s[1] in NEW and last_li:
            size_at, size = last_li
            this = {3}
            r = first_this_call(a + 4, this)
            if not r:
                return {'size': size, 'size_at': size_at, 'new_at': a}
            call_at, tgt = r
            vts = vt_stores_after(call_at + 4, set(this) | {3})
            return {'size': size, 'size_at': size_at, 'new_at': a, 'call_at': call_at, 'callee': tgt, 'vt': vts}
        if s and s[0] == 'end':
            return None
        a += 4
    return None


classes = {}


def C(cls):
    return classes.setdefault(cls, {'class': cls, 'module': '', 'size': '', 'base': '', 'how': '', 'evidence': []})


# vtable -> class: main.dol's __vt__ data symbols, then each class's own final store
vt_class = {}
for a, (m, d) in name.items():
    mm = re.match(r'^__vt__(\d+)(\w+)$', m)
    if mm and len(mm.group(2)) == int(mm.group(1)):
        vt_class[a] = mm.group(2)
built = []  # (cls, callee, call_at, vts, kind)

# 1. named constructors
for a, cls in sorted(ctor_of.items()):
    c = C(cls)
    c['module'] = c['module'] or module_of(a)
    this = {3}
    r = first_this_call(a, this)
    if r and r[1] in ctor_of and ctor_of[r[1]] != cls:
        vts = vt_stores_after(r[0] + 4, set(this) | {3})
        built.append((cls, ctor_of[r[1]], r[0], vts, f'{a:08X} {cls}::__ct'))
        if vts and vts[-1][1] is not None:
            vt_class.setdefault(vts[-1][1], cls)

# 2. classInit build functions
unnamed_owner = {}
pending = []
for cls, a in sorted(classinit.items()):
    s = classinit_scan(a)
    c = C(cls)
    c['module'] = module_of(a)
    if not s:
        c['evidence'].append(f'{a:08X} {cls}_classInit: no operator new pattern')
        continue
    c['size'] = f'0x{s["size"]:X}'
    c['evidence'].append(f'{a:08X} {cls}_classInit: {s["size_at"]:08X} li r3,0x{s["size"]:X}; {s["new_at"]:08X} bl operator new')
    if 'callee' not in s:
        continue
    tgt, vts = s['callee'], s['vt']
    callee = ctor_of.get(tgt)
    if callee == cls or (callee is None and not vts):
        # X's own constructor (named, or unnamed with no vtable store after it)
        if callee is None:
            unnamed_owner[tgt] = cls
            r = first_this_call(tgt, {3})
            c['evidence'].append(f'{s["call_at"]:08X} bl {tgt:08X} (its own constructor; no vtable store after it)')
            if r:
                pending.append((cls, tgt, r))
        continue
    built.append((cls, callee or f'ctor@{tgt:08X}', s['call_at'], vts, f'{a:08X} {cls}_classInit (own constructor inlined)'))
    if vts and vts[-1][1] is not None:
        vt_class.setdefault(vts[-1][1], cls)

# bases: one vtable store after the base call = the callee is the direct base;
# more = inlined classes in between, the direct base owns the second-to-last vtable
for cls, callee, call_at, vts, where in built:
    c = classes[cls]
    ev = (f'{where}: {call_at:08X} bl {callee}; vtable stores at +0x60: '
          + (', '.join(f'{x:08X}' + (f'=0x{v:08X}' if v is not None else '') for x, v in vts) or 'none'))
    c['evidence'].append(ev)
    if len(vts) <= 1:
        b, how = callee, 'calls the base constructor, then stores one vtable'
    else:
        prev = vts[-2][1]
        if prev in vt_class and vt_class[prev] != cls:
            b, how = vt_class[prev], f'base constructor inlined: its vtable 0x{prev:08X} is stored first'
        else:
            b, how = '~' + callee, f'{len(vts)} vtable stores: inlined classes between it and {callee}'
    if c['base'] and c['base'] != b:
        c['how'] += f'; CONFLICT {b}'
    else:
        c['base'], c['how'] = b, how
    # the inlined classes themselves: vts[0]'s class derives from the callee,
    # vts[i]'s from vts[i-1]'s
    chain = [callee] + [vt_class.get(v) for _, v in vts[:-1]]
    for i in range(1, len(chain)):
        k, kb = chain[i], chain[i - 1]
        if k and kb and k != cls and not kb.startswith('ctor@'):
            ck = C(k)
            if not ck['base']:
                ck['base'], ck['how'] = kb, f'constructor inlined into {cls}\'s: its vtable is stored after {kb}\'s'
                ck['evidence'].append(f'vtable order in {where}')
                vm = module_of(vts[i - 1][1]) if vts[i - 1][1] is not None else '?'
                ck['module'] = ck['module'] or (vm if vm != '?' else c['module'])
            elif ck['base'] != kb and 'CONFLICT' not in ck['how']:
                ck['how'] += f'; CONFLICT {kb} (from {cls})'

# sizes verified from the constructors in Phase 1.3 (phase1-actor-base-layout.md)
for k, v in {'fBase_c': 0x64, 'dBase_c': 0x70, 'dBaseActor_c': 0x128, 'dActor_c': 0x394,
             'dActorState_c': 0x3D0, 'dActorMultiState_c': 0x414}.items():
    ck = C(k)
    if not ck['size']:
        ck['size'] = f'0x{v:X}'
        ck['evidence'].append('size: phase1-actor-base-layout.md (Phase 1.3)')
    ck['module'] = ck['module'] or 'main'

# check: a class is never smaller than its base
bad = []
for k, ck in classes.items():
    b = ck['base'].lstrip('~')
    if ck['size'] and b in classes and classes[b]['size'] and int(ck['size'], 16) < int(classes[b]['size'], 16):
        bad.append((k, ck['size'], b, classes[b]['size']))
print('size < base size:', bad[:10], len(bad))

for cls, tgt, (at, t2) in pending:
    c = classes[cls]
    b = ctor_of.get(t2) or unnamed_owner.get(t2) or f'ctor@{t2:08X}'
    c['base'], c['how'] = b, 'own constructor calls base constructor'
    c['evidence'].append(f'{tgt:08X} ctor: {at:08X} bl {t2:08X} ({b})')

# resolve ctor@ placeholders found to be some class's own constructor
for c in classes.values():
    m = re.match(r'(~?)ctor@([0-9A-F]{8})', c['base'])
    if m and int(m.group(2), 16) in unnamed_owner:
        c['base'] = m.group(1) + unnamed_owner[int(m.group(2), 16)]

rows = sorted((c for c in classes.values() if c['module'] in MODULES), key=lambda c: (MODULES.index(c['module']) if c['module'] in MODULES else 9, c['class']))
with open(sys.argv[3], 'w', encoding='utf-8', newline='') as f:
    f.write('class\tmodule\tsize\tbase\thow\tevidence\n')
    for c in rows:
        f.write('\t'.join([c['class'], c['module'], c['size'], c['base'], c['how'], ' | '.join(c['evidence'])]) + '\n')
n = len(rows)
print('classes', n, 'size', sum(1 for c in rows if c['size']), 'base', sum(1 for c in rows if c['base']),
      'base~', sum(1 for c in rows if c['base'].startswith('~')), 'ctor@', sum(1 for c in rows if 'ctor@' in c['base']),
      'conflicts', sum(1 for c in rows if 'CONFLICT' in c['how']))
