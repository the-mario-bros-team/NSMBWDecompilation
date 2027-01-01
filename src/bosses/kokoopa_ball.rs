//! `daKokoopaBall_c`: 24 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806b6be0Current};
use crate::game::layouts::{DaPlBase};
use crate::game::layouts::{DActor, DBaseActor, DaKokoopaBall};
use crate::bosses::boss::actor_method;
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
/// and `+0x6D8`; calls [`set_starting_angles_806b5a80`], `0x8007F900` and the sound helper
/// `0x80197F00` with sound id `0x536`.
///
/// # Safety
/// `actor` must be live; the `+0x60` vtable must provide slots `+0x2A4` and
/// `+0x28C`.
///
/// # Confidence
/// high - every store, table read, virtual call and sound id is explicit.
pub unsafe fn da_kokoopa_ball_initialize_state_move(actor: usize) {
    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AA78))));
    DBaseActor::at(actor).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AB08))));
    DBaseActor::at(actor).set_gravity(-platform::read_f32(crate::platform::rel(0x807C_AA88)));

    let index = DActor::at(actor).facing() as usize;
    let table_char = platform::read_u8(0x8042_C1A0 + index) as i8;
    // observed: signed-byte conversion through the 2^52+2^31 constant at
    // 0x807CAB00 (see [`set_starting_angles_806b5a80`]).
    DBaseActor::at(actor).speed().set_x((table_char as f32) * platform::read_f32(crate::platform::rel(0x807C_AA74)));

    DaKokoopaBall::at(actor).set_spin_speed(actor_method0(actor, 0x2A4) as i16);
    DActor::at(actor).set_action_state(1);
    platform::in_frame(crate::platform::rel(0x806B_5A80u32), || set_starting_angles_806b5a80(actor));
    DaKokoopaBall::at(actor).set_unk_6c8(f32::from_bits(platform::read_u32(crate::platform::rel(0x807C_AA64))));
    DaKokoopaBall::at(actor).set_bounce_speed(actor_method0_f32(actor, 0x28C));

    abi_call1!(0x8007_F900, actor + DaKokoopaBall::OFFSET_BG_COLLISION);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    // 0x806B5DB0: the sound object is loaded before the conversion.
    let sound = platform::read_u32(0x8042_9D5C);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_7F00,
        sound,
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
pub unsafe fn da_kokoopa_ball_execute_state_move(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_AA64)); // 0.0
    let one = platform::read_f32(crate::platform::rel(0x807C_AA68)); // 1.0
    let back = platform::read_f32(crate::platform::rel(0x807C_AB10)); // -1.0
    let scale = platform::read_f32(crate::platform::rel(0x807C_AB14)); // 256.0

    call_f32x2_u32(
        0x8015_F470,
        one,
        platform::read_f32(crate::platform::rel(0x807C_AB0C)),
        (this + DaKokoopaBall::OFFSET_UNK_6C8) as u32,
    );
    let probe = abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);

    if probe == 0 {
        let state = DActor::at(this as usize).action_state();
        if state == 1 {
            abi_call1!(0x8006_CDE0, this);
            abi_call1!(0x8009_55F0, this);
            let current = actor_method0(this, 0x2A4) as u16 as i16;
            // observed: `extsh r3` / `lha r4,0x6D4` / `subf`: a 32-bit difference,
            // not cut back to 16 bits before the int-to-float conversion.
            let delta = current as i32 - DaKokoopaBall::at(this).spin_speed() as i32;
            let mut direction = back;
            if zero < delta as f32 {
                direction = one;
            }
            let target = actor_method0(this, 0x2A4) as i16;
            let step = (scale * direction) as i32 as i16;
            abi_call3!(
                0x8015_F340,
                this + DaKokoopaBall::OFFSET_SPIN_SPEED,
                target as i32,
                step as i32
            );
            DBaseActor::at(this as usize).angle().set_z(((DBaseActor::at(this as usize).angle().z() as u16).wrapping_add((DaKokoopaBall::at(this).spin_speed() as u16))) as i16);

            if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0
                && DBaseActor::at(this as usize).speed().y() <= zero
            {
                let mut point = crate::platform::GuestLocal::at_frame(0x18, [0u32; 3]);
                point[0] = DBaseActor::at(this as usize).pos().x().to_bits();
                point[1] = DBaseActor::at(this as usize).pos().y().to_bits();
                point[2] = DBaseActor::at(this as usize).pos().z().to_bits();
                let lift = actor_method0_f32(this, 0x288);
                point[1] = (f32::from_bits(point[1]) - lift).to_bits();
                abi_call5!(
                    0x8007_57B0,
                    point.as_mut_ptr() as u32,
                    this + DaKokoopaBall::OFFSET_BASE_Y,
                    DActor::at(this as usize).layer() as u32,
                    1,
                    0xFFFF_FFFF
                );
                abi_call2!(crate::platform::rel(0x806B_4ED0), this, 1);
                DActor::at(this as usize).set_action_state(2);
                let sound = platform::read_u32(0x8042_9D60);
                let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
                abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
                abi_call4!(0x8019_8C30, sound, 0x537, position.as_mut_ptr() as u32, 0);
                abi_call1!(crate::platform::rel(0x806B_4F90), this);
                let minimum = actor_method0_f32(this, 0x2A8);
                if DaKokoopaBall::at(this).bounce_speed() < minimum {
                    actor_method1(this, 0xD4, crate::platform::rel(0x8082_C4FC));
                }
            }
        } else if state == 2 {
            abi_call1!(0x8009_55F0, this);
            let travel = DaKokoopaBall::at(this).spin_speed();
            let mut direction = back;
            if zero < travel as f32 {
                direction = one;
            }
            let step = (scale * -direction) as i32 as i16;
            abi_call3!(0x8015_F340, this + DaKokoopaBall::OFFSET_SPIN_SPEED, 0, step as i32);
            DBaseActor::at(this as usize).angle().set_z(((DBaseActor::at(this as usize).angle().z() as u16).wrapping_add((DaKokoopaBall::at(this).spin_speed() as u16))) as i16);

            let ratio = actor_method0_f32(this, 0x284);
            let span = actor_method0_f32(this, 0x288);
            DBaseActor::at(this as usize).pos().set_y(DaKokoopaBall::at(this).base_y() + DBaseActor::at(this as usize).scale().y() * (span / ratio));
            if platform::read_f32(crate::platform::rel(0x8082_C38C)) <= DaKokoopaBall::at(this).unk_6dc() {
                DBaseActor::at(this as usize).speed().set_y(DaKokoopaBall::at(this).bounce_speed());
                DActor::at(this as usize).set_action_state(1);
                let factor = actor_method0_f32(this, 0x290);
                DaKokoopaBall::at(this)
                    .set_bounce_speed(DaKokoopaBall::at(this).bounce_speed() * factor);
            }
        }
    } else {
        let sound = platform::read_u32(0x8042_9D60);
        let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u32; 2]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
        abi_call4!(0x8019_8C30, sound, 0x538, position.as_mut_ptr() as u32, 0);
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
pub unsafe fn release_object_806b6aa0(object: usize, free: i32) -> usize {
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
pub unsafe fn find_ancestor_with_child_806b6be0(object: usize) -> usize {
    let mut current = object;
    let mut depth = 0;
    while depth < 5 {
        let child = Rec806b6be0Current::at(current).unk_30() as usize;
        if vmethod0(child, 0x0C) != 0 {
            return current;
        }
        current = Rec806b6be0Current::at(current).unk_30() as usize;
        depth += 1;
    }
    platform::in_frame(crate::platform::rel(0x806B_6BE0u32), || find_ancestor_with_child_806b6be0(current))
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
pub unsafe fn compare_name_suffix_806b6cc0(object: usize, name: usize) -> bool {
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
pub unsafe fn call_interface_slot_18_806b6d80(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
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
pub unsafe fn call_interface_slot_24_806b6db0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Resets the unnamed actor's transform records and rebuilds its layout.
///
/// Clears the nine words at `+0x5BC..+0x5DC`, converts the three values
/// returned by virtual `+0x288` into fixed-point words (`<< 12`, `* -0x1000`,
/// `<< 12`), and hands the three blocks to `0x8006D090`.
///
/// # Original
/// `FUN_806b53f0`, `0x806b53f0`, 220 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b53f0_FUN_806b53f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live object whose vtable at `+0x60` exposes slot `+0x288`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5BC`, `+0x5C0`, `+0x5C4`, `+0x5C8`, `+0x5CC`, `+0x5D0`,
/// `+0x5D4`, `+0x5D8` and `+0x5DC`; calls `0x8006D090` with three of the
/// cleared blocks and the actor's `+0x1EC` block.
///
/// # Safety
/// `actor` must be live and its vtable must provide `+0x288` returning a
/// `float`; `0x8006D090` must accept the five pointers.
///
/// # Confidence
/// high - three identical virtual calls and every store are explicit; only the
/// meaning of the returned value is `// unknown:`.
pub unsafe fn set_bc_sensor_records_806b53f0(actor: usize) {
    DaKokoopaBall::at(actor).set_unk_5bc(0);
    DaKokoopaBall::at(actor).set_unk_5c0(0);

    // observed: the first C call prints no arguments, but the same slot is
    // called with `param_1` twice below; `this` stays in `r3`.
    let first = actor_method0_f32(actor, 0x288);

    DaKokoopaBall::at(actor).set_unk_5c8(0);
    DaKokoopaBall::at(actor).set_unk_5cc(0);
    DaKokoopaBall::at(actor).set_unk_5c4((first as i32).wrapping_shl(12) as u32);

    let second = actor_method0_f32(actor, 0x288);
    DaKokoopaBall::at(actor).set_unk_5d4(0);
    DaKokoopaBall::at(actor).set_unk_5d0((second as i32).wrapping_mul(-0x1000) as u32);

    let third = actor_method0_f32(actor, 0x288);
    DaKokoopaBall::at(actor).set_unk_5dc(0);
    DaKokoopaBall::at(actor).set_unk_5d8((third as i32).wrapping_shl(12) as u32);

    abi_call5!(
        0x8006_D090,
        actor + DActor::OFFSET_BC,
        actor,
        actor + DaKokoopaBall::OFFSET_UNK_5C8,
        actor + DaKokoopaBall::OFFSET_UNK_5BC,
        actor + DaKokoopaBall::OFFSET_UNK_5D4
    );
}

/// Refreshes the sub-interface at `+0x544` while the flag at `+0x6D0` is set.
///
/// # Original
/// `FUN_806b58e0`, `0x806b58e0`, 60 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b58e0_FUN_806b58e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live object; flag `+0x6D0`, interface `+0x544`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// When `+0x6D0` is non-zero, calls virtual `+0x14` on the interface object at
/// `+0x544`.
///
/// # Safety
/// `actor` must be live and `+0x544` must hold a valid interface vtable.
///
/// # Confidence
/// high - the flag test and the single virtual call are explicit.
pub unsafe fn call_member_544_slot_14_if_flag_6d0_806b58e0(actor: usize) -> u32 {
    if DaKokoopaBall::at(actor).unk_6d0() != 0 {
        vmethod0(actor + DaKokoopaBall::OFFSET_UNK_544, 0x14);
    }
    1
}

/// Copies a nine-word palette block and the source actor's variant byte.
///
/// # Original
/// `FUN_806b59a0`, `0x806b59a0`, 212 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b59a0_FUN_806b59a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live object; palette at `+0x414..+0x432`.
/// * `source` - optional source object whose virtual `+0x6C` returns a pointer
///   to a byte; `0` keeps the default `0xFF` variant.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x432`, `+0x414..+0x42C`, `+0x430` and `+0x431`.
///
/// # Safety
/// `source`, when non-zero, must be live with the same vtable shape.
///
/// # Confidence
/// high - every constant word is explicit; the palette meaning is `// unknown:`.
pub unsafe fn copy_constants_and_source_byte_806b59a0(actor: usize, source: usize) {
    let mut variant = 0xFFu8;
    if source != 0 {
        let function = actor_method(source, 0x6C);
        let byte_ptr = abi_call1!(function, source) as usize;
        variant = platform::read_u8(byte_ptr);
    }

    DaKokoopaBall::at(actor).set_unk_432(1);
    DaKokoopaBall::at(actor).set_unk_414(platform::read_u32(crate::platform::rel(0x807C_AAE0)));
    DaKokoopaBall::at(actor).set_unk_418(platform::read_u32(crate::platform::rel(0x807C_AAE4)));
    DaKokoopaBall::at(actor).set_unk_41c(platform::read_u32(crate::platform::rel(0x807C_AAE8)));
    DaKokoopaBall::at(actor).set_unk_420(platform::read_u32(crate::platform::rel(0x807C_AAEC)));
    DaKokoopaBall::at(actor).set_unk_424(platform::read_u32(crate::platform::rel(0x807C_AAF0)));
    DaKokoopaBall::at(actor).set_unk_428(platform::read_u32(crate::platform::rel(0x807C_AAF4)));
    DaKokoopaBall::at(actor).set_unk_42c(platform::read_u32(crate::platform::rel(0x807C_AAF8)));
    DaKokoopaBall::at(actor).set_unk_430((platform::read_u32(crate::platform::rel(0x807C_AAFC)) >> 24) as u8);
    DaKokoopaBall::at(actor).set_unk_431(variant);
}

/// Sets the actor's starting angles from the local player's variant table.
///
/// The byte at `+0x348` indexes two `main.dol` tables at `0x8042C1A0` (signed
/// bytes) and `0x8042C1A4` (signed halfwords). With no player the angles are
/// rebuilt from those tables; with a player the source angle at `+0x102` is
/// kept and shifted by the table delta.
///
/// # Original
/// `FUN_806b5a80`, `0x806b5a80`, 308 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b5a80_FUN_806b5a80.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live object; variant byte `+0x348`, angles `+0x100..+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Optionally writes `+0x348`; always writes `+0x100` (zero), `+0x102` and
/// `+0x104` (zero).
///
/// # Safety
/// `actor` must be live. The `main.dol` tables must be readable.
///
/// # Confidence
/// high - the table indexing and both arithmetic paths are explicit.
/// `// unknown:` the physical meaning of the table entries.
pub unsafe fn set_starting_angles_806b5a80(actor: usize) {
    let player = abi_call1!(0x8016_2590, actor) as usize;
    let scale = platform::read_f32(crate::platform::rel(0x807C_AA9C));

    // observed: `(double)CONCAT44(0x43300000, x ^ 0x80000000)` minus the
    // double at `0x807CAB00` (0x43300000_80000000 = 2^52 + 2^31) is the
    // compiler's signed-integer-to-double conversion. The expressions below are
    // therefore plain signed table values.
    if player == 0 {
        let index = DActor::at(actor).facing() as usize;
        let angle = platform::read_u16(0x8042_C1A4 + index * 2) as i16;
        let table_char = platform::read_u8(0x8042_C1A0 + index) as i8;

        DBaseActor::at(actor).angle().set_x(0);
        let y = (angle as f32) + (table_char as f32) * scale;
        DBaseActor::at(actor).angle().set_y(((y as i32 as i16) as u16) as i16);
    } else {
        let index = DActor::at(player).facing() as usize;
        let table_char = platform::read_u8(0x8042_C1A0 + index) as i8;
        let previous = (DBaseActor::at(player).angle().y() as u16) as i16;

        DActor::at(actor).set_facing(index as u8);
        DBaseActor::at(actor).angle().set_x((DBaseActor::at(player).angle().x() as u16) as i16);

        let y = (previous as f32) + (table_char as f32) * scale;
        DBaseActor::at(actor).angle().set_y(((y as i32 as i16) as u16) as i16);
    }

    DBaseActor::at(actor).angle().set_z(0);
}

// ---------------------------------------------------------------------------
// Wave 118: vtable constant getters (0x806B4D70..0x806B4F40)
// ---------------------------------------------------------------------------

/// Returns the shared main.dol object at `0x80377A04`.
///
/// One of five identical twelve-byte vtable slots (`0x806B4D70`, `0x806B4D80`,
/// `0x806B4D90` and `0x806B4DA0`); every one returns the same address, which is
/// why they are kept as separate bodies rather than folded into one.
///
/// # Original
/// - Ghidra: `FUN_806b4d70` at `0x806B4D70` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4d70_FUN_806b4d70.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the body is a single literal return.
pub unsafe fn return_data_80377a04_806b4d70() -> u32 {
    0x8037_7A04
}

/// Returns the shared main.dol object at `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_806b4d80` at `0x806B4D80` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4d80_FUN_806b4d80.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the body is a single literal return.
pub unsafe fn return_data_80377a04_806b4d80() -> u32 {
    0x8037_7A04
}

/// Returns the shared main.dol object at `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_806b4d90` at `0x806B4D90` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4d90_FUN_806b4d90.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the body is a single literal return.
pub unsafe fn return_data_80377a04_806b4d90() -> u32 {
    0x8037_7A04
}

/// Returns the shared main.dol object at `0x80377A04`.
///
/// # Original
/// - Ghidra: `FUN_806b4da0` at `0x806B4DA0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4da0_FUN_806b4da0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the body is a single literal return.
pub unsafe fn return_data_80377a04_806b4da0() -> u32 {
    0x8037_7A04
}

/// Returns the constant `2`.
///
/// Sits in the same vtable group as the four `0x80377A04` getters and is
/// probably this class's "mode"/"kind" slot.
///
/// # Original
/// - Ghidra: `FUN_806b4f40` at `0x806B4F40` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4f40_FUN_806b4f40.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No memory is touched.
///
/// # Confidence
/// high - the body is a single literal return; only the slot's meaning is
/// inferred.
pub unsafe fn return_2_806b4f40() -> u32 {
    2
}

/// Initialises the stomp actor's scale, timing and six-record jump table.
///
/// A fixed sequence of virtual calls on the `+0x60` owner drives a lazy `.bss`
/// block of six 40-byte records (`0x8082C340`) through `0x802BE800`, then binds
/// the `0x6DC` timer, the `+0x6D6` state halfword and the `0x8082C43C` message.
///
/// # Original
/// - Ghidra: `FUN_806b5180` at `0x806B5180` (620 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b5180_FUN_806b5180.c`
///
/// # Arguments
/// * `this` - actor: scale `+0x6C4`/`+0x6C8`, timer block `+0x6CC`, anim
///   `+0x31C`/`+0x318`, message binding `+0x6DC`.
///
/// # Returns
/// `1` (`li r3,1` before the epilogue).
///
/// # Side effects
/// Runs the `+0x300`, `+0x2A4`, `+0x284`, `+0x288` (twice), `+0x304`, `+0x28C`,
/// `+0xD4` and `+0x2F8` virtuals, seeds the 24-float static block, and calls
/// `0x806B53F0`, `0x802BE800` (six times), `0x800E81A0` and `0x806B5A80`.
///
/// # Safety
/// `this` must be a live actor whose `+0x60` owner holds a valid vtable.
///
/// # Confidence
/// high - every virtual slot, constant and the `+0x28`-stride loop is literal;
/// the `unaff_GQR0` noise is the `f31` spill pair.
pub unsafe fn init_kokoopa_ball_806b5180(this: usize) -> u32 {
    #[cfg(feature = "guest-memory")]
    let r4 = platform::call_registers(actor_method(this, 0x300), &[this as u32], &[])
        .expect("ball setup failed")
        .r4;
    #[cfg(not(feature = "guest-memory"))]
    abi_call1!(actor_method(this, 0x300), this);

    DaKokoopaBall::at(this).set_unk_6c8(platform::read_f32(crate::platform::rel(0x807C_AA68))); // 1.0
    DaKokoopaBall::at(this).set_base_y(platform::read_f32(crate::platform::rel(0x807C_AA64))); // 0.0
    DaKokoopaBall::at(this).set_unk_6cc(0);
    DaKokoopaBall::at(this).set_unk_6d0(0);

    #[cfg(feature = "guest-memory")]
    let shape_result = platform::call_registers(
        actor_method(this, 0x2A4),
        &[this as u32, r4],
        &[DaKokoopaBall::at(this).unk_6c8() as f64],
    )
    .expect("ball shape query failed");
    #[cfg(feature = "guest-memory")]
    let shape = shape_result.r3;
    #[cfg(not(feature = "guest-memory"))]
    let shape = abi_call1!(actor_method(this, 0x2A4), this);
    DaKokoopaBall::at(this).set_spin_speed(shape as i16);

    // observed: these float slots all get `this` in r3 (`mr r3,r25`).
    // The three size calls only replace r3 and r12 between bctrls.
    #[cfg(feature = "guest-memory")]
    let mut measure = {
        let mut previous = shape_result;
        move |slot| {
            previous = platform::call_registers(
                actor_method(this, slot),
                &[this as u32, previous.r4],
                &[previous.f1],
            )
            .expect("ball size query failed");
            previous.f1 as f32
        }
    };
    #[cfg(not(feature = "guest-memory"))]
    let measure = |slot| actor_method0_f32(this, slot);
    let size = measure(0x284);
    DBaseActor::at(this).scale().set_x(size);
    DBaseActor::at(this).scale().set_y(size);
    DBaseActor::at(this).scale().set_z(size);

    let two = platform::read_f32(crate::platform::rel(0x807C_AAB0)); // 2.0
    let first = two * measure(0x288);
    let second = two * measure(0x288);
    DActor::at(this)
        .visible_offset()
        .set_x(platform::read_f32(crate::platform::rel(0x807C_AA64)));
    DActor::at(this)
        .visible_offset()
        .set_y(platform::read_f32(crate::platform::rel(0x807C_AA64)));
    DActor::at(this).visible_size().set_x(second);
    DActor::at(this).visible_size().set_y(first);

    platform::call1(crate::platform::rel(0x806B_53F0usize), this as u32);

    abi_call1!(actor_method(this, 0x304), this);

    DBaseActor::at(this)
        .pos()
        .set_z(platform::read_f32(crate::platform::rel(0x807C_AA64)));

    // unknown: 0x8082C320 is a six-element static block of 40-byte records with
    // a shared word counter at 0x8082C32C; the record element type is not
    // visible in this REL.
    if platform::read_u32(crate::platform::rel(0x8082_C32C)) == 0 {
        const BLOCK: usize = 0x8082_C340;
        let zero = platform::read_f32(crate::platform::rel(0x807C_AA64));
        let one = platform::read_f32(crate::platform::rel(0x807C_AA68));
        let one2 = platform::read_f32(crate::platform::rel(0x807C_AAC4)); // 1.2
        let eighth = platform::read_f32(crate::platform::rel(0x807C_AAC8)); // 0.8
        let c95 = platform::read_f32(crate::platform::rel(0x807C_AACC)); // 0.95
        let c115 = platform::read_f32(crate::platform::rel(0x807C_AAD0)); // 1.15
        let c11 = platform::read_f32(crate::platform::rel(0x807C_AAD4)); // 1.1
        let c09 = platform::read_f32(crate::platform::rel(0x807C_AAD8)); // 0.9
        let c105 = platform::read_f32(crate::platform::rel(0x807C_AADC)); // 1.05
        let c2 = platform::read_f32(crate::platform::rel(0x807C_AAB0)); // 2.0
        let c5 = platform::read_f32(crate::platform::rel(0x807C_AAB4)); // 5.0
        let c8 = platform::read_f32(crate::platform::rel(0x807C_AAB8)); // 8.0
        let c11b = platform::read_f32(crate::platform::rel(0x807C_AABC)); // 11.0
        let c14 = platform::read_f32(crate::platform::rel(0x807C_AAC0)); // 14.0
        platform::write_f32(crate::platform::rel(BLOCK) + 0x24, zero);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x4C, c2);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x74, c5);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x9C, c8);
        platform::write_f32(crate::platform::rel(BLOCK) + 0xC4, c11b);
        platform::write_f32(crate::platform::rel(BLOCK) + 0xEC, c14);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x0C, one);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x10, one);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x14, one);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x34, one2);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x38, eighth);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x3C, one);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x5C, c95);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x60, c115);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x64, one);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x84, c11);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x88, c09);
        platform::write_f32(crate::platform::rel(BLOCK) + 0x8C, one);
        platform::write_f32(crate::platform::rel(BLOCK) + 0xAC, c95);
        platform::write_f32(crate::platform::rel(BLOCK) + 0xB0, c105);
        platform::write_f32(crate::platform::rel(BLOCK) + 0xB4, one);
        platform::write_f32(crate::platform::rel(BLOCK) + 0xD4, one);
        platform::write_f32(crate::platform::rel(BLOCK) + 0xD8, one);
        platform::write_f32(crate::platform::rel(BLOCK) + 0xDC, one);

        let mut record = crate::platform::rel(BLOCK);
        let mut k = 0;
        while k < 6 {
            abi_call2!(0x802B_E800, crate::platform::rel(0x8082_C320u32), record);
            k += 1;
            record += 0x28;
            platform::write_u32(
                crate::platform::rel(0x8082_C32C),
                platform::read_u32(crate::platform::rel(0x8082_C32C)) + 1,
            );
        }
    }

    call_f32x2_u32(
        0x800E_81A0,
        platform::read_f32(crate::platform::rel(0x807C_AA64)), // 0.0
        platform::read_f32(crate::platform::rel(0x807C_AAC0)), // 14.0
        (this + DaKokoopaBall::OFFSET_UNK_6DC) as u32,
    );
    platform::call1(crate::platform::rel(0x806B_5A80usize), this as u32);
    DaKokoopaBall::at(this).set_unk_6d6(1);

    let rate = actor_method0_f32(this, 0x28C);
    DaKokoopaBall::at(this).set_bounce_speed(rate);
    DaKokoopaBall::at(this).set_unk_6f4(0);

    abi_call2!(
        actor_method(this, 0xD4),
        this,
        crate::platform::rel(0x8082_C43Cu32)
    );
    abi_call1!(actor_method(this, 0x2F8), this);
    1
}

