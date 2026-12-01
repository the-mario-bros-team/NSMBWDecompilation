//! `daManta_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Drives the `manjirou` lift through its start and drop states.
///
/// State `1` integrates the stored velocity at `+0x6F4..+0x6FC` into the
/// position, steps the actor physics and counts `+0x728` down; when it reaches
/// zero the state becomes `2` and the button word `+0x744` is cleared. State `2`
/// keeps stepping the physics and posts event `0x8082E8F0` on the frame the lift
/// crosses height `0`.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1340` at `0x806F1340` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1340_FUN_806f1340.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; state `+0x360`, position `+0xE8`,
///   velocity `+0x6F4`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Accumulates the position, calls the physics steps `0x8006CD40`/`0x8006CDE0`,
/// zeroes 12 bytes at `+0x100` and may post the drop event.
///
/// # Safety
/// `actor` must be live and the interface at `+0x394` must have a vtable.
///
/// # Confidence
/// high - the two cases, the velocity adds, the timer and the closing compare
/// are literal; `0x807CC088` is `0.0f` in the image.
pub unsafe fn fn_806f1340(actor: usize) {
    abi_call3!(0x8015_F4F0, actor + 0x100, 0, 10);
    match platform::read_i32(actor + 0x360) {
        1 => {
            platform::write_f32(
                actor + 0xE8,
                platform::read_f32(actor + 0xE8) + platform::read_f32(actor + 0x6F4),
            );
            platform::write_f32(
                actor + 0xEC,
                platform::read_f32(actor + 0xEC) + platform::read_f32(actor + 0x6F8),
            );
            platform::write_f32(
                actor + 0xF0,
                platform::read_f32(actor + 0xF0) + platform::read_f32(actor + 0x6FC),
            );
            abi_call1!(0x8006_CD40, actor);
            let timer = platform::read_i32(actor + 0x728) - 1;
            platform::write_i32(actor + 0x728, timer);
            if timer < 1 {
                platform::write_u16(actor + 0x744, 0);
                platform::write_u32(actor + 0x360, 2);
            }
        }
        2 => {
            let before = platform::read_f32(actor + 0xEC) as f64;
            abi_call1!(0x8006_CDE0, actor);
            abi_call1!(0x8006_CD40, actor);
            // observed: 0x807CC088 is 0.0f - this is a height zero-crossing test.
            let floor = platform::read_f32(crate::platform::rel(0x807C_C088)) as f64;
            if floor < before && (platform::read_f32(actor + 0xEC) as f64) <= floor {
                vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E8F0));
            }
        }
        _ => {}
    }
}

/// Runs the `manjirou` lift's exit countdown.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1480` at `0x806F1480` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1480_FUN_806f1480.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; timer `+0x72C`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CD90`, `0x8006CD40`, zeroes 12 bytes at `+0x100`, decrements
/// `+0x72C` and posts event `0x8082E930` when it reaches zero.
///
/// # Safety
/// `actor` must be live and the interface at `+0x394` must have a vtable.
///
/// # Confidence
/// medium - all three calls and the timer are literal; Ghidra prints
/// `0x8006CD90` without arguments, but the instruction stream leaves the object
/// pointer in `r3`, so `actor` is passed through.
pub unsafe fn fn_806f1480(actor: usize) {
    abi_call1!(0x8006_CD90, actor);
    abi_call1!(0x8006_CD40, actor);
    abi_call3!(0x8015_F4F0, actor + 0x100, 0, 0xC);
    let timer = platform::read_i32(actor + 0x72C) - 1;
    platform::write_i32(actor + 0x72C, timer);
    if timer < 1 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_E930));
    }
}

/// Runs the `manjirou` lift's post-drop settle state.
///
/// # Original
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Ghidra: `FUN_806f1560` at `0x806F1560` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1560_FUN_806f1560.c`
///
/// # Arguments
/// - `actor`: live `manjirou` object; variant byte `+0x348`, blink counter
///   `+0x964`, contact bytes `+0x952`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Steps the physics, zeroes 12 bytes at `+0x100`, counts `+0x964` down and,
/// once it is zero, fills the eight contact bytes at `+0x952` with `0xD0` (or
/// `0x30` for the other variant).
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the calls, the counter and the two fill values are literal; Ghidra
/// prints the fill byte as `2000`/`0xFFFFF830`, but the `addi` constants are
/// `+2000`/`-2000` and `memset` uses their low byte.
pub unsafe fn fn_806f1560(actor: usize) {
    abi_call1!(0x8006_CD90, actor);
    abi_call1!(0x8006_CDE0, actor);
    abi_call1!(0x8006_CD40, actor);
    abi_call3!(0x8015_F4F0, actor + 0x100, 0x1500, 0xC);
    let blink = platform::read_u8(actor + 0x964);
    if blink != 0 {
        platform::write_u8(actor + 0x964, blink - 1);
    }
    if platform::read_u8(actor + 0x964) == 0 {
        // observed: 0x8015F4F0 is memset; only the low byte of the value counts.
        let fill = if platform::read_u8(actor + 0x348) != 0 {
            0xFFFF_F830u32
        } else {
            2000u32
        };
        abi_call3!(0x8015_F4F0, actor + 0x952, fill, 8);
    }
}

/// Resets the tilt-controller actor for a fresh launch.
///
/// # Original
/// - Ghidra: `FUN_806f1210` at `0x806F_1210` (276 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f1210_FUN_806f1210.c`
///
/// # Arguments
/// * `this` - live tilt actor; variant byte `+0x348`, selection word `+0x73C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes `+0xE8`/`+0xEC`/`+0xF0`/`+0x11C`, sets the frame budget `+0x728`
/// to `0x10`, stores the two per-frame rates `+0x6F4`/`+0x6F8` (the selected
/// `0.6`/`-0.6` and `0.88`/`0.95` entries each divided by `16.0`), clears
/// `+0x744`, stores `-0.002` at `+0x114`, the render flag `0xED00` at `+0x100`,
/// calls [`fn_806f1110`] and finally writes `1` at `+0x360`.
///
/// # Safety
/// `this` must be live; `+0x348` must be `0`/`1` and `+0x73C` must be `0`/`1`
/// (the original indexes the six-float stack table unchecked).
///
/// # Confidence
/// high - the two `lfsx` table reads, the `fdivs` by `16.0` (the
/// `0x43300000`/`0x80000010` pair minus `0x807C_C0C0`), the six float stores
/// and the final `+0x360 = 1` are literal. The stack table is
/// `[0.6, -0.6, 0.88, 0.95, 1.02, 1.02]` (the export's `local_38[4]` plus the
/// two `local_28`/`local_24` slots).
pub unsafe fn fn_806f1210(this: usize) {
    const TABLE: [f32; 6] = [0.6, -0.6, 0.88, 0.95, 1.02, 1.02];

    let selection = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let variant = crate::game::layouts::DaManta::at(this as usize).unk_73c() as usize;
    let zero = platform::read_f32(crate::platform::rel(0x807C_C088));

    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(zero);
    crate::game::layouts::DaManta::at(this as usize).set_unk_728(0x10);
    crate::game::layouts::DaManta::at(this as usize).set_unk_6f4(*TABLE.get_unchecked(selection) / 16.0);
    crate::game::layouts::DaManta::at(this as usize).set_unk_6fc(zero);
    crate::game::layouts::DaManta::at(this as usize).set_unk_6f8(*TABLE.get_unchecked(2 + variant) / 16.0);
    crate::game::layouts::DaManta::at(this as usize).set_unk_744(0);
    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(-0.002);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((0xED00 as u16) as i16);

    fn_806f1110(this);

    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}
