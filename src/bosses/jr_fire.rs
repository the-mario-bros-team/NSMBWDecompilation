//! `daJrFire_c`: 2 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Starts the actor: resets the model holder, snapshots its position and
/// selects the initial state.
///
/// # Original
/// `FUN_806A74A0`, `0x806a74a0`, 164 bytes,
/// `work/ghidra/rel-d_basesNP/export/806a74a0_FUN_806a74a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor whose layout matches [`fn_806a60e0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the class virtual at `+0x164`, the transform virtual at `+0x5B0`,
/// `0x8016A0F0` on the model holder `+0x3F0`, and `0x8008C380` on the
/// interface block `+0x148`; copies the position `+0xAC..+0xB4` into the
/// previous-position words `+0x6E0..+0x6F4`; then calls `0x806A6A70`,
/// `0x806A6AA0` and sets the start flag at `+0x360`.
///
/// # Safety
/// `actor` must be a fully constructed instance with valid vtables at `+0x60`
/// and `+0x5B0`.
///
/// # Confidence
/// high - every virtual call, copy and store is explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_806a74a0(actor: usize) {
    vmethod0(actor, 0x164);
    vmethod0(actor + 0x5B0, 0x10);
    abi_call3!(0x8016_A0F0, actor + 0x3F0, 1, 1);
    abi_call1!(0x8008_C380, actor + 0x148);
    platform::write_u32(actor + 0x6EC, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x6F0, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x6F4, platform::read_u32(actor + 0xB4));
    platform::write_u32(actor + 0x6E0, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x6E4, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x6E8, platform::read_u32(actor + 0xB4));
    abi_call1!(crate::platform::rel(0x806A_6A70), actor);
    abi_call2!(crate::platform::rel(0x806A_6AA0), actor, actor + 0xAC);
    platform::write_u32(actor + 0x360, 1);
}

/// Two-state lift / oscillation driver for the `+0x360` state word.
///
/// State 1 raises the two twelve-byte `+0x6E0` lanes by the signed sampler at
/// `0x8042C1A0` scaled by `2.0`, runs `0x806A6A70`/`0x806A6AA0` per lane, and
/// then advances the state once `+0xAC + 12.5 < +0x6E0`. State 2 runs
/// `0x806A6C50` and either finishes through `0x80162510` or falls into the shared
/// message tail with the position at `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_806a75b0` at `0x806A75B0` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806a75b0_FUN_806a75b0.c`
///
/// # Arguments
/// * `this` - actor: state `+0x360`, lanes `+0x6E0`, latch `+0x6D8`,
///   countdown halfword `+0x714`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two lanes, may bump `+0x360` and copy `+0x714` to `+0x6D8`, and
/// posts message `0x5B2` unless the state-2 arm finished early.
///
/// # Safety
/// `this` must be a live actor with a valid `+0x6E0` block and line-id
/// singleton `[0x80429D60]`.
///
/// # Confidence
/// high - both arms, the loop bound `< 2`, the state writes and all nine callees
/// are explicit; note the sampler byte is zero-extended (`lbz` + `extsh`), so it
/// is `0..255`, not a signed byte as the wave-131 prose states.
pub unsafe fn fn_806a75b0(this: usize) {
    let mut finished_early = false;
    match crate::game::layouts::DActor::at(this as usize).action_state() {
        1 => {
            let two = platform::read_f32(crate::platform::rel(0x807C_A44C)); // 2.0
            let mut lane = 0usize;
            while lane < 2 {
                // observed: the export is `lbz` + `extsh`, i.e. an unsigned byte.
                let sample = platform::read_u8(0x8042_C1A0 + lane) as i32;
                let lift = sample as f32 * two;
                let address = this + 0x6E0 + lane * 12;
                platform::write_f32(address, platform::read_f32(address) + lift);
                abi_call1!(crate::platform::rel(0x806A_6A70), this);
                abi_call2!(crate::platform::rel(0x806A_6AA0), this, address);
                lane += 1;
            }
            // observed: `fadds f1 = +0xAC + 25.0 * 0.5` against `+0x6E0`.
            let threshold = crate::game::layouts::DBaseActor::at(this as usize).pos().x()
                + platform::read_f32(crate::platform::rel(0x807C_A448)) * platform::read_f32(crate::platform::rel(0x807C_A460));
            if threshold < platform::read_f32(this + 0x6E0) {
                crate::game::layouts::DActor::at(this as usize).set_action_state(crate::game::layouts::DActor::at(this as usize).action_state() + 1);
                platform::write_u32(this + 0x6D8, platform::read_u16(this + 0x714) as u32);
            }
        }
        2 => {
            abi_call1!(crate::platform::rel(0x806A_6C50), this);
            if platform::read_u32(this + 0x6D8) & 0xFFFF == 0
                || abi_call1!(crate::platform::rel(0x806A_70C0), this) != 0
            {
                abi_call1!(0x8016_2510, this);
                finished_early = true;
            }
        }
        _ => {}
    }

    if !finished_early {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + 0xAC);
        abi_call5!(
            0x8019_9390,
            platform::read_u32(0x8042_9D60),
            0x5B2,
            platform::read_u32(this),
            position.as_ptr() as usize,
            0
        );
    }
}