/// Emits the `"Wm_en_landsmoke_s"` effect at the actor's lifted position.
///
/// Builds `(x, +0x6C4, z)`, calls vtable slot `+0x2AC` three times on `this`
/// for the three parameter floats, and spawns the named effect with the store
/// order `(third, second, first)`.
///
/// # Original
/// - Ghidra: `FUN_806b4f90` at `0x806B4F90` (208 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4f90_FUN_806b4f90.c`
///
/// # Arguments
/// * `this` - actor: vtable `+0x60`, height `+0x6C4`, position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual calls and one five-argument spawn (`0x8016C890`).
///
/// # Safety
/// `this` must be a live actor whose vtable slot `+0x2AC` returns `f32`.
///
/// # Confidence
/// medium - all 52 words decode and the height override plus the spawn are
/// literal; the contract of vtable slot `0x2AC` and the meaning of the three
/// parameter floats are not in this artifact.
pub unsafe fn emit_landsmoke_s_806b4f90(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(this).pos().x(),
        // observed: `y` is replaced by the height at `+0x6C4`.
        DaKokoopaBall::at(this).base_y(),
        DBaseActor::at(this).pos().z(),
    ]);

    // unknown: vtable slot 0x2AC is a scalar getter on `this`, called three
    // times; each site re-loads the vtable and the slot word.
    let getter = actor_method(this, 0x2AC);
    let first = call_f32_1(getter, this as u32);
    let getter = actor_method(this, 0x2AC);
    let second = call_f32_1(getter, this as u32);
    let getter = actor_method(this, 0x2AC);
    let third = call_f32_1(getter, this as u32);

    // observed: `[0] = third`, `[1] = second`, `[2] = first`.
    let params = crate::platform::GuestLocal::new( [third, second, first]);
    // unknown: 0x8016C890(name, 0, &pos, 0, &params) spawns the named effect.
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_5824u32),
        0,
        position.as_ptr(),
        0,
        params.as_ptr()
    );
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806b4db0` at `0x806B4DB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4db0_FUN_806b4db0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806b4db0() -> u32 {
    0x8037_7A04
}

