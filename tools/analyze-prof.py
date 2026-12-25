"""Where interpreted instructions go, from a NSMBW_PROF file: by game function, and whether a Rust body exists.
Run: analyze-prof.py <prof.txt> <symbol map> [rows]"""
import bisect, sys, collections

prof = sys.argv[1]
names = {}
for line in open(sys.argv[2], errors='replace'):
    a, _, n = line.rstrip('\n').partition(' ')
    names[int(a, 16)] = n

blocks, runs, nested, fpu, bodies, body_ns = [], {}, {}, {}, set(), 0
for line in open(prof):
    p = line.split()
    if p[0] == 'B':
        blocks.append((int(p[1], 16), int(p[2]), int(p[3])))
    elif p[0] in 'RNF':
        {'R': runs, 'N': nested, 'F': fpu}[p[0]][int(p[1], 16)] = int(p[2])
    elif p[0] == 'A':
        bodies.add(int(p[1], 16))
    elif p[0] == 'T':
        body_ns = int(p[1])

starts = sorted(set(names) | bodies)
by = collections.defaultdict(lambda: [0, 0])
for a, disp, inner in blocks:
    i = bisect.bisect_right(starts, a) - 1
    f = starts[i] if i >= 0 else a
    by[f][0] += disp
    by[f][1] += inner

total = sum(d + i for d, i in by.values())
have = sum(d + i for f, (d, i) in by.items() if f in bodies)
print(f'{total / 1e6:.0f} M instructions interpreted; from inside Rust bodies\' calls: '
      f'{sum(i for _, i in by.values()) / max(1, total):.0%}; in functions that have a Rust body: {have / max(1, total):.0%}')
print(f'bodies run {sum(runs.values())}, skipped as nested {sum(nested.values())}, skipped FPU off {sum(fpu.values())}; '
      f'time in bodies and what they call: {body_ns / 1e9:.1f} s')
cum = 0
print(f'{"share":>6} {"cum":>5} {"body":>4} {"ran":>9} {"nested":>9} {"fpu-off":>9}  function')
for f, (d, i) in sorted(by.items(), key=lambda kv: -sum(kv[1]))[:int(sys.argv[3]) if len(sys.argv) > 3 else 40]:
    cum += d + i
    print(f'{(d + i) / total:6.1%} {cum / total:5.0%} {"yes" if f in bodies else "-":>4} {runs.get(f, 0):9} {nested.get(f, 0):9} '
          f'{fpu.get(f, 0):9}  {f:08x} {names.get(f, "?")[:80]}')
