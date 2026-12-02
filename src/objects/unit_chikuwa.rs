//! `daUnitChikuwa_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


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
        platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_0758));
        abi_call1!(0x8006_9020, actor + 0x128);
        abi_call1!(0x8016_A2F0, actor + 0x144);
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
    if platform::read_u32(actor + 0x13C) != current {
        let animation = platform::read_u32(actor + 0x150) as usize;
        abi_call1!(platform::read_u32(animation + 0x10) as usize, actor + 0x150);
        let model = platform::read_u32(actor + 0x144) as usize;
        abi_call1!(platform::read_u32(model + 0x10) as usize, actor + 0x144);
        abi_call1!(0x8016_A880, actor + 0x128);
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
    call_f32x3_u32(0x801C_0BD0, x, y, z, (actor + 0x7C) as u32);

    let angle_x = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x100)]);
    let angle_y = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x102)]);
    let angle_z = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x104)]);
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        angle_x.as_ptr() as u32,
        angle_y.as_ptr() as u32,
        angle_z.as_ptr() as u32
    );
    abi_call2!(0x8016_A170, actor + 0x144, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x144, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x144, 0);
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
        actor + 0x144,
        model.as_mut_ptr() as u32,
        actor + 0x128,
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
        actor + 0x128,
        0,
        1
    );
    abi_call3!(0x8016_6F40, actor + 0x150, 1, 0);
    let speed = platform::read_f32(crate::platform::rel(0x807C_E328));
    call_f32_u32x2(0x8016_6EF0, speed, (actor + 0x150) as u32, 0);
    call_f32_u32x2(0x8016_6F10, speed, (actor + 0x150) as u32, 0);

    let vtable = platform::read_u32(actor + 0x144) as usize;
    abi_call2!(
        platform::read_u32(vtable + 0x18) as usize,
        actor + 0x144,
        actor + 0x150
    );
    abi_call2!(0x800B_42B0, actor + 0x144, 0);

    let offset = platform::read_f32(crate::platform::rel(0x807C_E32C));
    let x = platform::read_f32(actor + 0xAC) - offset;
    let y = platform::read_f32(actor + 0xB0) + offset;
    platform::write_u32(actor + 0x17C, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x180, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x184, platform::read_u32(actor + 0xB4));
    platform::write_f32(actor + 0xAC, x);
    platform::write_f32(actor + 0xB0, y);
    platform::write_f32(actor + 0xB8, x);
    platform::write_f32(actor + 0xBC, y);
    platform::write_u32(actor + 0xC0, platform::read_u32(actor + 0xB4));

    crate::platform::in_frame(crate::platform::rel(0x8074_4CF0u32), || fn_80744cf0(actor));
    1
}

/// Re-runs the rail pass and reports success.
///
/// # Original
/// - Ghidra: `FUN_80745270` at `0x80745270` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745270_FUN_80745270.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Calls [`fn_80745550`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call is literal; the receiver is restored from
/// [`fn_80745550`]'s own export.
pub unsafe fn fn_80745270(actor: usize) -> u32 {
    crate::platform::in_frame(crate::platform::rel(0x8074_5550u32), || fn_80745550(actor));
    1
}

/// Writes the actor transform using the per-variant offset pair.
///
/// The variant index (`(flags & 0xFF)`) selects an `(x, y)` offset pair from
/// the interleaved table at `0x80810818`; the rest of the matrix update is the
/// same as [`fn_80744cf0`].
///
/// # Original
/// - Ghidra: `FUN_807452a0` at `0x807452A0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807452a0_FUN_807452a0.c`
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
/// medium - the table stride and the four calls are literal; the offset
/// semantics are `// inferred:` from the two float loads.
pub unsafe fn fn_807452a0(actor: usize) {
    let variant = (platform::read_u32(actor + 4) & 0xFF) as usize;
    let x = platform::read_f32(actor + 0xAC) + platform::read_f32(crate::platform::rel(0x8081_0818) + variant * 8);
    let y = platform::read_f32(actor + 0xB0) + platform::read_f32(crate::platform::rel(0x8081_081C) + variant * 8);
    let z = f32::from_bits(platform::read_u32(actor + 0xB4));
    call_f32x3_u32(0x801C_0BD0, x, y, z, (actor + 0x7C) as u32);

    let angle_x = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x100)]);
    let angle_y = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x102)]);
    let angle_z = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x104)]);
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        angle_x.as_ptr() as u32,
        angle_y.as_ptr() as u32,
        angle_z.as_ptr() as u32
    );
    abi_call2!(0x8016_A170, actor + 0x144, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x144, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x144, 0);
}

