//! One side of a comparison: guest memory and a CPU that runs the original
//! code, or serves as the guest runtime of a Rust body. A call that leaves a
//! function is recorded and given a scripted result, unless the callee is in
//! `run`, which both sides then execute for real.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use guest_cpu::{Cpu, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::Mem;

use crate::guide::{Patch, Trail};
use crate::image::{nice_float, splitmix, Image, MEM1, MEM2, SP0};

const RETURN: u32 = 0xCAFE_0000;
/// Eight argument objects.
pub const OBJ_BASE: u32 = 0x80E0_0000;
pub const OBJ_STRIDE: u32 = 0x4000;
const MAX_STEPS: u64 = 100_000;
const MAX_CALLS: usize = 600;
const CALL_SCRATCH: u32 = 0x8000_1800;
const GUEST_LOCALS: (u32, u32) = nsmbw::platform::GUEST_LOCALS;
const PAGE: usize = 4096;

/// Addresses on either side's stack: two different ones stand for the same
/// local.
pub fn stackish(w: u32) -> bool {
    (SP0 - 0x4000..SP0 + 0x100).contains(&w) || (GUEST_LOCALS.0..GUEST_LOCALS.1).contains(&w)
}

fn ignored(addr: u32) -> bool {
    (SP0 - 0x4000..SP0 + 8).contains(&addr)
        || (CALL_SCRATCH - 0x1000..CALL_SCRATCH + 0x1000).contains(&addr)
        || (0x8000_00E4..0x8000_00F4).contains(&addr)
        || (GUEST_LOCALS.0..GUEST_LOCALS.1).contains(&addr)
}

/// Why a side did not finish.
#[derive(Clone, Debug)]
pub enum End {
    Fault(String),
    TooLong,
    TooManyCalls,
    Exception,
    Timebase,
    Panic(String),
}

impl End {
    pub fn describe(&self) -> String {
        match self {
            End::Fault(s) => format!("faults ({s})"),
            End::TooLong => format!("runs past {MAX_STEPS} instructions"),
            End::TooManyCalls => format!("makes more than {MAX_CALLS} calls"),
            End::Exception => "takes a CPU exception (sc, trap or interrupt)".into(),
            End::Timebase => "reads the timebase".into(),
            End::Panic(s) => format!("panics: {s}"),
        }
    }
}

pub struct Call {
    pub target: u32,
    pub sp: u32,
    /// r3..r10 and f1..f8 as the callee would see them.
    pub gpr: [u32; 8],
    pub fpr: [u64; 8],
    /// How many of them the Rust call passed (0 on the original side).
    pub passed: (usize, usize),
    /// `cr1` bit 6 at the call: a variadic callee homes `f1..f8` only when
    /// it is set (`crxor 6,6,6` before the `bl` clears it).
    pub cr1_fp: bool,
    /// The word behind each stack pointer argument.
    pub behind: [u32; 8],
    /// What memory holds by now that it did not at entry.
    pub digest: u64,
    /// The words behind `digest`, kept only with `Machine::record_writes`
    /// (`--only`), to name the first one that differs.
    pub written: Option<Vec<(u32, u32)>>,
}

pub fn gpr_sentinel(reg: usize, v: u32) -> bool {
    v >> 16 == 0xDEAD && (v >> 8) as usize & 0xFF == reg
}

pub fn fpr_sentinel(reg: usize, v: u64) -> bool {
    v == 0xFFF7_DEAD_0000_0000 | reg as u64
}

#[derive(Default)]
struct Io {
    seed: u64,
    /// Reads so far of each hardware address.
    reads: HashMap<u32, u64>,
    /// Bytes written to hardware, in order.
    writes: Vec<(u32, u8)>,
}

struct Mmio(Rc<RefCell<Io>>);

impl guest_mem::Mmio for Mmio {
    fn read(&mut self, addr: u32, size: u32) -> u32 {
        let mut io = self.0.borrow_mut();
        let count = io.reads.entry(addr).or_default();
        *count += 1;
        // The same value for a while, so that reading a register twice where
        // the other side reads it once changes nothing; then another, so
        // that polls end.
        let turn = (*count - 1) / 8;
        let v = splitmix(io.seed ^ u64::from(addr) << 20 ^ turn) as u32;
        // Status bits are mostly clear or set as a whole, so polls end.
        let v = match v % 4 {
            0 => 0,
            1 => u32::MAX,
            _ => v,
        };
        if size >= 4 { v } else { v & ((1 << (size * 8)) - 1) }
    }

