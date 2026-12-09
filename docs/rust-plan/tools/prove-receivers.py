# Prove from the original binary which functions in a class's file take that
# class's own instance in r3 (so their first parameter can be typed on the
# class's layout view). Classes: those with a layout in layouts/actor/, files
# by their "//! `Class`: N functions" header.
#   Seeds: functions whose first Rust parameter is `this`; slots of the class's
#   own +0x60 vtable (phase1-class-bases.tsv) that sit in its files.
#   Step: F is proven when (a) it has a `bl F` somewhere or is the function
#   word of a member-function pointer {0, -1, F} in data, (b) no other data
#   word holds its address, and (c) every `bl F` in main.dol and the 4 RELs is
#   inside a proven function of the same class with r3 = that function's own
#   entry r3 (`mr r3,rN` where rN was copied from r3 before any branch target
#   or call and is never written again except by stack restores; or r3
#   untouched in straight-line code from the entry).
# usage: python docs/rust-plan/tools/prove-receivers.py <elf-dir> <out.tsv>
#   <elf-dir> holds main.elf and the RELs as ELFs (tools/rel2elf.mjs).
# out: class, file, function, parameter, reason (non-`this` receivers only).
import collections
import csv
import os
import re
import struct

import bisect
import glob
import sys

os.chdir(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))))
D = sys.argv[1].rstrip('/\\') + '/'
OUT = sys.argv[2]
MODS = ['main', 'd_profileNP', 'd_basesNP', 'd_enemiesNP', 'd_en_bossNP']


def load_elf(p):
    b = open(p, 'rb').read()
    phoff, = struct.unpack_from('>I', b, 0x1c)
    phent, phnum = struct.unpack_from('>HH', b, 0x2a)
    segs = []
    for i in range(phnum):
        o = phoff + i * phent
        typ, off, va, _, fsz, _, flags = struct.unpack_from('>IIIIIII', b, o)
        if typ == 1 and fsz:
            segs.append((va, b[off:off + fsz], bool(flags & 1)))
    return segs


code = {}   # addr -> word, executable segments
data_words = collections.Counter()
data_at = {}      # addr -> word, data segments
data_pos = collections.defaultdict(list)
for m in MODS:
    for va, blob, x in load_elf(D + m + '.elf'):
        n = len(blob) // 4
        ws = struct.unpack('>%dI' % n, blob[:n * 4])
        if x:
            for i, w in enumerate(ws):
                code[va + 4 * i] = w
        else:
            data_words.update(ws)
            for i, w in enumerate(ws):
                data_at[va + 4 * i] = w
                if 0x80000000 <= w < 0x80C00000:
                    data_pos[w].append(va + 4 * i)

# function starts (every row of the name table), per address -> (module, file, name)
rows = {}
starts = []
for r in csv.DictReader(open('docs/rust-plan/phase1-name-table.tsv', encoding='utf-8'), delimiter='\t'):
    a = int(r['address'], 16)
    rows[a] = r
    starts.append(a)
starts.sort()


def fn_end(a):
    i = bisect.bisect_right(starts, a)
    e = starts[i] if i < len(starts) else a + 0x4000
    return min(e, a + 0x8000)


def sx16(v):
    return v - 0x10000 if v & 0x8000 else v


LOGIC = {28, 60, 124, 284, 316, 412, 444, 476, 24, 536, 792, 824, 26, 922, 954}
NOWRITE31 = {0, 32, 4, 86, 54, 278, 246, 1014, 470, 982, 598, 854, 467, 144, 146, 210, 242, 306, 566,
             151, 215, 407, 662, 918, 661, 663, 727, 983, 150, 535, 599}
UPD31_A = {183, 247, 439, 695, 759, 567, 631}       # update stores / float update loads: rA only
UPD31_DA = {55, 119, 311, 375}                       # update int loads: rD and rA


