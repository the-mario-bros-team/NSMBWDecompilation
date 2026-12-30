//! A bounded worker probe for adapters whose reference cannot normally return.
//! Only a complete comparison earns "matched". A returned adapter or a shared
//! call prefix is diagnostic evidence and never counts as a differential pass.

use super::*;
use crate::image::PTR_LO;

fn fixture(pc: u32, entry: &mut Cpu, words: &mut Variant) -> HashSet<u32> {
    let mut run = HashSet::new();
    let mut put = |addr, value: u32| words.push((addr, value.to_be_bytes().to_vec()));
    // Interior labels documented in src/resource/archive.rs. Recreate the
    // parent frame for the interpreter. The adapters take logical arguments.
    let frame = match pc {
        // Empty animation lists use a circular sentinel. The group stores
        // an indirect list pointer and calls the first operation directly.
        0x8016_4080 | 0x8016_4120 | 0x8016_4460 => {
            let list = entry.gpr[4];
            put(list + 0x10, list + 0x10);
            if pc == 0x8016_4460 {
                put(entry.gpr[3] + 8, entry.gpr[5]);
                put(entry.gpr[5], list);
                entry.gpr[4] = 1;
                run.insert(0x8016_4080);
            }
            0
        }
        0x8017_4E10 | 0x8017_5510 => {
            // A menu descriptor with an empty UTF-16 string and two
            // comma-separated empty fields. Run the constructor so its
            // return value points to the allocation and carries the owner.
            let descriptor = if pc == 0x8017_4E10 {
                run.extend([0x8017_54B0, 0x8017_5330, 0x8017_5500, 0x8017_5510]);
                entry.gpr[3]
            } else {
                put(entry.gpr[3] + 4, entry.gpr[4]);
                entry.gpr[4]
            };
            put(descriptor + 8, entry.gpr[5]);
            put(descriptor + 12, entry.gpr[6]);
            put(entry.gpr[6], u32::from_be_bytes(*b",,\0\0"));
            run.extend([0x8017_5D70, 0x8017_5EE0]);
            0
        }
        0x801A_EFA0 => {
            // Initial MEM1 arena for the boot argument vector.
            put(SDA - 0x6180, entry.gpr[6]);
            0
        }
        0x801B_53A0 => {
            // Joinable current thread with empty queues, scheduling locked.
            put(0x8000_00E4, entry.gpr[4]);
            put(SDA - 0x4F80, 1);
            // The Rust implementation calls the interrupt and queue
            // helpers directly. Execute them on the interpreter side too.
            run.extend([
                0x801B_1140,
                0x801B_1180,
                0x801A_9B20,
                0x801A_9B30,
                0x801B_4B30,
                0x801B_5D80,
                0x801B_4EA0,
            ]);
            0
        }
        // The low-level DVD builders require a free, initialized context
        // before they can submit a request to the scripted IOS callee.
        0x801D_14A0 | 0x801D_1FC0 | 0x801D_2130 | 0x801D_22D0 | 0x801D_2470 | 0x801D_25E0
        | 0x801D_2760 | 0x801D_28E0 | 0x801D_2A80 | 0x801D_2C20 | 0x801D_2D90 | 0x801D_30D0
        | 0x801D_3280 | 0x801D_33F0 | 0x801D_3560 | 0x801D_3700 => {
            put(SDA - 0x4C90, 0);
            put(SDA - 0x4C94, 0);
            put(SDA - 0x4C7C, OBJ_BASE + 7 * OBJ_STRIDE);
            put(0x8039_5BE8, 0);
            put(0x8039_5BEC, 0xFEEB_DAED);
            0
        }
        0x802D_DEF0 | 0x802D_DF30 | 0x802D_E124 => {
            run.extend([0x802D_DE04, 0x802D_DB7C, 0x802D_DEF0, 0x802D_E1F4]);
            run.extend((0x802D_DF44..0x802D_E124).step_by(24));
            run.extend([0x802D_DF30, 0x802D_E124]);
            entry.gpr[4] = if pc == 0x802D_E124 { 16 } else { 1 };
            entry.gpr[30] = entry.gpr[4];
            entry.gpr[31] = entry.gpr[3];
            if pc == 0x802D_DEF0 {
                0
            } else {
                0x70
            }
        }
        0x802D_DF44..=0x802D_E10C if (pc - 0x802D_DF44) % 24 == 0 => {
            run.extend([0x802D_DE04, 0x802D_E1F4]);
            entry.gpr[31] = entry.gpr[3];
            0x70
        }
        0x802D_4CD0..=0x802D_4D7C if pc == 0x802D_4CD0 || pc & 15 == 12 => {
            run.extend((0x802D_4CFC..=0x802D_4D7C).step_by(16));
            run.extend((0x802D_50B0..=0x802D_5DD0).step_by(0x1E0));
            run.insert(0x802D_4D88);
            entry.gpr[4] = if pc < 0x802D_4CFC {
                1
            } else {
                (pc - 0x802D_4CFC) / 16 + 1
            };
            if pc == 0x802D_4D7C {
                run.insert(0x802D_4DA0);
                run.extend((0x802D_4EB8..0x802D_4F00).step_by(4));
            }
            if pc == 0x802D_4CD0 {
                0
            } else {
                0x10
            }
        }
        0x802D_4DA0 | 0x802D_4DFC..=0x802D_4EB8
            if pc == 0x802D_4DA0 || pc == 0x802D_4EB8 || (pc - 0x802D_4DFC) % 24 == 0 =>
        {
            run.extend((0x802D_4EB8..0x802D_4F00).step_by(4));
            if pc == 0x802D_4DA0 {
                entry.gpr[4] = 0;
                return run;
            }
            let slot = entry.gpr[3];
            let record = entry.gpr[4];
            entry.gpr[29] = slot;
            entry.gpr[30] = record;
            put(slot, record);
            put(slot + 4, 1);
            put(record, entry.gpr[5]);
            put(entry.gpr[5], entry.gpr[6]);
            put(entry.gpr[6] + 0x20, PTR_LO);
            0x20
        }
        _ => 0,
    };
    if frame != 0 {
        entry.gpr[1] -= frame;
        put(SP0 + 4, 0xCAFE_0000);
    }
    run
}

