"""Owner classes for the REL functions the name table leaves without one.

    python -I tools/rel-owners.py <d_profileNP.elf> <d_basesNP.elf> <d_enemiesNP.elf> <d_en_bossNP.elf>

The ELFs come from `node tools/rel2elf.mjs` (analysis addresses, relocations applied; docs/REL.md).
Writes docs/rust-plan/phase1-rel-owners.tsv: one row per REL function the name table has no owner
for and that a rule below places, with the rule (`how`) and its evidence.

Rules, in order (each only for functions still unplaced):
  classInit- `<Class>_classInit` (the profile's create function, from the class table's evidence).
  vtable   - the function is a slot of the vtable(s) a class's constructor stores at +0x60
             (docs/rust-plan/phase1-class-bases.tsv); its owner is the most basic of those classes,
             when one of them is a base (or the same) of all the others, and that class is also
             the class of a placed neighbour by address (an inherited slot of a base whose vtable
             is not known would otherwise land in the derived class).
  between  - by address, the nearest placed functions on both sides belong to one class: the
             compiler emits one source file's functions together.
  tail     - it sits after class A's functions and before class B's constructor or
             `<B>_classInit`, which open B's source file (by the symbols, every class whose
             constructor or classInit is named starts with it): the tail of A's file.
`between` repeats until nothing changes. Tried and left out, as checked against the symbols:
  - by callers: 8 of 102 wrong (constructors of member objects, called by the class holding them);
  - by the data a function references (a source file's constants sit together): 125 of 299 wrong
    at class boundaries;
  - a constructor found by the vtable it stores, as the start of its class's file: 15 of 92 wrong
    (inherited slots), and only 46 of the leftovers store a vtable at all.
What is left (about 1,000 functions) sits between the end of one class's file and a class whose
first function (its constructor) has no name, so the split point is unknown. Every rule is also scored against the
functions whose owner the name table gives (the symbols): the counts are printed.
"""
import collections
import os
import re
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TABLE = os.path.join(ROOT, 'docs', 'rust-plan', 'phase1-name-table.tsv')
CLASSES = os.path.join(ROOT, 'docs', 'rust-plan', 'phase1-class-bases.tsv')
OUT = os.path.join(ROOT, 'docs', 'rust-plan', 'phase1-rel-owners.tsv')
MODULES = ['d_profileNP', 'd_basesNP', 'd_enemiesNP', 'd_en_bossNP']


def base_class(owner):
    """`sFStateID_c<daYoshi_c>` -> `daYoshi_c`; `dWmLib::Foo_t` -> `dWmLib` (as tools/layout-map.mjs)."""
    o = owner.strip()
    m = re.match(r'^s[A-Za-z]*State[A-Za-z]*_c<([^>]+)>$', o)
    if m:
        o = m.group(1)
    return o.split('::')[0]


class Elf:
    def __init__(self, path):
        b = open(path, 'rb').read()
        phoff = struct.unpack('>I', b[0x1c:0x20])[0]
        size, count = struct.unpack('>HH', b[0x2a:0x2e])
        self.b, self.segs, self.text = b, [], []
        for i in range(count):
            _, off, va, _, fsz, _, flags, _ = struct.unpack('>8I', b[phoff + i * size:phoff + i * size + 32])
            if fsz:
                self.segs.append((va, off, fsz, flags))
                if flags & 1:
                    self.text.append((va, va + fsz))

    def word(self, a):
        for va, off, fsz, _ in self.segs:
            if va <= a and a + 4 <= va + fsz:
                return struct.unpack('>I', self.b[off + a - va:off + a - va + 4])[0]
        return None

    def is_code(self, a):
        return any(s <= a < e for s, e in self.text)