    fn write(&mut self, addr: u32, size: u32, value: u32) {
        let mut io = self.0.borrow_mut();
        if io.writes.len() < 100_000 {
            for i in 0..size.min(4) {
                io.writes.push((addr + i, (value >> (8 * (size.min(4) - 1 - i))) as u8));
            }
        }
    }
}

/// The words a seed puts over the base image.
pub type Variant = Vec<(u32, Vec<u8>)>;

/// Which way each conditional branch of the tested function has gone:
/// bit 0 taken, bit 1 not.
pub struct Coverage {
    pub start: u32,
    pub seen: Vec<u8>,
}

pub struct Machine {
    pub image: Rc<Image>,
    pub mem: Mem,
    pub cpu: Cpu,
    pub entry: Cpu,
    io: Rc<RefCell<Io>>,
    variant: Rc<Variant>,
    stack_top: u32,
    pub calls: Vec<Call>,
    /// Callees executed instead of stubbed.
    pub run: Rc<HashSet<u32>>,
    pub coverage: Coverage,
    /// The original side follows its values, to steer the next state.
    pub trail: Option<Box<Trail>>,
    /// What to set after a faulting load or store.
    pub repair: Option<Patch>,
    steps: u64,
    error: Option<End>,
    seed: u64,
    /// Keep each call's written words (`Call::written`); off in full runs.
    pub record_writes: bool,
}

impl Machine {
    pub fn new(image: Rc<Image>) -> Self {
        let io = Rc::new(RefCell::new(Io::default()));
        let mut mem = Mem::new(Box::new(Mmio(io.clone())));
        let len = image.mem1.len();
        mem.ram_mut(MEM1, len).expect("MEM1").copy_from_slice(&image.mem1);
        if !image.mem2.is_empty() {
            mem.ram_mut(MEM2, image.mem2.len()).expect("MEM2").copy_from_slice(&image.mem2);
        }
        mem.track_writes();
        mem.clear_dirty();
        Self {
            image,
            mem,
            cpu: Cpu::new(),
            entry: Cpu::new(),
            io,
            variant: Rc::new(Vec::new()),
            stack_top: SP0,
            calls: Vec::new(),
            run: Rc::new(HashSet::new()),
            coverage: Coverage { start: 0, seen: Vec::new() },
            trail: None,
            repair: None,
            steps: 0,
            error: None,
            seed: 0,
            record_writes: false,
        }
    }

    pub fn setup(&mut self, seed: u64, entry: &Cpu, variant: &Rc<Variant>) {
        for (addr, bytes) in variant.iter() {
            self.mem.ram_mut(*addr, bytes.len()).expect("variant").copy_from_slice(bytes);
        }
        self.variant = variant.clone();
        self.mem.clear_dirty();
        *self.io.borrow_mut() = Io { seed, ..Io::default() };
        self.seed = seed;
        self.entry = entry.clone();
        self.cpu = entry.clone();
        self.calls.clear();
        self.steps = 0;
        self.error = None;
        self.coverage.seen.fill(0);
        if let Some(t) = &mut self.trail {
            t.reset();
        }
        self.repair = None;
    }

