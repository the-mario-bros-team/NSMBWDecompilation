//! Class daEnPataMet_c: the winged Met enemy (Para Beetle), with models met_pata and met_pataBig selected by variant.
//! Its only state is Move (StateID_Move), run each frame by da_en_pata_met_execute_state_move.
//! Contact: para_beetle_update_contacts_and_height_snap_80ae0d30 sweeps the contact lists (the second and third only for variant 1) into a hit mask; para_beetle_handle_player_contact_80ae0b30 reacts to each touching player (knock-back speeds, sound, clip phase, timer).
//! Body clip phases are wait, ridden and rise; para_beetle_set_phase_anim_80ae06d0 binds them. With no contact, the height snaps to the target height under the snap latch.
//! Sweat effect and sounds: para_beetle_construct_actor_3c_above_players_80ae0780 emits the effect, para_beetle_step_contact_count_and_play_sound_80ae0880 plays the per-slot sounds, para_beetle_clear_stale_contact_slots_80ae0a20 clears stale slots.
//! Start at da_en_pata_met_execute_state_move for movement and para_beetle_update_contacts_and_height_snap_80ae0d30 for contacts; para_beetle_create_body_model_80ae0560 builds the model and alloc_pata_kuribo_actor constructs the object.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl80B30CF8, Tbl80B5FAC0, Tbl80B5FAF8, Tbl80B5FB00, Tbl80B5FB28, Tbl80B76E98};
use crate::game::enemies::*;
use crate::game::layouts::{DaEnPataMet};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor, EffectManager};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_0: usize = W89_F32_ZERO_BODY;
const STR_WAIT: usize = W89_STR_WAIT;
const F_1: usize = W89_F32_ONE_BODY;
const F_NEG_1_25: usize = 0x80B3_0D18;
const F_NEG_1: usize = 0x80B3_0D1C;
const F_NEG_0_5: usize = 0x80B3_0D14;
const F_NEG_1_875: usize = 0x80B3_0D0C;
const F_NEG_1_5: usize = 0x80B3_0D10;
const F_0_0625: usize = 0x80B3_0D20;
const F_8: usize = 0x80B3_0C34;
const F_NEG_0_0625: usize = 0x80B3_0D24;
const F_0_5: usize = 0x80B3_0D28;
const F_8_2: usize = 0x80B3_0C38;
const STR_WM_EN_PATAMETSWEAT: usize = W89_STR_PATAMETSWEAT;
const F_2: usize = W153_F32_80B30D04;

/// `daPlBase_c::onStatus( int )`.
const DA_PL_BASE_ON_STATUS: usize = 0x8005_6C70;


/// Moves the enemy for one frame of its Move state. It adds the gravity field to the vertical
/// speed, clamps that speed to the speed limit in the direction gravity pulls, runs the base
/// position step and the contact sweep, then steps the body model's holder through its update slot.
///
/// # Original
/// - Ghidra: `FUN_80ae1080` at `0x80AE1080` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1080_FUN_80ae1080.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - body actor; speed `+0xEC`, limit `+0xF8`, acceleration
///   `+0x114`, holder `+0x548`.
///
/// # Side effects
/// Steps the speed, runs the base step and the contact handler, and commits the
/// matrix.
///
/// # Safety
/// `actor` must be live and the `+0x548` holder's slot `+0x1C` callable.
///
/// # Confidence
/// high - the clamp, the three calls and the slot dispatch are literal.
pub unsafe fn da_en_pata_met_execute_state_move(actor: usize) {
    let met = DaEnPataMet::at(actor);
    let body = DBaseActor::at(actor);
    let acceleration = body.gravity();
    let mut speed = body.speed().y() + acceleration;
    if acceleration < ro_f32(F_0) {
        if speed < body.speed_target().y() {
            speed = body.speed_target().y();
        }
    } else if body.speed_target().y() < speed {
        speed = body.speed_target().y();
    }
    body.speed().set_y(speed);

    call1(D_BASE_ACTOR_POS_MOVE, actor as u32);
    crate::platform::in_frame(rel(0x80AE_0D30u32), || para_beetle_update_contacts_and_height_snap_80ae0d30(actor));
    invoke_slot(met.model_addr() as usize, 0x1C);
}


