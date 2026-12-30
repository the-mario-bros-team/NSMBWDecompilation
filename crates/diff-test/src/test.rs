//! Tests one body: makes each seed's starting state, runs both sides and
//! compares what they did.

mod fallback;
mod probe;

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use guest_cpu::Cpu;
use native_hooks::{BodyKind, TableBody};

use crate::image::{nice_float, random_word, splitmix, Image, MEM1, PROFILES, SDA, SDA2, SP0};
use crate::guide::{flip, Patch, Source};
use crate::machine::{fpr_sentinel, gpr_sentinel, stackish, Coverage, End, Machine, Variant, OBJ_BASE, OBJ_STRIDE};

const OBJ_SIZE: u32 = 0x1000;

/// How an adapter truncates an argument register, so the entry value can be
/// one the calling convention allows.
#[derive(Clone, Copy, PartialEq)]
pub enum Narrow {
    U8,
    I8,
    U16,
    I16,
}

pub type Narrows = HashMap<u32, Vec<(usize, Narrow)>>;

/// Reads the casts in the generated adapters (`gprs[4] as u8`).
pub fn read_narrows(sources: &[std::path::PathBuf]) -> Result<Narrows, String> {
    let mut out = Narrows::new();
    for path in sources {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        for block in text.split("unsafe fn n_").skip(1) {
            let Ok(addr) = u32::from_str_radix(&block[..8.min(block.len())], 16) else { continue };
            let block = &block[..block.find("\n}").unwrap_or(block.len())];
            for part in block.split("gprs[").skip(1) {
                let Some((reg, rest)) = part.split_once(']') else { continue };
                let Ok(reg) = reg.parse::<usize>() else { continue };
                let narrow = if rest.starts_with(" as u8") {
                    Narrow::U8
                } else if rest.starts_with(" as i8") {
                    Narrow::I8
                } else if rest.starts_with(" as u16") {
                    Narrow::U16
                } else if rest.starts_with(" as i16") {
                    Narrow::I16
                } else {
                    continue;
                };
                out.entry(addr).or_default().push((reg, narrow));
            }
        }
    }
    Ok(out)
}

const LOW_EQUAL: &str = " (low byte equal)";
/// Differing seeds after which a body has shown enough.
const ENOUGH_FAILS: u32 = 10;

/// What one seed showed.
enum Verdict {
    Pass,
    /// Neither side can be judged from this state.
    Invalid(String),
    /// A difference, and a callee that might explain it if both sides ran it.
    Differ(String, Option<u32>),
}

pub struct Report {
    pub status: &'static str,
    pub passed: u32,
    /// Seeds that differed: all of them says more than one in forty.
    pub failed: u32,
    pub invalid: u32,
    pub suspects: u32,
    pub covered: u32,
    pub outcomes: u32,
    pub seed: u64,
    pub message: String,
}

/// Gives each pointer argument that repeats an earlier one an object of its
/// own. Whether there was any.
fn separate(cpu: &mut Cpu) -> bool {
    let mut any = false;
    for r in 4..11 {
        let p = cpu.gpr[r];
        if p >= MEM1 && cpu.gpr[3..r].contains(&p) {
            cpu.gpr[r] = OBJ_BASE + (r as u32 - 3) * OBJ_STRIDE + 0x40;
            any = any || cpu.gpr[r] != p;
        }
    }
    any
}

/// A difference without the values that change from seed to seed.
fn shape(what: &str) -> String {
    for start in ["Rust panics", "Rust faults"] {
        if what.starts_with(start) {
            return start.into();
        }
    }
    what.split(" is ").next().unwrap_or(what).into()
}

