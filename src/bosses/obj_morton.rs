//! `daObjMorton_c`: 24 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase, Rec807160b0Effect};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DaObjMorton};
use crate::bosses::boss::actor_method;
use crate::game::bases::*;


/// Loads `g3d/boss_morton_ashiba.brres` and its magic pane.
///
/// # Original
/// `FUN_80715930`, `0x80715930`, 292 bytes,
/// `work/ghidra/rel-d_basesNP/export/80715930_FUN_80715930.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - Morton axle object; accessor `+0x524`, resource `+0x540`, model
///   `+0x544`, magic `+0x634`, binding `+0x638`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds `boss_morton_ashiba` at priority `0x120`, attaches
/// `magic_boss_morton_ashiba` and releases the accessor.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the three names and every call are explicit.
pub unsafe fn load_morton_model_80715930(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaObjMorton::OFFSET_ALLOCATOR_524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_760Cu32),
        crate::platform::rel(0x8080_75ECu32)
    );
    DaObjMorton::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaObjMorton::OFFSET_RES_FILE, crate::platform::rel(0x8080_760Cu32));
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + DaObjMorton::OFFSET_MODEL,
        model_binding.as_mut_ptr() as u32,
        actor + DaObjMorton::OFFSET_ALLOCATOR_524,
        0x120,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaObjMorton::OFFSET_MODEL);

    let magic = abi_call2!(0x8023_A270, actor + DaObjMorton::OFFSET_RES_FILE, crate::platform::rel(0x8080_7620u32));
    DaObjMorton::at(actor).set_unk_634(magic);
    let mut magic_model = crate::platform::GuestLocal::new( [model]);
    let mut magic_source = crate::platform::GuestLocal::new( [magic]);
    abi_call6!(
        0x8016_7420,
        actor + DaObjMorton::OFFSET_TEX_SRT_ANIM,
        magic_model.as_mut_ptr() as u32,
        magic_source.as_mut_ptr() as u32,
        actor + DaObjMorton::OFFSET_ALLOCATOR_524,
        0,
        1
    );
    let mut magic_slot = crate::platform::GuestLocal::new( [DaObjMorton::at(actor).unk_634()]);
    abi_call5!(
        0x8016_7800,
        actor + DaObjMorton::OFFSET_TEX_SRT_ANIM,
        actor + DaObjMorton::OFFSET_MODEL,
        magic_slot.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaObjMorton::OFFSET_MODEL, 0x18, (actor + DaObjMorton::OFFSET_TEX_SRT_ANIM) as u32);
    abi_call1!(0x8006_90E0, actor + DaObjMorton::OFFSET_ALLOCATOR_524);
}

/// Constructs the `0x7C8`-byte Morton pillar object.
///
/// # Original
/// - Ghidra: `FUN_80715840` at `0x80715840` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715840_FUN_80715840.c`
///
/// # Arguments
/// * `actor` - storage for the whole object.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Writes the class vtable `0x80807650` at `+0x60`, initialises the resource
/// accessor `+0x524`, the model holder `+0x544`, the particle block `+0x550`,
/// the magic holder `+0x634` with its binding `+0x638`, the animation block
/// `+0x644`, the base rate `+0x694` from `0x807CCD30`, the inline object at
/// `+0x69C` (vtable `0x80310ED8`), the two pillar slots `+0x668`/`+0x66C` and
/// the timer `+0x7C4`.
///
/// # Safety
/// `actor` must point to `0x7C8` writable bytes.
///
/// # Confidence
/// high - every offset, vtable and constant is literal; the class name is
/// `// inferred:` from the `boss_morton_ashiba` loader [`load_morton_model_80715930`].
pub unsafe fn da_obj_morton_da_obj_morton_c(actor: usize) -> usize {
    platform::call1(0x8009_4E80, actor as u32);
    platform::write_u32(actor + DActor::OFFSET_VPTR, crate::platform::rel(0x8080_7650));
    abi_call1!(0x8006_9020, actor + DaObjMorton::OFFSET_ALLOCATOR_524);
    DaObjMorton::at(actor).set_res_file(0);
    abi_call1!(0x8016_A2F0, actor + DaObjMorton::OFFSET_MODEL);
    abi_call1!(0x8007_F7A0, actor + DaObjMorton::OFFSET_BG_COLLISION);
    DaObjMorton::at(actor).set_unk_634(0);
    DaObjMorton::at(actor).set_tex_srt_anim(0x8032_95D8);
    DaObjMorton::at(actor).set_unk_63c(0);
    DaObjMorton::at(actor).set_unk_640(0);
    abi_call1!(0x8016_A5E0, actor + DaObjMorton::OFFSET_ALLOCATOR_644);
    let base_rate = platform::read_u32(crate::platform::rel(0x807C_CD30));
    DaObjMorton::at(actor).set_tex_srt_anim(0x8032_9578);
    DaObjMorton::at(actor).set_unk_660(0);
    DaObjMorton::at(actor).set_unk_694(f32::from_bits(base_rate));
    abi_call1!(0x802D_7AA0, actor + DaObjMorton::OFFSET_EFFECT);
    DaObjMorton::at(actor).set_unk_7b0(0);
    DaObjMorton::at(actor).set_unk_7b4(0);
    DaObjMorton::at(actor).set_unk_7b8(0);
    DaObjMorton::at(actor).set_unk_7b9(0);
    DaObjMorton::at(actor).set_unk_7bc(0);
    DaObjMorton::at(actor).set_unk_7c0(0);
    DaObjMorton::at(actor).set_effect(0x8031_0ED8);
    DaObjMorton::at(actor).set_unk_7c4(0);
    DaObjMorton::at(actor).set_unk_668(0);
    DaObjMorton::at(actor).set_unk_66c(0);
    actor
}

