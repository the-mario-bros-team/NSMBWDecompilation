# Replace raw `platform::read_*/write_*(this + 0xNNN ...)` with view accessors
# where the class layout (with its bases) has a field of that width and type.
# usage: python tools/type-views.py <file> <Class> [<var>...]   (var defaults to this)
# then:  python tools/type-views-owner.py <file>...   (each field through its owning class)
# Only same-width, same-type accesses change (float fields copied as words go
# through to_bits/from_bits; bool fields are written only for literal 0/1 and
# never read as u8), so memory traffic is unchanged; run the gate after.
import json
import re
import sys

import os
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + '/'
path, cls = sys.argv[1], sys.argv[2]
names = sys.argv[3:] or ['this']
layouts = {}
for c in ['fBase_c', 'dBase_c', 'dBaseActor_c', 'dActor_c', 'dActorState_c', 'dActorMultiState_c', 'dEn_c']:
    layouts[c] = json.load(open(root + 'layouts/actor/' + c + '.json', encoding='utf-8'))
view = {'fBase_c': 'FBase', 'dBase_c': 'DBase', 'dBaseActor_c': 'DBaseActor', 'dActor_c': 'DActor',
        'dActorState_c': 'DActorState', 'dActorMultiState_c': 'DActorMultiState', 'dEn_c': 'DEn'}[cls]


def snake(s):
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', s).lower()
    return s


# offset -> (accessor expr suffix, kind): kind in u8,i8,u16,i16,u32,i32,f32
fields = {}
c = cls
chain = []
while c:
    chain.append(c)
    c = layouts[c].get('base')
for c in chain:
    for f in layouts[c]['fields']:
        o, ty, nm = f['offset'], f['type'], snake(f['name'])
        if o in fields:
            continue
        if ty == 'bool':
            fields[o] = (nm, 'bool', None)
        elif ty in ('u8', 'u16', 'u32', 'i32', 'f32') or ty in ('s8', 'i8', 's16', 'i16'):
            k = {'s8': 'i8', 's16': 'i16'}.get(ty, ty)
            fields[o] = (nm, k, None)
        elif ty == 'mVec3_c':
            for i, comp in enumerate('xyz'):
                fields[o + 4 * i] = (f'{nm}().{comp}', 'f32', 'vec')
        elif ty == 'mVec2_c':
            for i, comp in enumerate('xy'):
                fields[o + 4 * i] = (f'{nm}().{comp}', 'f32', 'vec')
        elif ty == 'mAng3_c':
            for i, comp in enumerate('xyz'):
                fields[o + 2 * i] = (f'{nm}().{comp}', 'i16', 'vec')

WIDTH = {'bool': 'u8', 'u8': 'u8', 'i8': 'u8', 'u16': 'u16', 'i16': 'u16', 'u32': 'u32', 'i32': 'u32', 'f32': 'f32'}
text = open(root + path, encoding='utf-8').read()
var = '|'.join(names)
rd = re.compile(r'(?:platform::)?read_(u8|u16|u32|i32|f32)\(\s*(' + var + r')(?: as usize)? \+ 0x([0-9A-Fa-f_]+)\s*\)')
wr = re.compile(r'(?:platform::)?write_(u8|u16|u32|i32|f32)\(\s*(' + var + r')(?: as usize)? \+ 0x([0-9A-Fa-f_]+),\s*')
count = [0, 0]


def get_name(nm):
    return nm if '().' in nm else nm


def setter(nm):
    if '().' in nm:
        a, b = nm.split('().')
        return f'{a}().set_{b}'
    return f'set_{nm}'


def rd_sub(m):
    w, v, off = m.group(1), m.group(2), int(m.group(3).replace('_', ''), 16)
    f = fields.get(off)
    if not f:
        return m.group(0)
    nm, k, _ = f
    expr = f'{view}::at({v} as usize).{nm}()'
    if k == 'f32' and w == 'u32':
        count[0] += 1
        return f'{expr}.to_bits()'
    if k == 'bool':
        return m.group(0)  # a bool getter would fold 2..255 to 1
    if WIDTH[k] != {'i32': 'u32'}.get(w, w) or (k == 'f32') != (w == 'f32'):
        return m.group(0)
    count[0] += 1
    if w == 'i32' and k == 'u32':
        return f'({expr} as i32)'
    if w == k or (w == 'i32' and k == 'i32'):
        return expr
    return f'({expr} as {w})'


out = []
i = 0
while True:
    m = wr.search(text, i)
    if not m:
        out.append(text[i:])
        break
    out.append(text[i:m.start()])
    w, v, off = m.group(1), m.group(2), int(m.group(3).replace('_', ''), 16)
    # find the closing paren of the write call
    depth, j = 1, m.end()
    while depth:
        ch = text[j]
        if ch == '(':
            depth += 1
        elif ch == ')':
            depth -= 1
        j += 1
    arg = text[m.end():j - 1].rstrip().rstrip(',')
    f = fields.get(off)
    if '//' in arg:  # a comment inside the call: leave it as written
        f = None
    ok = f and WIDTH[f[1]] == {'i32': 'u32'}.get(w, w) and (f[1] == 'f32') == (w == 'f32')
    if f and f[1] == 'f32' and w == 'u32':
        out.append(f'{view}::at({v} as usize).{setter(f[0])}(f32::from_bits({arg}))')
        count[1] += 1
    elif f and f[1] == 'bool':
        if w == 'u8' and arg.strip() in ('0', '1'):
            out.append(f'{view}::at({v} as usize).{setter(f[0])}({"true" if arg.strip() == "1" else "false"})')
            count[1] += 1
        else:
            out.append(text[m.start():j])
    elif not ok:
        out.append(text[m.start():j])
    else:
        nm, k, _ = f
        val = arg if k == w or (w == 'u32' and k == 'u32') else f'({arg}) as {k}'
        if w == 'i32' and k == 'i32':
            val = arg
        out.append(f'{view}::at({v} as usize).{setter(nm)}({val})')
        count[1] += 1
    i = j
text = ''.join(out)
text = rd.sub(rd_sub, text)
open(root + path, 'w', encoding='utf-8', newline='').write(text)
print(path, 'reads', count[0], 'writes', count[1])
