"""Finds Rust bodies registered as returning nothing (or a word) whose originals do return something:
 A) the original writes r3 (or f1) and returns without reading it again: a compiler only does that for a return value;
 B) a caller reads r3 (or f1) after calling it, before writing it.
Bodies that return what they were given in r3 are fine: the adapter leaves r3 alone. Writes returns.txt.
Run: find-returns.py <ram.bin from --dump-ram 900:ram.bin> <a NSMBW_PROF file> <symbol map: 'address name' lines>"""
import collections, os, re, struct, sys

ram = open(sys.argv[1], 'rb').read()[:0x1800000]
code = struct.unpack(f'>{len(ram) // 4}I', ram)
word = lambda a: code[(a - 0x80000000) >> 2]
BASE = {1: 0x807685a0, 2: 0x8076d770, 3: 0x809a2db0, 4: 0x80b1ca30}
kind = {}
root = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'crates', 'native-hooks', 'src', '')
for f in ('generated.rs', 'generated_untabled.rs'):
    t = open(root + f, encoding='utf-8').read()
    for a, n, k in re.findall(r'^    \((0x[0-9A-Fa-f_]+), (n_\w+), Kind::(\w+)\)', t, re.M):
        kind.setdefault(int(a.replace('_', ''), 16), k)
    for l, m, o, n, k in re.findall(r'^    \((0x[0-9A-Fa-f_]+), (\d), (0x[0-9A-Fa-f_]+), (n_\w+), Kind::(\w+)\)', t, re.M):
        kind.setdefault(BASE[int(m)] + int(o.replace('_', ''), 16), k)
live = {int(l.split()[1], 16) for l in open(sys.argv[2]) if l[0] == 'A'}
print(len(kind), 'generated bodies;', sum(a in live for a in kind), 'at addresses the game registers')
names = {int(l.split()[0], 16): l.split(' ', 1)[1].strip() for l in open(sys.argv[3], errors='replace')}
HELPERS = range(0x802DCC80, 0x802DCE20)      # _savefpr/_restfpr/_savegpr/_restgpr: only r11 and saved registers


def effects(w):
    """(general registers read, written, float registers read, written)"""
    op, d, a, b, c = w >> 26, w >> 21 & 31, w >> 16 & 31, w >> 11 & 31, w >> 6 & 31
    A = {a} if a else set()
    if op in (7, 8, 12, 13): return {a}, {d}, set(), set()
    if op in (14, 15): return A, {d}, set(), set()
    if op in (10, 11): return {a}, set(), set(), set()
    if op == 20: return {d, a}, {a}, set(), set()
    if op == 21 or 24 <= op <= 29: return {d}, {a}, set(), set()
    if op == 23: return {d, b}, {a}, set(), set()
    if op in (32, 34, 40, 42): return A, {d}, set(), set()
    if op in (33, 35, 41, 43): return {a}, {d, a}, set(), set()
    if op in (36, 38, 44): return A | {d}, set(), set(), set()
    if op in (37, 39, 45): return {a, d}, {a}, set(), set()
    if op == 46: return A, set(range(d, 32)), set(), set()
    if op == 47: return A | set(range(d, 32)), set(), set(), set()
    if op in (48, 49, 50, 51, 56, 57): return A, ({a} if op & 1 else set()), set(), {d}
    if op in (52, 53, 54, 55, 60, 61): return A, ({a} if op & 1 else set()), {d}, set()
    if op == 31:
        x = w >> 1 & 0x3FF
        if x in (0, 32): return {a, b}, set(), set(), set()
        if x in (28, 444, 316, 124, 60, 412, 476, 284, 24, 536, 792): return {d, b}, {a}, set(), set()
        if x in (824, 26, 954, 922): return {d}, {a}, set(), set()
        if x in (339, 19, 83, 371, 595, 659): return set(), {d}, set(), set()
        if x in (467, 144, 146, 210): return {d}, set(), set(), set()
        if x in (23, 87, 279, 343, 55, 119, 311, 375, 20, 534, 790): return A | {b}, {d} | ({a} if x & 32 and x not in (534, 790) else set()), set(), set()
        if x in (151, 215, 407, 183, 247, 439, 150, 662, 918): return A | {b, d}, set(), set(), set()
        if x in (535, 599, 567, 631): return A | {b}, set(), set(), {d}
        if x in (663, 727, 695, 759, 983): return A | {b}, set(), {d}, set()
        if x & 0x1FF in (104, 202, 200, 234, 232): return {a}, {d}, set(), set()
        if x & 0x1FF in (266, 40, 235, 75, 11, 491, 459, 8, 10, 138, 136): return {a, b}, {d}, set(), set()
        return A | {b}, set(), set(), set()
    if op in (59, 63, 4):
        x5, x = w >> 1 & 31, w >> 1 & 0x3FF
        if op == 4 and x5 in (6, 7) : return A | {b}, set(), ({d} if x5 == 7 else set()), (set() if x5 == 7 else {d})
        if x in (0, 32, 64, 96) and op != 59: return set(), set(), {a, b}, set()
        if x5 in (18, 20, 21): return set(), set(), {a, b}, {d}
        if x5 in (25, 12, 13) and not (op == 63 and x == 12): return set(), set(), {a, c}, {d}
        if x5 in (28, 29, 30, 31, 23, 10, 11, 14, 15) and not (op == 63 and x in (14, 15)): return set(), set(), {a, b, c}, {d}
        if op == 4 and x in (528, 560, 592, 624): return set(), set(), {a, b}, {d}
        return set(), set(), {b}, {d}
    return set(), set(), set(), set()