impl Tester {
    pub(crate) fn probe(&mut self, body: &TableBody) -> Report {
        let mut report = Report {
            status: "unavailable",
            passed: 0,
            failed: 0,
            invalid: 0,
            suspects: 0,
            covered: 0,
            outcomes: 0,
            seed: 0,
            message: String::new(),
        };
        let Some(real) = self
            .image
            .real(body.addr)
            .filter(|&a| self.image.is_code(a))
        else {
            report.message = "no reference code".into();
            return report;
        };
        self.original.trail = None;
        // Seed 2 scripts the first menu allocation as a guest pointer.
        let seed = if matches!(real, 0x8017_4E10 | 0x8017_5510) {
            2
        } else {
            0
        };
        report.seed = seed;
        let state = State {
            seed,
            fallback: Some(0),
            patches: vec![],
        };
        let mut entry = self.registers(body, real, &state);
        let mut words = (*self.words(&state)).clone();
        let run = fixture(real, &mut entry, &mut words);
        if body.addr == 0x8074_5550 {
            // The model setup reads the variant at global->0x40.
            words.push((0x8042_9DD8, entry.gpr[4].to_be_bytes().to_vec()));
        }
        if words.iter().any(|(addr, bytes)| {
            // The arena pointer has a file-backed uninitialized sentinel.
            let arena = real == 0x801A_EFA0
                && *addr == SDA - 0x6180
                && bytes.len() == 4
                && self.image.word(*addr) == Some(u32::MAX)
                && !self.image.is_code(*addr);
            !arena && !self.image.free_range(*addr, *addr + bytes.len() as u32)
        }) {
            report.message = "fixture overlaps loaded data".into();
            return report;
        }
        let words = Rc::new(words);
        self.original.run = Rc::new(run);
        self.rust.run = self.original.run.clone();
        self.original.setup(seed, &entry, &words);
        self.rust.setup(seed, &entry, &words);
        let reference = self.original.run_original(real);
        // run_rust uses its first argument to decode the frame prologue.
        // The switch arms inherit that frame from the enclosing function.
        let prologue = match SP0 - entry.gpr[1] {
            0x10 => 0x802D_4CD0,
            0x20 => 0x802D_4DA0,
            0x70 => 0x802D_DEF0,
            _ => real,
        };
        let result = self.rust.run_rust(prologue, body.body);
        let calls = self
            .original
            .calls
            .iter()
            .zip(&self.rust.calls)
            .take_while(|(a, b)| {
                let (g, f) = b.passed;
                a.target == b.target
                    && (self.image.is_code(a.target) || a.target == PTR_LO)
                    && a.gpr[..g] == b.gpr[..g]
                    && a.fpr[..f] == b.fpr[..f]
                    && a.digest == b.digest
            })
            .count();
        let outcome = match &result {
            Ok((r3, _, _)) => format!("returned {r3:#010x}"),
            Err(e) => e.describe(),
        };
        let returned = result.is_ok();
        let verdict = self.compare(real, body.kind, &entry, reference, result);
        let detail = match verdict {
            Verdict::Pass => {
                report.status = "matched";
                report.passed = 1;
                String::new()
            }
            Verdict::Differ(why, Some(_)) if why.ends_with("takes a local") => {
                report.status = "needs_callee";
                report.invalid = 1;
                why
            }
            Verdict::Differ(why, _) => {
                report.status = "difference";
                report.failed = 1;
                why
            }
            Verdict::Invalid(why) => {
                report.status = if returned {
                    "returned"
                } else if calls > 0 {
                    "prefix"
                } else {
                    "stopped"
                };
                report.invalid = 1;
                why
            }
        };
        report.message = format!("{outcome}, calls {calls}/{}", self.rust.calls.len());
        if !detail.is_empty() {
            report.message.push_str(&format!(", {detail}"));
        }
        self.original.restore();
        self.rust.restore();
        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PC: u32 = 0x8000_4000;

    fn run(code: &[u32], body: hle_os::NativeBody) -> Report {
        let mut tester = Tester::new(Rc::new(Image::program(PC, code)), Narrows::new());
        tester.probe(&TableBody {
            addr: PC,
            body,
            kind: BodyKind::Word,
        })
    }

    #[test]
    fn probe_checks_return_and_extra_writes() {
        let code = [0x3860_0007, 0x4e80_0020]; // li r3,7; blr
        let good = run(&code, |_, _, _| 7);
        assert_eq!((good.status, good.passed), ("matched", 1));
        assert_eq!(run(&code, |_, _, _| 8).status, "difference");
        let write = run(&code, |rt, g, _| {
            rt.memory().write_u32(g[3], 1).unwrap();
            7
        });
        assert_eq!(write.status, "difference");
    }

    #[test]
    fn probe_invokes_adapter_even_if_reference_faults() {
        let code = [0x3d60_4100, 0x806b_0000]; // lis r11,0x4100; lwz r3,0(r11)
        let result = run(&code, |_, _, _| 0xcafe);
        assert!(result.message.contains("0x0000cafe"));
        assert_eq!((result.status, result.passed), ("returned", 0));
        let stopped = run(&code, |_, _, _| panic!("no device"));
        assert_eq!((stopped.status, stopped.passed), ("stopped", 0));
    }

    #[test]
    fn partial_call_requires_the_same_target_and_arguments() {
        // bl pc+12, followed by a faulting load. The call itself is stubbed.
        let code = [0x4800_000d, 0x3d60_4100, 0x806b_0000, 0x4e80_0020];
        let prefix = run(&code, |rt, g, _| {
            rt.call_registers(PC + 12, &[g[3]], &[]).unwrap();
            panic!("wait");
        });
        assert_eq!((prefix.status, prefix.passed), ("prefix", 0));
        let wrong = run(&code, |rt, g, _| {
            rt.call_registers(PC + 12, &[g[4]], &[]).unwrap();
            panic!("wait");
        });
        assert_eq!(wrong.status, "stopped");
        let redirected = run(&code, |rt, g, _| {
            rt.call_registers(PC + 8, &[g[3]], &[]).unwrap();
            panic!("wait");
        });
        assert_eq!(redirected.status, "stopped");
    }
}
