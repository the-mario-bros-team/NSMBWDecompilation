//! `daLiftDokan_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};


/// Advances the `lift_dokan` offset and rotation.
///
/// # Original
/// `FUN_806C8AD0`, `0x806C8AD0`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c8ad0_FUN_806c8ad0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; animation `+0x408`, offset `+0x564`, speed `+0x464`,
///   angle `+0x102`, spin rate `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances the animation with `0x800D7820`, applies [`fn_806c87e0`], and adds
/// `+0x468 * 0x807CB180` (as a truncated integer) to the 16-bit angle.
///
/// # Safety
/// `actor` must be live and the animation at `+0x408` constructed.
///
/// # Confidence
/// high - the truncation and the angle add are explicit.
pub unsafe fn fn_806c8ad0(actor: usize) {
    abi_call1!(0x800D_7820, actor + 0x408);
    fn_806c87e0(actor);
    let step = (platform::read_f32(actor + 0x468) * platform::read_f32(crate::platform::rel(0x807C_B180))) as i32 as i16;
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((crate::game::layouts::DBaseActor::at(actor as usize).angle().y() as u16).wrapping_add(step as u16)) as i16);
}


/// Allocates `0x568` bytes and constructs the actor whose vtable is
/// `0x807F93C8`.
///
/// # Original
/// `FUN_806C8380`, `0x806C8380`, 244 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c8380_FUN_806c8380.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The allocated object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80066FC0`, `0x80069020`, `0x802DC9A0`,
/// `0x8015FC90` and `0x8007F7A0`; writes the class and interface vtables.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation, guard and every store are explicit; the class identity
/// is `// unknown:`.
pub unsafe fn fn_806c8380() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by this family.
    let object = abi_call1!(0x8016_28C0, 0x568) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_93C8));
        abi_call1!(0x8006_9020, object + 0x3D0);
        platform::write_u32(object + 0x3EC, 0);
        // unknown: 0x802DC9A0 builds a callback table (stride 0xC, 2 entries).
        abi_call5!(
            0x802D_C9A0,
            object + 0x3F0,
            0x8016_A2F0,
            0x8016_A340,
            0xC,
            2
        );
        platform::write_u32(object + 0x408, crate::platform::rel(0x807F_94D8));
        platform::write_u32(object + 0x40C, crate::platform::rel(0x807D_1018));
        platform::write_u32(object + 0x410, crate::platform::rel(0x807F_9508));
        platform::write_u32(object + 0x414, crate::platform::rel(0x807F_9520));
        platform::write_u32(object + 0x418, (object + 0x408) as u32);
        platform::write_u32(object + 0x41C, 0);
        abi_call4!(
            0x8015_FC90,
            object + 0x420,
            object + 0x40C,
            object + 0x410,
            0x8037_7A04
        );
        platform::write_u32(object + 0x408, crate::platform::rel(0x807F_94A8));
        abi_call1!(0x8007_F7A0, object + 0x480);
    }
    object
}

