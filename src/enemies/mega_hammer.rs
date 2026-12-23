//! `daMegaHammer_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Releases the actor once its watched handle stops reporting the expected
/// sub-object.
///
/// Resolves the handle at `+0x410` with `0x80162D00`, then asks the target's
/// `+0x394` interface for its `+0x28` view and probes that view for the binding
/// `0x80358004`. On a zero result the actor either idles (no `+0x414` word) or
/// fires event `0x8082EA70` and the follow-up virtual `+0x1C`; on any other
/// result, and whenever the handle or the target check fails, the actor is
/// retired with `0x80162510`.
///
/// # Original
/// - Ghidra: `FUN_806F4B10` at `0x806F4B10` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f4b10_FUN_806f4b10.c`
///
/// # Arguments
/// * `actor` - owning actor; handle `+0x410`, idle word `+0x414`, interface
///   `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May dispatch two interface transitions and calls `0x80162510(actor)`.
///
/// # Safety
/// `actor` must be live and `+0x410` must be `0` or a valid actor handle.
///
/// # Confidence
/// medium - the null/state guards and the virtual chain are literal; the roles
/// of `0x80162D00` (handle resolve) and `0x80162510` (retire) are `// inferred:`
/// from the rest of this file, and the C's `-1 < (int)(-u | u)` test is written
/// as `value == 0`.
pub unsafe fn da_mega_hammer_execute_state_wait(actor: usize) {
    let handle = platform::read_u32(actor + 0x410);
    if handle != 0 {
        let target = abi_call1!(0x8016_2D00, handle) as usize;
        if target != 0 && platform::read_u8(target + 0x390) == 0 {
            let view = vmethod0(target + 0x394, 0x28) as usize;
            // observed: `-1 < (int)(-uVar3 | uVar3)` is the compiler's zero test.
            let bound = vmethod1(view, 0x14, 0x8035_8004);
            if bound == 0 {
                if platform::read_u32(actor + 0x414) == 0 {
                    return;
                }
                vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_EA70));
                vmethod0(actor + 0x394, 0x1C);
                return;
            }
        }
        abi_call1!(0x8016_2510, actor);
    }
}

/// Seeds the actor's speed/scale table entry and rebuilds its matrix.
///
/// Reads the variant byte at `+0x348`, selects one of the two sign-paired
/// speed values from `0x807CC1A0` (`1.5`/`-1.5`), writes the five float
/// constants, rebuilds the `+0x7C` matrix from the `+0xAC` position and the
/// `+0x100` angles, arms the `+0x41C` countdown with `4` and resets the
/// `+0x148` collision block.
///
/// # Original
/// - Ghidra: `FUN_806f4be0` at `0x806F4BE0` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f4be0_FUN_806f4be0.c`
///
/// # Arguments
/// * `this` - actor: variant byte `+0x348`, speeds `+0xE8..+0xF8`, matrix
///   `+0x7C`, position `+0xAC`, angles `+0x100`, collision `+0x148`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five float stores, the `4` countdown, `0x8016F130`, `0x8016F050` and the
/// collision reset `0x8008C330`.
///
/// # Safety
/// `this` must be live and the `+0x7C`/`+0x148` blocks initialised.
///
/// # Confidence
/// high - the `lbz`/`rlwinm` table index, the `lfsx` load from `0x807CC1A0` and
/// the four `lfs` constants (`0.0` at `0x807CC160`, `3.5`, `-6.0`, `-0.125`)
/// are all read from the raw words.
pub unsafe fn da_mega_hammer_initialize_state_move(this: usize) {
    let variant = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(platform::read_f32(crate::platform::rel(0x807C_C1A0) + variant * 4));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_C1A8)));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(platform::read_f32(crate::platform::rel(0x807C_C160)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(platform::read_f32(crate::platform::rel(0x807C_C1AC)));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(platform::read_f32(crate::platform::rel(0x807C_C1B0)));

    // observed: `0x8016F130` applies the `+0xAC` translation to the `+0x7C`
    // matrix, `0x8016F050` rebuilds it from the `+0x100` source angles.
    abi_call2!(0x8016_F130, this + 0x7C, this + 0xAC);
    abi_call2!(0x8016_F050, this + 0x7C, this + 0x100);
    crate::game::layouts::DEn::at(this as usize).set_death_fall_limit(f32::from_bits(4));
    abi_call1!(0x8008_C330, this + 0x148);
}

/// Steps the actor's `+0x100` angle, ticks the `+0x41C` countdown and posts cue
/// `0x1ED`.
///
/// The signed angle at `+0x100` advances by the 16-bit table entry at
/// `0x807CC1B4 + variant * 2` (`2048`, `-2048`, `0`, `493`, ...). The physics
/// pair `0x8006CDE0`/`0x8006CD40` then runs; while the `+0x41C` countdown is
/// positive it decrements and, at zero, sets bit `0x200` of `+0x17C`. Finally
/// the actor's first word is forwarded as the fifth argument of the 5-argument
/// sound helper `0x80198660` with cue `0x1ED` and the `+0xAC` position.
///
/// # Original
/// - Ghidra: `FUN_806f4c80` at `0x806F4C80` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806f4c80_FUN_806f4c80.c`
///
/// # Arguments
/// * `this` - actor: variant byte `+0x348`, angle `+0x100`, flags `+0x17C`,
///   countdown `+0x41C`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the angle and possibly the `0x200` flag bit; posts cue `0x1ED`.
///
/// # Safety
/// `this` must be live and `[0x80429D5C]` must be an initialised sound object.
///
/// # Confidence
/// high - the `lhax`/`add`/`sth` angle update, the `addic.` countdown, the
/// `0x200` mask, the `493` cue and the five call arguments are literal.
pub unsafe fn da_mega_hammer_execute_state_move(this: usize) {
    let step = platform::read_u16(crate::platform::rel(0x807C_C1B4) + crate::game::layouts::DActor::at(this as usize).facing() as usize * 2)
        as i16;
    let angle = ((crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16) as i16).wrapping_add(step);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_x((angle as u16) as i16);

    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8006_CD40, this);

    if platform::read_i32(this + 0x41C) > 0 {
        let remaining = platform::read_i32(this + 0x41C) - 1;
        platform::write_i32(this + 0x41C, remaining);
        if remaining == 0 {
            crate::game::layouts::DActor::at(this as usize).cc().set_unk_34(crate::game::layouts::DActor::at(this as usize).cc().unk_34() | 0x200);
        }
    }

    let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
    abi_call5!(
        0x8019_8660,
        platform::read_u32(0x8042_9D5C),
        0x1ED,
        platform::read_u32(this),
        position.as_mut_ptr() as u32,
        0
    );
}