/// Reacts to a player landing on, or leaving, the Morton pillar.
///
/// # Original
/// - Ghidra: `FUN_80715A60` at `0x80715a60` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715a60_FUN_80715a60.c`
///
/// # Arguments
/// * `param_1` - pillar object.
/// * `player` - the player actor that triggered the event.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the player's byte at `+0x38C` is `1`, tests `0x80056CF0(player, 0x1D)`,
/// arms the pillar through [`arm_pillar_dent_80715f20`] and reports the event with
/// `0x80056370(player, pillar, 3)`. Otherwise, for actor kind `0xFE` with a
/// non-zero byte at `+0xED8`, it tests virtual `+0x14` on the object at
/// `+0x5F8` and arms the pillar with mode `0` or `1`.
///
/// # Safety
/// `player` must be a live actor and the pillar's `+0x5F8` object valid.
///
/// # Confidence
/// medium - the branches and calls are literal; the meaning of the `0x1D` query
/// and kind `0xFE` is `// unknown:`.
pub unsafe fn react_to_player_contact_80715a60(actor: usize, player: usize) {
    if DActor::at(player).kind() == 1 {
        if abi_call2!(0x8005_6CF0, player, 0x1D) != 0 {
            platform::in_frame(crate::platform::rel(0x8071_5F20u32), || arm_pillar_dent_80715f20(actor, 1));
        }
        abi_call3!(0x8005_6370, player, actor, 3);
    } else if FBase::at(player).profile_name() == 0xFE
        && DActor::at(player).unk_ed8() != 0
    {
        let holder = DActor::at(player).unk_5f8() as usize;
        let armed = vmethod0(holder, 0x14);
        platform::in_frame(crate::platform::rel(0x8071_5F20u32), || arm_pillar_dent_80715f20(actor, if armed == 0 { 0 } else { 1 }));
    }
}

/// Per-frame state of the Morton pillar.
///
/// # Original
/// - Ghidra: `FUN_80715C90` at `0x80715c90` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715c90_FUN_80715c90.c`
///
/// # Arguments
/// * `actor` - live pillar object; height `+0xB0`, base `+0x670`, state
///   `+0x694`, flag `+0x698`, interface `+0x394`, timer `+0x7C4`, particle block
///   `+0x550`.
///
/// # Returns
/// `1`, matching the C.
///
/// # Side effects
/// Writes `0` or `1` at `+0x698` from the height/base compare, and when the state
/// word equals `0x807CCD30` decrements `+0x7C4` and runs virtual `+0x10` on the
/// interface before stepping `0x8007FDA0` on `+0x550`; otherwise it only steps
/// `0x8007FDA0`.
///
/// # Safety
/// `actor` must be live and the interface vtable valid.
///
/// # Confidence
/// medium - every compare and store is literal; the two field roles are
/// `// inferred:` from the branch structure.
pub unsafe fn update_pillar_state_80715c90(actor: usize) -> u32 {
    if DBaseActor::at(actor).pos().y()
        > (DaObjMorton::at(actor).floor_y() + platform::read_f32(crate::platform::rel(0x807C_CCB4)))
            - platform::read_f32(crate::platform::rel(0x807C_CD50))
    {
        DaObjMorton::at(actor).set_unk_698(1);
    } else {
        DaObjMorton::at(actor).set_unk_698(0);
    }
    if DaObjMorton::at(actor).unk_694() == platform::read_f32(crate::platform::rel(0x807C_CD30)) {
        let timer = DaObjMorton::at(actor).unk_7c4();
        if timer != 0 {
            DaObjMorton::at(actor).set_unk_7c4(timer - 1);
        }
        vmethod0(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10);
        abi_call1!(0x8007_FDA0, actor + DaObjMorton::OFFSET_BG_COLLISION);
    } else {
        abi_call1!(0x8007_FDA0, actor + DaObjMorton::OFFSET_BG_COLLISION);
    }
    1
}