def writes(w):
    """GPRs an instruction writes (a superset where unsure); 'call' for bl/bctrl/bclrl."""
    op = w >> 26
    d, a = (w >> 21) & 31, (w >> 16) & 31
    if op == 18:
        return 'call' if w & 1 else set()
    if op == 16:
        return 'call' if w & 1 else set()
    if op == 19:
        xo = (w >> 1) & 0x3ff
        return 'call' if (xo in (16, 528) and w & 1) else set()
    if op in (14, 15, 7, 8, 12, 13, 32, 34, 40, 42):
        return {d}
    if op in (33, 35, 41, 43):
        return {d, a}
    if op == 46:
        return set(range(d, 32))
    if op in (36, 38, 44, 47, 48, 50, 52, 54, 56, 60, 10, 11, 3, 17, 59, 63):
        return set()
    if op in (37, 39, 45, 49, 51, 53, 55, 57, 61):
        return {a}
    if op in (24, 25, 26, 27, 28, 29, 20, 21, 23):
        return {a}
    if op == 4:
        return {a} if ((w >> 1) & 63) in (38, 39) else set()
    if op == 31:
        xo = (w >> 1) & 0x3ff
        if xo in LOGIC:
            return {a}
        if xo in NOWRITE31:
            return set()
        if xo in UPD31_A:
            return {a}
        if xo in UPD31_DA:
            return {d, a}
        return {d}
    return set(range(32))


def is_mr(w):
    """`mr rA,rS` (or rA,rS,rS / addi rA,rS,0) -> (dst, src) else None"""
    op = w >> 26
    if op == 31 and ((w >> 1) & 0x3ff) == 444 and ((w >> 21) & 31) == ((w >> 11) & 31) and not w & 1:
        return (w >> 16) & 31, (w >> 21) & 31
    if op == 14 and (w & 0xffff) == 0 and (w >> 16) & 31:
        return (w >> 21) & 31, (w >> 16) & 31
    return None


def bl_target(a, w):
    if w >> 26 == 18 and (w & 3) == 1:
        li = w & 0x3fffffc
        if li & 0x2000000:
            li -= 0x4000000
        return (a + li) & 0xffffffff
    return None


# all bl sites: target -> [site addr]
bl_sites = collections.defaultdict(list)
for a, w in code.items():
    t = bl_target(a, w)
    if t is not None:
        bl_sites[t].append(a)


def owner_fn(site):
    i = bisect.bisect_right(starts, site) - 1
    return starts[i] if i >= 0 else None


analysed = {}


def this_calls(g):
    """bl sites in function g where r3 is g's own entry r3."""
    if g in analysed:
        return analysed[g]
    end = fn_end(g)
    ins = [(a, code.get(a)) for a in range(g, end, 4)]
    ins = [(a, w) for a, w in ins if w is not None]
    targets = set()
    for a, w in ins:
        op = w >> 26
        if op == 16:
            bd = w & 0xfffc
            targets.add(((a if not w & 2 else 0) + sx16(bd)) & 0xffffffff)
        elif op == 18 and not w & 1:
            li = w & 0x3fffffc
            if li & 0x2000000:
                li -= 0x4000000
            targets.add((a + li) & 0xffffffff)
    # registers copied from the entry r3 before any branch target or call
    holders = set()
    r3_live = True
    for a, w in ins:
        if a != g and a in targets:
            break
        m = is_mr(w)
        wr = writes(w)
        if wr == 'call':
            break
        if m and m[1] == 3 and r3_live:
            holders.add(m[0])
            continue
        if 3 in wr:
            r3_live = False
        holders -= wr
    # a holder must never be written again except by stack restores (lmw / lwz rN,x(r1))
    good = set()
    for h in holders:
        if h < 14:
            continue
        n = 0
        for a, w in ins:
            m = is_mr(w)
            if m and m == (h, 3):
                n += 1
                continue
            wr = writes(w)
            if wr == 'call' or h not in wr:
                continue
            op = w >> 26
            if op == 46 or (op == 32 and ((w >> 16) & 31) == 1):
                continue
            n += 99
        if n == 1:
            good.add(h)
    res = set()
    entry_block = True
    for i, (a, w) in enumerate(ins):
        if a != g and a in targets:
            entry_block = False
        t = bl_target(a, w)
        if t is None:
            if writes(w) == 'call':
                entry_block = False
            continue
        # last write to r3 in this block
        ok = None
        j = i - 1
        while j >= 0:
            b, v = ins[j]
            m = is_mr(v)
            wr = writes(v)
            if m and m[0] == 3:
                ok = m[1] in good
                break
            if wr == 'call' or 3 in wr:
                ok = False
                break
            if b in targets and b != g:
                ok = False
                break
            if b == g:
                ok = True  # untouched since entry, straight line
                break
            j -= 1
        if ok is None:
            ok = entry_block
        if ok:
            res.add(a)
        if writes(w) == 'call':
            entry_block = False
    analysed[g] = res
    return res


