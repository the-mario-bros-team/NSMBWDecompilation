//! SMNE01 bodies, including their real prologues, FIFO order and branch targets.
use super::*;
use crate::gx_e1::*;
use crate::gx_light_init::LightInit;
use crate::gx_matrix::MatrixUpload;
use crate::gx_registers::{ChannelColor, PixelState, RegisterState as R};

const SLOT: u32 = LIBC_TEST_RAM;
const R2: u32 = SLOT + 0x4ef8;
const GX: u32 = STATE + 0x5000;
const SOURCE: u32 = GX + 0x700;
const SP: u32 = STATE + 0x100;
const RING: u32 = 0x0022_0000;
const FIFO: u32 = 0xcc00_8000;

fn entries() -> [(u32, &'static [u32], RegisteredBody); 12] {
    use RegisteredBody::{RamGxLightInit, RamGxMatrix, RamGxRegisters};
    [
        (
            0x801c_6900,
            AMBIENT,
            RamGxRegisters(R::ChannelColor(ChannelColor::Ambient)),
        ),
        (
            0x801c_69e0,
            MATERIAL,
            RamGxRegisters(R::ChannelColor(ChannelColor::Material)),
        ),
        (
            0x801c_8e10,
            COLOR,
            RamGxRegisters(R::Pixel(PixelState::ColorUpdate)),
        ),
        (
            0x801c_8e40,
            ALPHA,
            RamGxRegisters(R::Pixel(PixelState::AlphaUpdate)),
        ),
        (
            0x801c_8e70,
            Z_MODE,
            RamGxRegisters(R::Pixel(PixelState::ZMode)),
        ),
        (
            0x801c_8f90,
            DITHER,
            RamGxRegisters(R::Pixel(PixelState::Dither)),
        ),
        (
            0x801c_8fc0,
            DST_ALPHA,
            RamGxRegisters(R::Pixel(PixelState::DestinationAlpha)),
        ),
        (0x801c_7d90, INDIRECT, RamGxRegisters(R::SetTevIndirect)),
        (0x801c_8640, SWAP, RamGxRegisters(R::SetTevSwapTable)),
        (0x801c_8790, ORDER, RamGxRegisters(R::SetTevOrder)),
        (0x801c_99c0, NORMAL, RamGxMatrix(MatrixUpload::Normal)),
        (
            0x801c_6610,
            DISTANCE,
            RamGxLightInit(LightInit::DistanceFalloff),
        ),
    ]
}

fn setup(s: &mut System, pc: u32, words: &[u32], selector: u32) {
    for (i, word) in words.iter().enumerate() {
        s.mem.write_u32(pc + 4 * i as u32, *word).unwrap();
    }
    s.mem.write_u16(0xcc00_0002, 0x10).unwrap();
    s.mem.write_u32(0xcc00_300c, RING).unwrap();
    s.mem.write_u32(0xcc00_3010, RING + 128).unwrap();
    s.mem.write_u32(0xcc00_3014, RING).unwrap();
    s.mem.ram_mut(RING | 0x8000_0000, 160).unwrap().fill(0x55);
    s.mem.ram_mut(SP - 16, 32).unwrap().fill(0xab);
    s.mem.write_u32(SP + 8, 1).unwrap();
    s.mem.write_u32(SP + 12, 3).unwrap();
    s.mem.ram_mut(GX, 0x800).unwrap().fill(0xa5);
    s.mem.write_u32(SLOT, GX).unwrap();
    for (off, v) in [(0x4ec0, 0), (0x4ea8, 0x3f80_0000), (0x4e94, 0x3f00_0000)] {
        s.mem.write_u32(R2 - off, v).unwrap();
    }
    for (i, v) in [0, 1, 0, 1, 0, 1, 7, 5, 6].into_iter().enumerate() {
        s.mem.write_u32(0x8034_1450 + i as u32 * 4, v).unwrap();
    }
    for i in 0..12 {
        s.mem
            .write_u32(SOURCE + 4 * i, (i as f32 + 0.25).to_bits())
            .unwrap();
    }
    s.cpu.pc = pc;
    s.cpu.lr = PARK;
    s.cpu.msr |= guest_cpu::MSR_FP;
    s.cpu.gpr[1..=10].copy_from_slice(&[SP, R2, selector, 2, 3, 1, 5, 2, 3, 1]);
    s.cpu.gpr[30] = 0x9876_5432;
    s.cpu.gpr[31] = 0x1234_5678;
    match pc {
        0x801c_6900 | 0x801c_69e0 => {
            s.cpu.gpr[4] = SOURCE;
            s.mem.write_u32(SOURCE, 0x1234_5678).unwrap();
        }
        0x801c_99c0 | 0x801c_6610 => {
            s.cpu.gpr[3] = SOURCE;
            s.cpu.gpr[4] = selector;
            s.cpu.fpr[1] = [2.0, 17.0];
            s.cpu.fpr[2] = [0.25, 23.0];
        }
        0x801c_8790 if selector == 15 => {
            s.cpu.gpr[4..7].copy_from_slice(&[7, 0xff, 8]);
        }
        0x801c_8790 if selector == 8 => {
            s.cpu.gpr[4..7].copy_from_slice(&[0, 8, 6]);
        }
        0x801c_8790 if selector & 1 != 0 => {
            s.cpu.gpr[4..7].copy_from_slice(&[0xff, 0x103, 0xff]);
        }
        _ => (),
    }
    s.slices.borrow_mut().end = s.cpu.cycles + SLICE;
}

fn effects(s: &mut System) -> Vec<u8> {
    // Flush even the partial final gather burst into the observed ring.
    for _ in 0..32 {
        s.mem.write_u8(FIFO, 0).unwrap();
    }
    let wp = s.mem.read_u32(0xcc00_3014).unwrap().to_be_bytes();
    [
        s.mem.ram(SP - 16, 32).unwrap(),
        s.mem.ram(GX, 0x800).unwrap(),
        s.mem.ram(RING | 0x8000_0000, 160).unwrap(),
        &wp,
    ]
    .concat()
}

#[test]
fn smne01_accounted_gx_matches_interpreter() {
    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("e1-gx-ppc");
    let mut native = fixture.boot("e1-gx-accounted");
    native.set_native_accounted(true, 64);
    let mut declined = Vec::new();
    for (pc, words, body) in entries() {
        native.register_ram_body(pc, body, true);
        let selectors: &[u32] = match pc {
            0x801c_6900 | 0x801c_69e0 => &[0, 1, 2, 3, 4, 5],
            0x801c_8790 | 0x801c_7d90 => &[0, 1, 2, 3, 8, 15],
            0x801c_8640 => &[0, 3],
            0x801c_6610 => &[0, 1, 2, 3, 4, 5, 6],
            _ => &[0, 1],
        };
        for &selector in selectors {
            setup(&mut native, pc, words, selector);
            setup(&mut ppc, pc, words, selector);
            for s in [&mut native, &mut ppc] {
                if pc == 0x801c_6610 && selector >= 4 {
                    s.cpu.gpr[4] = 2;
                    match selector {
                        4 => s.cpu.fpr[1][0] = -1.0,
                        5 => s.cpu.fpr[2][0] = 0.0,
                        _ => s.cpu.fpr[2][0] = 1.0,
                    }
                }
            }
            if !native.accounted(pc, body) {
                declined.push(format!("{pc:x}/{selector}"));
                continue;
            }
            for _ in 0..words.len() {
                ppc.cpu.step(&mut ppc.mem).unwrap();
                if ppc.cpu.pc == PARK {
                    break;
                }
            }
            assert_eq!(ppc.cpu.pc, PARK);
            assert!(
                same_cpu_state(&mut native.cpu, &mut ppc.cpu),
                "{pc:x}/{selector}"
            );
            assert_eq!(effects(&mut native), effects(&mut ppc), "{pc:x}/{selector}");
        }
    }
    assert!(declined.is_empty(), "declined {declined:?}");
}

fn run_leaf(s: &mut System, pc: u32, body: RegisteredBody, end: u64) -> AccountedLeaf {
    match body {
        RegisteredBody::RamGxRegisters(op) => op.run(pc, &mut s.cpu, &mut s.mem, end),
        RegisteredBody::RamGxMatrix(op) => op.run(pc, &mut s.cpu, &mut s.mem, end),
        RegisteredBody::RamGxLightInit(op) => op.run(pc, &mut s.cpu, &mut s.mem, end),
        _ => unreachable!(),
    }
}

#[test]
fn smne01_gx_rejection_is_atomic() {
    let fixture = DiscFixture::new();
    let mut s = fixture.boot("e1-gx-rejection");
    let mut control = fixture.boot("e1-gx-control");
    for (pc, words, body) in entries() {
        for poll in [false, true] {
            setup(&mut s, pc, words, 1);
            setup(&mut control, pc, words, 1);
            if !poll {
                // Corrupt the last instruction before BLR, after provisional stores.
                s.mem
                    .write_u32(pc + 4 * (words.len() as u32 - 2), 0)
                    .unwrap();
            }
            let mut before = s.cpu.clone();
            let end = before.cycles + if poll { 1 } else { SLICE };
            let result = run_leaf(&mut s, pc, body, end);
            assert!(
                matches!(
                    (poll, result),
                    (true, AccountedLeaf::Poll) | (false, AccountedLeaf::Unsupported)
                ),
                "{pc:x}"
            );
            assert!(same_cpu_state(&mut before, &mut s.cpu), "{pc:x}");
            assert_eq!(effects(&mut s), effects(&mut control), "{pc:x}");
        }
    }
}

#[test]
fn smne01_tev_frames_reject_cache_aliases_and_changed_spills() {
    let fixture = DiscFixture::new();
    let mut s = fixture.boot("e1-gx-stack");
    for (pc, words, body) in entries() {
        if !matches!(pc, 0x801c_7d90 | 0x801c_8640) {
            continue;
        }
        for alias in [true, false] {
            setup(&mut s, pc, words, 1);
            if alias {
                s.cpu.gpr[1] = (GX + 16) ^ 0x4000_0000;
            } else {
                s.mem.write_u32(pc + 0x10, 0x93e1_0008).unwrap();
            }
            let mut before = s.cpu.clone();
            let old = s.mem.ram(GX, 0x800).unwrap().to_vec();
            assert!(matches!(
                run_leaf(&mut s, pc, body, before.cycles + SLICE),
                AccountedLeaf::Unsupported
            ));
            assert!(same_cpu_state(&mut before, &mut s.cpu));
            assert_eq!(s.mem.ram(GX, 0x800).unwrap(), old);
        }
    }
}