/// Rebuilds the Morton pillar matrix with a fixed three-angle rotation.
///
/// # Original
/// - Ghidra: `FUN_80715DA0` at `0x80715da0` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715da0_FUN_80715da0.c`
///
/// # Arguments
/// * `actor` - live pillar object; position `+0xAC..+0xB4`, matrix `+0x7C`,
///   model holder `+0x544`, root `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the position matrix with `0x801C0BD0`, builds a second matrix from the
/// constants `0x807CCD30`/`0x807CCD44`/`0x807CCD30`, multiplies with
/// `0x801C0540` and binds through `0x8016A170`/`0x8016A150`.
///
/// # Safety
/// `actor` must be live and the model holder constructed.
///
/// # Confidence
/// high - the call sequence and the three constants are literal.
pub unsafe fn rebuild_pillar_matrix_80715da0(actor: usize) {
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor).pos().x(),
        DBaseActor::at(actor).pos().y(),
        DBaseActor::at(actor).pos().z(),
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    let mut rotation = crate::platform::GuestLocal::new( [0u32; 13]);
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(crate::platform::rel(0x807C_CD30)),
        platform::read_f32(crate::platform::rel(0x807C_CD44)),
        platform::read_f32(crate::platform::rel(0x807C_CD30)),
        rotation.as_mut_ptr() as u32,
    );
    abi_call3!(
        0x801C_0540,
        actor + DBaseActor::OFFSET_MATRIX,
        rotation.as_mut_ptr() as u32,
        actor + DBaseActor::OFFSET_MATRIX
    );
    abi_call2!(0x8016_A170, actor + DaObjMorton::OFFSET_MODEL, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + DaObjMorton::OFFSET_MODEL, actor + DBaseActor::OFFSET_SCALE);
}

/// Spawns the `Wm_mo_pillarhit` effect at the pillar position.
///
/// # Original
/// - Ghidra: `FUN_80715ED0` at `0x80715ed0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715ed0_FUN_80715ed0.c`
///
/// # Arguments
/// * `actor` - live pillar object; position `+0xAC..+0xB4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016C890` with the name `Wm_mo_pillarhit` (`0x80807640`), a
/// three-float position and two zero arguments.
///
/// # Safety
/// `actor` must be live and the effect system initialised.
///
/// # Confidence
/// high - the name pointer and the argument list are literal.
pub unsafe fn spawn_pillar_hit_effect_80715ed0(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        DBaseActor::at(actor as usize).pos().x().to_bits(),
        DBaseActor::at(actor as usize).pos().y().to_bits(),
        DBaseActor::at(actor as usize).pos().z().to_bits(),
    ]);
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x8080_7640u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Arms the Morton pillar's shatter state and spawns its two sub-effects.
///
/// # Original
/// - Ghidra: `FUN_80715F20` at `0x80715f20` (400 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715f20_FUN_80715f20.c`
///
/// # Arguments
/// * `actor` - live pillar object; effect slots `+0x668`/`+0x66C`, timers
///   `+0x674`/`+0x684`, base height `+0x670`.
/// * `mode` - `0` for the lower/standard variant, non-zero for the alternate.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queues sound `0x573` through `0x8006A4B0` + `0x80198C30`, returns early when
/// both pane tests (`0x8082FAE0`, `0x8082FE60`) fail, fills the `+0x674` record
/// with the constants `0x807CCCCC`/`0x807CCCD0` (or `0x807CCCDC`/
/// `0x807CCCE0`) and the height `+0x670 + 0x807CCCD8` (or `+0x807CCCE8`),
/// dispatches class virtual `+0xD4` with `0x8082FDA0`, then arms both effect
/// slots through [`start_pillar_state_807160b0`].
///
/// # Safety
/// `actor` must be live, its interface valid and both `+0x668`/`+0x66C` slots
/// null or live objects.
///
/// # Confidence
/// medium - all calls, stores and constants are literal; the pane names and the
/// `+0x674` record fields are `// unknown:`.
pub unsafe fn arm_pillar_dent_80715f20(actor: usize, mode: i32) {
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    // 0x80715F54: the sound object is loaded before the conversion.
    let sound = platform::read_u32(0x8042_9D60);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + DBaseActor::OFFSET_POS);
    abi_call4!(
        0x8019_8C30,
        sound,
        0x573,
        sample.as_ptr() as u32,
        0
    );
    let view = vmethod0(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28) as usize;
    if vmethod1(view, 0x14, crate::platform::rel(0x8082_FAE0)) == 0 {
        let view = vmethod0(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28) as usize;
        if vmethod1(view, 0x14, crate::platform::rel(0x8082_FE60)) == 0 {
            return;
        }
    }
    if mode == 0 {
        DaObjMorton::at(actor).set_unk_674(platform::read_u32(crate::platform::rel(0x807C_CCCC)));
        DaObjMorton::at(actor).set_unk_678(platform::read_u32(crate::platform::rel(0x807C_CCD0)));
        DaObjMorton::at(actor).set_unk_67c(3);
        DaObjMorton::at(actor).set_dent_floor_y(DaObjMorton::at(actor).floor_y() + platform::read_f32(crate::platform::rel(0x807C_CCD8)));
    } else {
        DaObjMorton::at(actor).set_unk_674(platform::read_u32(crate::platform::rel(0x807C_CCDC)));
        DaObjMorton::at(actor).set_unk_678(platform::read_u32(crate::platform::rel(0x807C_CCE0)));
        DaObjMorton::at(actor).set_unk_67c(3);
        DaObjMorton::at(actor).set_dent_floor_y(DaObjMorton::at(actor).floor_y() + platform::read_f32(crate::platform::rel(0x807C_CCE8)));
    }
    let dispatch = actor_method(actor, 0xD4);
    abi_call2!(dispatch, actor, crate::platform::rel(0x8082_FDA0u32));
    for index in 0..2 {
        let slot = platform::read_u32(actor + DaObjMorton::OFFSET_UNK_668 + index * 4) as usize;
        if slot != 0 {
            platform::in_frame(crate::platform::rel(0x8071_60B0u32), || start_pillar_state_807160b0(slot, mode));
        }
    }
}