    fn dirty_pages(&self) -> impl Iterator<Item = (u32, usize)> + '_ {
        self.mem.dirty_pages().map(|page| (page, PAGE))
    }

    /// Puts back the image where this run and its seed wrote.
    pub fn restore(&mut self) {
        for (addr, bytes) in self.variant.iter() {
            let (ram, base) = if *addr >= MEM2 { (&self.image.mem2, MEM2) } else { (&self.image.mem1, MEM1) };
            let at = (addr - base) as usize;
            self.mem.ram_mut(*addr, bytes.len()).expect("variant").copy_from_slice(&ram[at..at + bytes.len()]);
        }
        let pages: Vec<(u32, usize)> = self.dirty_pages().collect();
        for (addr, len) in pages {
            let (ram, base) = if addr >= MEM2 { (&self.image.mem2, MEM2) } else { (&self.image.mem1, MEM1) };
            let at = (addr.wrapping_sub(base)) as usize;
            let source = if addr >= 0xE000_0000 { None } else { ram.get(at..at + len) };
            let dest = self.mem.ram_mut(addr, len).expect("dirty page");
            match source {
                Some(s) => dest.copy_from_slice(s),
                None => dest.fill(0),
            }
        }
        self.mem.clear_dirty();
    }

    fn initial(&self, addr: u32) -> u32 {
        for (start, bytes) in self.variant.iter().rev() {
            if addr >= *start && ((addr - start) as usize) < bytes.len() {
                let at = (addr - start) as usize & !3;
                return u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
            }
        }
        if addr >= 0xE000_0000 {
            0
        } else {
            self.image.word(addr).unwrap_or(0)
        }
    }

    /// The `(address, word)` pairs [`Machine::digest`] hashes, in order.
    fn written(&self) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        for (page, len) in self.dirty_pages() {
            let Some(bytes) = self.mem.ram(page, len) else { continue };
            for (i, w) in bytes.chunks_exact(4).enumerate() {
                let addr = page + (i * 4) as u32;
                let v = u32::from_be_bytes(w.try_into().unwrap());
                if ignored(addr) || v == self.initial(addr) {
                    continue;
                }
                out.push((addr, if stackish(v) { 0x5747_4143 } else { v }));
            }
        }
        out
    }

    fn digest(&self) -> u64 {
        let mut hash = 0u64;
        for (page, len) in self.dirty_pages() {
            let Some(bytes) = self.mem.ram(page, len) else { continue };
            for (i, w) in bytes.chunks_exact(4).enumerate() {
                let addr = page + (i * 4) as u32;
                let v = u32::from_be_bytes(w.try_into().unwrap());
                if ignored(addr) || v == self.initial(addr) {
                    continue;
                }
                let v = if stackish(v) { 0x5747_4143 } else { v };
                hash = splitmix(hash ^ u64::from(addr) << 32 ^ u64::from(v));
            }
        }
        hash
    }

    /// The first word outside the stacks that differs: `(address, a's, b's)`.
    pub fn first_difference(a: &Machine, b: &Machine) -> Option<(u32, u32, u32)> {
        let mut pages: Vec<(u32, usize)> = a.dirty_pages().chain(b.dirty_pages()).collect();
        pages.sort_unstable();
        pages.dedup();
        for (page, len) in pages {
            let (Some(x), Some(y)) = (a.mem.ram(page, len), b.mem.ram(page, len)) else { continue };
            if x == y {
                continue;
            }
            for (i, (p, q)) in x.chunks_exact(4).zip(y.chunks_exact(4)).enumerate() {
                if p != q {
                    let addr = page + (i * 4) as u32;
                    let p = u32::from_be_bytes(p.try_into().unwrap());
                    let q = u32::from_be_bytes(q.try_into().unwrap());
                    if !ignored(addr) && !(stackish(p) && stackish(q)) {
                        return Some((addr, p, q));
                    }
                }
            }
        }
        None
    }

    pub fn hardware_difference(a: &Machine, b: &Machine) -> Option<String> {
        let (a, b) = (a.io.borrow(), b.io.borrow());
        let i = a.writes.iter().zip(&b.writes).position(|(x, y)| x != y).unwrap_or(a.writes.len().min(b.writes.len()));
        if i == a.writes.len() && i == b.writes.len() {
            return None;
        }
        let show = |w: Option<&(u32, u8)>| w.map_or("nothing".into(), |w| format!("{:02x} to {:#010x}", w.1, w.0));
        Some(format!(
            "hardware write {i}: original {}, Rust {} ({} and {} bytes in all)",
            show(a.writes.get(i)),
            show(b.writes.get(i)),
            a.writes.len(),
            b.writes.len()
        ))
    }

    /// Whether a call to `target` is executed: the compiler's register and
    /// member-pointer helpers always are.
    fn runs(&self, target: u32) -> bool {
        self.image.is_code(target) && ((0x802D_CA00..0x802D_CE00).contains(&target) || self.run.contains(&target))
    }

    /// Records a call and returns the scripted `(r3, r4, f1)`.
    fn stub(
        &mut self,
        target: u32,
        cpu_gpr: [u32; 32],
        cpu_fpr: [[f64; 2]; 32],
        cr: u32,
        passed: (usize, usize),
    ) -> Result<(u32, u32, f64), End> {
        // A branch through a pointer ignores its two low bits.
        let target = target & !3;
        let index = self.calls.len();
        if index >= MAX_CALLS {
            return Err(End::TooManyCalls);
        }
        let gpr: [u32; 8] = std::array::from_fn(|i| cpu_gpr[3 + i]);
        let fpr: [u64; 8] = std::array::from_fn(|i| cpu_fpr[1 + i][0].to_bits());
        let behind = std::array::from_fn(|i| if stackish(gpr[i]) { self.mem.read_u32(gpr[i] & !3).unwrap_or(0) } else { 0 });
        let digest = self.digest();
        let cr1_fp = cr & 0x0200_0000 != 0;
        let written = self.record_writes.then(|| self.written());
        self.calls.push(Call { target, sp: cpu_gpr[1], gpr, fpr, passed, cr1_fp, behind, digest, written });
        let h = splitmix(self.seed.wrapping_mul(0x1000_0001) ^ index as u64);
        // Zero, small and pointer results agree on every width a caller tests.
        let word = |h: u64| match h % 10 {
            0..=2 => 0,
            3 => 1,
            4 | 5 => 2 + ((h >> 8) % 6) as u32,
            6 => u32::MAX,
            _ => 0x80F0_0040 + ((h >> 8) % 128) as u32 * 0x100,
        };
        Ok((word(h), word(h >> 24), f64::from(nice_float(h >> 40))))
    }

    /// Runs from `cpu.pc` until the function entered with `sp_exit` returns.
    fn interpret(&mut self, sp_exit: u32) -> Result<(), End> {
        let image = self.image.clone();
        loop {
            let pc = self.cpu.pc;
            if pc == RETURN && self.cpu.gpr[1] == sp_exit {
                return Ok(());
            }
            if !image.is_code(pc) {
                return Err(End::Fault(format!("jumps to {pc:#010x}")));
            }
            self.steps += 1;
            if self.steps > MAX_STEPS {
                return Err(End::TooLong);
            }
            let word = self.mem.read_u32(pc).map_err(|f| End::Fault(format!("{f:?}")))?;
            // A wild store through a physical address can rewrite the code
            // being run; what happens then tells nothing.
            if image.word(pc) != Some(word) {
                return Err(End::Fault(format!("runs code written over at {pc:#010x}")));
            }
            let (exceptions, tb) = (self.cpu.exceptions, self.cpu.tb_reads);
            self.cpu.msr |= guest_cpu::MSR_FP_FORCE;
            if let Some(t) = &mut self.trail {
                t.step(pc, word, &self.cpu);
            }
            if let Err(e) = self.cpu.step(&mut self.mem) {
                if let Some(t) = &self.trail {
                    let object = OBJ_BASE + (self.steps as u32 % 8) * OBJ_STRIDE + 0x40;
                    self.repair = t.repair(word, &self.cpu, object);
                }
                return Err(End::Fault(format!("{e:x?}")));
            }
            if self.cpu.exceptions != exceptions {
                return Err(End::Exception);
            }
            if self.cpu.tb_reads != tb {
                return Err(End::Timebase);
            }
            if !guest_cpu::is_branch(word) {
                continue;
            }
            let op = word >> 26;
            let taken = self.cpu.pc != pc.wrapping_add(4);
            if op != 18 && (word >> 21) & 20 != 20 {
                let at = pc.wrapping_sub(self.coverage.start) as usize / 4;
                if let Some(c) = self.coverage.seen.get_mut(at) {
                    *c |= if taken { 1 } else { 2 };
                }
            }
            let target = self.cpu.pc;
            if !taken || target == RETURN {
                continue;
            }
            let link = word & 1 != 0;
            let returns = op == 19 && (word >> 1) & 0x3FF == 16 && !link;
            let call = link || (!returns && image.function_of(target) != image.function_of(pc));
            if call && !self.runs(target) {
                let (r3, r4, f1) = self.stub(target, self.cpu.gpr, self.cpu.fpr, self.cpu.cr, (0, 0))?;
                let index = self.calls.len() as u32 & 0xFF;
                if let Some(t) = &mut self.trail {
                    t.called();
                }
                for reg in [0, 5, 6, 7, 8, 9, 10, 11, 12] {
                    self.cpu.gpr[reg] = 0xDEAD_0000 | (reg as u32) << 8 | index;
                }
                for reg in [0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13] {
                    let v = f64::from_bits(0xFFF7_DEAD_0000_0000 | reg as u64);
                    self.cpu.fpr[reg] = [v, v];
                }
                self.cpu.gpr[3] = r3;
                self.cpu.gpr[4] = r4;
                self.cpu.fpr[1] = [f1, f1];
                self.cpu.pc = if link { pc.wrapping_add(4) } else { self.cpu.lr & !3 };
            }
        }
    }

    pub fn run_original(&mut self, entry: u32) -> Result<(), End> {
        self.cpu.pc = entry;
        self.cpu.lr = RETURN;
        self.interpret(SP0)
    }

    /// The size of the frame the function at `addr` makes, read from its
    /// first eight instructions as the live runtime reads it (`stwu r1,-N(r1)`,
    /// or a `stwux r1,r1,rX` that can align the incoming stack pointer).
    fn frame(&self, addr: u32, entry_r1: u32) -> u32 {
        let words = (0..8).map_while(|i| self.image.word(addr + i * 4));
        hle_os::prologue::frame_size_with_sp(words, entry_r1)
    }

    /// Runs a Rust body as the lockstep checker's shadow does: its guest
    /// calls start below the original's frame, from the entry registers.
    pub fn run_rust(&mut self, entry: u32, body: hle_os::NativeBody) -> Result<(u32, Option<f64>, Option<u32>), End> {
        self.stack_top = SP0 - self.frame(entry, SP0);
        let (gprs, fprs) = (self.entry.gpr, self.entry.fpr);
        let _ = hle_os::take_native_f1();
        let _ = hle_os::take_native_r4();
        // The entry's LR, CR, MSR, FPSCR, CTR, XER, DAR and DSISR, for bodies
        // that read them through `hle_os::hook_entry*`.
        // LR is `RETURN`, as `run_original` enters the original with it.
        let mut regs = self.entry.hook_entry_regs();
        regs.lr = RETURN;
        self.cpu.lr = RETURN;
        let outer = hle_os::set_hook_entry(regs);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe { body(self, &gprs, &fprs) }));
        hle_os::set_hook_entry(outer);
        if let Some(e) = self.error.take() {
            return Err(e);
        }
        match result {
            Ok(r3) => Ok((r3, hle_os::take_native_f1(), hle_os::take_native_r4())),
            Err(p) => {
                let text = p
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                Err(End::Panic(text))
            }
        }
    }

    fn call_from_rust(&mut self, addr: u32, gprs: &[u32], fprs: &[f64], stack_top: u32) -> Result<GuestCallResult, End> {
        let mut cpu = self.entry.clone();
        cpu.gpr[1] = stack_top;
        cpu.gpr[3..3 + gprs.len()].copy_from_slice(gprs);
        for (register, &value) in cpu.fpr[1..].iter_mut().zip(fprs) {
            register[0] = value;
        }
        if !self.runs(addr) {
            let (r3, r4, f1) = self.stub(addr, cpu.gpr, cpu.fpr, cpu.cr, (gprs.len(), fprs.len()))?;
            // As for the original's stubbed calls: r5..r10 hold the
            // `0xDEAD_0000 | reg << 8 | call` sentinels.
            let index = self.calls.len() as u32 & 0xFF;
            let r5_r10 = std::array::from_fn(|i| 0xDEAD_0000 | ((5 + i) as u32) << 8 | index);
            return Ok(GuestCallResult { r3, r4, f1, r5_r10 });
        }
        cpu.pc = addr;
        cpu.lr = RETURN;
        let saved = std::mem::replace(&mut self.cpu, cpu);
        let done = self.interpret(stack_top);
        let result = GuestCallResult { r3: self.cpu.gpr[3], r4: self.cpu.gpr[4], f1: self.cpu.fpr[1][0], r5_r10: std::array::from_fn(|i| self.cpu.gpr[5 + i]) };
        self.cpu = saved;
        done.map(|()| result)
    }

    /// Keeps why a guest call failed, since the body only sees a panic.
    fn failed(&mut self, e: End) -> String {
        let text = e.describe();
        self.error.get_or_insert(e);
        text
    }
}

