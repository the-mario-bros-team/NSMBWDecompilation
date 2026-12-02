//! `daKokoopaBall_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Initialises the unnamed actor's palette, scale, variant and state.
///
/// # Original
/// `FUN_806b5ce0`, `0x806b5ce0`, 264 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b5ce0_FUN_806b5ce0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live object; vtable at `+0x60`, variant byte `+0x348`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF8`, `+0x114`, `+0x360`, `+0x6C8`, `+0x6D4`
/// and `+0x6D8`; calls [`fn_806b5a80`], `0x8007F900` and the sound helper
/// `0x80197F00` with sound id `0x536`.
///
/// # Safety
/// `actor` must be live; the `+0x60` vtable must provide slots `+0x2A4` and
/// `+0x28C`.
///
/// # Confidence
/// high - every store, table read, virtual call and sound id is explicit.
pub unsafe fn fn_806b5ce0(actor: usize) {
    platform::write_u32(actor + 0xEC, platform::read_u32(crate::platform::rel(0x807C_AA78)));
    platform::write_u32(actor + 0xF8, platform::read_u32(crate::platform::rel(0x807C_AB08)));
    platform::write_f32(actor + 0x114, -platform::read_f32(crate::platform::rel(0x807C_AA88)));

    let index = platform::read_u8(actor + 0x348) as usize;
    let table_char = platform::read_u8(0x8042_C1A0 + index) as i8;
    // observed: signed-byte conversion through the 2^52+2^31 constant at
    // 0x807CAB00 (see [`fn_806b5a80`]).
    platform::write_f32(
        actor + 0xE8,
        (table_char as f32) * platform::read_f32(crate::platform::rel(0x807C_AA74)),
    );

    platform::write_u16(actor + 0x6D4, actor_method0(actor, 0x2A4) as u16);
    platform::write_u32(actor + 0x360, 1);
    platform::in_frame(crate::platform::rel(0x806B_5A80u32), || fn_806b5a80(actor));
    platform::write_u32(actor + 0x6C8, platform::read_u32(crate::platform::rel(0x807C_AA64)));
    platform::write_f32(actor + 0x6D8, actor_method0_f32(actor, 0x28C));

    abi_call1!(0x8007_F900, actor + 0x5E0);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
    abi_call4!(
        0x8019_7F00,
        platform::read_u32(0x8042_9D5C),
        0x536,
        sample.as_mut_ptr() as u32,
        0
    );
}

/// Two-state stomp/landing actor.
///
/// # Original
/// - Ghidra: `FUN_806B5E00` at `0x806B5E00` (892 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b5e00_FUN_806b5e00.c`
///
/// # Arguments
/// * `this` - stomping actor: state at `+0x360`, angle at `+0x104`, angle step
///   at `+0x6D4`, impact height at `+0x6D8`, threshold at `+0x6DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x6D4` through `0x8015F340`, adds it to the angle, writes the
/// ground point through `0x800757B0`, switches between states 1 and 2, emits
/// sound `0x537`/`0x538` and the `0x8082C4FC` cell.
///
/// # Safety
/// `this` must be a live actor with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - all five virtual slots and the two `0x8015F340` calls are literal; the
/// `unaff_GQR0` noise at the head and tail is the prologue/epilogue spill pair
/// described in `docs/REL_ELF_MAPPING.md` and is omitted.
pub unsafe fn fn_806b5e00(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_AA64)); // 0.0
    let one = platform::read_f32(crate::platform::rel(0x807C_AA68)); // 1.0
    let back = platform::read_f32(crate::platform::rel(0x807C_AB10)); // -1.0
    let scale = platform::read_f32(crate::platform::rel(0x807C_AB14)); // 256.0

    call_f32x2_u32(
        0x8015_F470,
        one,
        platform::read_f32(crate::platform::rel(0x807C_AB0C)),
        (this + 0x6C8) as u32,
    );
    let probe = abi_call2!(0x8006_FA40, this + 0x1EC, 0);

    if probe == 0 {
        let state = crate::game::layouts::DActor::at(this as usize).action_state();
        if state == 1 {
            abi_call1!(0x8006_CDE0, this);
            abi_call1!(0x8009_55F0, this);
            let current = actor_method0(this, 0x2A4) as u16 as i16;
            // observed: `extsh r3` / `lha r4,0x6D4` / `subf`: a 32-bit difference,
            // not cut back to 16 bits before the int-to-float conversion.
            let delta = current as i32 - platform::read_u16(this + 0x6D4) as i16 as i32;
            let mut direction = back;
            if zero < delta as f32 {
                direction = one;
            }
            let step = (scale * direction) as i32 as i16;
            abi_call3!(
                0x8015_F340,
                this + 0x6D4,
                current as i32,
                step as i32
            );
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z(((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16).wrapping_add(platform::read_u16(this + 0x6D4))) as i16);

            if abi_call1!(0x8007_2BC0, this + 0x1EC) != 0
                && crate::game::layouts::DBaseActor::at(this as usize).speed().y() <= zero
            {
                let lift = actor_method0_f32(this, 0x288);
                let mut point = crate::platform::GuestLocal::new( [0u32; 3]);
                point[0] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
                point[1] = (crate::game::layouts::DBaseActor::at(this as usize).pos().y() - lift).to_bits();
                point[2] = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();
                abi_call5!(
                    0x8007_57B0,
                    point.as_mut_ptr() as u32,
                    this + 0x6C4,
                    crate::game::layouts::DActor::at(this as usize).layer() as u32,
                    1,
                    0xFFFF_FFFF
                );
                abi_call2!(crate::platform::rel(0x806B_4ED0), this, 1);
                crate::game::layouts::DActor::at(this as usize).set_action_state(2);
                let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
                abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
                abi_call4!(
                    0x8019_8C30,
                    platform::read_u32(0x8042_9D60),
                    0x537,
                    position.as_mut_ptr() as u32,
                    0
                );
                abi_call1!(crate::platform::rel(0x806B_4F90), this);
                if platform::read_f32(this + 0x6D8) < actor_method0_f32(this, 0x2A8) {
                    actor_method1(this, 0xD4, crate::platform::rel(0x8082_C4FC));
                }
            }
        } else if state == 2 {
            abi_call1!(0x8009_55F0, this);
            let travel = platform::read_u16(this + 0x6D4) as i16;
            let mut direction = back;
            if zero < travel as f32 {
                direction = one;
            }
            let step = (scale * -direction) as i32 as i16;
            abi_call3!(0x8015_F340, this + 0x6D4, 0, step as i32);
            crate::game::layouts::DBaseActor::at(this as usize).angle().set_z(((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16).wrapping_add(platform::read_u16(this + 0x6D4))) as i16);

            let ratio = actor_method0_f32(this, 0x284);
            let span = actor_method0_f32(this, 0x288);
            crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(platform::read_f32(this + 0x6C4) + crate::game::layouts::DBaseActor::at(this as usize).scale().y() * (span / ratio));
            if platform::read_f32(crate::platform::rel(0x8082_C38C)) <= platform::read_f32(this + 0x6DC) {
                crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(platform::read_f32(this + 0x6D8));
                crate::game::layouts::DActor::at(this as usize).set_action_state(1);
                platform::write_f32(
                    this + 0x6D8,
                    platform::read_f32(this + 0x6D8) * actor_method0_f32(this, 0x290),
                );
            }
        }
    } else {
        let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D5C),
            0x538,
            position.as_mut_ptr() as u32,
            0
        );
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_C4FC));
    }
}