/// Arms one of the two Morton pillar sub-effects.
///
/// # Original
/// - Ghidra: `FUN_807160B0` at `0x807160b0` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807160b0_FUN_807160b0.c`
///
/// # Arguments
/// * `effect` - live sub-effect object; record `+0x684`, height `+0x670`.
/// * `mode` - `0` for the standard offsets, non-zero for the alternate.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Returns unless the effect's pane test (`0x8082FAE0`) succeeds, then fills the
/// `+0x684` record with `0x807CCCEC`/`0x807CCCF0` (or `0x807CCCFC`/
/// `0x807CCD00`) and `+0x670 + 0x807CCCF8` (or `+0x807CCD08`), and dispatches
/// class virtual `+0xD4` with `0x8082FE60`.
///
/// # Safety
/// `effect` must be live with a valid interface and class vtable.
///
/// # Confidence
/// medium - all calls and constants are literal; the pane name and the record
/// fields are `// unknown:`.
pub unsafe fn start_pillar_state_807160b0(effect: usize, mode: i32) {
    let view = vmethod0(effect + Rec807160b0Effect::OFFSET_UNK_394, 0x28) as usize;
    if vmethod1(view, 0x14, crate::platform::rel(0x8082_FAE0)) == 0 {
        return;
    }
    if mode == 0 {
        Rec807160b0Effect::at(effect).set_unk_684(platform::read_u32(crate::platform::rel(0x807C_CCEC)));
        Rec807160b0Effect::at(effect).set_unk_688(platform::read_u32(crate::platform::rel(0x807C_CCF0)));
        Rec807160b0Effect::at(effect).set_unk_68c(3);
        Rec807160b0Effect::at(effect).set_unk_690(Rec807160b0Effect::at(effect).unk_670() + platform::read_f32(crate::platform::rel(0x807C_CCF8)));
    } else {
        Rec807160b0Effect::at(effect).set_unk_684(platform::read_u32(crate::platform::rel(0x807C_CCFC)));
        Rec807160b0Effect::at(effect).set_unk_688(platform::read_u32(crate::platform::rel(0x807C_CD00)));
        Rec807160b0Effect::at(effect).set_unk_68c(3);
        Rec807160b0Effect::at(effect).set_unk_690(Rec807160b0Effect::at(effect).unk_670() + platform::read_f32(crate::platform::rel(0x807C_CD08)));
    }
    let dispatch = ptr_at((Rec807160b0Effect::at(effect).unk_60() as usize) + 0xD4);
    abi_call2!(dispatch, effect, crate::platform::rel(0x8082_FE60u32));
}

// ---------------------------------------------------------------------------
// `boss_morton_ashiba` pillar tail (0x80715E20..0x807168F0)
// ---------------------------------------------------------------------------
//
// These bodies continue the `0x7C8`-byte Morton pillar whose constructor is
// [`da_obj_morton_da_obj_morton_c`] and whose loader is [`load_morton_model_80715930`]. `+0x544` is the model,
// `+0x634`/`+0x638` the magic holder and its binding, `+0x644` the animation
// block, `+0x670` the base height, `+0x680` the armed height, `+0x6D4`/`+0x6D6`
// the current/target angle pair and `+0x7C4` a halfword counter. The E8-vector at
// `+0xE8` is the pillar's scale. `0x8082FAE0`, `0x8082FC60`, `0x8082FD20` and
// `0x8082FDE0` are its state descriptors; their names stay `// unknown:`.

