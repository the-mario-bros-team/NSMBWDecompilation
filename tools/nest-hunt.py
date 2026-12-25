"""Finds the functions that break the game when a Rust body calls them as Rust, by itself:
run with every function allowed to nest but the ones found so far; if that fails, halve the address
range until one function is left, add it to the list, start again. Everything goes to nest-hunt.txt and
nest-bad.txt (read back at the start). Run: nest-hunt.py <nsmbw-port.exe> <port.toml> <prof.txt> [frames...]"""
import os, re, shutil, subprocess, sys, time

exe, port_toml, prof = map(os.path.abspath, sys.argv[1:4])   # the program, a port.toml naming the game, a NSMBW_PROF file
T = os.path.abspath('nest-run')
LOG = 'nest-hunt.txt'
BAD = 'nest-bad.txt'
for n in range(3):
    os.makedirs(f'{T}{n}', exist_ok=True)
    shutil.copy(port_toml, f'{T}{n}')
bad = [l.split()[0] for l in open(BAD)] if os.path.exists(BAD) else []
starts = sorted({int(l.split()[1], 16) for l in open(prof) if l[0] == 'A'})


def say(*a):
    with open(LOG, 'a') as f:
        print(time.strftime('%H:%M:%S'), *a, file=f)


def mb(pid):
    import ctypes
    from ctypes import wintypes as w
    class C(ctypes.Structure):
        _fields_ = [('cb', w.DWORD), ('pf', w.DWORD)] + [(n, ctypes.c_size_t) for n in 'peak ws a b c d page pp'.split()]
    k = ctypes.windll.kernel32; k.OpenProcess.restype = w.HANDLE
    h = k.OpenProcess(0x410, False, pid); c = C(); c.cb = ctypes.sizeof(c)
    ctypes.windll.psapi.GetProcessMemoryInfo(w.HANDLE(h), ctypes.byref(c), c.cb); k.CloseHandle(w.HANDLE(h))
    return c.page >> 20


from concurrent.futures import ThreadPoolExecutor
pool = ThreadPoolExecutor(3)


def good(n, hi, frames, limit):
    """Whether the game gets through `frames` with [0, hi) allowed to nest, in folder n."""
    d = f'{T}{n}'
    shutil.rmtree(d + r'\saves', ignore_errors=True)
    env = dict(os.environ, NSMBW_RUST_BODIES='direct', NSMBW_RUST_BODIES_NEST='1', NSMBW_NEST_RANGE=f'0-{hi:x}', NSMBW_NEST_SKIP=','.join(bad))
    env.pop('NSMBW_PROF', None)
    log = open(d + r'\run.log', 'w')
    p = subprocess.Popen([exe, '--headless', '--interpreter', '--no-audio', '--frames', str(frames),
                          '--press-file', os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'scripts', '1-1.press')], cwd=d, env=env, stdout=log, stderr=subprocess.STDOUT)
    t = time.time()
    while p.poll() is None and time.time() - t < limit and mb(p.pid) < 4000:
        time.sleep(0.3)
        if re.search('panicked|ran away', open(d + r'\run.log', errors='replace').read()): limit = 0
    ended = p.poll() is not None
    if not ended:
        p.kill(); p.wait()
    log.close()
    text = open(d + r'\run.log', errors='replace').read()
    faults = re.findall(r'panicked|has run for 30 s|did not return|stopped:', text)
    ok = ended and p.returncode == 0 and not faults
    say(f'  {frames} f, nest below {hi:08x}', 'ok' if ok else f'FAILS ({"exit " + str(p.returncode) if ended else "stuck"}{", " + faults[0] if faults else ""})', f'{time.time() - t:.0f} s')
    return ok


END = 0x81000000
for frames in [int(a) for a in sys.argv[4:]] or [60, 300, 700, 1000, 1300]:
    t0 = time.time()
    base = list(pool.map(lambda n: good(n, 1, frames, 900), range(3)))
    assert all(base), 'fails without nesting'
    limit = max(30, 3 * (time.time() - t0))
    floor = 0
    while len(bad) < 150:
        if good(0, END, frames, limit):
            say(f'STAGE {frames} passes;', len(bad), 'left out'); break
        a, b = floor, len(starts)      # the first bad one is in starts[a:b]
        while b - a > 1:
            cuts = sorted({a + (b - a) * k // 4 for k in (1, 2, 3)} - {a})
            res = list(pool.map(lambda nc: good(nc[0], starts[nc[1]], frames, limit), enumerate(cuts)))
            for c, ok in zip(cuts, res):
                if not ok:
                    b = c; break
                a = c
        f, floor = f'{starts[a]:08x}', a
        if f in bad:
            say('STOPPED: found', f, 'again'); sys.exit(1)
        bad.append(f)
        with open(BAD, 'a') as out:
            out.write(f + '\n')
        say('BAD', f)