impl GuestRuntime for Machine {
    fn isolated_cpu(&mut self) -> Option<(&mut Cpu, &mut Mem)> {
        Some((&mut self.cpu, &mut self.mem))
    }

    fn memory(&mut self) -> &mut Mem {
        &mut self.mem
    }

    fn resolve_rel_address(&self, address: RelAddress, len: usize, _executable: bool) -> Option<u32> {
        self.image
            .rel_sections
            .iter()
            .find(|s| s.module == address.module && s.section == address.section)
            .filter(|s| address.offset as usize + len <= s.size as usize + 1)
            .map(|s| s.base + address.offset)
    }

    fn call_registers(&mut self, addr: u32, gprs: &[u32], fprs: &[f64]) -> Result<GuestCallResult, String> {
        if gprs.len() > 8 || fprs.len() > 8 {
            return Err("call exceeds the argument registers".into());
        }
        let top = self.stack_top;
        self.call_from_rust(addr, gprs, fprs, top).map_err(|e| self.failed(e))
    }

    fn call_on_stack(&mut self, addr: u32, gprs: &[u32], sp: u32) -> Result<(), String> {
        if gprs.len() > 8 {
            return Err("call exceeds the argument registers".into());
        }
        self.call_from_rust(addr, gprs, &[], sp).map(|_| ()).map_err(|e| self.failed(e))
    }