/// Applies two per-variant animation parameters to every model node.
///
/// Reads the current variant from `0x80429DD8 + 0x40`, loads one word from
/// `0x808107C8` and one from `0x808107DC`, and hands each to
/// [`fn_80745490`] under slot 1 and 2.
///
/// # Original
/// - Ghidra: `FUN_80745380` at `0x80745380` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745380_FUN_80745380.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two [`fn_80745490`] passes over the model nodes.
///
/// # Safety
/// The model at `+0x144` must be live.
///
/// # Confidence
/// medium - the tables and both calls are literal; the parameter meaning is
/// `// unknown:`.
pub unsafe fn fn_80745380(actor: usize) {
    // `lwz r4,-0x6228(r4)`: `0x80429DD8` holds a pointer; the variant is its
    // word `+0x40`.
    let variant = platform::read_u32(platform::read_u32(0x8042_9DD8) as usize + 0x40) as usize;
    let mut first = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x8081_07C8) + variant * 4)]);
    crate::platform::in_frame(crate::platform::rel(0x8074_5490u32), || fn_80745490(actor, 1, first.as_mut_ptr() as usize));
    let mut second = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(0x8081_07DC) + variant * 4)]);
    crate::platform::in_frame(crate::platform::rel(0x8074_5490u32), || fn_80745490(actor, 2, second.as_mut_ptr() as usize));
}

/// Binds the `rail_mat` material and applies two per-variant words.
///
/// Fetches the model through `0x80168400`, looks up the `rail_mat` material
/// with `0x8023B760`, clears bit `0x8000` in its flags at `+0x1A8`, and writes
/// the `0x808107F0`/`0x808107F4` pair into `+0x1F8`/`+0x1FC`.
///
/// # Original
/// - Ghidra: `FUN_80745410` at `0x80745410` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745410_FUN_80745410.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor; model at `+0x144`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears one material flag bit and writes two material words.
///
/// # Safety
/// The model must be live and contain a `rail_mat` material.
///
/// # Confidence
/// medium - the material name, the mask and both stores are literal; the
/// variant table's role is inferred.
pub unsafe fn fn_80745410(actor: usize) {
    // `stw r3,0x8(r1)` / `addi r3,r1,8`: the model handle goes by address.
    let model = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + 0x144)]);
    let material = abi_call2!(0x8023_B760, model.as_ptr() as u32, crate::platform::rel(0x8081_0934u32)) as usize;
    platform::write_u32(
        material + 0x1A8,
        platform::read_u32(material + 0x1A8) & 0xFFFF_7FFF,
    );
    let variant = platform::read_u32(platform::read_u32(0x8042_9DD8) as usize + 0x40) as usize;
    platform::write_u32(material + 0x1F8, platform::read_u32(crate::platform::rel(0x8081_07F0) + variant * 8));
    platform::write_u32(material + 0x1FC, platform::read_u32(crate::platform::rel(0x8081_07F4) + variant * 8));
}

