//! `daBattleKinopio_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SResLookupEntryS;
use crate::game::layouts::{DActor, DBaseActor, DaBattleKinopio};
use crate::game::bases::*;


/// Allocates `0x4A0` bytes and constructs the actor whose vtable is
/// `0x807E426C`; the adjacent loader names it `MG_kinopio`.
///
/// # Original
/// `FUN_8064C3A0`, `0x8064C3A0`, 192 bytes,
/// `work/ghidra/rel-d_basesNP/export/8064c3a0_FUN_8064c3a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80064110`, `0x80069020`, `0x80169CD0` twice,
/// `0x80168D10`, `0x8016A5E0`; writes `+0x60`, `+0x394`, `+0x3B0`,
/// `+0x3B4`, `+0x434`, `+0x46C..+0x494`.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation, guard and every store are explicit; the class identity
/// is `// inferred:` from the adjacent `MG_kinopio` loader.
pub unsafe fn da_battle_kinopio_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x4A0) as usize;
    if object != 0 {
        abi_call1!(0x8006_4110, object);
        platform::write_u32(object + DActor::OFFSET_VPTR, crate::platform::rel(0x807E_426C));
        abi_call1!(0x8006_9020, object + DaBattleKinopio::OFFSET_UNK_394);
        DaBattleKinopio::at(object as usize).set_unk_3b0(0);
        abi_call1!(0x8016_9CD0, object + DaBattleKinopio::OFFSET_UNK_3B4);
        abi_call1!(0x8016_9CD0, object + DaBattleKinopio::OFFSET_UNK_3F4);
        abi_call1!(0x8016_8D10, object + DaBattleKinopio::OFFSET_UNK_434);
        DaBattleKinopio::at(object as usize).set_unk_434(crate::platform::rel(0x807E_3E98));
        // observed: two interface vtable halves are stored over +0x46C.
        DaBattleKinopio::at(object as usize).set_unk_46c(0x8032_95D8);
        DaBattleKinopio::at(object as usize).set_unk_470(0);
        DaBattleKinopio::at(object as usize).set_unk_474(0);
        abi_call1!(0x8016_A5E0, object + DaBattleKinopio::OFFSET_UNK_478);
        DaBattleKinopio::at(object as usize).set_unk_46c(0x8032_9548);
        DaBattleKinopio::at(object as usize).set_unk_494(0);
    }
    object
}