    fn call_frame_with_scratch(
        &mut self,
        addr: u32,
        gprs: &[GuestWord],
        fprs: &[f64],
        stack: &[u8],
        scratch: &mut [u8],
    ) -> Result<GuestCallResult, String> {
        let len = scratch.len();
        if gprs.len() > 8 || fprs.len() > 8 || len > 0x400 || stack.len() > 0x400 {
            return Err("call exceeds the argument registers, scratch or stack area".into());
        }
        let mut words = [0; 8];
        for (word, arg) in words.iter_mut().zip(gprs) {
            *word = match *arg {
                GuestWord::Immediate(value) => value,
                GuestWord::ScratchOffset(offset) => CALL_SCRATCH + offset as u32,
            };
        }
        self.mem.ram_mut(CALL_SCRATCH, len).ok_or("scratch memory")?.copy_from_slice(scratch);
        let top = self.stack_top - stack.len().next_multiple_of(16) as u32;
        if !stack.is_empty() {
            self.mem.ram_mut(top + 8, stack.len()).ok_or("guest call stack")?.copy_from_slice(stack);
        }
        let result = self.call_from_rust(addr, &words[..gprs.len()], fprs, top).map_err(|e| self.failed(e));
        if result.is_ok() {
            scratch.copy_from_slice(self.mem.ram(CALL_SCRATCH, len).ok_or("scratch memory")?);
        }
        result
    }