/// Writes the `+0x664` mode byte into the model's `0x8000D5B0` record and
/// advances the model.
///
/// # Original
/// - Ghidra: `FUN_80715e20` at `0x80715E20` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715e20_FUN_80715e20.c`
///
/// # Arguments
/// * `actor` - live Morton pillar.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Reads the model record with `0x8000D5B0`, replaces its low byte with `+0x664`,
/// writes it back with `0x80168880` and calls the model's virtual `+0x14`.
///
/// # Safety
/// `actor` and its `+0x544` model must be live.
///
/// # Confidence
/// high - the merge, the byte source and the three calls are literal.
pub unsafe fn write_mode_byte_80715e20(actor: usize) -> u32 {
    let mut record = crate::platform::GuestLocal::<u32>::new( 0u32);
    abi_call4!(
        0x8000_D5B0,
        (record.as_mut_ptr() as *mut u32) as u32,
        actor + DaObjMorton::OFFSET_MODEL,
        0,
        2
    );
    // observed: `CONCAT31` keeps the upper three bytes and replaces the low one.
    *record = (*record & 0xFFFF_FF00) | DaObjMorton::at(actor).unk_664() as u32;
    abi_call5!(
        0x8016_8880,
        actor + DaObjMorton::OFFSET_MODEL,
        0,
        2,
        (record.as_ptr() as *const u32) as u32,
        0
    );
    vmethod0(actor + DaObjMorton::OFFSET_MODEL, 0x14);
    1
}

/// Lifts the pillar to its base height plus `16.0` and restarts its binding.
///
/// # Original
/// - Ghidra: `FUN_80716240` at `0x80716240` (140 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80716240_FUN_80716240.c`
///
/// # Arguments
/// * `actor` - live Morton pillar.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the `+0x634` handle into the animation binding at `+0x638`, sets the
/// height to `+0x670 + 16.0` (`0x807CCD0C`), binds the model, calls the model's
/// virtual `+0x18` and starts frame `1.0` (`0x807CCD34`) with `0x80167B40`.
///
/// # Safety
/// `actor`, its model and its `+0x638` binding must be live.
///
/// # Confidence
/// high - the handle, the height constant and the call order are literal.
pub unsafe fn da_obj_morton_initialize_state_demo_wait(actor: usize) {
    let mut handle = crate::platform::GuestLocal::new( [DaObjMorton::at(actor as usize).unk_634()]);
    DBaseActor::at(actor as usize).pos().set_y(DaObjMorton::at(actor as usize).floor_y() + platform::read_f32(crate::platform::rel(0x807C_CD0C)));
    abi_call5!(
        0x8016_7800,
        actor + DaObjMorton::OFFSET_TEX_SRT_ANIM,
        actor + DaObjMorton::OFFSET_MODEL,
        handle.as_mut_ptr() as u32,
        0,
        0
    );
    vmethod1(actor + DaObjMorton::OFFSET_MODEL, 0x18, (actor + DaObjMorton::OFFSET_TEX_SRT_ANIM) as u32);
    call_f32_u32x2(
        0x8016_7B40,
        platform::read_f32(crate::platform::rel(0x807C_CD34)),
        (actor + DaObjMorton::OFFSET_TEX_SRT_ANIM) as u32,
        0,
    );
}

/// Runs one virtual step on the model and one on its binding.
///
/// # Original
/// - Ghidra: `FUN_807162e0` at `0x807162E0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807162e0_FUN_807162e0.c`
///
/// # Arguments
/// * `actor` - live Morton pillar.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Virtual `+0x1C` on `+0x544`, then virtual `+0x14` on `+0x638`.
///
/// # Safety
/// Both objects must expose those slots.
///
/// # Confidence
/// high - two literal virtual calls.
pub unsafe fn da_obj_morton_execute_state_demo_wait(actor: usize) {
    vmethod0(actor + DaObjMorton::OFFSET_MODEL, 0x1C);
    vmethod0(actor + DaObjMorton::OFFSET_TEX_SRT_ANIM, 0x14);
}

/// Shrinks the pillar with its lift height and clamps it once the rise is over.
///
/// The scale written at `+0xEC` is `(600 - h)^2 * 300 / 600^2` clamped to `15.9`
/// (`h` is the halfword at `+0x7C4`). The body then runs the generic update
/// `0x800955F0` and, when the pillar would sink past `+0x670 + 160.0`, clamps the
/// height and switches to state `0x8082FC60`.
///
/// # Original
/// - Ghidra: `FUN_807164b0` at `0x807164B0` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807164b0_FUN_807164b0.c`
///
/// # Arguments
/// * `actor` - live Morton pillar; scale vector at `+0xE8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, calls `0x800955F0`, writes `+0xB0` and dispatches the
/// class state slot `+0xD4`.
///
/// # Safety
/// `actor` and its class vtable must be live.
///
/// # Confidence
/// medium - the arithmetic and constants (`600.0`, `300.0`, `15.9`, `160.0`) are
/// literal; `0x800955F0` receives the actor by inference from the field use.
pub unsafe fn da_obj_morton_execute_state_attack_side(actor: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_CD30));
    let span = platform::read_f32(crate::platform::rel(0x807C_CCB8));
    let height = DaObjMorton::at(actor as usize).unk_7c4() as i32 as f32;
    let mut scale = (span - height) * (span - height) * platform::read_f32(crate::platform::rel(0x807C_CCA8))
        / (span * span);
    let limit = platform::read_f32(crate::platform::rel(0x807C_CD54));
    if limit < scale {
        scale = limit;
    }
    DBaseActor::at(actor as usize).speed().set_x(zero);
    DBaseActor::at(actor as usize).speed().set_y(scale);
    DBaseActor::at(actor as usize).speed().set_z(zero);

    abi_call1!(0x8009_55F0, actor);

    let floor = DaObjMorton::at(actor as usize).floor_y() + platform::read_f32(crate::platform::rel(0x807C_CCB4));
    if floor < DBaseActor::at(actor as usize).pos().y() {
        DBaseActor::at(actor as usize).pos().set_y(floor);
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_FC60u32));
    }
}

