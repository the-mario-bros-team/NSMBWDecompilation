//! `daBlockTaru_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Advances the mover, snaps the position after a teleport and reports the
/// mover state as slot `6`.
///
/// # Original
/// - Ghidra: `FUN_806551D0` at `0x806551D0` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806551d0_FUN_806551d0.c`
///
/// # Arguments
/// * `actor` - platform actor; `+0xEC` vertical speed, `+0xAC` x, `+0xB8` the
///   snap target.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8006CDE0`, `0x8006CD40`, `0x80072BC0`, `0x8006FA40` and
/// `0x800651C0` with the two-word record from `0x80429D08`/`0x80429D0C`.
///
/// # Safety
/// `actor` must be live and the mover at `+0x1EC` constructed.
///
/// # Confidence
/// medium - the guards and stores are literal; `0x800651C0`'s `6` and the
/// two-word record role are `// inferred:`.
pub unsafe fn fn_806551d0(actor: usize) {
    // observed: the export drops the `this` argument of 0x8006CDE0.
    platform::call1(0x8006_CDE0, actor as u32);
    abi_call1!(0x8006_CD40, actor);

    if abi_call1!(0x8007_2BC0, actor + 0x1EC) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8850))));
    }
    if abi_call2!(0x8006_FA40, actor + 0x1EC, 0) != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(f32::from_bits(crate::game::layouts::DBaseActor::at(actor as usize).prev_pos().x().to_bits()));
    }

    let mut axes = crate::platform::GuestLocal::new( [
        platform::read_u32(0x8042_9D08),
        platform::read_u32(0x8042_9D0C),
    ]);
    abi_call3!(0x8006_51C0, actor as u32, 6, axes.as_mut_ptr() as u32);
}

/// Re-enters the platform actor: clears the direction bit, reloads the
/// `fence` animation and resets the mover range through `0x8007FBF0`.
///
/// # Original
/// - Ghidra: `FUN_80655270` at `0x80655270` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655270_FUN_80655270.c`
///
/// # Arguments
/// * `actor` - platform actor; player slot at `+0x38D`, flags at `+0x120`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_80653c50`], `0x8008C3E0` and `0x8007FBF0`, writes `+0x284`,
/// `+0x100`, `+0x102` and clears bit 1 of `+0x120`.
///
/// # Safety
/// `actor` must be live with the `+0x148` animation block constructed.
///
/// # Confidence
/// medium - every store and call is literal; the role of the four range floats
/// and of `+0x284` is `// inferred:` from the neighbouring bodies.
pub unsafe fn fn_80655270(actor: usize) {
    // observed: the export drops the actor argument of 0x80653C50.
    fn_80653c50(actor);
    platform::write_u8(actor + 0x284, platform::read_u8(actor + 0x38D));
    platform::write_u16(actor + 0x100, 0xC000);
    platform::write_u16(actor + 0x102, 0);
    abi_call3!(0x8008_C3E0, actor + 0x148, actor as u32, crate::platform::rel(0x807E_5B80u32));

    // unknown: 0x8007FBF0 installs a symmetric mover range (four floats plus
    // the mover and a zero).
    call_f32x4_u32x2(
        0x8007_FBF0,
        -platform::read_f32(crate::platform::rel(0x8082_8768)),
        platform::read_f32(crate::platform::rel(0x8082_8764)),
        platform::read_f32(crate::platform::rel(0x8082_8768)),
        platform::read_f32(crate::platform::rel(0x807C_8850)),
        (actor + 0x5A0) as u32,
        0,
    );

    platform::write_u32(actor + 0x120, platform::read_u32(actor + 0x120) & !2);
}

/// Detaches the rider from this platform and re-arms its own state flags.
///
/// # Original
/// - Ghidra: `FUN_80655300` at `0x80655300` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655300_FUN_80655300.c`
///
/// # Arguments
/// * `actor` - platform actor; player slot byte at `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8005F900` and `0x8012E510`, clears bits 0-1 of `+0x12C`, sets bit 1
/// of `+0x120` and resets the orientation block through [`fn_80653c20`].
///
/// # Safety
/// `actor` must be live and the player manager initialised.
///
/// # Confidence
/// high - the masks, the calls and their arguments are literal.
pub unsafe fn fn_80655300(actor: usize) {
    let player = abi_call1!(
        0x8005_F900,
        platform::read_u8(actor + 0x38D) as i8 as i32 as u32
    );
    abi_call2!(0x8012_E510, player, actor as u32);
    platform::write_u32(actor + 0x12C, platform::read_u32(actor + 0x12C) & 0xFFFF_FFFC);
    platform::write_u32(actor + 0x120, platform::read_u32(actor + 0x120) | 2);
    fn_80653c20(actor);
}