    fn replace_f31(&mut self, value: [f64; 2]) -> Option<[f64; 2]> {
        Some(std::mem::replace(&mut self.entry.fpr[31], value))
    }

    fn enter_frame(&mut self, addr: u32) -> u32 {
        let saved = self.stack_top;
        if let Some(real) = self.image.real(addr) {
            self.stack_top -= self.frame(real, saved);
        }
        saved
    }

    fn leave_frame(&mut self, saved: u32) {
        self.stack_top = saved;
    }

    fn frame_base(&mut self) -> u32 {
        self.stack_top
    }
}

#[test]
fn nested_frame_uses_the_callers_stack_alignment() {
    // Subtract 64 bytes plus the low four bits of the incoming r1.
    let pc = MEM1 + 0x4000;
    let words = [0x542b_073e, 0x216b_ffc0, 0x7c21_596e];
    let mut machine = Machine::new(Rc::new(Image::program(pc, &words)));
    machine.stack_top = SP0 - 8;
    let saved = machine.enter_frame(pc);
    assert_eq!(machine.frame_base(), SP0 - 0x50);
    machine.leave_frame(saved);
    assert_eq!(machine.frame_base(), SP0 - 8);
}

#[test]
fn isolated_register_writes_and_dma_are_observable() {
    use nsmbw::audio::ax;
    let mut machine = Machine::new(Rc::new(Image::program(MEM1 + 0x4000, &[0x4e80_0020])));
    let main = MEM1 + 0x8000;
    let cache = 0xE000_0000;
    machine.mem.write_u32(main, 0x1234_5678).unwrap();
    machine.cpu.fpscr = 0x8000_0001;
    nsmbw::platform::with_guest_runtime(&mut machine, || unsafe {
        ax::ppc_mtdec(123);
        ax::ppc_mtmmcr1(456);
        ax::ppc_mtpmc4(789);
        ax::ppc_set_fp_non_ieee_mode();
        ax::lc_load_blocks(cache, main, 1);
        ax::lc_store_blocks(main + 32, cache, 1);
    });
    assert_eq!(machine.cpu.read_dec(), 123);
    assert_eq!(machine.cpu.spr[956], 456);
    assert_eq!(machine.cpu.spr[958], 789);
    assert_eq!(machine.cpu.fpscr, 0x8000_0005);
    assert_eq!(machine.cpu.spr[923] & 2, 0);
    assert_eq!(machine.mem.read_u32(main + 32), Ok(0x1234_5678));
}