/// Destroys one enemy object. It runs the object's release step and returns the block to the
/// allocator only when the free flag is positive. The object pointer is returned unchanged, and a
/// null object is returned as is.
///
/// # Original
/// - Ghidra: `FUN_80ae1430` at `0x80AE1430` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1430_FUN_80ae1430.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` - `this` pointer; may be null.
/// * `free` - non-zero to return the block to the allocator.
///
/// # Returns
/// The `object` pointer, as the C++ ABI expects.
///
/// # Side effects
/// Releases sub-objects and may free the block.
///
/// # Safety
/// `object` must be null or the live object built by [`da_en_pata_c_class_init`].
///
/// # Confidence
/// high - both calls, the null guard and the return are literal.
pub unsafe fn s_f_state_virtual_id_da_en_pata_met_destruct(object: usize, free: i32) -> usize {
    if object != 0 {
        call2(S_STATE_ID_DT, object as u32, 0);
        if free > 0 {
            call1(DL, object as u32);
        }
    }
    object
}

/// Deleting-destructor forwarder. It hands the teardown to the enemy's embedded interface and
/// passes the free flag through.
///
/// # Original
/// - Ghidra: `FUN_80ae1550` at `0x80AE1550` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1550_FUN_80ae1550.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word, duplicated in both argument slots by the
///   original compiler output.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of the `0xAB0`-byte class.
///
/// # Confidence
/// high - the three-argument forward is the whole function.
pub unsafe fn s_f_state_id_da_en_pata_met_execute_state(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x18);
}

/// Second deleting-destructor forwarder, the same as the one above but through a different entry of
/// the embedded interface.
///
/// # Original
/// - Ghidra: `FUN_80ae1580` at `0x80AE1580` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae1580_FUN_80ae1580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `this` pointer.
/// * `free` - the ABI flag word.
///
/// # Side effects
/// Delegates teardown to `0x802DCBFC`.
///
/// # Safety
/// `actor` must be a live object of the `0xAB0`-byte class.
///
/// # Confidence
/// high - byte-for-byte the same call as `0x80AE1550`.
pub unsafe fn s_f_state_id_da_en_pata_met_finalize_state(actor: usize, free: u32) {
    crate::game::bases::interface_call_thunk::<u32>(actor as usize, free, 0x24);
}


/// Builds the body model when the enemy is created. It creates the heap loader, looks up the
/// resource and the model for the current variant, binds the model and its wait animation, applies
/// the animation frame taken from the anm frame field, and adjusts the loader's frame heap.
///
/// # Original
/// - Ghidra: `FUN_80ae0560` at `0x80AE0560` (364 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0560_FUN_80ae0560.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - body actor; loader `+0x528`, model `+0x544`, matrices
///   `+0x548`/`+0x588`, variant `+0x818`, scale `+0x5B0`.
///
/// # Side effects
/// Loads an archive, writes `+0x544`, and binds three holder objects.
///
/// # Safety
/// `this` must be the live object whose constructor initialised `+0x528` and
/// `+0x818`; the archive must resolve on the target's file system.
///
/// # Confidence
/// high - the three pointer tables, the clip name and every call argument are
/// literal.
pub unsafe fn para_beetle_create_body_model_80ae0560(this: usize) {
    let met = DaEnPataMet::at(this);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        met.loader_addr(),
        0xFFFF_FFFF,
        platform::read_u32(GAME_HEAP),
        0,
        0x20,
    );

    let variant = met.variant() as usize;
    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(RES_MANAGER) + 4,
        Tbl80B5FAC0::at(rel(W89_PTR_MET_PATA_NAMES)).arr_0(variant),
        Tbl80B5FAF8::at(rel(W89_PTR_MET_PATA_ARCHIVES)).arr_0(variant),
    );
    platform::write_u32(met.res_file_addr() as usize, model);

    let animation = GuestLocal::new(call2(
        RES_FILE_GET_RES_MDL,
        met.res_file_addr(),
        Tbl80B5FB00::at(rel(W89_PTR_MET_PATA_CLIPS)).arr_0(variant),
    ));
    call6(
        MDL_CREATE,
        met.model_addr(),
        ((animation.as_ptr() as *const u32)) as u32,
        met.loader_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, met.model_addr());

    let mut clip = call2(RES_FILE_GET_RES_ANM_CHR, met.res_file_addr(), rel(STR_WAIT) as u32);
    // observed: 0x801650D0 takes the two words as two adjacent pointers, so the
    // pair is materialised in one array and passed as `&pair[0]`, `&pair[1]`.
    let pair = GuestLocal::new([*animation, clip]);
    call5(
        ANM_CHR_CREATE,
        met.anm_addr(),
        pair.as_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        met.loader_addr(),
        0,
    );
    let attach = GuestLocal::new([clip]);
    call4(
        ANM_CHR_SET_ANM,
        met.anm_addr(),
        met.model_addr(),
        attach.as_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        ro_f32(F_1) as f64,
        met.model_addr(),
        met.anm_addr(),
    );

    // observed: the export also materialises `(longlong)(int)*(float *)(+0x5B0)`
    // into `local_28`, which is dead; the live path is the 2^52 integer-to-double
    // conversion that feeds the scale call, narrowed to `f32` first exactly as
    // the original `(double)(float)(...)` cast does.
    // observed: the `fctiwz` integer goes to `bl 0x800B2EE0` (a random value
    // below it); that result, not the integer, is the converted frame.
    // `fctiwz` gives 0x80000000 for NaN; the `as` cast would give 0.
    let frames = met.anm_frame();
    let limit = if frames.is_nan() { i32::MIN } else { frames as i32 };
    let scale = call1(D_GAME_COM_RND_INT, limit as u32) as i32;
    call2_f64(
        FANM_SET_FRAME,
        (scale as f64) as f32 as f64,
        met.anm_addr(),
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, met.loader_addr());
}

