# `View::at(x).name(` where `name` is not View's: use the class in View's base
# chain that defines it (bases define their own fields; views do not inherit).
import json
import re
import sys

import os
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + '/'
lay = open(root + 'src/game/layouts.rs', encoding='utf-8').read()
owner = {}
cur = None
for line in lay.split('\n'):
    m = re.match(r'impl (\w+) \{', line)
    if m:
        cur = m.group(1)
    m = re.search(r'pub (?:unsafe )?fn (\w+)\(&self', line)
    if m and cur:
        owner.setdefault(m.group(1), set()).add(cur)


def struct_ident(name):  # as tools/gen-layout-views.mjs names the views
    parts = name.split('_')
    if len(parts) > 1 and parts[-1] == 'c':
        parts.pop()
    return ''.join(w[0].upper() + w[1:] for w in re.split(r'[^A-Za-z0-9]+', '_'.join(parts)) if w)


base = {}
for fn in os.listdir(root + 'layouts/actor'):
    if fn.endswith('.json'):
        j = json.load(open(root + 'layouts/actor/' + fn, encoding='utf-8'))
        base[struct_ident(j['name'])] = struct_ident(j['base']) if j.get('base') else None


def chain(v):  # v, its base, ..., the root
    out = []
    while v and v not in out:
        out.append(v)
        v = base.get(v)
    return out


n = 0
for path in sys.argv[1:]:
    t = open(root + path, encoding='utf-8').read()

    def fix(m):
        global n
        v, x, name = m.group(1), m.group(2), m.group(3)
        if v in owner.get(name, ()):
            return m.group(0)
        for cand in reversed(chain(v)):  # the base-most class that has it
            if cand in owner.get(name, ()):
                n += 1
                return f'{cand}::at({x}).{name}('
        return m.group(0)
    t = re.sub(r'\b(' + '|'.join(sorted(base, key=len, reverse=True)) + r')::at\(([^()]*)\)\.(\w+)\(', fix, t)
    open(root + path, 'w', encoding='utf-8', newline='').write(t)
print(n)