/// Returns `0`.
///
/// # Original
/// - Ghidra: `FUN_806b4ec0` at `0x806B4EC0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4ec0_FUN_806b4ec0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0`, always.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body performs no memory access.
///
/// # Confidence
/// high - `li r3,0` and `blr`.
pub unsafe fn return_0_806b4ec0() -> u32 {
    0
}

/// Throws this actor along the direction away from a state-1 `other` actor.
///
/// # Original
/// - Ghidra: `FUN_806b4ba0` at `0x806B4BA0` (456 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4ba0_FUN_806b4ba0.c`
///
/// The closest already-translated sibling is [`bounce_player_away_806c3790`], which shares the
/// `0x806B4ED0`/`0x80170980`/virtual `+0x2A0`/`+0x294`/`+0x2B8`/`0x806B4F40`/
/// `+0x3FC` skeleton. This body differs in three ways: it has no `+0x898`
/// ground-band step, it clamps the vertical component against the virtual
/// `+0x298`/`+0x29C` limit picked by `other + 0x1090 == 3`, and it builds a
/// second, unread position pair on the stack (see the notes).
///
/// # Arguments
/// * `this` - the reacting actor; vtable `+0x60`, motion word `+0x6C4`,
///   position `+0xAC`.
/// * `other` - the reference actor; state byte `+0x38C` (body runs only for
///   `1`), position `+0xAC`, mode word `+0x1090`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x806B4ED0(this, 0)` and the `0x80170980` vector normaliser, reads
/// virtual `+0x2A0`/`+0x294`/`+0x298`/`+0x29C` of `this`, dispatches virtual
/// `+0x2B8` of `this`, and finally calls `other`'s virtual `+0x3FC` with the
/// derived `(vertical, horizontal)` pair, `other`, `1`, `2` and `0`.
///
/// # Safety
/// Both actors must be live and their `+0x60` vtables valid; `other` must be a
/// readable actor object.
///
/// # Confidence
/// medium - every offset and both constants were re-read from the words
/// (`0x807CAA64` = `0.0`, used for the `max(dy, 0)` fold and the `z` slot;
/// `0x807CAA68` = `1.0`, consumed only by the dead store block). The A-form
/// operands `0xEC2100B2` (`fmuls f1,f1,f2`) and `0xEC00082A`
/// (`fadds f0,f0,f1`), the `fcmpo`/`bc 4,0` max fold and the `fc000840`;
/// `bc 4,1` min fold were all decoded by hand. The reaction's meaning is
/// `// inferred:` from the shared skeleton with [`bounce_player_away_806c3790`].
pub unsafe fn bounce_player_away_806b4ba0(this: usize, other: usize) {
    if DActor::at(other).kind() != 1 {
        return;
    }

    abi_call2!(crate::platform::rel(0x806B_4ED0), this, 0);

    let dx = DBaseActor::at(other).pos().x() - DBaseActor::at(this).pos().x();
    let dy = DBaseActor::at(other).pos().y() - DBaseActor::at(this).pos().y();
    let zero = platform::read_f32(crate::platform::rel(0x807C_AA64)); // 0.0
    let mut vector = crate::platform::GuestLocal::new( [dx, if dy > zero { dy } else { zero }, zero]);
    abi_call1!(0x8017_0980, vector.as_mut_ptr() as u32);

    let base = DaKokoopaBall::at(this).base_y();
    let gain = actor_method0_f32(this, 0x2A0);
    vector[1] += gain * (DBaseActor::at(other).pos().y() - base);

    let scale = actor_method0_f32(this, 0x294);
    vector[0] *= scale;
    vector[1] *= scale;
    vector[2] *= scale;

    let limit = if DaPlBase::at(other).powerup() == 3 {
        actor_method0_f32(this, 0x29C)
    } else {
        actor_method0_f32(this, 0x298)
    };
    if vector[1] > limit {
        vector[1] = limit;
    }

    actor_method0(this, 0x2B8);
    let kinematic = return_2_806b4f40();
    let slot = actor_method(other, 0x3FC);
    call_f32x2_u32x4(slot, vector[1], vector[0], other as u32, 1, kinematic, 0);
}