/// Releases an object built by the unnamed palette family.
///
/// # Original
/// `FUN_806b6aa0`, `0x806b6aa0`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b6aa0_FUN_806b6aa0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - object to tear down, or zero.
/// * `free` - when greater than zero, release `object` through `0x802B9280`.
///
/// # Returns
/// The same pointer.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and optionally frees `object`.
///
/// # Safety
/// `object` must be zero or a live instance of the matching class.
///
/// # Confidence
/// high - both calls and the branch are explicit.
pub unsafe fn fn_806b6aa0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Walks up to five `+0x30` links looking for the first object whose vtable
/// slot `+0x0C` returns zero, then recurses one level further.
///
/// # Original
/// `FUN_806b6be0`, `0x806b6be0`, 224 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b6be0_FUN_806b6be0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - head of the `+0x30` chain.
///
/// # Returns
/// The object at which the walk stopped (or the recursive result).
///
/// # Side effects
/// Calls virtual `+0x0C` on each visited child; recursion depth follows the
/// chain, so the C's five inline steps become a bounded loop plus one recursive
/// call.
///
/// # Safety
/// Every visited `object` must be live and each `+0x30` child must expose the
/// same vtable shape.
///
/// # Confidence
/// high - the five unrolled steps and the recursion target are explicit.
pub unsafe fn fn_806b6be0(object: usize) -> usize {
    let mut current = object;
    let mut depth = 0;
    while depth < 5 {
        let child = platform::read_u32(current + 0x30) as usize;
        if vmethod0(child, 0x0C) != 0 {
            return current;
        }
        current = child;
        depth += 1;
    }
    platform::in_frame(crate::platform::rel(0x806B_6BE0u32), || fn_806b6be0(platform::read_u32(current + 0x30) as usize))
}

/// Compares the part of two names after the first `:` separator.
///
/// # Original
/// `FUN_806b6cc0`, `0x806b6cc0`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b6cc0_FUN_806b6cc0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - object whose virtual `+0x20` returns a name string.
/// * `name` - second name string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// Reads the two strings through `0x802E1C40` (find `':'`) and
/// `0x802E1AB4` (compare).
///
/// # Safety
/// Both strings must be NUL-terminated; the `+0x20` virtual must return a
/// readable string.
///
/// # Confidence
/// high - the separator constant and both helper calls are explicit; the
/// helper identities are `// inferred:` from their use.
pub unsafe fn fn_806b6cc0(object: usize, name: usize) -> bool {
    let separator = abi_call2!(0x802E_1C40, name, 0x3A);
    let tail = if separator != 0 {
        (separator as usize) + 1
    } else {
        name
    };

    let object_name = vmethod0(object, 0x20);
    let object_separator = abi_call2!(0x802E_1C40, object_name, 0x3A);
    // observed: the C does not null-check this second lookup; it always adds
    // one to the returned address.
    let object_tail = (object_separator as usize) + 1;

    abi_call2!(0x802E_1AB4, object_tail, tail) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806b6d80` at `0x806B6D80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b6d80_FUN_806b6d80.c`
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
/// - Ghidra: `FUN_806b6d80` at `0x806B6D80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b6d80_FUN_806b6d80.c`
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
pub unsafe fn fn_806b6d80(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806b6db0` at `0x806B6DB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b6db0_FUN_806b6db0.c`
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
/// - Ghidra: `FUN_806b6db0` at `0x806B6DB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b6db0_FUN_806b6db0.c`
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
pub unsafe fn fn_806b6db0(interface: usize, object: u32) -> u32 {
    interface_call(interface, object, 0x24)
}
