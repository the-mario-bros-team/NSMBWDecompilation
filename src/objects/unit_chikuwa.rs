//! `daUnitChikuwa_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};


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

pub unsafe fn fn_80744b10() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x18C) as usize;
    if actor != 0 {
        // unknown: Ghidra prints no `this` argument for 0x8006C6D0; the call
        // is the base constructor of this object.
        abi_call1!(0x8006_C6D0, actor);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(0x8081_0758));
        abi_call1!(0x8006_9020, actor + DActor::OFFSET_UNK_128);
        abi_call1!(0x8016_A2F0, actor + DActor::OFFSET_UNK_144);
        platform::write_u32(actor + 0x150, 0x8032_95D8);
        platform::write_u32(actor + 0x154, 0);
        platform::write_u32(actor + 0x158, 0);
        abi_call1!(0x8016_A5E0, actor + 0x15C);
        platform::write_u32(actor + 0x150, 0x8032_9548);
        platform::write_u32(actor + 0x178, 0);
    }
    actor
}

/// Stops the actor's animation once the clip has reached its end.
///
/// Compares the stored frame at `+0x13C` with `0x8016A5D0` (the current frame)
/// and, when they differ, releases the animation virtual at `+0x150`, the
/// model virtual at `+0x144` and the animation object at `+0x128`.
///
/// # Original
/// - Ghidra: `FUN_80744c50` at `0x80744C50` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744c50_FUN_80744c50.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Two virtual calls and one release when the frame changed.
///
/// # Safety
/// The two sub-objects must be live.
///
/// # Confidence
/// medium - the frame compare and the three calls are literal; the frame
/// identity of `0x8016A5D0` is inferred.
pub unsafe fn fn_80744c50(actor: usize) -> u32 {
    let current = call0_ret(0x8016_A5D0);
    if DActor::at(actor).unk_13c() != current {
        let animation = platform::read_u32(actor + 0x150) as usize;
        abi_call1!(platform::read_u32(animation + 0x10) as usize, actor + 0x150);
        let model = DActor::at(actor).unk_144() as usize;
        abi_call1!(platform::read_u32(model + 0x10) as usize, actor + DActor::OFFSET_UNK_144);
        abi_call1!(0x8016_A880, actor + DActor::OFFSET_UNK_128);
    }
    1
}

/// Re-runs the chikuwa-block setup and reports success.
///
/// # Original
/// - Ghidra: `FUN_80744cc0` at `0x80744CC0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744cc0_FUN_80744cc0.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls [`fn_80744dc0`].
///
/// # Safety
/// `actor` must be live and already constructed.
///
/// # Confidence
/// medium - the call is literal; Ghidra prints no argument because the callee
/// has no prototype, and the receiver is restored from [`fn_80744dc0`]'s own
/// export.
pub unsafe fn fn_80744cc0(actor: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x8074_4DC0u32), || fn_80744dc0(actor));
    1
}

/// Writes the actor transform from the saved position at `+0x17C`.
///
/// Builds the `+0x7C` matrix from the saved position plus the `0x808315FC`
/// offset, applies the three angle words at `+0x100..+0x104`, the scale at
/// `+0xDC` and clears the model visibility flag.
///
/// # Original
/// - Ghidra: `FUN_80744cf0` at `0x80744CF0` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744cf0_FUN_80744cf0.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the matrix at `+0x7C` and pushes it to the model at `+0x144`.
///
/// # Safety
/// The model object must be live.
///
/// # Confidence
/// medium - the offset loads and the four model calls are literal; the
/// three-float argument list of `0x801C0BD0` is restored from its local
/// layout (Ghidra printed only the matrix).
pub unsafe fn fn_80744cf0(actor: usize) {
    let x = platform::read_f32(actor + 0x17C) + platform::read_f32(crate::platform::rel(0x8083_15FC));
    let y = platform::read_f32(actor + 0x180) + platform::read_f32(crate::platform::rel(0x8083_1600));
    let z = f32::from_bits(platform::read_u32(actor + 0x184));
    call_f32x3_u32(0x801C_0BD0, x, y, z, (actor + DBaseActor::OFFSET_MATRIX) as u32);

    let angle_x = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().x() as u16]);
    let angle_y = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().y() as u16]);
    let angle_z = crate::platform::GuestLocal::new( [DBaseActor::at(actor).angle().z() as u16]);
    abi_call4!(
        0x8016_EF50,
        actor + DBaseActor::OFFSET_MATRIX,
        angle_x.as_ptr() as u32,
        angle_y.as_ptr() as u32,
        angle_z.as_ptr() as u32
    );
    abi_call2!(0x8016_A170, actor + DActor::OFFSET_UNK_144, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DActor::OFFSET_UNK_144, actor + DBaseActor::OFFSET_SCALE);
    abi_call2!(0x8016_A1A0, actor + DActor::OFFSET_UNK_144, 0);
}