/// Loads the `MG_kinopio` BRRES, two panes and their animation clips.
///
/// # Original
/// `FUN_8064C460`, `0x8064C460`, 448 bytes,
/// `work/ghidra/rel-d_basesNP/export/8064c460_FUN_8064c460.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource block starts at `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_MG_kinopio_807e421c` from `s_g3d_MG_kinopio_brres_807e4204`,
/// builds the `KDH_model`, `KDB_model` and `KB_trs_open` bindings, writes
/// `+0x3B0`, `+0x3B4`, `+0x3F4`, `+0x434`, `+0x46C` and calls the model
/// vtable slot `+0x18`.
///
/// # Safety
/// `actor` must be a live actor and the main.dol resource manager at
/// `0x8042A038` must be initialised.
///
/// # Confidence
/// high - all strings, the two models and the animation sequence are
/// explicit.
pub unsafe fn battle_kinopio_load_model(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaBattleKinopio::OFFSET_UNK_394,
        0x0000_C000,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_421Cu32),
        crate::platform::rel(0x807E_4204u32)
    );
    DaBattleKinopio::at(actor).set_unk_3b0(resource);

    let model_kdh = abi_call2!(0x8023_9E30, actor + DaBattleKinopio::OFFSET_UNK_3B0, crate::platform::rel(0x807E_4228u32));
    let mut kdh = crate::platform::GuestLocal::new( [0u32; 4]);
    kdh[0] = model_kdh;
    abi_call6!(
        0x8016_9D90,
        actor + DaBattleKinopio::OFFSET_UNK_3B4,
        kdh.as_mut_ptr() as u32,
        actor + DaBattleKinopio::OFFSET_UNK_394,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BC0, actor + DaBattleKinopio::OFFSET_UNK_3B4);

    let animation = abi_call2!(0x8023_A200, actor + DaBattleKinopio::OFFSET_UNK_3B0, crate::platform::rel(0x807E_4234u32));
    // observed: two adjacent stack words are passed by address.
    let mut first_model = crate::platform::GuestLocal::new( model_kdh);
    let mut first_animation = crate::platform::GuestLocal::new( animation);
    abi_call6!(
        0x8016_6830,
        actor + DaBattleKinopio::OFFSET_UNK_46C,
        (first_model.as_mut_ptr() as *mut u32) as u32,
        (first_animation.as_mut_ptr() as *mut u32) as u32,
        actor + DaBattleKinopio::OFFSET_UNK_394,
        0,
        1
    );
    let mut clip = crate::platform::GuestLocal::new( [animation]);
    abi_call5!(
        0x8016_6BD0,
        actor + DaBattleKinopio::OFFSET_UNK_46C,
        actor + DaBattleKinopio::OFFSET_UNK_3B4,
        clip.as_mut_ptr() as u32,
        0,
        4
    );
    // observed: the C calls the vtable slot at +0x18 with (model, animation).
    vmethod1(actor + DaBattleKinopio::OFFSET_UNK_3B4, 0x18, (actor + DaBattleKinopio::OFFSET_UNK_46C) as u32);

    let model_kdb = abi_call2!(0x8023_9E30, actor + DaBattleKinopio::OFFSET_UNK_3B0, crate::platform::rel(0x807E_4240u32));
    let mut kdb = crate::platform::GuestLocal::new( [0u32; 4]);
    kdb[0] = model_kdb;
    abi_call6!(
        0x8016_9D90,
        actor + DaBattleKinopio::OFFSET_UNK_3F4,
        kdb.as_mut_ptr() as u32,
        actor + DaBattleKinopio::OFFSET_UNK_394,
        0x23,
        1,
        0
    );
    abi_call1!(0x8006_4BC0, actor + DaBattleKinopio::OFFSET_UNK_3F4);

    let animation2 = abi_call2!(0x8023_A0B0, actor + DaBattleKinopio::OFFSET_UNK_3B0, crate::platform::rel(0x807E_4234u32));
    let mut second_model = crate::platform::GuestLocal::new( model_kdb);
    let mut second_animation = crate::platform::GuestLocal::new( animation2);
    abi_call5!(
        0x8016_50D0,
        actor + DaBattleKinopio::OFFSET_UNK_434,
        (second_model.as_mut_ptr() as *mut u32) as u32,
        (second_animation.as_mut_ptr() as *mut u32) as u32,
        actor + DaBattleKinopio::OFFSET_UNK_394,
        0
    );
    let mut second_clip = crate::platform::GuestLocal::new( [animation2]);
    abi_call4!(
        0x8016_51F0,
        actor + DaBattleKinopio::OFFSET_UNK_434,
        actor + DaBattleKinopio::OFFSET_UNK_3F4,
        second_clip.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_85E8)),
        (actor + DaBattleKinopio::OFFSET_UNK_3F4) as u32,
        (actor + DaBattleKinopio::OFFSET_UNK_434) as u32,
    );
    abi_call1!(0x8006_90E0, actor + DaBattleKinopio::OFFSET_UNK_394);
}