/// Steers the rider's landing probe: picks the launch direction from the
/// rider's x, arms the `+0xE8`/`+0xEC`/`+0xF0` velocity triple and dispatches
/// the `+0x394` state descriptor.
///
/// # Original
/// - Ghidra: `FUN_80655360` at `0x80655360` (576 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655360_FUN_80655360.c`
///
/// # Arguments
/// * `actor` - platform actor; direction byte `+0x348`, tilt table index
///   `+0x130`, one-shot flag `+0x6A1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the heading halfword `+0x69E`, calls `0x80056CF0` (query `0x46`),
/// `0x8006EF40`, `0x8006FA40`, [`fn_80654a50`], `0x80129910` and dispatches
/// `0x80828800` or `0x80828840` through the `+0x394` interface.
///
/// # Safety
/// `actor` must be live, its mover at `+0x1EC` constructed and the player
/// returned by `0x8005F900` valid.
///
/// # Confidence
/// medium - every branch, id and store is literal; the role of query `0x46`
/// and the meaning of the direction bit are `// inferred:`.
pub unsafe fn fn_80655360(actor: usize) {
    let player = abi_call1!(
        0x8005_F900,
        platform::read_u8(actor + 0x38D) as i8 as i32 as u32
    ) as usize;

    let heading = platform::call1(0x8012_9910, player as u32) as u16;
    platform::write_u16(
        actor + 0x69E,
        heading
            .wrapping_add(platform::read_u16(player + 0x102))
            .wrapping_add(0x4000),
    );

    if (platform::read_u32(actor + 0x12C) & 1) != 0 {
        // observed: the tilt table at 0x807C8810 is indexed by `+0x130`.
        let index = platform::read_u8(actor + 0x130) as usize;
        platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x130));
        let base = platform::read_f32(crate::platform::rel(0x807C_8810) + index * 4);
        let extra = platform::read_f32(crate::platform::rel(0x807C_88AC)) * platform::read_f32(player + 0xE8);
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_88A0)));
        platform::write_u32(actor + 0xF0, platform::read_u32(crate::platform::rel(0x807C_8850)));
        platform::write_f32(actor + 0xE8, base + extra);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8800));
        return;
    }

    if abi_call2!(0x8005_6CF0, player as u32, 0x46) != 0 {
        return;
    }

    let x = platform::read_f32(player + 0xC4);
    let y = platform::read_f32(player + 0xC8);
    let z = platform::read_u32(player + 0xCC);

    // observed: the dispatch below only runs when the rider is above the zero
    // constant *and* the mover reports a live block.
    let blocked = platform::read_f32(crate::platform::rel(0x807C_8850)) < y
        && abi_call2!(0x8006_EF40, actor + 0x1EC, 0) != 0;
    if blocked {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8840));
        return;
    }

    let direction = (platform::read_f32(crate::platform::rel(0x807C_8850)) <= x) as u32;
    let mut position = crate::platform::GuestLocal::new( [x, y, f32::from_bits(z)]);
    let mover = abi_call2!(
        0x8006_FA40,
        actor + 0x1EC,
        position.as_mut_ptr() as u32
    );

    if mover != 0 {
        let value = platform::read_u32(crate::platform::rel(0x807C_8818) + ((direction ^ 1) as usize) * 4);
        platform::write_u8(actor + 0x348, (direction ^ 1) as u8);
        platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(0x807C_88B0)));
        platform::write_u32(actor + 0xE8, value);
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_88B4)));
        platform::write_u32(actor + 0xF0, platform::read_u32(crate::platform::rel(0x807C_8850)));
        platform::write_u8(actor + 0x6A1, 1);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8800));
        return;
    }

    let mut status = crate::platform::GuestLocal::<u32>::new( 0u32);
    if crate::platform::in_frame(crate::platform::rel(0x8065_4A50u32), || fn_80654a50(actor, direction, (status.as_mut_ptr() as *mut u32) as usize)) != 0 && *status != 0 {
        let value = platform::read_u32(crate::platform::rel(0x807C_8818) + ((direction ^ 1) as usize) * 4);
        platform::write_u8(actor + 0x348, (direction ^ 1) as u8);
        platform::write_u32(actor + 0x114, platform::read_u32(crate::platform::rel(0x807C_88B0)));
        platform::write_u32(actor + 0xE8, value);
        platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_88B4)));
        platform::write_u32(actor + 0xF0, platform::read_u32(crate::platform::rel(0x807C_8850)));
        platform::write_u8(actor + 0x6A1, 1);
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8800));
    }
}