/// Switches the body animation to a phase: wait, ridden or rise. It binds that clip with its flag,
/// sets the given frame and the blend weights, and records the phase.
///
/// # Original
/// - Ghidra: `FUN_80ae06d0` at `0x80AE06D0` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae06d0_FUN_80ae06d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `frame` - blend frame, printed as an `undefined8` (an `f64` in `f1`).
/// * `actor` - body actor; model `+0x544`, matrices `+0x548`/`+0x588`.
/// * `phase` - 0..2, an index into the clip and flag tables.
///
/// # Side effects
/// Rebinds `+0x588`, applies the blend and writes `+0x81C`.
///
/// # Safety
/// `actor` must hold the two live holders, and `phase` must be `0..2`.
///
/// # Confidence
/// medium - the table, the flag words and the calls are literal; the two
/// `GQR0`/`ldexpf` fragments in the export are quantiser fiction, and the
/// `0`/`1`/`0` flag words are reproduced as raw words rather than as a
/// named animation flag.
pub unsafe fn para_beetle_set_phase_anim_80ae06d0(frame: f64, actor: usize, phase: u32) {
    let clip = GuestLocal::new([call2(
        RES_FILE_GET_RES_ANM_CHR,
        DaEnPataMet::at(actor).res_file_addr(),
        Tbl80B5FB28::at(rel(W89_PTR_PHASE_CLIPS)).arr_0(phase as usize),
    )]);
    call4(
        ANM_CHR_SET_ANM,
        DaEnPataMet::at(actor).anm_addr(),
        DaEnPataMet::at(actor).model_addr(),
        clip.as_ptr() as u32,
        Tbl80B30CF8::at(rel(W89_PHASE_FLAGS)).arr_0(phase as usize),
    );
    call3_f64(
        MDL_SET_ANM,
        frame,
        DaEnPataMet::at(actor).model_addr(),
        DaEnPataMet::at(actor).anm_addr(),
    );
    call2_f64(BANM_SET_RATE, ro_f32(F_1) as f64, DaEnPataMet::at(actor).anm_addr());
    DaEnPataMet::at(actor).set_phase(phase);
}

