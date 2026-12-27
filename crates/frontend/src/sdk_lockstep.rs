//! Exercises SDK lockstep through the same interpreter and hardware used by the frontend.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use hle_os::{ram_libc::RamLibc, System, SLICE};

const CALLER: u32 = 0x8000_1000;
const LEAF: u32 = 0x8000_4000;
const RETURN: u32 = 0x8000_5000;
const SOURCE: u32 = 0x8000_6000;
const FIFO: u32 = 0x8060_0000;
const NOP: u32 = 0x6000_0000;
const BLR: u32 = 0x4e80_0020;

struct Fixture(PathBuf);

impl Fixture {
    const SYS_FILES: [&str; 5] = [
        "boot.bin",
        "main.dol",
        "fst.bin",
        "bi2.bin",
        "apploader.img",
    ];

    fn boot() -> (Self, System) {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let fixture = Self(
            std::env::temp_dir().join(format!("nsmbw-lockstep-{}-{nonce}", std::process::id())),
        );
        fs::create_dir(&fixture.0).unwrap();
        let sys = fixture.0.join("sys");
        fs::create_dir(&sys).unwrap();
        let mut boot = [0; 0x440];
        boot[..6].copy_from_slice(b"TEST00");
        boot[0x420..0x424].copy_from_slice(&0x1000u32.to_be_bytes());
        boot[0x424..0x428].copy_from_slice(&0x1100u32.to_be_bytes());
        let mut dol = [0; 0x100];
        dol[0xe0..0xe4].copy_from_slice(&CALLER.to_be_bytes());
        let mut fst = [0; 12];
        fst[0] = 1;
        fst[11] = 1;
        for (name, bytes) in Self::SYS_FILES
            .into_iter()
            .zip([&boot[..], &dol, &fst, &[], &[]])
        {
            fs::write(sys.join(name), bytes).unwrap();
        }
        fs::write(fixture.0.join("tmd.bin"), [0; 0x18c]).unwrap();
        let system = System::boot(&fixture.0, fixture.0.join("nand")).unwrap();
        (fixture, system)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for name in Self::SYS_FILES {
            let _ = fs::remove_file(self.0.join("sys").join(name));
        }
        let _ = fs::remove_file(self.0.join("tmd.bin"));
        let _ = fs::remove_dir(self.0.join("sys"));
        let _ = fs::remove_dir(&self.0);
    }
}

fn check_fifo_at_poll(first_instruction: u32, call_cycle: u64) -> System {
    let (_fixture, mut system) = Fixture::boot();
    for i in 0..call_cycle as u32 - 1 {
        system.mem.write_u32(CALLER + i * 4, NOP).unwrap();
    }
    let branch = CALLER + (call_cycle as u32 - 1) * 4;
    system
        .mem
        .write_u32(branch, 0x4800_0000 | (LEAF - branch))
        .unwrap();
    system.mem.write_u32(LEAF, first_instruction).unwrap();
    system.mem.write_u32(LEAF + 4, BLR).unwrap();
    system.mem.write_u32(RETURN, 0x4800_0000).unwrap(); // b .

    // memchr returns the existing r3 for this input. The authored guest leaf
    // returns the same pointer without writing guest RAM.
    system.mem.write_u8(SOURCE, 0x42).unwrap();
    system.cpu.gpr[1] = 0x8001_0000;
    system.cpu.gpr[3..6].copy_from_slice(&[SOURCE, 0x42, 1]);
    system.cpu.lr = RETURN;
    system.register_ram_libc(LEAF, RamLibc::Memchr);
    system.set_native_lockstep(true, 1);

    // Queue an unrelated FIFO DMA before the call. The first hardware poll
    // publishes it, independently of whether the hook has returned by then.
    system.mem.write_u32(FIFO, u32::MAX).unwrap();
    let physical = FIFO & 0x1fff_ffff;
    system.mem.mmio.write(0xcc00_300c, 4, physical);
    system.mem.mmio.write(0xcc00_3010, 4, physical + 64);
    system.mem.mmio.write(0xcc00_3014, 4, physical);
    for _ in 0..8 {
        system.mem.mmio.write(0xcc00_8000, 4, 0);
    }
    assert_eq!(system.mem.read_u32(FIFO), Ok(u32::MAX));
    system.run_field(2 * SLICE).unwrap();
    assert_eq!(system.mem.read_u32(FIFO), Ok(0));
    assert_eq!(system.cpu.gpr[3], SOURCE);
    system
}

#[test]
fn lockstep_checks_a_completed_leaf_before_the_fifo_poll() {
    let system = check_fifo_at_poll(NOP, SLICE - 2);
    assert_eq!(system.native_per_body(), vec![(LEAF, 1, 0, 0)]);
}

#[test]
fn lockstep_declines_a_leaf_that_spans_the_fifo_poll() {
    let system = check_fifo_at_poll(0x4800_0004, SLICE - 1); // b to blr
    assert_eq!(system.native_per_body(), vec![(LEAF, 0, 0, 1)]);
}