/// Void register writers have no return value to catch missing effects.
/// Compare the whole SPR bank, including DMA completion, and both lanes
/// of every restored FPR by bits, even for signed zeros and NaNs.
fn register_difference(pc: u32, a: &Cpu, b: &Cpu) -> Option<String> {
    match pc {
        0x801A_9B80 if a.read_dec() != b.read_dec() => Some("decrementer differs".into()),
        0x801A_9BC0..=0x801A_9C10 | 0x801A_9CA0 | 0x801A_C710 | 0x801A_C740 => {
            a.spr.iter().zip(&b.spr).position(|(x, y)| x != y).map(|i| {
                format!("SPR {i}: original {:#010x}, Rust {:#010x}", a.spr[i], b.spr[i])
            })
        }
        0x801A_9C40 | 0x801A_9CE0 | 0x801A_CAD0 => {
            if a.fpscr != b.fpscr {
                return Some(format!("FPSCR: original {:#010x}, Rust {:#010x}", a.fpscr, b.fpscr));
            }
            a.fpr.iter().zip(&b.fpr)
                .position(|(x, y)| x.map(f64::to_bits) != y.map(f64::to_bits))
                .map(|i| format!("f{i} differs"))
        }
        _ => None,
    }
}

#[test]
fn void_register_writers_require_matching_state() {
    let a = Cpu::new();
    let mut b = a.clone();
    b.write_dec(1);
    b.spr[956] = 42;
    b.fpscr = 4;
    for pc in [0x801A_9B80, 0x801A_9BD0, 0x801A_9CE0] {
        assert!(register_difference(pc, &a, &a).is_none());
        assert!(register_difference(pc, &a, &b).is_some());
    }
    b.fpscr = a.fpscr;
    b.fpr[31][1] = -0.0;
    assert!(register_difference(0x801A_CAD0, &a, &b).is_some());
}

/// A state: the random words of a seed, and the words steering has set.
#[derive(Clone, Default)]
struct State {
    seed: u64,
    fallback: Option<usize>,
    patches: Vec<Patch>,
}

pub struct Tester {
    pub image: Rc<Image>,
    original: Machine,
    rust: Machine,
    narrows: Narrows,
    variants: HashMap<(u64, Option<usize>), Rc<Variant>>,
    pub verbose: bool,
    /// A worker says which seed it is on, so a hang names one.
    pub progress: bool,
}

impl Tester {
    pub fn new(image: Rc<Image>, narrows: Narrows) -> Self {
        let mut original = Machine::new(image.clone());
        original.trail = Some(Box::default());
        Self {
            original,
            rust: Machine::new(image.clone()),
            image,
            narrows,
            variants: HashMap::new(),
            verbose: false,
            progress: false,
        }
    }

    /// The random words a seed puts in the argument objects and the
    /// zero-initialised small data (the same for every function).
    fn variant(&mut self, state: &State) -> Rc<Variant> {
        let seed = state.seed;
        let image = &self.image;
        self.variants
            .entry((seed, state.fallback))
            .or_insert_with(|| {
                if let Some(index) = state.fallback {
                    return Rc::new(fallback::words(image, index));
                }
                let mut out = Variant::new();
                if image.snapshot {
                    return Rc::new(out);
                }
                let profile = PROFILES[(seed % PROFILES.len() as u64) as usize];
                let areas = (0..8)
                    .map(|i| (OBJ_BASE + i * OBJ_STRIDE, OBJ_BASE + i * OBJ_STRIDE + OBJ_SIZE))
                    .chain(image.unset_small_data.iter().map(|&(a, b)| (a.next_multiple_of(4), b & !3)));
                for (lo, hi) in areas {
                    let bytes = (lo..hi)
                        .step_by(4)
                        .flat_map(|a| random_word(splitmix(seed << 32 ^ u64::from(a)), profile).to_be_bytes())
                        .collect();
                    out.push((lo, bytes));
                }
                Rc::new(out)
            })
            .clone()
    }