/// Clamps the pillar at its base height and arms state `0x8082FAE0`.
///
/// # Original
/// - Ghidra: `FUN_807166b0` at `0x807166B0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807166b0_FUN_807166b0.c`
///
/// # Arguments
/// * `actor` - live Morton pillar.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800955F0`, raises `+0xB0` to `+0x670` when it sank below, and
/// dispatches state `0x8082FAE0`.
///
/// # Safety
/// `actor` and its class vtable must be live.
///
/// # Confidence
/// medium - the comparison, the clamp and the state id are literal; the lost
/// receiver of `0x800955F0` is supplied from the surrounding fields.
pub unsafe fn da_obj_morton_execute_state_attack_side_en(actor: usize) {
    // observed: Ghidra prints `func_0x800955f0();`; the update body operates on
    // the same actor whose height is tested next.
    abi_call1!(0x8009_55F0, actor);
    if DBaseActor::at(actor as usize).pos().y() < DaObjMorton::at(actor as usize).floor_y() {
        DBaseActor::at(actor as usize).pos().set_y(DaObjMorton::at(actor as usize).floor_y());
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_FAE0u32));
    }
}

/// Raises the pillar by `160.0` at most and arms state `0x8082FD20`.
///
/// # Original
/// - Ghidra: `FUN_80716750` at `0x80716750` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80716750_FUN_80716750.c`
///
/// # Arguments
/// * `actor` - live Morton pillar.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800955F0`, clamps `+0xB0` at `+0x670 + (-22.0)` (`0x807CCCC8`) and
/// dispatches state `0x8082FD20`.
///
/// # Safety
/// `actor` and its class vtable must be live.
///
/// # Confidence
/// medium - the offset constant, clamp and state id are literal; the lost
/// receiver of `0x800955F0` is supplied from the surrounding fields.
pub unsafe fn da_obj_morton_execute_state_attack_center(actor: usize) {
    abi_call1!(0x8009_55F0, actor);
    let ceiling = DaObjMorton::at(actor as usize).floor_y() + platform::read_f32(crate::platform::rel(0x807C_CCC8));
    if DBaseActor::at(actor as usize).pos().y() < ceiling {
        DBaseActor::at(actor as usize).pos().set_y(ceiling);
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_FD20u32));
    }
}

/// Sinks the pillar to its base height and arms state `0x8082FAE0`.
///
/// Mirror image of [`da_obj_morton_execute_state_attack_side_en`]: it triggers when the pillar is *above* `+0x670`.
///
/// # Original
/// - Ghidra: `FUN_80716860` at `0x80716860` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80716860_FUN_80716860.c`
///
/// # Arguments
/// * `actor` - live Morton pillar.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800955F0`, lowers `+0xB0` to `+0x670` and dispatches state
/// `0x8082FAE0`.
///
/// # Safety
/// `actor` and its class vtable must be live.
///
/// # Confidence
/// medium - the reversed comparison, the clamp and the state id are literal; the
/// lost receiver of `0x800955F0` is supplied from the surrounding fields.
pub unsafe fn da_obj_morton_execute_state_attack_center_en(actor: usize) {
    abi_call1!(0x8009_55F0, actor);
    if DaObjMorton::at(actor as usize).floor_y() < DBaseActor::at(actor as usize).pos().y() {
        DBaseActor::at(actor as usize).pos().set_y(DaObjMorton::at(actor as usize).floor_y());
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_FAE0u32));
    }
}

/// Sinks the pillar to its armed height `+0x680` and arms state `0x8082FDE0`.
///
/// # Original
/// - Ghidra: `FUN_807168f0` at `0x807168F0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807168f0_FUN_807168f0.c`
///
/// # Arguments
/// * `actor` - live Morton pillar; `+0x680` is the height armed by
///   [`arm_pillar_dent_80715f20`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800955F0`, raises `+0xB0` to `+0x680` and dispatches state
/// `0x8082FDE0`.
///
/// # Safety
/// `actor` and its class vtable must be live.
///
/// # Confidence
/// medium - the field, the clamp and the state id are literal; the lost receiver
/// of `0x800955F0` is supplied from the surrounding fields.
pub unsafe fn da_obj_morton_execute_state_dent(actor: usize) {
    abi_call1!(0x8009_55F0, actor);
    if DBaseActor::at(actor as usize).pos().y() < DaObjMorton::at(actor as usize).dent_floor_y() {
        DBaseActor::at(actor as usize).pos().set_y(DaObjMorton::at(actor as usize).dent_floor_y());
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_FDE0u32));
    }
}

