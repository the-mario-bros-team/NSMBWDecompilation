//! `daUnitRail_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80745270Value};
use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaUnitRailEntry, DaUnitRailMaterial};
use crate::game::layouts::{FBase};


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
/// Calls [`load_rail_model_80745550`].
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// medium - the call is literal; the receiver is restored from
/// [`load_rail_model_80745550`]'s own export.
pub unsafe fn forward_to_load_rail_model_80745270(actor: usize) -> u32 {
    crate::platform::call1(crate::platform::rel(0x8074_5550usize), actor as u32);
    1
}

/// Writes the actor transform using the per-variant offset pair.
///
/// The variant index (`(flags & 0xFF)`) selects an `(x, y)` offset pair from
/// the interleaved table at `0x80810818`; the rest of the matrix update is the
/// same as [`write_chikuwa_transform_80744cf0`].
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
pub unsafe fn write_rail_transform_807452a0(actor: usize) {
    let variant = (FBase::at(actor).params() & 0xFF) as usize;
    let x = DBaseActor::at(actor).pos().x() + crate::game::layouts::Rel80810818Record::at(crate::platform::rel(0x8081_0818)).entry(variant);
    let y = DBaseActor::at(actor).pos().y() + crate::game::layouts::Rel8081081CRecord::at(crate::platform::rel(0x8081_081C)).entry(variant);
    let z = f32::from_bits(DBaseActor::at(actor).pos().z().to_bits());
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

/// Applies two per-variant animation parameters to every model node.
///
/// Reads the current variant from `0x80429DD8 + 0x40`, loads one word from
/// `0x808107C8` and one from `0x808107DC`, and hands each to
/// [`write_rail_model_nodes_80745490`] under slot 1 and 2.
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
/// Two [`write_rail_model_nodes_80745490`] passes over the model nodes.
///
/// # Safety
/// The model at `+0x144` must be live.
///
/// # Confidence
/// medium - the tables and both calls are literal; the parameter meaning is
/// `// unknown:`.
pub unsafe fn apply_rail_anim_params_80745380(actor: usize) {
    // `lwz r4,-0x6228(r4)`: `0x80429DD8` holds a pointer; the variant is its
    // word `+0x40`.
    let variant = platform::read_u32(platform::read_u32(0x8042_9DD8) as usize + 0x40) as usize;
    let mut first = crate::platform::GuestLocal::at_frame(
        0xc,
        [
            crate::game::layouts::Rel808107C8Record::at(crate::platform::rel(0x8081_07C8))
                .entry(variant),
        ],
    );
    crate::platform::call3(
        crate::platform::rel(0x8074_5490usize),
        actor as u32,
        1,
        first.as_mut_ptr() as u32,
    );
    let mut second = crate::platform::GuestLocal::at_frame(
        8,
        [
            crate::game::layouts::Rel808107DCRecord::at(crate::platform::rel(0x8081_07DC))
                .entry(variant),
        ],
    );
    crate::platform::call3(
        crate::platform::rel(0x8074_5490usize),
        actor as u32,
        2,
        second.as_mut_ptr() as u32,
    );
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
pub unsafe fn bind_rail_material_80745410(actor: usize) {
    // `stw r3,0x8(r1)` / `addi r3,r1,8`: the model handle goes by address.
    let model = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + DActor::OFFSET_UNK_144)]);
    let material = abi_call2!(0x8023_B760, model.as_ptr() as u32, crate::platform::rel(0x8081_0934u32)) as usize;
    DaUnitRailMaterial::at(material).set_unk_1a8(DaUnitRailMaterial::at(material).unk_1a8() & 0xFFFF_7FFF);
    let variant = platform::read_u32(platform::read_u32(0x8042_9DD8) as usize + 0x40) as usize;
    DaUnitRailMaterial::at(material).set_unk_1f8(crate::game::layouts::Rel808107F0Record::at(crate::platform::rel(0x8081_07F0)).entry(variant));
    DaUnitRailMaterial::at(material).set_unk_1fc(crate::game::layouts::Rel808107F4Record::at(crate::platform::rel(0x8081_07F4)).entry(variant));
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
pub unsafe fn write_rail_model_nodes_80745490(actor: usize, slot: u32, value: usize) {
    let mut list = crate::platform::GuestLocal::new( [abi_call1!(0x8016_8400, actor + DActor::OFFSET_UNK_144)]);
    let mut index = 0u32;
    // The length is asked again before every entry (`bl 0x8023B8C0` in the
    // loop test).
    while index < abi_call1!(0x8023_B8C0, list.as_ptr() as u32) {
        let entry = abi_call2!(0x8023_B860, list.as_ptr() as u32, index) as usize;
        let link = DaUnitRailEntry::at(entry).unk_3c();
        let base = if link == 0 {
            0u32
        } else {
            // `add r3,r3,r0`: the sum stays in 32 bits.
            (entry as u32).wrapping_add(link)
        };
        let mut node = crate::platform::GuestLocal::new( base.wrapping_add(0x20));
        let mut argument = crate::platform::GuestLocal::new( [ActUnk80745270Value::at(value).unk_0()]);
        abi_call3!(
            0x8023_D3C0,
            node.as_mut_ptr() as u32,
            slot,
            argument.as_ptr() as u32
        );
        abi_call2!(0x8023_CA80, node.as_mut_ptr() as u32, 0);
        index += 1;
    }
}

/// Loads `g3d/rail.brres` and rebuilds the rail pass.
///
/// The variant index selects a `rail_00`-family name from the table at
/// `0x808109D8`; the model is bound with priority 0, then
/// [`apply_rail_anim_params_80745380`], [`bind_rail_material_80745410`] and [`write_rail_transform_807452a0`] run.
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
pub unsafe fn load_rail_model_80745550(actor: usize) -> u32 {
    let variant = (FBase::at(actor).params() & 0xFF) as usize;
    let mut holder = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_0A50u32),
        crate::platform::rel(0x8081_0A40u32)
    )]);
    let mut model = crate::platform::GuestLocal::new( [abi_call2!(
        0x8023_9E30,
        holder.as_mut_ptr() as u32,
        crate::game::layouts::Rel808109D8Record::at(crate::platform::rel(0x8081_09D8)).entry(variant)
    )]);
    abi_call6!(
        0x8016_A3A0,
        actor + DActor::OFFSET_UNK_144,
        model.as_mut_ptr() as u32,
        actor + DActor::OFFSET_UNK_128,
        0,
        1,
        0
    );
    abi_call2!(0x8000_F030, actor + DActor::OFFSET_UNK_144, 0);

    crate::platform::in_frame(crate::platform::rel(0x8074_5380u32), || apply_rail_anim_params_80745380(actor));
    crate::platform::in_frame(crate::platform::rel(0x8074_5410u32), || bind_rail_material_80745410(actor));
    crate::platform::in_frame(crate::platform::rel(0x8074_52A0u32), || write_rail_transform_807452a0(actor));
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
pub unsafe fn destroy_unit_rail_actor_80745610(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8016_A340, actor + DActor::OFFSET_UNK_144, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + DActor::OFFSET_UNK_128, 0xFFFF_FFFF);
        abi_call2!(0x8006_C7F0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}