    /// The registers a seed enters the function at `addr` with.
    fn entry(&self, addr: u32, real: u32, state: &State) -> Cpu {
        let seed = state.seed;
        let mut h = splitmix(u64::from(addr) << 20 ^ seed);
        let mut next = move || {
            h = splitmix(h);
            h
        };
        let mut cpu = Cpu::new();
        for r in 0..32 {
            cpu.gpr[r] = 0x5A00_0000 | (r as u32) << 16 | (next() as u32 & 0xFFFF);
            let v = f64::from(nice_float(next()));
            cpu.fpr[r] = [v, v];
        }
        cpu.gpr[1] = SP0;
        cpu.gpr[2] = SDA2;
        cpu.gpr[13] = SDA;
        cpu.cr = next() as u32;
        cpu.msr = 0x8000 | guest_cpu::MSR_FP;
        // The fixed quantisation registers OSInitFastCast sets up, plus the
        // GQR6/GQR7 pair the g3d setup at 0x8025EF10..0x8025EF24 installs
        // (the animation readers at 0x80240240/0x802403C0 load through them).
        for (i, v) in [
            (2, 0x0004_0004),
            (3, 0x0005_0005),
            (4, 0x0006_0006),
            (5, 0x0007_0007),
            (6, 0x0507_0507),
            (7, 0x0807_0807),
        ] {
            cpu.spr[guest_cpu::SPR_GQR0 + i] = v;
        }
        cpu.spr[guest_cpu::SPR_HID2] = 0xE000_0000;

        let object = |i: u32| OBJ_BASE + i * OBJ_STRIDE + 0x40;
        for i in 0..8u32 {
            let h = next();
            let pick = if i == 0 && h % 20 < 17 { 0 } else { h % 20 };
            let small = ((h >> 8) % 8) as u32;
            cpu.gpr[3 + i as usize] = match pick {
                0..=8 => object(i),
                9..=14 => small,
                15 | 16 => 0,
                17 => u32::MAX,
                18 => 100 + ((h >> 16) % 300) as u32,
                _ => object(((h >> 16) % 8) as u32),
            };
        }
        if self.image.snapshot && !self.image.objects.is_empty() {
            let objects = self.objects_for(real);
            let any = &self.image.objects;
            cpu.gpr[3] = if objects.is_empty() {
                any[next() as usize % any.len()].1
            } else {
                objects[next() as usize % objects.len()]
            };
            for r in 4..11 {
                if cpu.gpr[r] >= OBJ_BASE && cpu.gpr[r] < OBJ_BASE + 8 * OBJ_STRIDE {
                    cpu.gpr[r] = any[next() as usize % any.len()].1;
                }
            }
        }
        if let Some(index) = state.fallback {
            fallback::arguments(&mut cpu, index);
        }
        for &(reg, narrow) in self.narrows.get(&addr).into_iter().flatten() {
            if let Some(v) = cpu.gpr.get_mut(reg) {
                *v = match narrow {
                    Narrow::U8 => u32::from(*v as u8),
                    Narrow::I8 => *v as i8 as u32,
                    Narrow::U16 => u32::from(*v as u16),
                    Narrow::I16 => *v as i16 as u32,
                };
            }
        }
        cpu
    }

    /// Snapshot objects whose vtable holds the function at `addr`.
    fn objects_for(&self, addr: u32) -> Vec<u32> {
        let objects = &self.image.objects;
        let mut out = Vec::new();
        for (base, ram) in [(0x802E_DCC0u32, 0x8035_1680u32)]
            .into_iter()
            .chain(self.image.rel_sections.iter().filter(|s| s.section >= 4).map(|s| (s.base, s.base + s.size)))
        {
            for slot in (base..ram).step_by(4) {
                if self.image.word(slot) != Some(addr) {
                    continue;
                }
                let end = objects.partition_point(|&(v, _)| v <= slot);
                let Some(&(vtable, _)) = end.checked_sub(1).map(|i| &objects[i]) else { continue };
                if slot - vtable < 0x600 {
                    let start = objects.partition_point(|&(v, _)| v < vtable);
                    out.extend(objects[start..end].iter().map(|&(_, o)| o));
                }
            }
        }
        out.truncate(64);
        out
    }

    fn name(&self, addr: u32) -> String {
        if self.image.is_code(addr) {
            format!("{:#010x}", self.image.placeholder(addr))
        } else {
            format!("pointer {addr:#010x}")
        }
    }