/// Initialises a jump/launch: clears velocity, arms a timer, emits sound and camera.
///
/// Zeroes the three velocity floats at `+0xE8`, sets the `u16` timer at `+0x7C4`
/// to `20`, runs [`spawn_pillar_hit_effect_80715ed0`], copies `this+0xAC` into a stack vector and
/// emits one positional sound (id `1397`) plus one camera/rumble event.
///
/// # Original
/// - Ghidra: `FUN_80716590` at `0x80716590` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80716590_FUN_80716590.c`
///
/// # Arguments
/// * `this` - actor: velocity `+0xE8`, position `+0xAC`, timer `+0x7C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four calls (`spawn_pillar_hit_effect_80715ed0`, a three-float copy, the sound emitter and the
/// camera event) plus four stores.
///
/// # Safety
/// `this` must be a live actor; the BSS sound and camera cells must be
/// initialised.
///
/// # Confidence
/// medium - every store, both ids and all four calls are literal; the roles of
/// the two BSS unit cells and of ids `1397`/`1` are inferred.
pub unsafe fn da_obj_morton_initialize_state_attack_side_wait(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_CD30)); // observed: 0.0
    DBaseActor::at(this as usize).speed().set_x(zero);
    DBaseActor::at(this as usize).speed().set_y(zero);
    DBaseActor::at(this as usize).speed().set_z(zero);
    DaObjMorton::at(this as usize).set_unk_7c4(20); // observed: `li r0,20` / `sth`
    platform::in_frame(crate::platform::rel(0x8071_5ED0u32), || spawn_pillar_hit_effect_80715ed0(this));

    // observed: 0x8006A4B0(&dst[3], this+0xAC) copies three floats.
    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    let sound = ptr_at(0x8042_9D60); // 807165D0, before the conversion
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    // unknown: 0x80198C30(sound_unit, 1397, &vec3, 0) emits a positional sound.
    abi_call4!(
        0x8019_8C30,
        sound,
        0x575,
        sample.as_ptr() as u32,
        0
    );
    // unknown: 0x800D8C60(camera_unit, 0, 1, 0, 0) pushes a camera event.
    abi_call5!(0x800D_8C60, ptr_at(0x8042_A008), 0, 1, 0, 0);
}

/// Sinks the pillar to its armed height `+0x670` and arms state `0x8082FAE0`.
///
/// Byte-identical to [`da_obj_morton_execute_state_attack_center_en`]; the only difference between the two
/// copies is their address. Mirror image of [`da_obj_morton_execute_state_attack_side_en`], which triggers
/// while the pillar is *below* `+0x670`.
///
/// # Original
/// - Ghidra: `FUN_807169e0` at `0x807169E0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807169e0_FUN_807169e0.c`
///
/// # Arguments
/// * `actor` - live Morton pillar; `+0x670` is its base height (the field
///   [`arm_pillar_dent_80715f20`] reads when it arms `+0x680`), `+0xB0` the current height.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800955F0(actor)`, lowers `+0xB0` to `+0x670` and dispatches state
/// `0x8082FAE0` through class slot `+0xD4`.
///
/// # Safety
/// `actor` and its class vtable at `+0x60` must be live.
///
/// # Confidence
/// medium - the reversed `fcmpo`/`bc 4,1` test, the clamp and the state id
/// `0x8082FAE0` are literal; the lost receiver of `0x800955F0` is supplied
/// from the fields the same body tests, as in [`da_obj_morton_execute_state_attack_center_en`].
pub unsafe fn da_obj_morton_execute_state_dent_en(actor: usize) {
    // observed: Ghidra prints `func_0x800955f0();`; the raw words leave r3
    // holding the actor that is tested on the next instruction pair.
    abi_call1!(0x8009_55F0, actor);
    if DaObjMorton::at(actor as usize).floor_y() < DBaseActor::at(actor as usize).pos().y() {
        DBaseActor::at(actor as usize).pos().set_y(DaObjMorton::at(actor as usize).floor_y());
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_FAE0u32));
    }
}