/// Plays the contact sound for one player touching one contact slot. It does nothing for a null
/// player or a slot of minus one. The first call sets up the shared sound table. A slot's first
/// contact advances the shared per-player step count; when that count reaches eight it wraps to
/// zero, plays the burst sound at the enemy and runs the burst effect. Any other contact plays the
/// slot's current sound.
///
/// # Original
/// - Ghidra: `FUN_80ae0880` at `0x80AE0880` (408 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0880_FUN_80ae0880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`); the
///   `_restgpr_27` epilogue (`0x802DCDC0`) was never modelled. The pretended
///   64-bit return was the incoming `r3`/`r4`: the actor and the player pointer,
///   not a pair.
///
/// # Arguments
/// * `actor` - the body actor (`r3`).
/// * `player` - the player pointer; zero suppresses the body (`r4`).
/// * `slot` - contact slot `0..3`, or `-1` for "no contact" (`r5`).
///
/// # Side effects
/// Writes the BSS sound table on first use, steps the per-player counter and
/// requests a positional sound at `+0xAC`.
///
/// # Safety
/// `actor` must be the live actor and `slot` must be `0..3` (or `-1`).
///
/// # Confidence
/// medium - every store, id and call is literal.
pub unsafe fn para_beetle_step_contact_count_and_play_sound_80ae0880(actor: usize, player: u32, slot: i8) {
    let met = DaEnPataMet::at(actor);
    let body = DBaseActor::at(actor);
    if player == 0 || slot == -1 {
        return;
    }

    if platform::read_u8(rel(W89_SOUND_TABLE_READY)) == 0 {
        platform::write_u32(rel(W89_SOUND_TABLE), 0x227);
        Tbl80B76E98::at(rel(W89_SOUND_TABLE)).set_unk_4(0x227);
        Tbl80B76E98::at(rel(W89_SOUND_TABLE)).set_unk_8(0x228);
        Tbl80B76E98::at(rel(W89_SOUND_TABLE)).set_unk_c(0x229);
        Tbl80B76E98::at(rel(W89_SOUND_TABLE)).set_unk_10(0x22A);
        Tbl80B76E98::at(rel(W89_SOUND_TABLE)).set_unk_14(0x22B);
        Tbl80B76E98::at(rel(W89_SOUND_TABLE)).set_unk_18(0x22C);
        Tbl80B76E98::at(rel(W89_SOUND_TABLE)).set_unk_1c(0x22D);
        Tbl80B76E98::at(rel(W89_SOUND_TABLE)).set_unk_20(0x22E);
        platform::write_u8(rel(W89_SOUND_TABLE_READY), 1);
    }

    // `+0x820` is a four-word slot array; the export walks it by adding four
    // bytes per slot index.
    let base = actor + 4 * (slot as i32) as usize;
    let mut emit = false;
    if platform::read_u32(base + 0x820) == 0 {
        let counter = platform::read_u32(W89_PLAYER_COUNTERS) as usize + 4 * (slot as i32) as usize + 0x100;
        let next = platform::read_u32(counter) + 1;
        platform::write_u32(counter, next);
        platform::write_u32(base + 0x820, next);
        if next == 8 {
            platform::write_u32(counter, 0);
            let mut point = GuestLocal::new([0u32; 8]);
            call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
            call5(
                FN_80198290,
                platform::read_u32(ENEMY_SOUND),
                0x22F,
                point.as_ptr() as u32,
                met.variant() as u16 as i16 as u32,
                0,
            );
            call1(rel(W89_FN_80AE0780), actor as u32);
        } else {
            emit = true;
        }
    } else {
        emit = true;
    }
    if emit {
        let id = Tbl80B76E98::at(rel(W89_SOUND_TABLE)).arr_0(platform::read_u32(base + 0x820) as usize);
        let mut point = GuestLocal::new([0u32; 8]);
        call2(D_AUDIO_CVT_SND_OBJCT_POS, point.as_mut_ptr() as u32, body.pos().addr);
        call5(
            FN_80198290,
            platform::read_u32(ENEMY_SOUND),
            id,
            point.as_ptr() as u32,
            met.variant() as u16 as i16 as u32,
            0,
        );
    }
}