    /// Where `addr` is, for a message.
    fn place(&self, addr: u32, entry: &Cpu) -> String {
        for r in 3..11 {
            let p = entry.gpr[r];
            if p >= MEM1 && addr.wrapping_sub(p) < 0x2000 {
                return format!("{addr:#010x} (r{r}+{:#x})", addr - p);
            }
        }
        format!("{:#010x}", self.image.placeholder(addr))
    }

    fn compare(&self, pc: u32, kind: BodyKind, entry: &Cpu, original: Result<(), End>, rust: Result<(u32, Option<f64>, Option<u32>), End>) -> Verdict {
        let (a, b) = (&self.original, &self.rust);
        // Where the two call lists part: the callee to try running.
        let parted = a.calls.iter().zip(&b.calls).position(|(x, y)| x.target != y.target).unwrap_or(a.calls.len().min(b.calls.len()));
        let candidate = |t: Option<u32>| t.filter(|&t| a.image.is_code(t) && !a.run.contains(&t));
        let next = || candidate(a.calls.get(parted).map(|c| c.target)).or_else(|| candidate(b.calls.get(parted).map(|c| c.target)));
        let (r3, f1, r4) = match (original, rust) {
            (Err(e), _) => return Verdict::Invalid(format!("the original {}", e.describe())),
            // The game's pointers and indexes never leave 32 bits; the
            // original wraps a garbage one where Rust's `usize` does not.
            (Ok(()), Err(End::Panic(p))) if p.contains("wider than 32 bits") => {
                return Verdict::Invalid("Rust's address arithmetic leaves 32 bits (garbage index or pointer)".into())
            }
            (Ok(()), Err(e)) => return Verdict::Differ(format!("Rust {}", e.describe()), next()),
            (Ok(()), Ok(r)) => r,
        };
        for (k, (x, y)) in a.calls.iter().zip(&b.calls).enumerate() {
            if matches!(pc, 0x8019_F420 | 0x801A_CF20 | 0x801A_CF50) && x.sp != y.sp {
                return Verdict::Differ(format!("call {k}: original sp {:#010x}, Rust {:#010x}", x.sp, y.sp), None);
            }
            if x.target != y.target {
                return Verdict::Differ(
                    format!("call {k}: original calls {}, Rust calls {}", self.name(x.target), self.name(y.target)),
                    next(),
                );
            }
            // A callee nobody can read (a random virtual pointer): `this`
            // and what Rust passed.
            let mut live = a.image.live_in(x.target).unwrap_or_else(|| {
                1 << 3 | (((1u32 << y.passed.0) - 1) << 3) | (((1u32 << y.passed.1) - 1) << 17)
            });
            // A variadic callee (`bc 4,6` around its `stfd f1..f8` homing)
            // reads no FP argument when the original cleared `cr1` bit 6.
            let variadic = (0..8)
                .filter_map(|i| a.image.word(x.target.wrapping_add(i * 4)))
                .any(|w| w >> 16 == 0x4086);
            if variadic && !x.cr1_fp {
                live &= !(0xFF << 17);
            }
            let run = candidate(Some(x.target));
            for i in 0..8 {
                if live & 1 << (3 + i) != 0 {
                    let (p, q) = (x.gpr[i], y.gpr[i]);
                    if gpr_sentinel(3 + i, p) {
                        continue;
                    }
                    if stackish(p) && stackish(q) {
                        // The callee reads or writes the local: run it.
                        if run.is_some() {
                            return Verdict::Differ(format!("call {k} takes a local"), run);
                        }
                        if x.behind[i] != y.behind[i] && !stackish(x.behind[i]) {
                            return Verdict::Differ(
                                format!("call {k} to {}: the local in r{} holds {:#010x}, Rust's {:#010x}", self.name(x.target), 3 + i, x.behind[i], y.behind[i]),
                                None,
                            );
                        }
                    } else if p != q {
                        return Verdict::Differ(
                            format!("call {k} to {}: r{} is {p:#010x}, Rust passes {q:#010x}", self.name(x.target), 3 + i),
                            run,
                        );
                    }
                }
                if live & 1 << (17 + i) != 0 && x.fpr[i] != y.fpr[i] && !fpr_sentinel(1 + i, x.fpr[i]) {
                    return Verdict::Differ(
                        format!("call {k} to {}: f{} is {}, Rust passes {}", self.name(x.target), 1 + i, f64::from_bits(x.fpr[i]), f64::from_bits(y.fpr[i])),
                        run,
                    );
                }
            }
            if x.digest != y.digest {
                // With `--only`, name the first word that differs.
                let first = match (&x.written, &y.written) {
                    (Some(p), Some(q)) => {
                        let (pm, qm): (HashMap<u32, u32>, HashMap<u32, u32>) =
                            (p.iter().copied().collect(), q.iter().copied().collect());
                        let mut addrs: Vec<u32> = pm.keys().chain(qm.keys()).copied().collect();
                        addrs.sort_unstable();
                        addrs.dedup();
                        addrs.into_iter().find(|a| pm.get(a) != qm.get(a)).map(|a| {
                            let show = |v: Option<&u32>| v.map_or("unwritten".to_string(), |v| format!("{v:#010x}"));
                            format!(" (first at {a:#010x}: original {}, Rust {})", show(pm.get(&a)), show(qm.get(&a)))
                        })
                    }
                    _ => None,
                };
                return Verdict::Differ(
                    format!("call {k} to {}: memory written before it differs{}", self.name(x.target), first.unwrap_or_default()),
                    None,
                );
            }
        }
        if a.calls.len() != b.calls.len() {
            let extra = a.calls.get(parted).map_or_else(
                || format!("Rust also calls {}", self.name(b.calls[parted].target)),
                |c| format!("original also calls {}", self.name(c.target)),
            );
            return Verdict::Differ(format!("original makes {} calls, Rust {}: {extra}", a.calls.len(), b.calls.len()), next());
        }
        if let Some((addr, p, q)) = Machine::first_difference(a, b) {
            // A stubbed call leaves `0xDEAD_0000 | reg << 8 | call` in r0 and
            // r5..r12. When the original stored half of one (a `sth` may
            // straddle this word and the next), the real callee may have kept
            // that register: run that call for real on both sides.
            let next = a.mem.ram(addr.wrapping_add(4), 4).map_or(0, |w| u32::from_be_bytes([w[0], w[1], w[2], w[3]]));
            let pair = (u64::from(p) << 32) | u64::from(next);
            let stubbed = (0..4).map(|byte| ((pair >> (48 - 8 * byte)) & 0xFFFF) as u32).find_map(|half| {
                let (reg, call) = (half >> 8, (half & 0xFF) as usize);
                let clobbered = matches!(reg, 0 | 5..=12);
                (clobbered && call >= 1).then(|| a.calls.get(call - 1).map(|c| c.target)).flatten()
            });
            return Verdict::Differ(
                format!("memory at {}: original {p:#010x}, Rust {q:#010x}", self.place(addr, entry)),
                candidate(stubbed),
            );
        }
        if let Some(d) = Machine::hardware_difference(a, b) {
            return Verdict::Differ(d, None);
        }
        if let Some(d) = register_difference(pc, &a.cpu, &b.cpu) {
            return Verdict::Differ(d, None);
        }
        let word = |reg: usize, got: u32| {
            let want = a.cpu.gpr[reg];
            (want != got && !(stackish(want) && stackish(got))).then(|| {
                let low = if want as u8 == got as u8 { LOW_EQUAL } else { "" };
                format!("returns r{reg} {got:#010x}, original {want:#010x}{low}")
            })
        };
        // A difference only above the low byte may be a callee whose real
        // result is narrower than the scripted one: run the last callee.
        let truncated = a.calls.iter().rev().find_map(|c| candidate(Some(c.target)));
        let wrong = match kind {
            BodyKind::Void => None,
            BodyKind::Word => word(3, r3),
            BodyKind::Pair => word(3, r3).or_else(|| word(4, r4.unwrap_or(0))),
            BodyKind::Float => {
                let want = a.cpu.fpr[1][0];
                let got = f1.unwrap_or(f64::NAN);
                (want.to_bits() != got.to_bits() && !(want.is_nan() && got.is_nan())).then(|| format!("returns f1 {got}, original {want}"))
            }
        };
        wrong.map_or(Verdict::Pass, |w| {
            let callee = truncated.filter(|_| w.ends_with(LOW_EQUAL));
            Verdict::Differ(w, callee)
        })
    }