/// Standard registered-state destructor (second copy).
///
/// Byte-for-byte the same store/teardown shape as [`da_manta_mgr2_create_806f2cd0`]; the class is
/// the `0x768`-byte screen whose constructor is [`construct_castle_ludwig_screen_806f52b0`].
///
/// # Original
/// - Ghidra: `FUN_806F50A0` at `0x806F50A0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f50a0_FUN_806f50a0.c`
///
/// # Arguments
/// * `this` - state object, or `0`.
/// * `free` - when positive, the storage is released as well.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object of the owning class.
///
/// # Confidence
/// high - the guards and both callees are literal.
pub unsafe fn fn_806f50a0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Dispatches the interface embedded at `interface + 0x18` for `object`.
///
/// # Original
/// - Ghidra: `FUN_806F51C0` at `0x806F51C0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f51c0_FUN_806f51c0.c`
///
/// # Arguments
/// * `interface` - object carrying the `{self_adjust, index, table}` descriptor
///   at `+0x18`.
/// * `object` - receiver forwarded to the dispatched method in `r3`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a live descriptor and the receiver's vtable
/// chain must be valid.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802DCBFC` is the
/// whole body.
pub unsafe fn fn_806f51c0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Second copy of the `+0x24` interface forwarder.
///
/// # Original
/// - Ghidra: `FUN_806F51F0` at `0x806F51F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f51f0_FUN_806f51f0.c`
///
/// # Arguments
/// * `interface` - object carrying the `{self_adjust, index, table}` descriptor
///   at `+0x24`.
/// * `object` - receiver forwarded to the dispatched method in `r3`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a live descriptor and the receiver's vtable
/// chain must be valid.
///
/// # Confidence
/// high - `addi r12,r5,0x24` is the only difference from [`fn_806f51c0`], whose
/// `+0x18` setup is likewise literal; both bodies end in `bl 0x802DCBFC`.

/// Second copy of the `+0x24` interface forwarder.
///
/// # Original
/// - Ghidra: `FUN_806F51F0` at `0x806F51F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806f51f0_FUN_806f51f0.c`
///
/// # Arguments
/// * `interface` - object carrying the `{self_adjust, index, table}` descriptor
///   at `+0x24`.
/// * `object` - receiver forwarded to the dispatched method in `r3`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a live descriptor and the receiver's vtable
/// chain must be valid.
///
/// # Confidence
/// high - `addi r12,r5,0x24` is the only difference from [`fn_806f51c0`], whose
/// `+0x18` setup is likewise literal; both bodies end in `bl 0x802DCBFC`.
pub unsafe fn fn_806f51f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Loads `g3d/bros_mega.brres` and binds the `mega_hammer` pane.
///
/// # Original
/// `FUN_806F46A0`, `0x806F46A0`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f46a0_FUN_806f46a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object built by [`da_manhole_c_class_init`]; resource `+0x400`, model
///   `+0x404`, accessor `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, resolves `mega_hammer`, binds it with priority `0x20` and
/// finalises it with `0x80064BD0`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and every store are explicit.
pub unsafe fn fn_806f46a0(actor: usize) {
    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_12A8u32),
        crate::platform::rel(0x8080_1294u32)
    );
    platform::write_u32(actor + 0x400, resource);

    let model = abi_call2!(0x8023_9E30, actor + 0x400, crate::platform::rel(0x8080_12B4u32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x404,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BD0, actor + 0x404);
}

/// Copies a 12-word transform onto the `bros_mega` model.
///
/// # Original
/// `FUN_806F48A0`, `0x806F48A0`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806f48a0_FUN_806f48a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object whose model lives at `+0x404`.
/// * `source` - pointer to 12 words copied to `+0x7C..+0xA8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the transform block and applies it with `0x8016A170` plus the
/// position/visibility setters.
///
/// # Safety
/// `source` must point to at least 48 readable bytes and `actor` must be live.
///
/// # Confidence
/// high - the copy and the three calls are explicit.
pub unsafe fn fn_806f48a0(actor: usize, source: usize) {
    let mut index = 0usize;
    while index < 12 {
        platform::write_u32(
            actor + 0x7C + index * 4,
            platform::read_u32(source + index * 4),
        );
        index += 1;
    }
    abi_call2!(0x8016_A170, actor + 0x404, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x404, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x404, 0);
}