/// Sinks the pillar to its armed height `+0x690` and arms state `0x8082FEA0`.
///
/// Twin of [`da_obj_morton_execute_state_dent_en`] with the second armed height, and the sink-direction
/// counterpart of [`da_obj_morton_execute_state_dent`] (`+0x680` -> `0x8082FDE0`, which *raises*
/// instead).
///
/// # Original
/// - Ghidra: `FUN_80716a70` at `0x80716A70` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80716a70_FUN_80716a70.c`
///
/// # Arguments
/// * `actor` - live Morton pillar; `+0x690` is the second armed height,
///   `+0xB0` the current height.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800955F0(actor)`, lowers `+0xB0` to `+0x690` and dispatches state
/// `0x8082FEA0` through class slot `+0xD4`.
///
/// # Safety
/// `actor` and its class vtable at `+0x60` must be live.
///
/// # Confidence
/// medium - the `40810024` (`bc 4,1`) test, the `+0x690` field, the clamp and
/// the state id `0x8082FEA0` (`lis 0x8083` + `addi -0x160`) are literal; the
/// lost receiver of `0x800955F0` is supplied as in [`da_obj_morton_execute_state_dent_en`].
pub unsafe fn da_obj_morton_execute_state_bulge(actor: usize) {
    // observed: same lost `this` as da_obj_morton_execute_state_dent_en.
    abi_call1!(0x8009_55F0, actor);
    if DaObjMorton::at(actor as usize).bulge_limit_y() < DBaseActor::at(actor as usize).pos().y() {
        DBaseActor::at(actor as usize).pos().set_y(DaObjMorton::at(actor as usize).bulge_limit_y());
        let dispatch = actor_method(actor, 0xD4);
        abi_call2!(dispatch, actor as u32, crate::platform::rel(0x8082_FEA0u32));
    }
}

/// Raises the actor's height field to its recorded ceiling and fires an event.
///
/// # Original
/// - Ghidra: `FUN_80716b60` at `0x8071_6B60` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80716b60_FUN_80716b60.c`
///
/// # Arguments
/// * `this` - live actor; height `+0xB0`, ceiling `+0x670`, vtable `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the shared per-frame helper `0x8009_55F0(this)`; when the height is
/// below the ceiling it stores the ceiling over `+0xB0` and dispatches the
/// actor virtual slot `0xD4` with the event token `0x8082_FAE0`.
///
/// # Safety
/// `this` must be a live actor whose `+0x60` vtable resolves slot `0xD4`.
///
/// # Confidence
/// high - `fcmpo` + `bc 4,0` give the `<` test, both `lfs` offsets and the
/// `0x8082_FAE0` (`lis 0x8083` / `addi -1312`) token were read from the raw
/// words; `r3` is unchanged between the prologue and the first `bl`, so the
/// helper takes `this`.
pub unsafe fn da_obj_morton_execute_state_bulge_en(this: usize) {
    abi_call1!(0x8009_55F0, this);
    // observed: the ceiling at +0x670 is the shipped clamp value; its meaning
    // is // unknown: beyond "height limit".
    let ceiling = DaObjMorton::at(this as usize).floor_y();
    if DBaseActor::at(this as usize).pos().y() < ceiling {
        DBaseActor::at(this as usize).pos().set_y(ceiling);
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_FAE0));
    }
}


/// Allocates the `0x7C8`-byte Morton pillar object and constructs it.
///
/// # Original
/// - Ghidra: `FUN_80715810` at `0x80715810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80715810_FUN_80715810.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the constructor result is discarded.
///
/// # Side effects
/// Requests `0x7C8` bytes from `0x801628C0` and calls [`da_obj_morton_da_obj_morton_c`] when the
/// allocation succeeds.
///
/// # Safety
/// The heap must be initialised.
///
/// # Confidence
/// high - the size, the guard and the call are literal.
pub unsafe fn da_obj_morton_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x7C8);
    if object != 0 {
        platform::in_frame(crate::platform::rel(0x8071_5840u32), || da_obj_morton_da_obj_morton_c(object as usize));
    }
    object as usize // r3: the new actor (the constructor returns it), or 0
}

/// Destroys a registered object and optionally frees its storage.
///
/// # Original
/// - Ghidra: `FUN_80717960` at `0x8071_7960` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717960_FUN_80717960.c`
///
/// # Arguments
/// * `object` - registered object, or 0.
/// * `free` - free flag; only a positive value releases the storage.
///
/// # Returns
/// `object` unchanged, matching the C's `return param_1`.
///
/// # Side effects
/// Calls `0x8015_F800(object, 0)` and, when `free > 0`, `0x802B_9280(object)`.
///
/// # Safety
/// `object` must be null or a live object owned by the allocator.
///
/// # Confidence
/// high - the null guard, the `0x8015_F800`/`0x802B_9280` pair and the
/// `free > 0` test are literal, and the body is byte-for-byte the registered
/// state-destructor template already translated as [`destruct_and_free_when_flagged_80650980`] and
/// [`destroy_state_object_80714150`].
pub unsafe fn destroy_registered_object_80717960(object: usize, free: i32) -> usize {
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
/// - Ghidra: `FUN_80717a80` at `0x80717A80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717a80_FUN_80717a80.c`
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
/// - Ghidra: `FUN_80717a80` at `0x80717A80` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717a80_FUN_80717a80.c`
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
pub unsafe fn call_interface_slot_18_80717a80(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80717ab0` at `0x80717AB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717ab0_FUN_80717ab0.c`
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
/// - Ghidra: `FUN_80717ab0` at `0x80717AB0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80717ab0_FUN_80717ab0.c`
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
pub unsafe fn call_interface_slot_24_80717ab0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