/// Loads the two `lift_dokan` model parts.
///
/// # Original
/// `FUN_806C85D0`, `0x806C85D0`, 216 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c85d0_FUN_806c85d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3D0`, resource `+0x3EC`, part
///   slots `+0x3F0` and `+0x3FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `g3d/lift_dokan.brres`, then for each pointer in the
/// `s_lift_dokan_A_807F9398` table resolves the pane, binds it with
/// `0x8016A3A0`, and calls `0x80064BF0`. Releases the accessor at the end.
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - the loop bound `+0x408` and the two-entry table are explicit.
pub unsafe fn fn_806c85d0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_93B8u32),
        crate::platform::rel(0x807F_93A0u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let mut slot = actor + 0x3F0;
    let mut index = 0usize;
    while slot < actor + 0x408 {
        let name = platform::read_u32(crate::platform::rel(0x807F_9398) + index * 4);
        let mut binding = crate::platform::GuestLocal::new( [abi_call2!(0x8023_9E30, actor + 0x3EC, name)]);
        abi_call6!(
            0x8016_A3A0,
            slot,
            binding.as_mut_ptr() as u32,
            actor + 0x3D0,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, slot);
        slot += 0xC;
        index += 1;
    }
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Positions both `lift_dokan` parts from the actor state.
///
/// # Original
/// `FUN_806C86B0`, `0x806C86B0`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c86b0_FUN_806c86b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; position `+0xAC..+0xB4`, matrix `+0x7C`,
///   root `+0xDC`, parts `+0x3F0` and `+0x3FC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the matrix for the first part (offset by `0x807CB154` on x/y) and
/// for the second part (extra `0x807CB158` on y), binding each part and running
/// its virtual `+0x14`.
///
/// # Safety
/// `actor` must be live and both part objects constructed.
///
/// # Confidence
/// high - both offsets and the double model bind are explicit. `// observed:`
/// the first `0x801C0BD0` call prints no arguments in the C, but the three
/// locals are computed immediately before it.
pub unsafe fn fn_806c86b0(actor: usize) {
    let edge = platform::read_f32(crate::platform::rel(0x807C_B154));
    let mut x = DBaseActor::at(actor).pos().x() + edge;
    let mut y = DBaseActor::at(actor).pos().y() - edge;
    let z = DBaseActor::at(actor).pos().z();

    let matrix = actor + DBaseActor::OFFSET_MATRIX;
    call_f32x3_u32(0x801C_0BD0, x, y, z, matrix as u32);
    abi_call2!(0x8016_A170, actor + 0x3F0, matrix);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
    vmethod0(actor + 0x3F0, 0x14);

    y -= platform::read_f32(crate::platform::rel(0x807C_B158));
    call_f32x3_u32(0x801C_0BD0, x, y, z, matrix as u32);
    let mut yaw = crate::platform::GuestLocal::new( DBaseActor::at(actor).angle().y() as u16);
    abi_call2!(0x8016_EDD0, matrix, (yaw.as_mut_ptr() as *mut u16) as u32);
    abi_call2!(0x8016_A170, actor + 0x3FC, matrix);
    abi_call2!(0x8016_A150, actor + 0x3FC, actor + DBaseActor::OFFSET_SCALE);
    vmethod0(actor + 0x3FC, 0x14);
}

/// Copies x or y into the offset accumulator `+0x564`.
///
/// # Original
/// `FUN_806C87B0`, `0x806C87B0`, 36 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c87b0_FUN_806c87b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; orientation byte `+0x47D`, axis `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x564` from `+0xAC` when `+0x47D` is `0`, otherwise from `+0xB0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - both branches are one store each.
pub unsafe fn fn_806c87b0(actor: usize) {
    if platform::read_u8(actor + 0x47D) == 0 {
        platform::write_u32(actor + 0x564, DBaseActor::at(actor).pos().x().to_bits());
    } else {
        platform::write_u32(actor + 0x564, DBaseActor::at(actor).pos().y().to_bits());
    }
}

/// Applies the offset accumulator `+0x564` plus the speed `+0x464`.
///
/// # Original
/// `FUN_806C87E0`, `0x806C87E0`, 40 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c87e0_FUN_806c87e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - lift actor; orientation byte `+0x47D`, offset `+0x564`, speed
///   `+0x464`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds `+0x464` to `+0x564` and stores the sum at `+0xAC` (x) or `+0xB0` (y),
/// depending on `+0x47D`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the sum and both stores are explicit.
pub unsafe fn fn_806c87e0(actor: usize) {
    let sum = platform::read_f32(actor + 0x564) + platform::read_f32(actor + 0x464);
    if platform::read_u8(actor + 0x47D) == 0 {
        DBaseActor::at(actor).pos().set_x(sum);
    } else {
        DBaseActor::at(actor).pos().set_y(sum);
    }
}

/// Frame callback that repositions both `lift_dokan` parts.
///
/// # Original
/// `FUN_806C8A20`, `0x806C8A20`, 36 bytes,
/// `work/ghidra/rel-d_basesNP/export/806c8a20_FUN_806c8a20.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; the export prints `void`, but the instruction
///   stream passes the incoming `r3` straight to `0x806C86B0`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Delegates to [`fn_806c86b0`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the tail call and the constant return are explicit.
pub unsafe fn fn_806c8a20(actor: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x806C_86B0u32), || fn_806c86b0(actor));
    1
}

/// Selects one of two message strings from bits 12..15 of `flags`.
///
/// A zero nibble shows `0x8082D148` through virtual `+0x18` of the interface at
/// `+0x394`; any other value first calls `0x800D7880(this+0x408)` and then
/// shows `0x8082D188` the same way.
///
/// # Original
/// - Ghidra: `FUN_806c8810` at `0x806C8810` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c8810_FUN_806c8810.c`
///
/// # Arguments
/// * `this` - actor: interface at `+0x394`, target block at `+0x408`.
/// * `flags` - bit field; bits 12..15 choose the branch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One optional block call and one virtual message selection.
///
/// # Safety
/// `this+0x394` must hold a live interface and both strings must be valid at
/// run time (they live in the REL's zero-fill segment).
///
/// # Confidence
/// medium - the nibble test, both string addresses and the vtable slot are
/// literal; the strings' contents are not shipped and their roles are inferred.
pub unsafe fn fn_806c8810(this: usize, flags: u32) {
    if (flags >> 12) & 0xF == 0 {
        let vtable = platform::read_u32(this + 0x394) as usize;
        let method = platform::read_u32(vtable + 0x18) as usize;
        abi_call2!(method, (this + 0x394) as u32, crate::platform::rel(0x8082_D148u32));
    } else {
        abi_call1!(0x800D_7880, this + 0x408);
        let vtable = platform::read_u32(this + 0x394) as usize;
        let method = platform::read_u32(vtable + 0x18) as usize;
        abi_call2!(method, (this + 0x394) as u32, crate::platform::rel(0x8082_D188u32));
    }
}

