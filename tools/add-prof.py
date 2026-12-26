"""Temporary counting for a speed profile: instructions interpreted per block (from the dispatcher, and from
inside a Rust body's calls), bodies run, and calls a body was skipped for (nested, FPU off). NSMBW_PROF=<file>
writes it when the run ends. Never commit the result: run it on a copy of the source: add-prof.py <copy>"""

import pathlib
import sys

root = pathlib.Path(sys.argv[1]) / 'crates'


def edit(name, old, new, count=1):
    p = root / name
    t = p.read_bytes().decode('utf-8')
    crlf = '\r\n' in t
    t = t.replace('\r\n', '\n')
    assert t.count(old) == count, (name, old, t.count(old))
    t = t.replace(old, new)
    p.write_bytes(t.replace('\n', '\r\n' if crlf else '\n').encode('utf-8'))


# Counts start after the boot (field 700), so loading the title isn't what is measured.
edit('hle-os/src/lib.rs', """std::thread_local! {
    /// The switched function whose Rust body is running, for the panic message.""", """#[derive(Default)]
pub struct Prof {
    pub on: bool,
    pub blocks: std::collections::HashMap<u32, [u64; 2]>,
    pub runs: std::collections::HashMap<u32, u64>,
    pub nested: std::collections::HashMap<u32, u64>,
    pub fpu_off: std::collections::HashMap<u32, u64>,
    pub body_ns: u64,
}

std::thread_local! {
    pub static PROF: std::cell::RefCell<Prof> = Default::default();
}

std::thread_local! {
    /// The switched function whose Rust body is running, for the panic message.""")

edit('hle-os/src/lib.rs', """        if self.in_native && (!self.direct.nest || self.linked.is_empty() || !nest_allowed(pc)) {
            return false;""", """        if self.in_native && (!self.direct.nest || self.linked.is_empty() || !nest_allowed(pc)) {
            PROF.with_borrow_mut(|p| if p.on { *p.nested.entry(pc).or_default() += 1 });
            return false;""")

edit('hle-os/src/lib.rs', """            self.direct.fpu_off += 1;""", """            self.direct.fpu_off += 1;
            PROF.with_borrow_mut(|p| if p.on { *p.fpu_off.entry(pc).or_default() += 1 });""")

edit('hle-os/src/lib.rs', """        self.direct.thread = thread;
        let panicked""", """        self.direct.thread = thread;
        PROF.with_borrow_mut(|p| if p.on { *p.runs.entry(pc).or_default() += 1 });
        let began = (!nested).then(std::time::Instant::now);
        let panicked""")

edit('hle-os/src/lib.rs', """        self.in_native = nested;
        self.native_frame = saved_frame;
        let ret = match panicked {""", """        self.in_native = nested;
        self.native_frame = saved_frame;
        if let Some(t) = began {
            PROF.with_borrow_mut(|p| if p.on { p.body_ns += t.elapsed().as_nanos() as u64 });
        }
        let ret = match panicked {""")

edit('hle-os/src/lib.rs', """            let (n, branch) = self.cpu.run_block(&mut self.mem, &mut self.blocks).map_err(|e| format!("stopped: {e:?}"))?;""", """            let at = self.cpu.pc;
            let (n, branch) = self.cpu.run_block(&mut self.mem, &mut self.blocks).map_err(|e| format!("stopped: {e:?}"))?;
            PROF.with_borrow_mut(|p| if p.on { p.blocks.entry(at).or_default()[1] += u64::from(n) });""")

edit('hle-os/src/lib.rs', """            let (n, branch) = self.cpu.run_block(&mut self.mem, &mut self.blocks)?;""", """            let at = self.cpu.pc;
            let (n, branch) = self.cpu.run_block(&mut self.mem, &mut self.blocks)?;
            PROF.with_borrow_mut(|p| {
                if !p.on {
                    p.on = self.hw.borrow().retraces > 700 && std::env::var_os("NSMBW_PROF").is_some();
                } else {
                    p.blocks.entry(at).or_default()[0] += u64::from(n);
                }
            });""")

edit('hle-os/src/lib.rs', """    /// Direct mode: bodies run, guest calls they made,""", """    pub fn write_prof(&self) {
        let Some(path) = std::env::var_os("NSMBW_PROF") else { return };
        use std::fmt::Write as _;
        let mut out = String::new();
        PROF.with_borrow(|p| {
            for (a, n) in &p.blocks {
                let _ = writeln!(out, "B {a:08x} {} {}", n[0], n[1]);
            }
            for (tag, map) in [("R", &p.runs), ("N", &p.nested), ("F", &p.fpu_off)] {
                for (a, n) in map {
                    let _ = writeln!(out, "{tag} {a:08x} {n}");
                }
            }
            let _ = writeln!(out, "T {}", p.body_ns);
        });
        for (a, _) in &self.native_bodies {
            let _ = writeln!(out, "A {a:08x}");
        }
        let _ = std::fs::write(path, out);
    }

    /// Direct mode: bodies run, guest calls they made,""")

edit('frontend/src/emu.rs', """    // Lines from the loop first.
    crate::say::flush();""", """    // Lines from the loop first.
    crate::say::flush();
    sys.write_prof();""")
print('profile counting added')