/// Loads `g3d/obj_chikuwa_block.brres` and binds its animation.
///
/// Creates the resource holder with `0x800DF180`, the model with `0x80239E30`,
/// binds it with `0x8016A3A0` (priority `0x23`), builds the clip with
/// `0x8023A200`, starts it with `0x80166830`/`0x80166F40`, applies the two
/// speed constants, notifies the model virtual at `+0x18`, saves the current
/// position into `+0x17C..+0x184` and offsets the live position by
/// `0x807CE32C`.
///
/// # Original
/// - Ghidra: `FUN_80744dc0` at `0x80744DC0` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80744dc0_FUN_80744dc0.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor; arena `+0x128`, model `+0x144`,
///   animation `+0x150`, saved position `+0x17C`.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Loads a BRRES archive, builds a model and clip, rewrites the position
/// fields at `+0xAC`, `+0xB8` and `+0xC0`, and calls [`fn_80744cf0`].
///
/// # Safety
/// `actor` must be live and the stage archive at `0x8042A038` loaded.
///
/// # Confidence
/// high - the two resource strings, both model calls, the speed constants and
/// the position copies are literal.
pub unsafe fn fn_80744dc0(actor: usize) -> u32 {
    let mut holder = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_0740u32),
        crate::platform::rel(0x8081_0724u32)
    )]);
    let mut model = crate::platform::GuestLocal::new( [abi_call2!(
        0x8023_9E30,
        holder.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_0740u32)
    )]);
    abi_call6!(
        0x8016_A3A0,
        actor + DActor::OFFSET_UNK_144,
        model.as_mut_ptr() as u32,
        actor + DActor::OFFSET_UNK_128,
        0x23,
        1,
        0
    );

    let mut clip = [abi_call2!(
        0x8023_A200,
        holder.as_mut_ptr() as u32,
        crate::platform::rel(0x8081_0740u32)
    )];
    let mut binding = crate::platform::GuestLocal::new( [model[0]]);
    let mut animation = crate::platform::GuestLocal::new( [clip[0]]);
    abi_call6!(
        0x8016_6830,
        actor + 0x150,
        binding.as_mut_ptr() as u32,
        animation.as_mut_ptr() as u32,
        actor + DActor::OFFSET_UNK_128,
        0,
        1
    );
    abi_call3!(0x8016_6F40, actor + 0x150, 1, 0);
    let speed = platform::read_f32(crate::platform::rel(0x807C_E328));
    call_f32_u32x2(0x8016_6EF0, speed, (actor + 0x150) as u32, 0);
    call_f32_u32x2(0x8016_6F10, speed, (actor + 0x150) as u32, 0);

    let vtable = DActor::at(actor).unk_144() as usize;
    abi_call2!(
        platform::read_u32(vtable + 0x18) as usize,
        actor + DActor::OFFSET_UNK_144,
        actor + 0x150
    );
    abi_call2!(0x800B_42B0, actor + DActor::OFFSET_UNK_144, 0);

    let offset = platform::read_f32(crate::platform::rel(0x807C_E32C));
    let x = DBaseActor::at(actor).pos().x() - offset;
    let y = DBaseActor::at(actor).pos().y() + offset;
    platform::write_u32(actor + 0x17C, DBaseActor::at(actor).pos().x().to_bits());
    platform::write_u32(actor + 0x180, DBaseActor::at(actor).pos().y().to_bits());
    platform::write_u32(actor + 0x184, DBaseActor::at(actor).pos().z().to_bits());
    DBaseActor::at(actor).pos().set_x(x);
    DBaseActor::at(actor).pos().set_y(y);
    DBaseActor::at(actor).prev_pos().set_x(x);
    DBaseActor::at(actor).prev_pos().set_y(y);
    platform::write_u32(actor + DBaseActor::OFFSET_PREV_POS + 8, DBaseActor::at(actor).pos().z().to_bits());

    crate::platform::in_frame(crate::platform::rel(0x8074_4CF0u32), || fn_80744cf0(actor));
    1
}
