//! `daDummyDoor_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaDummyDoor};


/// Loads the `obj_door_obake` BRRES and binds its door pane.
///
/// # Original
/// `FUN_80677870`, `0x80677870`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80677870_FUN_80677870.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_obj_door_obake_807eb500` from
/// `s_g3d_obj_door_obake_brres_807eb4e4`, binds
/// `s_obj_obake_door_807eb510` at `+0x3B4`, and writes the model at `+0x3B0`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - all three strings and every call are explicit.
pub unsafe fn load_door_model_80677870(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x394,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_B500u32),
        crate::platform::rel(0x807E_B4E4u32)
    );
    DaDummyDoor::at(actor).set_unk_3b0(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaDummyDoor::OFFSET_UNK_3B0, crate::platform::rel(0x807E_B510u32));
    let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
    binding[0] = model;
    abi_call6!(
        0x8016_9D90,
        actor + 0x3B4,
        binding.as_mut_ptr() as u32,
        actor + 0x394,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3B4);
    abi_call1!(0x8006_90E0, actor + 0x394);
}

/// Puts the actor back into its initial clip and volume state.
///
/// # Original
/// - Ghidra: `FUN_80677970` at `0x80677970` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677970_FUN_80677970.c`
///
/// # Arguments
/// * `actor` - owner; animated block at `+0x148`, model at `+0x3B0`.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// Writes the `1.0` at `0x807C92F4` into `+0xDC..+0xE4`, the `0.0`/`24.0`/
/// `32.0`/`48.0` words at `0x807C9378..0x807C9384` into `+0x318..+0x324` and
/// `+0xD0..+0xD8`, binds the track block `0x807C9350` with `0x8008C3E0`,
/// starts it with `0x8008C330`, and reloads the model through
/// [`load_door_model_80677870`].
///
/// # Safety
/// `actor` must be live and the model layout at `+0x394` must exist.
///
/// # Confidence
/// medium - every store and both calls are literal; the two `0x8008Cxxx`
/// helpers are `// inferred:` to be the track binder and its start because they
/// always appear as a pair around `+0x148`.
pub unsafe fn create_dummy_door_80677970(actor: usize) -> u32 {
    // observed: the four constants decode to 0.0, 24.0, 32.0 and 48.0.
    DBaseActor::at(actor).scale().set_x(1.0);
    DBaseActor::at(actor).scale().set_y(1.0);
    DBaseActor::at(actor).scale().set_z(1.0);
    DActor::at(actor).visible_offset().set_x(0.0);
    DActor::at(actor).visible_offset().set_y(24.0);
    DActor::at(actor).visible_size().set_x(32.0);
    DActor::at(actor).visible_size().set_y(48.0);
    DBaseActor::at(actor).center_offset().set_x(0.0);
    DBaseActor::at(actor).center_offset().set_y(24.0);
    DBaseActor::at(actor).center_offset().set_z(0.0);

    abi_call3!(0x8008_C3E0, actor + DActor::OFFSET_CC, actor, crate::platform::rel(0x807C_9350u32));
    abi_call1!(0x8008_C330, actor + DActor::OFFSET_CC);
    crate::platform::in_frame(crate::platform::rel(0x8067_7870u32), || load_door_model_80677870(actor));
    1
}

/// Fires the open-door burst once the actor has settled.
///
/// Runs only when `0x80064F50(actor, 0)` reports idle and the byte at `+0x3F4`
/// is set: the position is converted, sound `0x295` plays, `Wm_en_obakedoor`
/// spawns on a second converted vector, and the same vector is handed to
/// `0x80066630` before `0x80064D10(actor, 1)` closes the state.
///
/// # Original
/// - Ghidra: `FUN_80677a00` at `0x80677A00` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80677a00_FUN_80677a00.c`
///
/// # Arguments
/// * `actor` - owner; gate byte `+0x3F4`, position `+0xAC`.
///
/// # Returns
/// `1`, unconditionally.
///
/// # Side effects
/// One sound, one `Wm_en_obakedoor` spawn, one `0x80066630` emitter and the
/// `0x80064D10(actor, 1)` flag write, all gated by the two preconditions.
///
/// # Safety
/// `actor` must be live; the effect and sound managers must be initialised.
///
/// # Confidence
/// medium - every call, string and gate is literal; the roles of the two
/// vector builders are `// inferred:` from their argument shapes.
pub unsafe fn fire_door_burst_80677a00(actor: usize) -> u32 {
    let state = abi_call2!(0x8006_4F50, actor, 0);
    if state == 0 && DaDummyDoor::at(actor).unk_3f4() != 0 {
        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(
            0x8006_A4B0,
            position.as_mut_ptr() as u32,
            (actor + DBaseActor::OFFSET_POS) as u32
        );
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            0x295,
            position.as_mut_ptr() as u32,
            0
        );

        let mut effect_position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(
            0x8006_CED0,
            effect_position.as_mut_ptr() as u32,
            actor as u32
        );
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x807E_B520u32),
            0,
            effect_position.as_mut_ptr() as u32,
            0,
            0
        );

        let mut sound_position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(
            0x8006_CED0,
            sound_position.as_mut_ptr() as u32,
            actor as u32
        );
        abi_call5!(
            0x8006_6630,
            platform::read_u32(0x8042_9D40),
            sound_position.as_mut_ptr() as u32,
            0,
            1,
            0
        );
        abi_call2!(0x8006_4D10, actor, 1);
    }
    1
}