def flow(pc):
    """(kind, target): how the instruction at pc leaves."""
    w = word(pc); op = w >> 26
    if op == 18:
        t = ((w & 0x3FFFFFC) ^ 0x2000000) - 0x2000000 + (0 if w & 2 else pc)
        return ('call' if w & 1 else 'jump'), t & 0xFFFFFFFF
    if op == 16:
        t = ((w & 0xFFFC) ^ 0x8000) - 0x8000 + pc
        return 'cond', t & 0xFFFFFFFF
    if op == 19:
        x, always = w >> 1 & 0x3FF, (w >> 21 & 0x14) == 0x14
        if x == 16: return ('return' if always else 'maybe-return'), 0
        if x == 528: return ('icall' if w & 1 else 'ijump'), 0
    return None, 0


memo = {}


def reads_first(pc, reg, fp, depth=0, returns=False):
    """Whether reg is read before it is written on some path from pc. `returns`: a return counts as a read."""
    key = (pc, reg, fp, returns)
    if key in memo: return memo[key]
    memo[key] = False
    seen, todo, steps = set(), [pc], 0
    while todo and steps < 400:
        p = todo.pop()
        while p not in seen and steps < 400 and 0x80004000 <= p < 0x81700000:
            seen.add(p); steps += 1
            k, t = flow(p)
            if k in ('call', 'icall'):
                if k == 'call' and t in HELPERS: p += 4; continue
                if k == 'icall' and not fp and reg == 3: memo[key] = True; return True
                if k == 'call' and depth < 3 and reads_first(t, reg, fp, depth + 1): memo[key] = True; return True
                break
            if k == 'return':
                if returns: memo[key] = True; return True
                break
            if k == 'maybe-return':
                if returns: memo[key] = True; return True
                p += 4; continue
            if k == 'ijump': break
            if k == 'jump': p = t; continue
            if k == 'cond': todo.append(t); p += 4; continue
            gr, gw, fr, fw = effects(word(p))
            if reg in (fr if fp else gr): memo[key] = True; return True
            if reg in (fw if fp else gw): break
            p += 4
    return False