/// Copies the `MG_kinopio` actor transform and the `face_1` bone into its panes.
///
/// # Original
/// - Ghidra: `FUN_8064c620` at `0x8064c620` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064c620_FUN_8064c620.c`
///
/// # Arguments
/// * `this` - `MG_kinopio` actor built by [`da_battle_kinopio_c_class_init`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a matrix from `+0xAC..+0xB4` and the rotation at `+0x100..+0x104`,
/// writes it into `+0x3F4`, looks up `face_1` through `0x8023B200`, samples
/// `0x80168180` and copies the sampled matrix into `+0x3B4`.
///
/// # Safety
/// `this` must be a live actor whose `+0x3B4`/`+0x3F4` objects are initialised.
///
/// # Confidence
/// medium - the offsets, the bone name and every call are literal; the two
/// stack matrices are 48 bytes each, so `[u32; 12]` mirrors the C frames.
pub unsafe fn battle_kinopio_copy_transform_to_panes(this: usize) {
    let base_actor = DBaseActor::at(this);
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(
        0x801C_0BD0,
        base_actor.pos().x(),
        base_actor.pos().y(),
        base_actor.pos().z(),
        matrix.as_mut_ptr() as u32,
    );
    let mut rot_x = crate::platform::GuestLocal::new( (base_actor.angle().x() as u16));
    let mut rot_y = crate::platform::GuestLocal::new( (base_actor.angle().y() as u16));
    let mut rot_z = crate::platform::GuestLocal::new( (base_actor.angle().z() as u16));
    abi_call4!(
        0x8016_EF50,
        matrix.as_mut_ptr() as u32,
        (rot_x.as_mut_ptr() as *mut u16) as u32,
        (rot_y.as_mut_ptr() as *mut u16) as u32,
        (rot_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, this + DaBattleKinopio::OFFSET_UNK_3F4, matrix.as_mut_ptr() as u32);
    abi_call2!(0x8016_A1A0, this + DaBattleKinopio::OFFSET_UNK_3F4, 0);

    let mut node = crate::platform::GuestLocal::new( abi_call1!(0x8016_8400, this + DaBattleKinopio::OFFSET_UNK_3F4));
    let found = abi_call2!(0x8023_B200, (node.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(0x807E_424Cu32));
    let bone = if found == 0 {
        0
    } else {
        SResLookupEntryS::at(found as usize).unk_c()
    };
    let mut sampled = crate::platform::GuestLocal::new( [0u32; 12]);
    abi_call3!(
        0x8016_8180,
        this + DaBattleKinopio::OFFSET_UNK_3F4,
        bone,
        sampled.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_A170, this + DaBattleKinopio::OFFSET_UNK_3B4, sampled.as_mut_ptr() as u32);
    abi_call2!(0x8016_A1A0, this + DaBattleKinopio::OFFSET_UNK_3B4, 0);
}

/// Selects one of the two `KB_trs` clips and attaches it to both models.
///
/// # Original
/// - Ghidra: `FUN_8064c700` at `0x8064c700` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064c700_FUN_8064c700.c`
///
/// # Arguments
/// * `this` - `MG_kinopio` actor.
/// * `choice` - record index into the two-word table at `0x807C85F0`; `0`
///   selects `KB_trs_open`, `1` selects `KB_trs_jump`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the `+0x434` animation from the model at `+0x3F0`, applies the
/// constant `0x807C8600`, builds the `+0x46C` clip from the `+0x3B4` model and
/// dispatches the `+0x18` model virtual.
///
/// # Safety
/// `this` must be a live actor with both models loaded; `choice` must be `0` or
/// `1` so the table read stays inside `0x807C85F0..0x807C85FC`.
///
/// # Confidence
/// high - both table words, the two constant addresses and every call are
/// literal; the table is `// inferred:` as `{name, companion word}` pairs from
/// the neighbouring `KB_trs_open` loader.
pub unsafe fn battle_kinopio_select_trs_clip(this: usize, choice: usize) {
    let name = crate::game::layouts::RecBattleKinopioSelectTrsClipBlock::at(crate::platform::rel(0x807C_85F0)).unk_0(choice) as usize;
    let companion = crate::game::layouts::RecBattleKinopioSelectTrsClipBlock::at(crate::platform::rel(0x807C_85F4)).unk_0(choice);
    let mut model = crate::platform::GuestLocal::new( abi_call2!(0x8023_A0B0, this + DaBattleKinopio::OFFSET_UNK_3B0, name));
    abi_call4!(
        0x8016_51F0,
        this + DaBattleKinopio::OFFSET_UNK_434,
        this + DaBattleKinopio::OFFSET_UNK_3F4,
        (model.as_mut_ptr() as *mut u32) as u32,
        companion
    );
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_8600)),
        (this + DaBattleKinopio::OFFSET_UNK_3F4) as u32,
        (this + DaBattleKinopio::OFFSET_UNK_434) as u32,
    );
    let mut animation = crate::platform::GuestLocal::new( abi_call2!(0x8023_A200, this + DaBattleKinopio::OFFSET_UNK_3B0, name));
    abi_call5!(
        0x8016_6BD0,
        this + DaBattleKinopio::OFFSET_UNK_46C,
        this + DaBattleKinopio::OFFSET_UNK_3B4,
        (animation.as_mut_ptr() as *mut u32) as u32,
        0,
        companion
    );
    // observed: the C calls the model vtable slot at +0x18 with the clip.
    vmethod1(this + DaBattleKinopio::OFFSET_UNK_3B4, 0x18, (this + DaBattleKinopio::OFFSET_UNK_46C) as u32);
}

/// Releases both `MG_kinopio` animation objects.
///
/// # Original
/// - Ghidra: `FUN_8064c8d0` at `0x8064c8d0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8064c8d0_FUN_8064c8d0.c`
///
/// # Arguments
/// * `this` - `MG_kinopio` actor.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Calls the virtual slot `+0x14` on `+0x3F4` and on `+0x3B4`.
///
/// # Safety
/// Both members must be live objects with a valid vtable.
///
/// # Confidence
/// high - both slots and the constant return are literal.
pub unsafe fn battle_kinopio_release_animations(this: usize) -> u32 {
    vmethod0(this + DaBattleKinopio::OFFSET_UNK_3F4, 0x14);
    vmethod0(this + DaBattleKinopio::OFFSET_UNK_3B4, 0x14);
    1
}