/// Restores the platform for one player: rebuilds the `+0x3F0` model, the
/// `+0x430` animation, the heading triple and the per-slot occupancy byte.
///
/// # Original
/// - Ghidra: `FUN_806555A0` at `0x806555A0` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806555a0_FUN_806555a0.c`
///
/// # Arguments
/// * `actor` - platform actor; player slot byte at `+0x38D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8023A0B0`, `0x801651F0`, `0x80169F80`, `0x801680E0`,
/// `0x8008C3E0` and `0x8007F950`; writes `+0x100`, `+0x102`, `+0x284`,
/// `+0x684`, `+0x690`, `+0x69C`, `+0x69E`, `+0x6A2`, `+0x6A3` and one
/// `+0x6A4 + slot` byte.
///
/// # Safety
/// `actor` must be live with the `+0x3EC` archive and `+0x5A0` mover.
///
/// # Confidence
/// medium - every call and store is literal; the `0x9C0000` mask and the
/// `0x1E` occupancy seed are `// inferred:` from the wave-68 siblings.
pub unsafe fn fn_806555a0(actor: usize) {
    // observed: 0x8023A0B0 returns the animation handle for the name pointer.
    let animation = abi_call2!(0x8023_A0B0, actor + 0x3EC, crate::platform::rel(0x807E_5BECu32));
    // `stw r3,0x8(r1)` / `addi r5,r1,8`: the handle goes by address.
    let handle = crate::platform::GuestLocal::at_frame(8, [animation]);
    abi_call4!(0x8016_51F0, actor + 0x430, actor + 0x3F0, handle.as_ptr() as usize, 0);
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_8850)),
        (actor + 0x3F0) as u32,
        (actor + 0x430) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_8878)),
        (actor + 0x430) as u32,
    );

    platform::write_u16(actor + 0x100, 0xC000);
    platform::write_u16(actor + 0x102, 0);
    platform::write_u16(actor + 0x69E, 0);
    abi_call3!(0x8008_C3E0, actor + 0x148, actor as u32, crate::platform::rel(0x807E_5BA4u32));
    abi_call1!(0x8007_F950, actor + 0x5A0);

    // observed: `(uint)(int)cVar1 < 4` is an unsigned compare of the
    // sign-extended slot byte, so negative slots take the `0xFF` branch.
    let slot = platform::read_u8(actor + 0x38D) as i8;
    if (slot as i32 as u32) < 4 {
        platform::write_u8(actor + 0x284, slot as u8);
        platform::write_u32(actor + 0x684, platform::read_u32(actor + 0x684) | 0x9C_0000);
        platform::write_u32(actor + 0x690, platform::read_u32(actor + 0x690) | 0x9C_0000);
        platform::write_u8(actor + 0x6A4 + slot as i32 as u32 as usize, 0x1E);
    } else {
        platform::write_u8(actor + 0x284, 0xFF);
    }

    platform::write_u16(actor + 0x69C, 0);
    platform::write_u8(actor + 0x6A2, 0);
    platform::write_u8(actor + 0x6A3, 0);
}