/// Writes one value into every node of the actor's model list.
///
/// The list comes from `0x80168400`, its length from `0x8023B8C0` and each
/// entry from `0x8023B860`. An entry with a non-zero link at `+0x3C` is
/// advanced by that link; the resulting node at `+0x20` receives the value
/// through `0x8023D3C0` and is committed with `0x8023CA80`.
///
/// # Original
/// - Ghidra: `FUN_80745490` at `0x80745490` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745490_FUN_80745490.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor; model at `+0x144`.
/// * `slot` - value identifier passed to `0x8023D3C0` (1 or 2).
/// * `value` - pointer to the four-byte value to write.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mutates every node returned by the model list.
///
/// # Safety
/// The model and its node list must be live; `value` must be readable.
///
/// # Confidence
/// medium - the loop, the link arithmetic and the two calls are literal; the
/// NW4R helper identities are inferred.
pub unsafe fn fn_80745490(actor: usize, slot: u32, value: usize) {
    let mut list = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + 0x144)]);
    let mut index = 0u32;
    // The length is asked again before every entry (`bl 0x8023B8C0` in the
    // loop test).
    while index < abi_call1!(0x8023_B8C0, list.as_ptr() as u32) {
        let entry = abi_call2!(0x8023_B860, list.as_ptr() as u32, index) as usize;
        let link = platform::read_u32(entry + 0x3C);
        let base = if link == 0 {
            0
        } else {
            entry + link as usize
        };
        let mut node = crate::platform::GuestLocal::new( base + 0x20);
        let mut argument = crate::platform::GuestLocal::new( [platform::read_u32(value)]);
        abi_call3!(
            0x8023_D3C0,
            (node.as_mut_ptr() as *mut usize) as u32,
            slot,
            argument.as_ptr() as u32
        );
        abi_call2!(0x8023_CA80, (node.as_mut_ptr() as *mut usize) as u32, 0);
        index += 1;
    }
}

/// Loads `g3d/rail.brres` and rebuilds the rail pass.
///
/// The variant index selects a `rail_00`-family name from the table at
/// `0x808109D8`; the model is bound with priority 0, then
/// [`fn_80745380`], [`fn_80745410`] and [`fn_807452a0`] run.
///
/// # Original
/// - Ghidra: `FUN_80745550` at `0x80745550` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745550_FUN_80745550.c`
///
/// # Arguments
/// * `actor` - the chikuwa-block actor; model at `+0x144`, arena `+0x128`.
///
/// # Returns
/// Always 1.
///
/// # Side effects
/// Loads a BRRES archive, builds a model and applies the three rail helpers.
///
/// # Safety
/// `actor` must be live and the stage archive at `0x8042A038` loaded.
///
/// # Confidence
/// high - both resource strings, the name table and the three helper calls
/// are literal.
pub unsafe fn fn_80745550(actor: usize) -> u32 {
    let variant = (platform::read_u32(actor + 4) & 0xFF) as usize;
    let mut holder = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_0A50u32),
        crate::platform::rel(0x8081_0A40u32)
    )]);
    let mut model = crate::platform::GuestLocal::new( [abi_call2!(
        0x8023_9E30,
        holder.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_09D8) + variant * 4)
    )]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x144,
        model.as_mut_ptr() as u32,
        actor + 0x128,
        0,
        1,
        0
    );
    abi_call2!(0x8000_F030, actor + 0x144, 0);

    crate::platform::in_frame(crate::platform::rel(0x8074_5380u32), || fn_80745380(actor));
    crate::platform::in_frame(crate::platform::rel(0x8074_5410u32), || fn_80745410(actor));
    crate::platform::in_frame(crate::platform::rel(0x8074_52A0u32), || fn_807452a0(actor));
    1
}

/// Destroys the chikuwa-block actor.
///
/// Closes the model at `+0x144` and the arena at `+0x128` with `-1`, runs the
/// base destructor `0x8006C7F0`, and releases the allocation when `free > 0`.
///
/// # Original
/// - Ghidra: `FUN_80745610` at `0x80745610` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80745610_FUN_80745610.c`
///
/// # Arguments
/// * `actor` - the actor being destroyed, or 0.
/// * `free` - free flag; only a positive value calls `0x80162920`.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Two handle closes, the base destructor and an optional free.
///
/// # Safety
/// `actor` must be a live actor or 0.
///
/// # Confidence
/// high - the two closes, the base call and the guarded free are literal.
pub unsafe fn fn_80745610(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8016_A340, actor + 0x144, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x128, 0xFFFF_FFFF);
        abi_call2!(0x8006_C7F0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}