/// Notifies the side of a state-1 `other` actor and re-aims this actor.
///
/// # Original
/// - Ghidra: `FUN_806b4b20` at `0x806B4B20` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4b20_FUN_806b4b20.c`
///
/// This is the twin of [`handle_contact_with_kind1_806c3710`]: same `+0x38C == 1` gate, same
/// `0x806B_4ED0(this, 1)`, same `fcmpu`/`mfcr`/`rlwinm`/`cntlzw` sign fold, and
/// the same `delta = this.x - other.x` subtraction (the raw `fsubs f1,f2,f1`
/// loads `f2` from `r30` = `this`, which is the reverse of the C text).
///
/// # Arguments
/// * `this` - reacting actor; x at `+0xAC`, target state at `+0x6EC`.
/// * `other` - reference actor; the body runs only for state byte `+0x38C == 1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`reset_value_and_store_word_806b4ed0`]`(this, 1)` and then [`bounce_player_away_806b4ba0`]`(this, other)`.
///
/// # Safety
/// Both actors must be live; `reset_value_and_store_word_806b4ed0` touches `+0x6DC..+0x6EE`.
///
/// # Confidence
/// high - every instruction of the 124-byte extent decodes literally. The
/// compare block (`0xFC010040`, `0x7C000026`, `0x540017FE`, `0x7C000034`,
/// `0x5405DE3E`) isolates the CR0 **GT** bit, so Ghidra's spelling
/// `cntlzw(0.0 < delta) >> 5` is `1` exactly when `delta <= 0.0`. The result
/// (r5) is computed for `bounce_player_away_806b4ba0`, which never reads r5 (its whole body
/// uses only r3, r4, r12, r0 and the float registers), so it is not forwarded.
pub unsafe fn handle_player_contact_806b4b20(this: usize, other: usize) {
    if DActor::at(other).kind() == 1 {
        crate::platform::in_frame(crate::platform::rel(0x806B_4ED0u32), || reset_value_and_store_word_806b4ed0(this, 1));
        let delta = DBaseActor::at(this).pos().x() - DBaseActor::at(other).pos().x();
        // observed: `cntlzw(0.0 < delta) >> 5`, i.e. 1 unless the delta is positive.
        // `bounce_player_away_806b4ba0` has no third parameter and never reads r5.
        let _flag = (delta <= 0.0) as u32;
        crate::platform::in_frame(crate::platform::rel(0x806B_4BA0u32), || bounce_player_away_806b4ba0(this, other));
    }
}

