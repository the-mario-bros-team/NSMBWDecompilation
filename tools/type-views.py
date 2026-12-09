# Replace raw `platform::read_*/write_*(this + 0xNNN ...)` with view accessors
# where the class layout (with its bases) has a field of that width and type.
# usage: python tools/type-views.py <file> <Class> [<var>...]   (var defaults to this)
#    or: python tools/type-views.py <file> <Class> --first-param <doc-regex>
#        (in each function, its first parameter, when that parameter's
#        `# Arguments` line matches the regex and the body never rebinds it)
#    or: python tools/type-views.py <file> <Class> --fns <list-file>
#        (the first parameter of each function named in the list, one name
#        per line, when the body never rebinds it: for receivers proven
#        another way, e.g. from the binary's call sites)
# then:  python tools/type-views-owner.py <file>...   (each field through its owning class)
# Only same-width, same-type accesses change (float fields copied as words go
# through to_bits/from_bits; bool fields are written only for literal 0/1 and
# never read as u8; read_i8/read_i16 are the wrappers over read_u8/read_u16),
# so memory traffic is unchanged; run the gate after. An offset may be a named
# constant when every `const NAME: usize = ...;` in src gives it the same value.
# A u32 access to the vtable word keeps its raw read/write; its offset becomes
# `<View>::OFFSET_VPTR`.
import json
import re
import sys

import os
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__))) + '/'
path, cls = sys.argv[1], sys.argv[2]
first_param = sys.argv[4] if sys.argv[3:4] == ['--first-param'] else None
fn_list = set(open(sys.argv[4], encoding='utf-8').read().split()) if sys.argv[3:4] == ['--fns'] else None
names = [] if first_param or fn_list is not None else (sys.argv[3:] or ['this'])
layouts = {}
for fn in sorted(os.listdir(root + 'layouts/actor')):
    if fn.endswith('.json'):
        j = json.load(open(root + 'layouts/actor/' + fn, encoding='utf-8'))
        layouts[j['name']] = j


def struct_ident(name):  # as tools/gen-layout-views.mjs names the views
    parts = name.split('_')
    if len(parts) > 1 and parts[-1] == 'c':
        parts.pop()
    return ''.join(w[0].upper() + w[1:] for w in re.split(r'[^A-Za-z0-9]+', '_'.join(parts)) if w)


view = struct_ident(cls)


def snake(s):
    s = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', s).lower()
    return s


# offset -> (accessor expr suffix, kind): kind in u8,i8,u16,i16,u32,i32,f32
fields = {}


def class_chain(c):
    out = []
    while c:
        out.append(c)
        c = layouts[c].get('base')
    return out


def collect(cname, off0, prefix):
    """The class's fields (derived first) at off0; a field whose type has its
    own layout (an embedded sub-object) is expanded through its accessor."""
    for c in class_chain(cname):
        for f in layouts[c]['fields']:
            o, ty, nm = off0 + f['offset'], f['type'], prefix + snake(f['name'])
            if ty in layouts:
                collect(ty, o, nm + '().')
                continue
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


chain = class_chain(cls)
collect(cls, 0, '')
vptr = next((f['offset'] for c in chain for f in layouts[c]['fields'] if f['type'] == 'vptr'), None)

WIDTH = {'bool': 'u8', 'u8': 'u8', 'i8': 'u8', 'u16': 'u16', 'i16': 'u16', 'u32': 'u32', 'i32': 'u32', 'f32': 'f32'}
NORM = {'i32': 'u32', 'i8': 'u8', 'i16': 'u16'}
count = [0, 0]
consts = {}
for dirpath, _, files in os.walk(root + 'src'):
    for fn in files:
        if fn.endswith('.rs'):
            for m in re.finditer(r'const ([A-Z][A-Z0-9_]*): usize = (0x[0-9A-Fa-f_]+|\d+);',
                                 open(os.path.join(dirpath, fn), encoding='utf-8').read()):
                consts.setdefault(m.group(1), set()).add(int(m.group(2).replace('_', ''), 0))
consts = {k: next(iter(v)) for k, v in consts.items() if len(v) == 1}


def offset(tok):
    return int(tok.replace('_', ''), 16) if tok.startswith('0x') else consts.get(tok, -1)


def setter(nm):
    if '().' in nm:
        a, b = nm.rsplit('().', 1)
        return f'{a}().set_{b}'
    return f'set_{nm}'