/// Clears the stale contact slots. For each slot that holds a contact it looks up the player. The
/// slot is released when the player is gone, when one of the listed status flags is set, or when a
/// collision bit is set without its partner bit; releasing a slot also resets its shared counter.
///
/// # Original
/// - Ghidra: `FUN_80ae0a20` at `0x80AE0A20` (268 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0a20_FUN_80ae0a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the actor is the incoming `r3`.
///
/// # Arguments
/// - `actor`: the body actor, passed in `r3`.
///
/// # Side effects
/// Clears slot words and clears the shared counters.
///
/// # Safety
/// `actor` must be the live body actor and the player table behind
/// `0x8005FB90` must be valid.
///
/// # Confidence
/// high - the four-iteration loop, every mask and both stores are literal.
pub unsafe fn para_beetle_clear_stale_contact_slots_80ae0a20(actor: usize) {
    let mut slot = 0usize;
    let mut base = actor;
    loop {
        if platform::read_u32(base + 0x820) != 0 {
            let player = call1(DA_PY_MNG_GET_CTRL_PLAYER, slot as u32) as usize;
            let mut stale = player == 0;
            if player != 0 {
                let flag_a = call2(DA_PL_BASE_IS_STATUS, player as u32, 4);
                let flag_b = call2(DA_PL_BASE_IS_STATUS, player as u32, 0x3A);
                let mask = DActor::at(player).bc().unk_88();
                stale = (mask & 0x2000) != 0 || flag_a != 0 || flag_b != 0;
                if (mask & 0x4000) != 0 && (mask & 0x8000) == 0 {
                    stale = true;
                }
                if (mask & 0x1_0000) != 0 {
                    stale = true;
                }
                if call2(DA_PL_BASE_IS_STATUS, player as u32, 0x53) != 0 {
                    stale = true;
                }
            }
            if stale {
                platform::write_u32(base + 0x820, 0);
                platform::write_u32(platform::read_u32(W89_PLAYER_COUNTERS) as usize + slot * 4 + 0x100, 0);
            }
        }
        slot += 1;
        base += 4;
        if slot >= 4 {
            break;
        }
    }
}

/// Reacts to one player touching the enemy. If that player's bit is not already in the hit mask, it
/// picks the knock-back speeds from the variant and whether the player is invulnerable, sets the
/// acceleration, plays the contact sound, and moves to the ridden phase if the actor is still in
/// the wait phase. In the ridden phase it moves to the rise phase once the current clip has stopped
/// and the speed has the sign that suits the variant. It then clears two player status flags and
/// re-arms the contact timer.
///
/// # Original
/// - Ghidra: `FUN_80ae0b30` at `0x80AE0B30` (504 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0b30_FUN_80ae0b30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - body actor; variant `+0x818`, speeds `+0xEC`/`+0xF8`,
///   acceleration `+0x114`, hit mask `+0x830`, timer `+0x814`.
/// * `player` - the contacting player object; type byte `+0x38C`, flags
///   `+0x1C`/`+0x1F`.
///
/// # Side effects
/// Writes five motion fields, the contact mask, two player flags and the timer,
/// and may rebind the clip.
///
/// # Safety
/// Both objects must be live and the class vtable of the player callable.
///
/// # Confidence
/// high - every constant, mask and call is literal; only the meaning of the
/// `0x89`/`0x83` player flags is inferred from their use as clears.
pub unsafe fn para_beetle_handle_player_contact_80ae0b30(actor: usize, player: usize) {
    let met = DaEnPataMet::at(actor);
    let body = DBaseActor::at(actor);
    let mut mask = 0x80u8;
    if DActor::at(player).kind() == 1 {
        let index = platform::read_u8(w89_player_kind(player)) as i8 as isize as usize; // extsb
        mask = platform::read_u8(rel(W89_PLAYER_MASKS).wrapping_add(index));
    }

    if (met.hit_mask() & mask) == 0 {
        // observed: the export guards the second probe inside the `&&` chain,
        // so it is only evaluated when the first one is clear.
        let mut invulnerable = call2(DA_PL_BASE_IS_STATUS, player as u32, 0x1C) != 0;
        if !invulnerable {
            invulnerable = call2(DA_PL_BASE_IS_STATUS, player as u32, 0x1F) != 0;
        }
        let variant = met.variant();
        if !invulnerable {
            if variant == 0 {
                body.speed().set_y(ro_f32(F_NEG_1_25)); // -1.25
                body.speed_target().set_y(ro_f32(F_1)); // 1.0
            } else {
                body.speed().set_y(ro_f32(F_NEG_1)); // -1.0
                body.speed_target().set_y(ro_f32(F_NEG_0_5)); // -0.5
            }
        } else if variant == 0 {
            body.speed().set_y(ro_f32(F_NEG_1_875)); // -1.875
            body.speed_target().set_y(ro_f32(F_1)); // 1.0
        } else {
            body.speed().set_y(ro_f32(F_NEG_1_5)); // -1.5
            body.speed_target().set_y(ro_f32(F_NEG_0_5)); // -0.5
        }
        body.set_gravity(ro_f32(F_0_0625)); // 0.0625

        let index = platform::read_u8(w89_player_kind(player));
        platform::in_frame(rel(0x80AE_0880u32), || para_beetle_step_contact_count_and_play_sound_80ae0880(actor, player as u32, index as i8));
        if met.phase() == 0 {
            platform::in_frame(rel(0x80AE_06D0u32), || para_beetle_set_phase_anim_80ae06d0(ro_f32(F_8) as f64, actor, 1)); // 8.0
        }
    }

    if met.phase() == 1
        && call1(FANM_IS_STOP, met.anm_addr()) != 0
    {
        let speed = body.speed().y();
        if met.variant() == 0 {
            if ro_f32(F_0) <= speed {
                platform::in_frame(rel(0x80AE_06D0u32), || para_beetle_set_phase_anim_80ae06d0(ro_f32(F_1) as f64, actor, 2));
            }
        } else if speed <= ro_f32(F_0) {
            platform::in_frame(rel(0x80AE_06D0u32), || para_beetle_set_phase_anim_80ae06d0(ro_f32(F_1) as f64, actor, 2));
        }
    }

    call2(DA_PL_BASE_ON_STATUS, player as u32, 0x89);
    call2(DA_PL_BASE_ON_STATUS, player as u32, 0x83);
    met.set_contact_timer(0x3C);
}