/// Per-frame callback of the platform actor: advances the rider effect, seeds
/// the `+0x69C` frame counter and dispatches the fall state.
///
/// # Original
/// - Ghidra: `FUN_806556B0` at `0x806556B0` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806556b0_FUN_806556b0.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   two `_restgpr_27` epilogue calls (`0x802DCDC0`, one for the `+0x6A1`
///   early exit and one for the shared tail). The prologue `bl` returns no
///   value; `mr r31,r3` right after it is the actor, so `r3` is the incoming
///   argument rather than an accessor result.
///
/// # Arguments
/// - `actor`: the platform actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the `+0x3F0` virtual `+0x1C`, `0x8006CDE0`, `0x8006CD40`,
/// [`fn_80654b90`], `0x8006EF40`, `0x8006FA40`, `0x80072BC0`,
/// `0x8006A4B0`, `0x80199390` (`0x2CE`) and `0x80198C30` (`0x2D0`).
///
/// # Safety
/// The current actor, its mover at `+0x1EC` and the effect managers must be
/// live.
///
/// # Confidence
/// medium - every guard, id and store is literal; the `0x2CE`/`0x2D0` effect
/// ids and the frame formula are `// inferred:`.
pub unsafe fn fn_806556b0(actor: usize) {
    vmethod0(actor + 0x3F0, 0x1C);
    // observed: the export drops the `this` argument of 0x8006CDE0.
    platform::call1(0x8006_CDE0, actor as u32);
    abi_call1!(0x8006_CD40, actor);
    crate::platform::in_frame(crate::platform::rel(0x8065_4B90u32), || fn_80654b90(actor));
    abi_call2!(0x8006_EF40, actor + 0x1EC, 0);

    let moved = abi_call2!(0x8006_FA40, actor + 0x1EC, 0);
    let alive = abi_call1!(0x8007_2BC0, actor + 0x1EC);

    if alive == 0 {
        platform::write_u8(actor + 0x6A2, 0);
    } else if platform::read_u8(actor + 0x6A1) != 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8840));
        return;
    } else {
        crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_8850))));
        let identity = platform::read_u32(actor);
        let frames = (crate::game::layouts::DBaseActor::at(actor as usize).speed().x()
            * (platform::read_f32(crate::platform::rel(0x807C_88B8))
                / (platform::read_f32(crate::platform::rel(0x807C_88BC)) * platform::read_f32(crate::platform::rel(0x8082_8750)))))
            as i32;
        platform::write_u16(actor + 0x69C, frames as u16);

        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(0x8006_A4B0, record.as_mut_ptr() as u32, actor + 0xAC);
        abi_call5!(
            0x8019_9390,
            platform::read_u32(0x8042_9D60),
            0x2CE,
            identity,
            record.as_mut_ptr() as u32,
            0
        );

        if platform::read_u8(actor + 0x6A2) == 0 {
            let mut other = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, other.as_mut_ptr() as u32, actor + 0xAC);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2D0,
                other.as_mut_ptr() as u32,
                0
            );
        }
        platform::write_u8(actor + 0x6A2, 1);
    }

    let frames = platform::read_u16(actor + 0x69C);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(frames)) as i16);

    // observed: `(int)(-u | u) < 0` is the sign test of the mover result.
    if moved != 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_8840));
    }
}


// ---------------------------------------------------------------------------
// Wave 120: 0x8065 bucket, `0x80655DA0..0x8065C210`
// ---------------------------------------------------------------------------

/// Releases one heap object through the two-step base destructor.
///
/// # Original
/// - Ghidra: `FUN_80655da0` at `0x80655DA0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655da0_FUN_80655da0.c`
///
/// # Arguments
/// * `object` - object to destroy; may be null.
/// * `free` - positive when the storage must also be released.
///
/// # Returns
/// `object` unchanged, the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` whenever `object` is non-null (the C's comma
/// operator runs it before the `free` test) and `0x802B9280(object)` when
/// `free > 0`.
///
/// # Safety
/// `object` must be null or a live object built by the matching constructor.
///
/// # Confidence
/// high - the comma expression, both guards and both call arguments are literal.
pub unsafe fn fn_80655da0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80655ec0` at `0x80655EC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655ec0_FUN_80655ec0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80655ec0` at `0x80655EC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655ec0_FUN_80655ec0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80655ec0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80655ef0` at `0x80655EF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655ef0_FUN_80655ef0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80655ef0` at `0x80655EF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80655ef0_FUN_80655ef0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_80655ef0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