/// Clears the actor's aim vector and stores a 16-bit state word.
///
/// # Original
/// - Ghidra: `FUN_806b4ed0` at `0x806B4ED0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4ed0_FUN_806b4ed0.c`
///
/// # Arguments
/// * `this` - actor carrying the enable byte `+0x6EC`, the vector `+0x6DC` and
///   the halfword `+0x6D6`.
/// * `value` - halfword written to `+0x6D6` (`sth r31,0x6d6(r30)`; the C's
///   `undefined2`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `*(u8*)(this + 0x6EC) != 0`: stores `0.0` at `+0x6DC` (`stfsu`, which
/// also advances `r3` to that same address), calls `0x800E_81C0` with
/// `f1 = 1.0`, `r3 = this + 0x6DC`, `r4 = 0`, then stores `value` at `+0x6D6`.
///
/// # Safety
/// `this + 0x6D6..this + 0x6EE` must be writable and `0x800E_81C0` must accept
/// the destination pointer.
///
/// # Confidence
/// high - the guard, both offsets and both constants were re-read from the raw
/// words (`0x807C_AA64` = `0.0f` loaded by `lfs`, not the double the C prints;
/// `0x807C_AA68` = `1.0f`). `// unknown:` the element contract of `0x800E_81C0`
/// (the same helper the translated [`da_koopa_ship_for_airship_demo_initialize_state_demo_wait`] calls with a count), here
/// invoked with `r4 = 0`.
pub unsafe fn reset_value_and_store_word_806b4ed0(this: usize, value: u16) {
    if DaKokoopaBall::at(this).unk_6ec() != 0 {
        DaKokoopaBall::at(this).set_unk_6dc(0.0);
        call_f32_u32x2(0x800E_81C0, 1.0, (this + DaKokoopaBall::OFFSET_UNK_6DC) as u32, 0);
        DaKokoopaBall::at(this).set_unk_6d6(value);
    }
}

