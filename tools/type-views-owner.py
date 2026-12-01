# `View::at(x).name(` where `name` is not View's: use the view that defines it.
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
# most-derived first is wrong here; pick the class that defines it (bases define their own fields)
views = ['DaPlBase', 'DEn', 'DActorMultiState', 'DActorState', 'DActor', 'DBaseActor', 'DBase', 'FBase']
n = 0
for path in sys.argv[1:]:
    t = open(root + path, encoding='utf-8').read()

    def fix(m):
        global n
        v, x, name = m.group(1), m.group(2), m.group(3)
        if v in owner.get(name, ()):
            return m.group(0)
        for cand in reversed(views):  # the base-most class that has it
            if cand in owner.get(name, ()):
                n += 1
                return f'{cand}::at({x}).{name}('
        return m.group(0)
    t = re.sub(r'\b(' + '|'.join(views) + r')::at\(([^()]*)\)\.(\w+)\(', fix, t)
    open(root + path, 'w', encoding='utf-8', newline='').write(t)
print(n)