    /// The entry registers of a state.
    fn registers(&self, body: &TableBody, real: u32, state: &State) -> Cpu {
        let mut entry = self.entry(body.addr, real, state);
        for p in &state.patches {
            if let Source::Reg(r) = p.at {
                entry.gpr[r as usize] = u32::from_be_bytes([p.bytes[0], p.bytes[1], p.bytes[2], p.bytes[3]]);
            }
        }
        entry
    }

    /// The memory of a state: its seed's words, then the patched ones.
    fn words(&mut self, state: &State) -> Rc<Variant> {
        let base = self.variant(state);
        if state.patches.iter().all(|p| matches!(p.at, Source::Reg(_))) {
            return base;
        }
        let mut out = (*base).clone();
        for p in &state.patches {
            let Source::Mem(at, size) = p.at else { continue };
            for (i, &byte) in p.bytes[..usize::from(size)].iter().enumerate() {
                let addr = at.wrapping_add(i as u32);
                let word = addr & !3;
                if !self.image.free(word) {
                    continue;
                }
                let held = out.iter().rev().find_map(|(start, b)| {
                    let at = word.checked_sub(*start)? as usize;
                    b.get(at..at + 4).map(|w| [w[0], w[1], w[2], w[3]])
                });
                let mut held = held.unwrap_or_else(|| self.image.word(word).unwrap_or(0).to_be_bytes());
                held[(addr - word) as usize] = byte;
                out.push((word, held.to_vec()));
            }
        }
        Rc::new(out)
    }