/// Rides the player's `+0xE8..+0xF0` velocity into the actor's carry slot.
///
/// For a player in mode `+0x38C == 1` this arms `0x806B4ED0(this, 1)`, reads
/// the player's speed vector, asks this actor's virtual `+0x298`/`+0x29C`
/// (selected by `player[+0x1090] == 3`) for a height, then calls the player's
/// `+0x3FC` method with `(height, player[+0xE8], player, 1, kinematic, 0)`.
/// Finally it runs this actor's `+0x2B8` method and, when `0x806B4EC0` reports
/// a state, its `+0xD4` method with the tag `0x8082C4FC`.
///
/// # Original
/// - Ghidra: `FUN_806b4a10` at `0x806b4a10` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b4a10_FUN_806b4a10.c`
///
/// # Arguments
/// * `this` - carrier actor; `+0x60` vtable.
/// * `player` - ridden player; `+0x38C` mode, `+0x1090` state, `+0xE8..+0xF0`
///   speed, `+0x60` vtable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x806B4ED0`, up to five virtual calls, one `0x806B4F40` and one
/// `0x806B4EC0`.
///
/// # Safety
/// Both actors must be live with valid `+0x60` vtables.
///
/// # Confidence
/// high - the mode guard, the `0x29C`/`0x298` switch on `== 3`, the
/// `(f1, f2, r3, r4, r5, r6)` argument order of the `+0x3FC` call (re-read from
/// `0x806B4AB4..0x806B4AC0`) and the constant callees (`0x806B4F40` returns 2,
/// `0x806B4EC0` returns 0) are literal. The three stack floats are the player
/// speed vector; only `+0xE8` survives as the second float.
pub unsafe fn bounce_player_806b4a10(this: usize, player: usize) {
    if DActor::at(player).kind() != 1 {
        return;
    }

    abi_call2!(crate::platform::rel(0x806B_4ED0), this, 1);

    let x = DBaseActor::at(player).speed().x();
    let height = if DActor::at(player).unk_1090() == 3 {
        actor_method0_f32(this, 0x29C)
    } else {
        actor_method0_f32(this, 0x298)
    };
    let kinematic = abi_call1!(crate::platform::rel(0x806B_4F40), this);

    let method = actor_method(player, 0x3FC);
    call_f32x2_u32x4(method, height, x, player as u32, 1, kinematic, 0);

    actor_method0(this, 0x2B8);
    if abi_call1!(crate::platform::rel(0x806B_4EC0), this) != 0 {
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_C4FC));
    }
}