#[test]
fn isolated_fpu_restore_checks_validity_and_paired_mode() {
    let mut machine = Machine::new(Rc::new(Image::program(MEM1 + 0x4000, &[0x4e80_0020])));
    let base = MEM1 + 0x8000;
    machine.mem.write_u16(base + 0x1a2, 0).unwrap();
    machine.mem.write_u64(base + 0x190, 0x1234).unwrap();
    machine.mem.write_u64(base + 0x90, 2.5f64.to_bits()).unwrap();
    machine.mem.write_u32(base + 0x1cc, (-3.0f32).to_bits()).unwrap();
    machine.cpu.fpr[0] = [1.0, 2.0];
    let restore = |m: &mut Machine| {
        nsmbw::platform::with_guest_runtime(m, || unsafe {
            nsmbw::audio::ax::os_load_fpu_context(base as usize);
        });
    };
    restore(&mut machine);
    assert_eq!(machine.cpu.fpr[0], [1.0, 2.0]);
    machine.mem.write_u16(base + 0x1a2, 1).unwrap();
    machine.cpu.spr[guest_cpu::SPR_HID2] = 0;
    restore(&mut machine);
    assert_eq!(machine.cpu.fpscr, 0x1234);
    assert_eq!(machine.cpu.fpr[0], [2.5, 2.0]);
    machine.cpu.spr[guest_cpu::SPR_HID2] = 1 << 29;
    restore(&mut machine);
    assert_eq!(machine.cpu.fpr[0], [2.5, -3.0]);
}

#[test]
fn fiber_callback_gets_the_alternate_stack_and_preserves_the_caller() {
    let pc = MEM1 + 0x4000;
    let mut m = Machine::new(Rc::new(Image::program(pc, &[0x4e80_0020])));
    let top = MEM1 + 0xa000;
    m.cpu.lr = RETURN;
    m.cpu.gpr[3..7].copy_from_slice(&[11, 22, 33, 44]);
    nsmbw::platform::with_guest_runtime(&mut m, || unsafe {
        nsmbw::audio::ax::os_switch_fiber_ex(pc as usize, top as usize);
    });
    assert_eq!(m.calls.len(), 1);
    assert_eq!(m.calls[0].sp, top - 8);
    assert_eq!(&m.calls[0].gpr[..7], &[11, 22, 33, 44, pc, top - 8, SP0]);
    assert_eq!(m.mem.read_u32(top - 8), Ok(SP0));
    assert_eq!(m.mem.read_u32(SP0 + 4), Ok(RETURN));
    assert_eq!(m.frame_base(), SP0);
}