def rd_sub(m):
    w, v, off = m.group(1), m.group(2), offset(m.group(3))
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
    if WIDTH[k] != NORM.get(w, w) or (k == 'f32') != (w == 'f32'):
        return m.group(0)
    count[0] += 1
    if w == k:
        return expr
    return f'({expr} as {w})'


def rewrite(text, names):
    var = '|'.join(names)
    rd = re.compile(r'(?:(?:crate::)?platform::)?read_(u8|i8|u16|i16|u32|i32|f32)\(\s*(' + var + r')(?: as usize)? \+ (0x[0-9A-Fa-f_]+|[A-Z][A-Z0-9_]*\b)\s*\)')
    wr = re.compile(r'(?:(?:crate::)?platform::)?write_(u8|u16|i16|u32|i32|f32)\(\s*(' + var + r')(?: as usize)? \+ (0x[0-9A-Fa-f_]+|[A-Z][A-Z0-9_]*\b),\s*')
    out = []
    i = 0
    while True:
        m = wr.search(text, i)
        if not m:
            out.append(text[i:])
            break
        out.append(text[i:m.start()])
        w, v, off = m.group(1), m.group(2), offset(m.group(3))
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
        ok = f and WIDTH[f[1]] == NORM.get(w, w) and (f[1] == 'f32') == (w == 'f32')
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
            val = arg if k == w else f'({arg}) as {k}'
            lit = re.fullmatch(r'\s*(0x[0-9A-Fa-f_]+|\d+)\s*', arg)
            if k in ('i8', 'i16') and lit and int(lit.group(1).replace('_', ''), 0) >= (0x80 if k == 'i8' else 0x8000):
                val = f'({lit.group(1)} as u{k[1:]}) as {k}'  # keeps the bit pattern; a plain cast is a lint error
            if k in ('u8', 'u16', 'u32') and re.fullmatch(r'\s*-\s*(0x[0-9A-Fa-f_]+|\d+)\s*', arg):
                val = f'(({arg.strip()}) as i{k[1:]}) as {k}'  # an unsigned literal cannot be negated
            out.append(f'{view}::at({v} as usize).{setter(nm)}({val})')
            count[1] += 1
        i = j
    text = rd.sub(rd_sub, ''.join(out))
    if vptr is None:
        return text

    def vp_sub(m):  # the vtable word keeps its raw u32 access; only the offset is named
        if offset(m.group(2)) != vptr:
            return m.group(0)
        count[0] += 1
        return f'{m.group(1)}crate::game::layouts::{view}::OFFSET_VPTR'
    vp = re.compile(r'((?:platform::)?(?:read|write)_u32\(\s*(?:' + var + r')(?: as usize)? \+ )(0x[0-9A-Fa-f_]+|[A-Z][A-Z0-9_]*\b)(?=\s*[,)])')
    return vp.sub(vp_sub, text)


def by_first_param(text, doc_regex, fns=None):
    doc_ok = re.compile(doc_regex, re.I) if doc_regex else None
    fn_re = re.compile(r'^(?:pub(?:\([a-z]+\))? )?(?:unsafe )?(?:extern "C" )?fn (\w+)\(\s*(\w+)\s*:', re.M)
    starts = []
    for m in fn_re.finditer(text):
        s = m.start()  # back up over the doc comment and attributes
        while s > 0:
            p = text.rfind('\n', 0, s - 1) + 1
            line = text[p:s].strip()
            if not (line.startswith('///') or line.startswith('#[')):
                break
            s = p
        starts.append((s, m.start(), m.group(2), m.group(1)))
    pieces, last = [], 0
    for n, (s, f, param, name) in enumerate(starts):
        end = starts[n + 1][0] if n + 1 < len(starts) else len(text)
        doc, body = text[s:f], text[f:end]
        d = re.search(r'^\s*///\s*[-*]\s*`' + param + r'`\s*[:-]\s*(.*)$', doc, re.M)
        rebound = re.search(r'\blet\s+(?:mut\s+)?' + param + r'\b|\|\s*' + param + r'\b', body)
        pieces.append(text[last:f])
        want = name in fns if fns is not None else bool(d and doc_ok.search(d.group(1)))
        pieces.append(rewrite(body, [param]) if want and not rebound else body)
        last = end
    pieces.append(text[last:])
    return ''.join(pieces)


text = open(root + path, encoding='utf-8').read()
if fn_list is not None:
    text = by_first_param(text, None, fn_list)
else:
    text = by_first_param(text, first_param) if first_param else rewrite(text, names)
open(root + path, 'w', encoding='utf-8', newline='').write(text)
print(path, 'reads', count[0], 'writes', count[1])
