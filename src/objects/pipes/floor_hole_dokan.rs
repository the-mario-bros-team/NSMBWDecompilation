//! `daFloorHoleDokan_c`: 1 function.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Runs one frame of the pendulum actor's pivot update.
///
/// `0x80682F40(this)` (the channel recompute) and `0x806830D0(this)` run first.
/// Then the signed step `+0xAB2` is added to the yaw `+0x104` and to the three
/// halves `+0xAB4/+0xAB6/+0xAB8` when the direction byte `+0x348` is clear, and
/// subtracted when it is set. Both controllers are re-placed: the `+0x92C` node
/// takes the `400.0`/`0.0` box through `0x800DB7D0` with the angle
/// `16099 + yaw`, then its slots `+0x0C` and `+0x10` run; the three `0x3D4` and
/// three `0x680` `0xE4`-byte blocks are flushed through `0x8007FDA0`. When
/// `+0xAA8` is set, each non-zero channel float `+0xABC + i*4` is pushed into
/// the live player of slot `i` through `0x80057820`.
///
/// # Original
/// - Ghidra: `FUN_80683200` at `0x8068_3200` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80683200_FUN_80683200.c`
///
/// # Arguments
/// * `this` - pendulum actor; direction `+0x348`, yaw `+0x104`, step `+0xAB2`,
///   three halves `+0xAB4..+0xAB8`, node `+0x92C`, blocks `+0x3D4`/`+0x680`,
///   flag `+0xAA8`, channels `+0xABC`.
///
/// # Returns
/// Nothing (`r3` is dead at the epilogue).
///
/// # Side effects
/// Writes four halves, one node transform (two virtual slots), six geometry
/// blocks, and up to four player parameters.
///
/// # Safety
/// `this` must be a live pendulum actor with a valid `+0x92C` vtable.
///
/// # Confidence
/// high - the two prologue calls, both direction arms, the three `0xE4` blocks
/// per run, the `16099` (`0x3EE3`) angle base, the `24.0`/`-16.0`/`0.0`
/// position pair and the `4`-element channel loop are literal. The
/// `psq_l`/`psq_st` pair is the plain `f32` spill of `f31` under GQR0 and the
/// `ldexpf` guards are compiler noise. The three register copies that feed
/// `0x800DB7D0` are `fneg f3,f1`, `fmr f4,f2`, `fmr f5,f3` (`0xFC600850`,
/// `0xFC801090`, `0xFCA01890`), i.e. `(400.0, 0.0, -400.0, 0.0, -400.0)`.
pub unsafe fn fn_80683200(this: usize) {
    fn_80682f40(this);
    abi_call1!(crate::platform::rel(0x8068_30D0), this);

    let step = platform::read_u16(this + 0xAB2) as i16;
    if crate::game::layouts::DActor::at(this as usize).unk_348() == 0 {
        let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((yaw.wrapping_add(step) as u16) as i16);
        for off in [0xAB4usize, 0xAB6, 0xAB8] {
            let value = platform::read_u16(this + off) as i16;
            platform::write_u16(this + off, value.wrapping_add(step) as u16);
        }
    } else {
        let yaw = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_z((yaw.wrapping_sub(step) as u16) as i16);
        for off in [0xAB4usize, 0xAB6, 0xAB8] {
            let value = platform::read_u16(this + off) as i16;
            platform::write_u16(this + off, value.wrapping_sub(step) as u16);
        }
    }

    let radius = platform::read_f32(crate::platform::rel(0x807C_9754)); // 400.0
    let zero = platform::read_f32(crate::platform::rel(0x807C_9758)); // 0.0
    let angle = ((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16 as i32 + 0x3EE3) as u32;
    let node = this + 0x92C;
    call_f32x5_u32x2(
        0x800D_B7D0,
        radius,
        zero,
        -radius,
        zero,
        -radius,
        node as u32,
        angle,
    );
    vmethod0(node, 0x0C);
    vmethod0(node, 0x10);

    for k in 0..3usize {
        abi_call1!(0x8007_FDA0, this + 0x3D4 + k * 0xE4);
        abi_call1!(0x8007_FDA0, this + 0x680 + k * 0xE4);
    }

    if platform::read_u32(this + 0xAA8) != 0 {
        let neutral = platform::read_f32(crate::platform::rel(0x807C_9758)); // 0.0
        for i in 0..4usize {
            let value = platform::read_f32(this + 0xABC + i * 4);
            // observed: `fc1f0000` compares against the `f31` copy of 0.0.
            if value != neutral {
                let player = abi_call1!(0x8005_F900, i as u32) as usize;
                if player != 0 {
                    call_f32_u32(0x8005_7820, value, player as u32);
                }
            }
        }
    }
}