# classes and their files
lay = {os.path.basename(p)[:-5] for p in glob.glob('layouts/actor/*.json')}
targets = []
for p in sorted(glob.glob('src/**/*.rs', recursive=True)):
    with open(p, encoding='utf-8') as f:
        m = re.match(r'//! `(\w+)`: \d+ functions', f.readline())
    if m and m.group(1) in lay:
        targets.append((m.group(1), p.replace(os.sep, '/')))
file_class = {p: c for c, p in targets}
vt = {(r['owner'], int(r['address'], 16)) for r in csv.DictReader(
    open('docs/rust-plan/phase1-rel-owners.tsv', encoding='utf-8'), delimiter='\t') if r['how'] == 'vtable'}
own_vt = {}
for r in csv.reader(open('docs/rust-plan/phase1-class-bases.tsv', encoding='utf-8'), delimiter='	'):
    if len(r) > 5:
        m = re.search(r'vtable stores at \+0x60: (.*)$', r[5])
        if m and m.group(1) != 'none':
            v = re.findall(r'=0x([0-9A-Fa-f]+)', m.group(1))
            if v:
                own_vt[r[0]] = int(v[-1], 16)


def vt_slots(v):
    out, k = set(), 2
    while True:
        w = data_at.get(v + 4 * k)
        if w is None or w not in code:
            break
        out.add(w)
        k += 1
    return out


def ptmf_only(a):
    # every data word holding a is the function word of a PTMF {0, -1, a}
    ps = data_pos.get(a, [])
    return bool(ps) and all(data_at.get(p - 8) == 0 and data_at.get(p - 4) == 0xFFFFFFFF for p in ps)


fn_re = re.compile(r'^(?:pub(?:\([a-z]+\))? )?(?:unsafe )?(?:extern "C" )?fn (\w+)\(\s*(\w+)\s*:', re.M)
cls_fns = collections.defaultdict(dict)   # class -> addr -> (file, name, param)
by_name = {}
for a, r in rows.items():
    by_name[(r['rustFile'], r['currentName'])] = a
for c, p in targets:
    text = open(p, encoding='utf-8').read()
    ms = list(fn_re.finditer(text))
    for i, m in enumerate(ms):
        a = by_name.get((p, m.group(1)))
        if a is None:
            continue
        body = text[m.start():ms[i + 1].start() if i + 1 < len(ms) else len(text)]
        par = m.group(2)
        rebinds = bool(re.search(r'\blet\s+(?:mut\s+)?' + par + r'\b|\|\s*' + par + r'\b', body))
        cls_fns[c][a] = (p, m.group(1), par, rebinds)

out = []
for c, fns in cls_fns.items():
    proven = {}
    slots = vt_slots(own_vt[c]) if c in own_vt else set()
    for a, (p, n, par, rb) in fns.items():
        if par == 'this':
            proven[a] = 'this'
        elif (c, a) in vt or a in slots:
            proven[a] = 'vtable'
    changed = True
    while changed:
        changed = False
        for a, (p, n, par, rb) in fns.items():
            if a in proven or par.startswith('_'):
                continue
            sites = bl_sites.get(a, [])
            ptmf = ptmf_only(a)
            if not (sites or ptmf) or (data_words.get(a) and not ptmf):
                continue
            ok = True
            for s in sites:
                g = owner_fn(s)
                if g not in proven or s not in this_calls(g):
                    ok = False
                    break
            if ok:
                proven[a] = ('member pointer; ' if ptmf else '') + 'bl from ' + ','.join(sorted('%08x' % owner_fn(s) for s in sites))
                changed = True
    for a, why in proven.items():
        p, n, par, rb = fns[a]
        if par != 'this' and not rb:
            out.append((c, p, n, par, why))
with open(OUT, 'w', encoding='utf-8', newline='') as f:
    f.write('class\tfile\tfunction\tparameter\treason\n')
    for r in sorted(out):
        f.write('\t'.join(r) + '\n')
print('proven non-this receivers', len(out), collections.Counter(r[4].split(' ')[0] for r in out))