def main():
    elfs = {m: Elf(p) for m, p in zip(MODULES, sys.argv[1:5])}

    # REL functions: module -> sorted [(address, row)]
    funcs = collections.defaultdict(list)
    known = {}       # address -> owner class from the name table
    name_of = {}
    for line in open(TABLE, encoding='utf-8'):
        p = line.rstrip('\r\n').split('\t')
        if len(p) < 10 or p[1] not in MODULES or not p[2].startswith('0x'):
            continue
        a = int(p[2], 16)
        funcs[p[1]].append(a)
        name_of[a] = p[7] or p[6] or p[5]
        if p[8] and p[9] == 'class':
            known[a] = base_class(p[8])
    for m in funcs:
        funcs[m].sort()
    starts_of = {}   # address -> class whose source file it opens (constructor or classInit)
    for a, c in known.items():
        bare = re.escape(c.split('<')[0])
        if re.search(r'(^|::)%s\(' % bare, name_of[a]) or 'classInit' in name_of[a]:
            starts_of[a] = c
    module_of = {a: m for m, l in funcs.items() for a in l}

    # Classes: base, and the vtables stored at +0x60 (the last is the class's own).
    base, vtables = {}, collections.defaultdict(list)
    class_init = {}  # classInit address -> class
    rows = [l.rstrip('\r\n').split('\t') for l in open(CLASSES, encoding='utf-8')][1:]
    for p in rows:
        cls, mod, b = p[0], p[1], p[3]
        if b:
            base[cls] = b
        ev = p[5] if len(p) > 5 else ''
        m = re.search(r'vtable stores at \+0x60: (.*)$', ev)
        if mod in MODULES and m and m.group(1) != 'none':
            vts = [int(v, 16) for v in re.findall(r'=0x([0-9A-Fa-f]+)', m.group(1))]
            # inlined base constructors store their vtables first: walk up the base chain
            c = cls
            for v in reversed(vts):
                if c and v not in vtables[c]:
                    vtables[c].append(v)
                c = base.get(c)
        for a, c in re.findall(r'([0-9A-F]{8}) (\w+?)_classInit\b', ev):
            if c == cls:
                class_init[int(a, 16)] = cls
                starts_of[int(a, 16)] = cls

    def ancestors(c):
        seen = []
        while c and c not in seen:
            seen.append(c)
            c = base.get(c)
        return seen

    vt_start = {v for vs in vtables.values() for v in vs}
    in_vtable = collections.defaultdict(set)
    for cls, vs in vtables.items():
        for v in vs:
            elf = next((e for e in elfs.values() if e.word(v) is not None), None)
            if not elf:
                continue
            k = 2
            while True:
                a = v + 4 * k
                if k > 2 and a in vt_start:
                    break
                w = elf.word(a)
                if w is None or not any(e.is_code(w) for e in elfs.values()) and not (0x80004000 <= w < 0x80400000):
                    break
                if w in module_of:
                    in_vtable[w].add(cls)
                k += 1

    owner, how, evidence = {}, {}, {}
    score = collections.defaultdict(lambda: [0, 0])  # rule -> [agrees, disagrees] on known owners

    def place(a, c, rule, ev):
        if a in known:
            score[rule][0 if known[a] == c else 1] += 1
            return
        if a not in owner:
            owner[a], how[a], evidence[a] = c, rule, ev

    for a, c in class_init.items():
        if a in module_of:
            place(a, c, 'classInit', f'{c}_classInit (phase1-class-bases.tsv)')
    known_or_init = lambda x: known.get(x) or (owner.get(x) if how.get(x) == 'classInit' else None)

    pending_vtable = []
    for a, cs in in_vtable.items():
        cs = {c for c in cs if re.match(r'^[A-Za-z_]\w*$', c)}
        roots = [c for c in cs if all(c in ancestors(d) for d in cs)]
        if len(roots) == 1:
            pending_vtable.append((a, roots[0], 'slot of ' + ', '.join(sorted(cs))))

    cur = lambda a: known.get(a) or owner.get(a)

    # Callers: bl targets by calling function.
    callers = collections.defaultdict(set)
    for m, elf in elfs.items():
        starts = funcs[m]
        for s, e in elf.text:
            idx = 0
            for pc in range(s, e, 4):
                w = elf.word(pc)
                if w is None or w >> 26 != 18 or w & 3 != 1:
                    continue
                li = w & 0x03FFFFFC
                if li & 0x02000000:
                    li -= 0x04000000
                t = (pc + li) & 0xFFFFFFFF
                if t not in module_of:
                    continue
                while idx + 1 < len(starts) and starts[idx + 1] <= pc:
                    idx += 1
                if starts and starts[idx] <= pc:
                    callers[t].add(starts[idx])

    pos = {a: (m, i) for m, l in funcs.items() for i, a in enumerate(l)}

    def neighbours(a, have):
        m, i = pos[a]
        l, out = funcs[m], set()
        for step in (-1, 1):
            j = i + step
            while 0 <= j < len(l) and not have(l[j]):
                j += step
            if 0 <= j < len(l):
                out.add(have(l[j]))
        return out

    def fill():
        changed = 0
        for m, l in funcs.items():
            for i, a in enumerate(l):
                if cur(a) and a not in known:
                    continue
                if a in known and a not in owner:
                    pass
                p = i - 1
                while p >= 0 and not cur(l[p]):
                    p -= 1
                n = i + 1
                while n < len(l) and not cur(l[n]):
                    n += 1
                if p >= 0 and n < len(l) and cur(l[p]) == cur(l[n]):
                    if a in known:
                        continue
                    if a not in owner:
                        place(a, cur(l[p]), 'between', f'0x{l[p]:08x} and 0x{l[n]:08x}')
                        changed += 1
        return changed

    # Score `between` and `callers` against known owners (leave-one-out on the symbols).
    for m, l in funcs.items():
        for i, a in enumerate(l):
            if a not in known:
                continue
            p, n = i - 1, i + 1
            while p >= 0 and l[p] not in known:
                p -= 1
            while n < len(l) and l[n] not in known:
                n += 1
            if p >= 0 and n < len(l) and known[l[p]] == known[l[n]]:
                score['between (symbols only)'][0 if known[a] == known[l[p]] else 1] += 1
    for a, cs in callers.items():
        if a in known:
            owners = {known.get(c) for c in cs}
            if len(owners) == 1 and None not in owners:
                c = next(iter(owners))
                if c in neighbours(a, lambda x: known.get(x) if x != a else None):
                    score['callers (symbols only)'][0 if known[a] == c else 1] += 1

    for a, c, ev in pending_vtable:
        if c in neighbours(a, lambda x: known_or_init(x) if x != a else None):
            place(a, c, 'vtable', ev)

    while fill():
        pass

    # Tail rule: B's constructor or classInit opens B's source file. Scored on the symbols: a
    # class's first named function is its start marker.
    for c in set(starts_of.values()):
        mine = [x for x in known if known[x] == c] + [x for x in starts_of if starts_of[x] == c]
        if len(mine) > 1:
            score['tail: first function opens the file (symbols)'][0 if starts_of.get(min(mine)) == c else 1] += 1
    for m, l in funcs.items():
        for i, a in enumerate(l):
            if cur(a):
                continue
            p = i - 1
            while p >= 0 and not cur(l[p]):
                p -= 1
            n = i + 1
            while n < len(l) and not cur(l[n]):
                n += 1
            if p >= 0 and n < len(l) and l[n] in starts_of and starts_of[l[n]] != cur(l[p]):
                place(a, cur(l[p]), 'tail', f'after 0x{l[p]:08x}, before {starts_of[l[n]]} opens its file at 0x{l[n]:08x}')
    while fill():
        pass

    with open(OUT, 'w', encoding='utf-8', newline='\n') as o:
        o.write('module\taddress\towner\thow\tevidence\n')
        for a in sorted(owner):
            o.write(f'{module_of[a]}\t0x{a:08x}\t{owner[a]}\t{how[a]}\t{evidence[a]}\n')

    total = {m: sum(1 for a in l if a not in known) for m, l in funcs.items()}
    print('rules against the symbols (agree, disagree):', {k: tuple(v) for k, v in score.items()})
    by = collections.Counter((module_of[a], how[a]) for a in owner)
    for m in MODULES:
        placed = sum(v for (mm, _), v in by.items() if mm == m)
        print(f'{m}: {placed} of {total.get(m, 0)} unowned placed', {h: v for (mm, h), v in by.items() if mm == m})


main()