    /// Both sides from the same state.
    fn once(&mut self, body: &TableBody, real: u32, state: &State, apart: bool) -> (Verdict, Vec<u8>) {
        let seed = state.seed;
        let mut entry = self.registers(body, real, state);
        if apart {
            separate(&mut entry);
        }
        let variant = self.words(state);
        self.original.record_writes = self.verbose;
        self.rust.record_writes = self.verbose;
        self.original.setup(seed, &entry, &variant);
        let original = self.original.run_original(real);
        // A state the original cannot get through says nothing, and may send
        // the Rust body round a loop for good.
        if let Err(e) = &original {
            if self.verbose {
                eprintln!("words {seed}: the original {}", e.describe());
            }
            let why = format!("the original {}", e.describe());
            self.original.restore();
            return (Verdict::Invalid(why), Vec::new());
        }
        self.rust.setup(seed, &entry, &variant);
        let rust = self.rust.run_rust(real, body.body);
        if self.verbose {
            let show = |m: &Machine| m.calls.iter().map(|c| format!("{}({:#x}, {:#x}, {:#x})", self.name(c.target), c.gpr[0], c.gpr[1], c.gpr[2])).collect::<Vec<_>>().join(" ");
            eprintln!("words {seed}: r3..r6 {:08x?}", &entry.gpr[3..7]);
            eprintln!("  original {:?} calls: {}", original.as_ref().map_err(End::describe), show(&self.original));
            eprintln!("  Rust     {:?} calls: {}", rust.as_ref().map_err(End::describe), show(&self.rust));
        }
        let verdict = self.compare(real, body.kind, &entry, original, rust);
        let seen = self.original.coverage.seen.clone();
        self.original.restore();
        self.rust.restore();
        (verdict, seen)
    }