/// Per-frame contact handler. It walks the first contact list and, for variant 1, the second and
/// third lists, and collects the hit mask from them. When nobody touches the enemy it snaps the
/// height to the target height and zeroes the speed if the snap latch is set, or after a previous
/// hit it clears the latch and zeroes the speed and decides the latch again from the height. When a
/// player touches the enemy in variant 1 it raises the sweat effect. It stores the new mask.
///
/// # Original
/// - Ghidra: `FUN_80ae0d30` at `0x80AE0D30` (800 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0d30_FUN_80ae0d30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The image reads the actor from
///   the incoming `r3` (`lwz r26,0x5D0(r3)`, `mr r29,r3`), so it is now an
///   explicit parameter.
///
/// # Arguments
/// * `actor` - live body actor; the incoming `r3`.
///
/// # Side effects
/// Writes height, speeds, acceleration, the snap flag and the contact mask,
/// and may raise an effect.
///
/// # Safety
/// `actor` must be live; the contact lists, the `+0x6D4` effect holder and
/// every player object must be valid.
///
/// # Confidence
/// medium - the loops, the masks and every store are literal; the roles of
/// `+0x808` (target height) and `+0x831` (snap latch) are inferred from the
/// comparisons, and the `0x80AE0780` burst is not translated.
pub unsafe fn para_beetle_update_contacts_and_height_snap_80ae0d30(actor: usize) {
    let met = DaEnPataMet::at(actor);
    let body = DBaseActor::at(actor);
    let mut mask = w89_sweep_contacts(actor, actor + 0x5D0);
    if met.variant() == 1 {
        mask |= w89_sweep_contacts(actor, actor + 0x62C);
        mask |= w89_sweep_contacts(actor, actor + 0x688);
    }

    if mask == 0 {
        if met.hit_mask() == 0 {
            if met.snap_latch() != 0 {
                if met.variant() == 0 {
                    if met.contact_timer() == 1 {
                        body.speed_target().set_y(ro_f32(F_NEG_0_5)); // -0.5
                        body.set_gravity(ro_f32(F_NEG_0_0625)); // -0.0625
                    }
                    if body.pos().y() <= met.target_height() {
                        body.pos().set_y(met.target_height());
                        body.speed().set_y(ro_f32(F_0));
                        body.set_gravity(ro_f32(F_0));
                    }
                } else {
                    if met.contact_timer() == 1 {
                        body.speed_target().set_y(ro_f32(F_0_5)); // 0.5
                        body.set_gravity(ro_f32(F_0_0625)); // 0.0625
                    }
                    if met.target_height() <= body.pos().y() {
                        body.pos().set_y(met.target_height());
                        body.speed().set_y(ro_f32(F_0));
                        body.set_gravity(ro_f32(F_0));
                    }
                }
            }
        } else {
            met.set_snap_latch(0);
            body.speed().set_y(ro_f32(F_0));
            body.set_gravity(ro_f32(F_0));
            if met.phase() != 0 {
                platform::in_frame(rel(0x80AE_06D0u32), || para_beetle_set_phase_anim_80ae06d0(ro_f32(F_8_2) as f64, actor, 0)); // 8.0
            }
            if met.variant() == 0 {
                if met.target_height() <= body.pos().y() {
                    met.set_snap_latch(1);
                }
            } else if body.pos().y() <= met.target_height() {
                met.set_snap_latch(1);
            }
        }
    } else if met.variant() == 1 {
        w89_effect_slot(met.effect_addr() as usize, rel(STR_WM_EN_PATAMETSWEAT), met.unk_7fc_addr() as usize);
    }

    met.set_hit_mask(mask);
}