/// Releases the object when the caller owns its storage.
///
/// # Original
/// - Ghidra: `FUN_806c84c0` at `0x806C84C0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c84c0_FUN_806c84c0.c`
///
/// # Arguments
/// * `state` - object to release, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls the heap free `0x802B9280` only when both conditions hold.
///
/// # Safety
/// `state` must be null or point to a heap block returned by the matching
/// allocator.
///
/// # Confidence
/// high - the `cmpwi`/`ble` pair and the single free call are literal.
pub unsafe fn fn_806c84c0(state: usize, free: i32) -> usize {
    if state != 0 && free > 0 {
        abi_call1!(0x802B_9280, state);
    }
    state
}

/// Destroys the `+0x18` sub-object and optionally releases the storage.
///
/// # Original
/// - Ghidra: `FUN_806c8500` at `0x806C8500` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c8500_FUN_806c8500.c`
///
/// # Arguments
/// * `state` - object with a constructed sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls the sub-object release `0x8015F9F0(state + 0x18, 0)` and, when
/// `free > 0`, the heap free `0x802B9280`.
///
/// # Safety
/// `state` must be null or a live object whose `+0x18` is a constructed state
/// object.
///
/// # Confidence
/// high - same body shape as the wave-4 destructors [`fn_806357e0`] and
/// [`fn_80635840`]; the `addic. r3,r3,24` null test is the C `if (p != 0)`.
pub unsafe fn fn_806c8500(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Twin of [`fn_806c8500`] with a second, redundant null test.
///
/// # Original
/// - Ghidra: `FUN_806c8560` at `0x806C8560` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c8560_FUN_806c8560.c`
///
/// # Arguments
/// * `state` - object with a constructed sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`fn_806c8500`].
///
/// # Safety
/// Same as [`fn_806c8500`].
///
/// # Confidence
/// high - the export is the same body plus a second `beq` on the same `cr0` at
/// `0x806C8584`, which can never be taken.
pub unsafe fn fn_806c8560(state: usize, free: i32) -> usize {
    if state != 0 {
        if state != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Seeds the renderer state from one packed bitfield word.
///
/// # Original
/// - Ghidra: `FUN_806c8880` at `0x806C8880` (308 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c8880_FUN_806c8880.c`
///
/// # Arguments
/// * `this` - owner of the `+0x04` bitfield and the `+0x318..+0x324` state.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Calls `0x800D77D0`, `0x806C87B0`, `0x806C85D0`, `0x8007FA40`,
/// `0x8007F900`, `0x806C8810` and `0x806C87E0`.
///
/// # Safety
/// The `+0x408`/`+0x480` sub-objects must be live.
///
/// # Confidence
/// high - the five bitfield extracts, the `16`/`48`/`-312`/`8`/`624`
/// constants and the `(0, 0, 32, -384)` spawn rectangle are literal.
pub unsafe fn fn_806c8880(this: usize) -> u32 {
    let word = platform::read_u32(this + 4);
    let kind = (word >> 12) & 0xF;
    abi_call6!(
        0x800D_77D0,
        (this + 0x408) as u32,
        kind,
        3,
        (word >> 16) & 0xF,
        (word >> 20) & 0xF,
        (word >> 8) & 3
    );
    fn_806c87b0(this);
    DActor::at(this).visible_offset().set_x(16.0);
    DActor::at(this).visible_offset().set_y(-312.0 + 8.0 * kind as f32);
    DActor::at(this).visible_size().set_x(48.0);
    DActor::at(this).visible_size().set_y(624.0 + 16.0 * kind as f32);
    crate::platform::in_frame(crate::platform::rel(0x806C_85D0u32), || fn_806c85d0(this));
    call_f32x4_u32x8(
        0x8007_FA40,
        0.0,
        0.0,
        32.0,
        -384.0,
        (this + 0x480) as u32,
        this as u32,
        0,
        0,
        0,
        3,
        0,
        0,
    );
    platform::write_u32(this + 0x550, 1);
    abi_call1!(0x8007_F900, (this + 0x480) as u32);
    crate::platform::in_frame(crate::platform::rel(0x806C_8810u32), || fn_806c8810(this, word));
    fn_806c87e0(this);
    1
}

/// Releases the class object through `0x8015F800` and, when asked, `0x802B9280`.
///
/// Byte-identical sibling of [`fn_806c6e40`].
///
/// # Original
/// - Ghidra: `FUN_806C8F00` at `0x806C8F00` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806c8f00_FUN_806c8f00.c`
///
/// # Arguments
/// * `this` - object pointer, or `0` to skip the whole body.
/// * `free` - positive when the storage must be returned to the allocator.
///
/// # Returns
/// `this` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and optionally `0x802B9280(this)`.
///
/// # Safety
/// `this` must be null or a live object owned by the allocator that `free`
/// describes.
///
/// # Confidence
/// high - byte-for-byte the same instruction sequence as [`fn_806bf4b0`].
pub unsafe fn fn_806c8f00(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806c9020` at `0x806C9020` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c9020_FUN_806c9020.c`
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
/// - Ghidra: `FUN_806c9020` at `0x806C9020` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c9020_FUN_806c9020.c`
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
pub unsafe fn fn_806c9020(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806c9050` at `0x806C9050` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c9050_FUN_806c9050.c`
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
/// - Ghidra: `FUN_806c9050` at `0x806C9050` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806c9050_FUN_806c9050.c`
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
pub unsafe fn fn_806c9050(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