    /// Runs `body` until `seeds` states have run and every branch has gone
    /// both ways, ten differ, or four times `seeds` have been tried. Every
    /// other state is one steered from an earlier one, when there is one. The
    /// search is the same every time, so a state's number reproduces it.
    pub fn test(&mut self, body: &TableBody, seeds: u32, only_seed: Option<u64>) -> Report {
        let mut report = Report { status: "untested", passed: 0, failed: 0, invalid: 0, suspects: 0, covered: 0, outcomes: 0, seed: 0, message: String::new() };
        let Some(real) = self.image.real(body.addr).filter(|&a| self.image.is_code(a)) else {
            report.message = "no code at this address in the image".into();
            return report;
        };
        let end = self.image.function_end(real);
        let conditional: Vec<usize> = (real..end)
            .step_by(4)
            .filter(|&a| {
                self.image.word(a).is_some_and(|w| {
                    matches!(w >> 26, 16 | 19) && guest_cpu::is_branch(w) && (w >> 21) & 20 != 20
                })
            })
            .map(|a| ((a - real) / 4) as usize)
            .collect();
        let mut seen = vec![0u8; ((end - real) / 4) as usize];
        let mut reasons: HashMap<String, u32> = HashMap::new();
        let mut suspects: Vec<(u64, String)> = Vec::new();
        let mut cleared: HashSet<String> = HashSet::new();
        let mut alias = None;
        self.original.coverage = Coverage { start: real, seen: seen.clone() };
        let mut steered: VecDeque<State> = VecDeque::new();
        let mut reached = seen.clone();
        let mut tried: HashMap<u32, usize> = HashMap::new();
        let mut random = 0u64;
        let mut fallback_start = None;
        let verbose = self.verbose;
        let ordinary_limit = u64::from(seeds) * 4;
        let extra = (fallback::LIMIT - fallback::GLOBALS) as u64;
        for n in 0..ordinary_limit + extra {
            if only_seed.is_some_and(|only| n > only) {
                break;
            }
            self.verbose = verbose && only_seed.map_or(true, |only| n == only);
            let ran = report.passed + report.failed;
            if report.failed >= ENOUGH_FAILS {
                break;
            }
            // Keep all ordinary trials. At their old stopping point only an
            // unresolved callee discrepancy warrants additional global states.
            // A plain match cannot clear a suspect: the same discrepancy must
            // still be settled by running the callee on both sides below.
            let exhausted = ran >= seeds && conditional.iter().all(|&i| seen[i] == 3);
            if fallback_start.is_none() && (exhausted || n >= ordinary_limit) {
                if self.image.snapshot
                    || alias.is_some()
                    || report.failed != 0
                    || !suspects
                        .iter()
                        .any(|(_, what)| !cleared.contains(&shape(what)))
                {
                    break;
                }
                fallback_start = Some((n, fallback::GLOBALS));
            }
            if fallback_start.is_none()
                && ran == 0
                && u64::from(report.invalid) >= u64::from(seeds) * 2
            {
                if self.image.snapshot || alias.is_some() {
                    break;
                }
                fallback_start = Some((n, 0));
            }
            let fallback = fallback_start.map(|(start, offset)| offset + (n - start) as usize);
            if n >= ordinary_limit && fallback.is_some_and(|i| i < fallback::GLOBALS) {
                break;
            }
            if fallback == Some(fallback::LIMIT) {
                break;
            }
            if self.progress {
                println!("s {n}");
            }
            let state = if let Some(index) = fallback {
                State {
                    seed: index as u64,
                    fallback,
                    ..State::default()
                }
            } else {
                let next = if n % 2 == 1 {
                    steered.pop_front()
                } else {
                    None
                };
                next.unwrap_or_else(|| {
                    random += 1;
                    State {
                        seed: random - 1,
                        ..State::default()
                    }
                })
            };
            let mut pending: Option<String> = None;
            // Callees this seed has both sides execute.
            let mut run: Rc<HashSet<u32>> = Rc::new(HashSet::new());
            let verdict = loop {
                self.original.run = run.clone();
                self.rust.run = run.clone();
                let (verdict, covered) = self.once(body, real, &state, false);
                match verdict {
                    Verdict::Differ(what, Some(callee)) if run.len() < 64 => {
                        if self.verbose {
                            eprintln!("  {what}: running {} for real", self.name(callee));
                        }
                        pending.get_or_insert(what);
                        Rc::make_mut(&mut run).insert(callee);
                    }
                    other => {
                        if matches!(other, Verdict::Pass) {
                            if let Some(what) = &pending {
                                cleared.insert(shape(what));
                            }
                            for (s, c) in seen.iter_mut().zip(covered) {
                                *s |= c;
                            }
                        }
                        break other;
                    }
                }
            };
            // Steer from what the original did with this state.
            if state.fallback.is_none() && state.patches.len() < 24 {
                let verbose = self.verbose;
                let image = self.image.clone();
                let usable = |p: &Patch| !matches!(p.at, Source::Mem(a, _) if !image.free(a));
                let with = |p: Patch| {
                    if verbose {
                        eprintln!("  state {n} steers: {:x?} = {:02x?}", p.at, p.bytes);
                    }
                    let mut next = state.clone();
                    next.patches.push(p);
                    next
                };
                if let Some(p) = self.original.repair.filter(usable) {
                    steered.push_front(with(p));
                } else {
                    for (r, c) in reached.iter_mut().zip(&self.original.coverage.seen) {
                        *r |= c;
                    }
                    let tested = self.original.trail.as_ref().map(|t| t.tested.clone()).unwrap_or_default();
                    for (pc, (x, y)) in tested {
                        let at = pc.wrapping_sub(real) as usize / 4;
                        if reached.get(at).is_some_and(|&r| r == 1 || r == 2) {
                            let k = tried.entry(pc).or_default();
                            while let Some(p) = flip(x, y, *k) {
                                *k += 1;
                                if usable(&p) {
                                    steered.push_back(with(p));
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            let seed = n;
            match verdict {
                Verdict::Pass => {
                    if fallback.is_some() && ran == 0 {
                        report.seed = seed;
                        report.message = "structured fallback".into();
                    }
                    report.passed += 1;
                }
                Verdict::Invalid(why) => {
                    report.invalid += 1;
                    // Not a difference: a callee that takes a local, or both
                    // sides faulting once it runs, says nothing by itself.
                    let both_fault = why.starts_with("the original faults");
                    if let Some(what) = pending {
                        if !(what.ends_with("takes a local") || what.starts_with("Rust ") && both_fault) {
                            report.suspects += 1;
                            suspects.push((seed, what));
                        }
                    }
                    *reasons.entry(why).or_default() += 1;
                }
                Verdict::Differ(what, _) => {
                    let mut apart = self.registers(body, real, &state);
                    if separate(&mut apart) {
                        self.original.run = run.clone();
                        self.rust.run = run.clone();
                        if matches!(self.once(body, real, &state, true).0, Verdict::Pass) {
                            alias.get_or_insert((seed, what));
                            continue;
                        }
                    }
                    report.failed += 1;
                    if report.failed > 1 {
                        continue;
                    }
                    report.status = "FAIL";
                    report.seed = seed;
                    // What first differed, then what was left once the
                    // callees that led there ran on both sides.
                    report.message = match pending {
                        Some(first) if first != what => format!("{first}; with callees run: {what}"),
                        _ => what,
                    };
                }
            }
        }
        self.verbose = verbose;
        report.outcomes = conditional.len() as u32 * 2;
        report.covered = conditional.iter().map(|&i| seen[i].count_ones()).sum();
        if report.status != "FAIL" {
            // A difference another seed settled by running the callee is settled.
            let suspect = suspects.into_iter().find(|(_, what)| !cleared.contains(&shape(what)));
            if let Some((seed, what)) = alias {
                report.status = "alias";
                report.seed = seed;
                report.message = format!("only when pointer arguments overlap: {what}");
            } else if let Some((seed, what)) = suspect {
                report.status = "suspect";
                report.seed = seed;
                report.message = what;
            } else if report.passed > 0 {
                report.status = "pass";
            } else {
                report.message = reasons.into_iter().max_by_key(|r| r.1).map_or_else(String::new, |r| r.0);
            }
        }
        report
    }
}