// --- 135b.11 `0x80AE0780` per-player effect burst ----------------------------

/// Emits the sweat effect at each eligible player. For each of the four player slots that has a
/// player, an enabled bit in the slot mask, and no excluded status, it spawns the effect at a point
/// raised above the player's position by the manager's height offset.
///
/// # Original
/// - Ghidra: `FUN_80ae0780` at `0x80AE0780` (248 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80ae0780_FUN_80ae0780.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// One effect request per eligible slot.
///
/// # Safety
/// Both `main.dol` globals must be initialised and `0x80064610` must be
/// callable.
///
/// # Confidence
/// medium - the mask test, the flag test and the exact six-float record are
/// literal; `0x80064610` is outside this module and its record is only known
/// from its five-argument call shape.
pub unsafe fn para_beetle_construct_actor_3c_above_players_80ae0780() {
    let lift = ro_f32(F_2);
    let zero = ro_f32(F_0);

    for slot in 0..4u32 {
        let player = call1(DA_PY_MNG_GET_PLAYER, slot) as usize;
        if player == 0 {
            continue;
        }
        // observed: `slw r0,r30,r0` then `and.` against the mask byte.
        if (platform::read_u8(DAT_80429CA8) as u32) & ((1u64 << ((slot & 0xFF) & 63)) as u32) == 0 {
            continue;
        }
        if call2(DA_PL_BASE_IS_STATUS, player as u32, 0x53) != 0 {
            continue;
        }

        let manager = platform::read_u32(DAT_80429E00) as usize;
        let x = DBaseActor::at(player).pos().x();
        let record = crate::platform::GuestLocal::at_frame(8, [
            x,
            lift + EffectManager::at(manager).unk_3c(),
            zero,
            x,
            DBaseActor::at(player).pos().y(),
            DBaseActor::at(player).pos().z(),
        ]);
        call5(
            D_ACTOR_CONSTRUCT,
            0x3C,
            0x87,
            record.as_ptr() as u32,
            0,
            0,
        );
    }
}


/// Allocates and constructs one enemy object of the size this family uses, installs its class
/// vtable, and builds its sub-objects: the heap loader, the model holder, the animation holders,
/// the three contact lists and the effect. Returns the new object, or null when the allocation
/// fails.
///
/// # Original
/// - Ghidra: `FUN_80adfdd0` at `0x80ADFDD0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80adfdd0_FUN_80adfdd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor address, or 0 on allocation failure.
///
/// # Side effects
/// Allocates heap memory and runs the base constructors.
///
/// # Safety
/// Same requirements as [`alloc_crasher_actor`].
///
/// # Confidence
/// high - allocation size and every field are explicit.
pub unsafe fn alloc_pata_kuribo_actor() -> usize {
    let base = call1(F_BASE_NW, 0x838) as usize;
    let met = DaEnPataMet::at(base);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + DActor::OFFSET_VPTR, rel(0x80B5_FB48));
        call1(D_HEAP_ALLOCATOR_CT, met.loader_addr());
        platform::write_u32(met.res_file_addr() as usize, 0);
        call1(MDL_CT, met.model_addr());
        call1(FANM_CT, met.anm_addr());
        platform::write_u32(met.anm_addr() as usize, rel(0x80B3_30E0));
        call1(D_RIDE2_POINT_CT, met.contacts_a().addr);
        call1(D_RIDE2_POINT_CT, met.contacts_b().addr);
        call1(D_RIDE2_POINT_CT, met.contacts_c().addr);
        call1(EFFECT_CT, met.effect_addr());
        platform::write_u32(met.effect_addr() as usize, 0x8032_9958);
        platform::write_u32(base + 0x7E8, 0);
        platform::write_u32(base + 0x7EC, 0);
        platform::write_u8(base + 0x7F0, 0);
        platform::write_u8(base + 0x7F1, 0);
        platform::write_u32(base + 0x7F4, 0);
        platform::write_u32(base + 0x7F8, 0);
    }
    base
}