def result_of(f):
    """What the original leaves in r3 and f1 when it returns: sets of 'entry', 'value' (written, not read again), 'other'."""
    out3, outf, seen = set(), set(), set()
    todo = [(f, {3: 'entry'}, 'entry', 'none')]
    steps = 0
    while todo and steps < 3000:
        p, regs, r3, f1 = todo.pop()
        regs = dict(regs)
        while steps < 3000 and 0x80004000 <= p < 0x81700000:
            state = (p, r3, f1, frozenset(k for k, v in regs.items() if v == 'entry'))
            if state in seen: break
            seen.add(state); steps += 1
            k, t = flow(p)
            if k in ('call', 'icall'):
                if not (k == 'call' and t in HELPERS):
                    r3, f1 = ('call', t), ('call', t)
                    for r in [r for r in regs if r < 13]: del regs[r]
                p += 4; continue
            if k in ('return', 'maybe-return'):
                out3.add(r3); outf.add(f1)
                if k == 'return': break
                p += 4; continue
            if k == 'ijump': out3.add('other'); outf.add('other'); break
            if k == 'jump':
                if t in kind or t in names and t != f: out3.add(('call', t)); outf.add(('call', t)); break
                p = t; continue
            if k == 'cond': todo.append((t, dict(regs), r3, f1)); p += 4; continue
            w = word(p); gr, gw, fr, fw = effects(w)
            if 3 in gr and r3 == 'value': r3 = 'other'
            if 1 in fr and f1 == 'value': f1 = 'other'
            copy = w >> 26 == 31 and (w >> 1 & 0x3FF) == 444 and (w >> 21 & 31) == (w >> 11 & 31)
            src = regs.get(w >> 21 & 31) if copy else None
            for r in gw: regs.pop(r, None)
            if copy and src: regs[w >> 16 & 31] = src
            if 3 in gw: r3 = 'entry' if regs.get(3) == 'entry' else 'value'
            if 1 in fw: f1 = 'value'
            p += 4
    return out3, outf


void = [a for a, k in kind.items() if k == 'Void']
wrong = {}
outs = {a: result_of(a) for a in kind}
for a in void:
    o3, of = outs[a]
    if o3 and o3 <= {'value'}: wrong[a] = 'A r3'
    elif of and of <= {'value'}: wrong[a] = 'A f1'
for a, k in kind.items():
    if k == 'Word' and outs[a][1] and outs[a][1] <= {'value'} and not outs[a][0] & {'value'}: wrong[a] = 'A f1 (word)'
# B: every direct call in the game's code.
callers = collections.defaultdict(list)
for lo, hi in ((0x80004000, 0x802F0000), (BASE[1], 0x80C00000)):
    for p in range(lo, hi, 4):
        w = word(p)
        if w >> 26 == 18 and w & 3 == 1:
            t = flow(p)[1]
            if t in kind: callers[t].append(p)
for a in void:
    if a in wrong or outs[a][0] <= {'entry'}: continue
    hits = [p for p in callers[a] if reads_first(p + 4, 3, False)]
    if hits: wrong[a] = f'B r3 at {hits[0]:08x}'
# C: a void whose every return hands on the result of a function that returns something.
again = True
while again:
    again = False
    for a in void:
        if a in wrong: continue
        o3 = outs[a][0]
        if o3 and all(isinstance(x, tuple) for x in o3) and all(kind.get(x[1]) == 'Word' or x[1] in wrong for x in o3):
            if any(reads_first(p + 4, 3, False) for p in callers[a]):
                wrong[a] = 'C r3'; again = True
runs = collections.Counter()
for l in open(sys.argv[2]):
    if l[0] in 'RN': runs[int(l.split()[1], 16)] += int(l.split()[2])
with open('returns.txt', 'w') as f:
    for a, why in sorted(wrong.items(), key=lambda x: -runs[x[0]]):
        print(f'{a:08x} {runs[a]:9} {why:18} {names.get(a, "?")[:90]}', file=f)
print('voids', len(void), '; wrong returns by kind:', collections.Counter(' '.join(w.split()[:2]) for w in wrong.values()))
print('of them called in World 1-1:', sum(runs[a] > 0 for a in wrong), 'taking', f'{sum(runs[a] for a in wrong) / sum(runs.values()):.1%}', 'of calls')
