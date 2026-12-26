//! `daEnKanonHead_c`: 14 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::enemies::*;
use super::common_ag::*;
use crate::game::layouts::{BillBlasterHeadTarget, DActor, DBaseActor, DEn, DaEnKanonHead, DaPlBase};

/// Class vtable installed by alloc_kanon_actor.
const HEAD_VTABLE: usize = 0x80B5_2EF0;
/// Archive path g3d/karon.brres loaded by kanon_head_bind_model_and_clip_80aa2310.
const BRRES_PATH: usize = 0x80B5_2EA8;
/// Model name karon, stored under the brres node (kanon_head_bind_model_and_clip_80aa2310).
const MODEL_NAME: usize = 0x80B5_2EB8;
/// Mesh node name karon_head bound to the head holder (kanon_head_bind_model_and_clip_80aa2310).
const HEAD_NODE_NAME: usize = 0x80B5_2EC0;
/// Clip name head_anim bound to the clip holder (kanon_head_bind_model_and_clip_80aa2310).
const HEAD_CLIP_NAME: usize = 0x80B5_2ECC;
/// Effect name Wm_en_landsmoke_s spawned on landing (kanon_head_spawn_landsmoke_at_actor_80aa2580).
const LANDSMOKE_EFFECT: usize = 0x80B5_2ED8;
/// f32 x offset added to the player x on attach, per facing side (da_en_kanon_head_initialize_state_dead).
const PLAYER_OFFSET_X_BY_SIDE: usize = 0x80B2_F478;
/// f32 side speed.x on attach, per facing side (da_en_kanon_head_initialize_state_dead).
const SPEED_X_BY_SIDE: usize = 0x80B2_F480;
/// f32 side speed.x used instead of SPEED_X_BY_SIDE when +0x5D0 is set (da_en_kanon_head_initialize_state_dead).
const SPEED_X_BY_SIDE_ALT: usize = 0x80B2_F488;
/// f32 subtracted from the player y on attach (da_en_kanon_head_initialize_state_dead).
const HEAD_Y_DROP: usize = 0x80B2_F424;
/// f32 gravity assigned to the head on attach (da_en_kanon_head_initialize_state_dead).
const HEAD_GRAVITY: usize = 0x80B2_F494;
/// u16 two-entry yaw step table indexed by the bounce count (da_en_kanon_head_execute_state_vibration).
const YAW_STEP_TABLE: usize = 0x80B2_F3F8;
/// f32 blend weight applied to the head clip (kanon_head_bind_model_and_clip_80aa2310).
const BLEND_WEIGHT: usize = 0x80B2_F420;
/// f32 z of the landing effect point (kanon_head_spawn_landsmoke_at_actor_80aa2580).
const LANDSMOKE_Z: usize = 0x80B2_F460;
/// f32 uniform scale of the landing effect when +0x5CC is 1 (kanon_head_spawn_landsmoke_at_actor_80aa2580).
const LANDSMOKE_SCALE: usize = 0x80B2_F468;
/// f32 per-axis distance under which the homing head switches state (da_en_kanon_head_execute_state_search).
const HOME_REACH: usize = 0x80B2_F498;
/// daEnKanon_c GetUp state record per states.txt; the da_en_kanon_head_execute_state_dead doc calls it Wait (see report).
const STATE_GET_UP: usize = 0x80B7_4788;
/// daEnKanonHead_c Vibration state record (states.txt).
const STATE_VIBRATION: usize = 0x80B7_4908;
/// daEnKanonHead_c Search state record (states.txt).
const STATE_SEARCH: usize = 0x80B7_4948;
/// daEnKanonHead_c SearchEnd state record (states.txt).
const STATE_SEARCH_END: usize = 0x80B7_4988;


/// `daEnKanon_c` attach entry: snap the head onto the current player.
///
/// The player is fetched with `0x80162590`; when it exists the actor takes its
/// position `+0x75C..+0x764`, with X offset by the per-side word of
/// `0x80B2F478` and Y lowered by `0x80B2F424`. The side speed comes from
/// `0x80B2F480`, or from `0x80B2F488` when `+0x5D0` is set, and the five motion
/// words are then reset to `0x80B2F438`/`0x80B2F430`/`0x80B2F490`. Finally the
/// source pitch `+0x102` is copied, `+0x5D4` is cleared, `+0x114` takes
/// `0x80B2F494` and `+0x5DC` is primed with `0x400`.
///
/// # Original
/// - Ghidra: `FUN_80aa28c0` at `0x80AA28C0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa28c0_FUN_80aa28c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0xAC..+0xB4`, `+0xE8..+0xFC`, `+0x102`, `+0x114`, `+0x5D4` and
/// `+0x5DC`.
///
/// # Safety
/// The player object and the two constant tables must be readable.
///
/// # Confidence
/// high - every source field, table index and store is explicit.
pub unsafe fn da_en_kanon_head_initialize_state_dead(actor: usize) {
    let head = DaEnKanonHead::at(actor);
    let target = crate::platform::call1(F_BASE_GET_CONNECT_PARENT, actor as u32) as usize;
    let target_obj = BillBlasterHeadTarget::at(target as usize);
    let target_body = DBaseActor::at(target as usize);
    if target == 0 {
        return;
    }

    let side = crate::game::layouts::DActor::at(actor as usize).facing() as usize;
    let offset_x = crate::game::layouts::AgTblPlayerOffsetXBySide::at(crate::platform::rel(PLAYER_OFFSET_X_BY_SIDE)).item_0_f32((side) as usize);
    let speed = if head.unk_5d0() != 0 {
        crate::game::layouts::AgTblSpeedXBySideAlt::at(crate::platform::rel(SPEED_X_BY_SIDE_ALT)).item_0((side) as usize)
    } else {
        crate::game::layouts::AgTblSpeedXBySide::at(crate::platform::rel(SPEED_X_BY_SIDE)).item_0((side) as usize)
    };

    // observed: the export stores the raw target position first and then
    // overwrites X and Y with the offset pair; only the final values are kept.
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(target_obj.unk_75c() + offset_x);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(target_obj.unk_760() - read_f32(crate::platform::rel(HEAD_Y_DROP)));
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(target_obj.unk_764()));

    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_x(f32::from_bits(speed));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F438))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F430))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F430))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F490))));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80B2_F430))));

    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y(((target_body.angle().y() as u16)) as i16);
    head.set_step_counter(0);
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(HEAD_GRAVITY))));
    head.set_spin_delta(0x400);
}

/// `daEnKanon_c` spin step: advance the frame, spin the head and release it
/// once the player leaves `Wait`.
///
/// The body runs [`kanon_head_integrate_launch_and_probe_walls_80aa26c0`], adds the spin delta `+0x5DC` to the yaw
/// `+0x100`, and then asks the player's owner for its state object. When that
/// object is no longer in `Wait` (`0x80B74788`) the actor switches to the
/// descriptor at `0x80B74908`.
///
/// # Original
/// - Ghidra: `FUN_80aa29b0` at `0x80AA29B0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa29b0_FUN_80aa29b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Runs the frame handler, writes the yaw, may switch state.
///
/// # Safety
/// The player owner at `+0x394` and both vtables must be valid.
///
/// # Confidence
/// high - the spin add, the owner query and the state switch are literal.
pub unsafe fn da_en_kanon_head_execute_state_dead(actor: usize) {
    let head = DaEnKanonHead::at(actor);
    platform::in_frame(crate::platform::rel(0x80AA_26C0u32), || kanon_head_integrate_launch_and_probe_walls_80aa26c0(actor));
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(head.spin_delta())) as i16);

    let target = call1(F_BASE_GET_CONNECT_PARENT, actor as u32) as usize;
    let target_sup = DaPlBase::at(target as usize);
    if target == 0 {
        return;
    }

    let owner = call1(
        platform::read_u32(target_sup.unk_394() as usize + 0x28) as usize,
        (target + STATE_MGR) as u32,
    ) as usize;
    let waiting = call2(
        platform::read_u32(platform::read_u32(owner) as usize + 0x14) as usize,
        owner as u32,
        crate::platform::rel(STATE_GET_UP as u32),
    );

    // observed: `(int)(-x | x) < 0` is the non-zero test on the state probe.
    if waiting != 0 {
        switch_state(actor, crate::platform::rel(STATE_VIBRATION));
    }
}

/// `daEnKanon_c` bounce step: ring the yaw, play the touch sound and tick the
/// holder.
///
/// When `+0x500` is zero the actor switches to the descriptor at `0x80B74948`
/// and nothing else happens. Otherwise the frame handler runs, the bounce
/// counter `+0x5DE` is incremented as a byte, the yaw `+0x100` receives the
/// two-entry halfword of `0x80B2F3F8`, the touch sound plays, and the `+0x544`
/// holder is ticked through its virtual `+0x1C` in both arms.
///
/// # Original
/// - Ghidra: `FUN_80aa2a80` at `0x80AA2A80` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2a80_FUN_80aa2a80.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0x5DE` and `+0x100`, may switch state, ticks the holder.
///
/// # Safety
/// The holder and the class vtable must be valid.
///
/// # Confidence
/// high - the gate, the byte counter, the table add and the holder tick are
/// literal.
pub unsafe fn da_en_kanon_head_execute_state_vibration(actor: usize) {
    let en = DEn::at(actor);
    let head = DaEnKanonHead::at(actor);
    if en.timer_0() == 0 {
        switch_state(actor, crate::platform::rel(STATE_SEARCH));
    } else {
        platform::in_frame(crate::platform::rel(0x80AA_26C0u32), || kanon_head_integrate_launch_and_probe_walls_80aa26c0(actor));

        let count = head.bounce_count().wrapping_add(1);
        head.set_bounce_count(count);
        // observed: `(count >> 1) & 2` indexes the two-entry table by halfword.
        let index = ((count as usize) >> 1) & 2;
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x(((crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16)
                .wrapping_add(platform::read_u16(crate::platform::rel(YAW_STEP_TABLE) + index))) as i16);

        platform::in_frame(crate::platform::rel(0x80AA_2620u32), || kanon_head_hold_enemy_sound_80aa2620(actor));
    }

    let holder_vtable = platform::read_u32(head.head_holder_addr() as usize) as usize;
    call1(
        platform::read_u32(holder_vtable + vslot::M3D_MDL_PLAY_BMDL_AND_CALC_BLEND) as usize,
        head.head_holder_addr(),
    );
}

/// `daEnKanon_c` homing step: steer the head towards the player.
///
/// The delta from the actor to the player position `+0x75C/+0x760` is
/// normalised with `0x80170A00`, scaled by `0x80B2F438` and added to `+0xAC` and
/// `+0xB0`. When both axis residuals fall below `0x80B2F498` the actor switches
/// to the descriptor at `0x80B74988`. The touch sound then plays and a non-zero
/// yaw is advanced by `0x800`, snapping to zero while it stays within
/// `+/-0x400`.
///
/// # Original
/// - Ghidra: `FUN_80aa2b40` at `0x80AA2B40` (332 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2b40_FUN_80aa2b40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Moves the actor, may switch state, writes the yaw, plays one sound.
///
/// # Safety
/// The player object and the class vtable must be valid.
///
/// # Confidence
/// high - the normalise/scale/add step, the reach test and the yaw wrap are
/// literal.
pub unsafe fn da_en_kanon_head_execute_state_search(actor: usize) {
    let target = crate::platform::call1(F_BASE_GET_CONNECT_PARENT, actor as u32) as usize;
    let target_obj = BillBlasterHeadTarget::at(target as usize);
    if target == 0 {
        return;
    }

    let target_x = target_obj.unk_75c();
    let target_y = target_obj.unk_760();
    let mut delta = crate::platform::GuestLocal::new( [
        target_x - crate::game::layouts::DBaseActor::at(actor as usize).pos().x(),
        target_y - crate::game::layouts::DBaseActor::at(actor as usize).pos().y(),
        read_f32(crate::platform::rel(0x80B2_F430)),
    ]);
    call1(0x8017_0A00, delta.as_mut_ptr() as u32);

    let speed = read_f32(crate::platform::rel(0x80B2_F438));
    delta[0] *= speed;
    delta[1] *= speed;
    delta[2] *= speed;

    let x = crate::game::layouts::DBaseActor::at(actor as usize).pos().x() + delta[0];
    let y = crate::game::layouts::DBaseActor::at(actor as usize).pos().y() + delta[1];
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(x);
    crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(y);

    let reach = read_f32(crate::platform::rel(HOME_REACH));
    if (target_x - x).abs() < reach && (target_y - y).abs() < reach {
        switch_state(actor, crate::platform::rel(STATE_SEARCH_END));
    }

    platform::in_frame(crate::platform::rel(0x80AA_2620u32), || kanon_head_hold_enemy_sound_80aa2620(actor));

    if (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16) != 0 {
        let angle = (crate::game::layouts::DBaseActor::at(actor as usize).angle().x() as u16).wrapping_add(0x800);
        crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((angle) as i16);
        // observed: `(int)signed + 0x400U < 0x800` is the +/-0x400 wrap test.
        if ((angle as i16 as i32).wrapping_add(0x400) as u32) < 0x800 {
            crate::game::layouts::DBaseActor::at(actor as usize).angle().set_x((0) as i16);
        }
    }
}

/// `daEnKanon_c` placement: copy the player position onto the actor.
///
/// # Original
/// - Ghidra: `FUN_80aa2cb0` at `0x80AA2CB0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2cb0_FUN_80aa2cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor.
///
/// # Side effects
/// Writes `+0xAC..+0xB4` when a player exists.
///
/// # Safety
/// The player object must be readable while it is alive.
///
/// # Confidence
/// high - three copies behind one null guard.
pub unsafe fn da_en_kanon_head_execute_state_search_end(actor: usize) {
    let target = crate::platform::call1(F_BASE_GET_CONNECT_PARENT, actor as u32) as usize;
    let target_obj = BillBlasterHeadTarget::at(target as usize);
    if target != 0 {
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_x(target_obj.unk_75c());
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_y(target_obj.unk_760());
        crate::game::layouts::DBaseActor::at(actor as usize).pos().set_z(f32::from_bits(target_obj.unk_764()));
    }
}


/// Allocates and constructs one `daEnKanon_c` actor (size `0x5E0`).
///
/// Installs class vtable `0x80B52EF0`, initialises the actor sub-object at
/// `+0x524`, zeroes `+0x540`, constructs the embedded list at `+0x544`, and
/// installs the holder at `+0x584` with vtable `0x80B330E0`.
///
/// # Original
/// - Ghidra: `FUN_80aa1fb0` at `0x80AA1FB0` (132 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa1fb0_FUN_80aa1fb0.c`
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
/// high - allocation size and vtable are explicit; class identity comes from
/// the adjacent `daEnKanon_c` state table.
pub unsafe fn alloc_kanon_actor() -> usize {
    let base = call1(F_BASE_NW, 0x5E0) as usize;
    let base_head = DaEnKanonHead::at(base as usize);
    if base != 0 {
        call1(D_EN_CT, base as u32);
        platform::write_u32(base + VPTR, crate::platform::rel(HEAD_VTABLE as u32));
        call1(D_HEAP_ALLOCATOR_CT, base_head.model_loader_addr());
        base_head.set_brres(0);
        call1(MDL_CT, base_head.head_holder_addr());
        call1(FANM_CT, base_head.clip_holder_addr());
        platform::write_u32(base_head.clip_holder_addr() as usize, crate::platform::rel(0x80B3_30E0));
    }
    base
}

/// Builds and commits the `daEnKanon_c` model transform.
///
/// The position comes from `+0xAC..+0xB4` with the `+0xB0` height lowered by
/// one constant, and the three Euler angles from `+0x100..+0x104`. The body
/// writes the position matrix into `+0x7C`, applies yaw, tilts the matrix by
/// `+0x5C8` and by its negation, applies pitch and roll, then commits the
/// matrix and the scale at `+0xDC` to the holder at `+0x544`.
///
/// # Original
/// - Ghidra: `FUN_80aa21e0` at `0x80AA21E0` (292 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa21e0_FUN_80aa21e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor with an initialised `+0x544` holder.
///
/// # Side effects
/// Rebuilds the matrix at `+0x7C` and updates the model transform.
///
/// # Safety
/// The holder, the matrix block and the tilt word at `+0x5C8` must be valid.
///
/// # Confidence
/// medium - the angle order and every matrix call are literal; the first
/// `0x801C0BD0` is printed with one argument, so the three position words it
/// saves on the stack are passed back in (`// inferred:`).
pub unsafe fn kanon_head_rebuild_model_matrix_80aa21e0(actor: usize) {
    let body = DBaseActor::at(actor);
    let head = DaEnKanonHead::at(actor);
    let x = body.pos().x();
    let y = body.pos().y() - read_f32(crate::platform::rel(0x80B2_F438));
    let z = body.pos().z();
    let rotation = [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ];

    // inferred: the export keeps (x, y, z) in three stack words and then prints
    // `0x801C0BD0(+0x7C)` with one argument. Every other call site of that
    // helper takes three coordinates and the destination matrix, and these are
    // exactly the three saved words.
    call4_f64x3(
        PSMTX_TRANS,
        x as f64,
        y as f64,
        z as f64,
        body.matrix_addr(),
    );

    let yaw = crate::platform::GuestLocal::new( [rotation[1], 0]);
    call2(M_MTX_YROT_M, body.matrix_addr(), yaw.as_ptr() as u32);

    let tilt = head.tilt() as f64;
    let zero = read_f32(crate::platform::rel(0x80B2_F430)) as f64;
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(PSMTX_TRANS, zero, tilt, zero, scratch.as_mut_ptr() as u32);
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch.as_ptr() as u32,
        body.matrix_addr(),
    );

    let pitch = crate::platform::GuestLocal::new( [rotation[0], 0]);
    call2(M_MTX_XROT_M, body.matrix_addr(), pitch.as_ptr() as u32);

    call4_f64x3(PSMTX_TRANS, zero, -tilt, zero, scratch.as_mut_ptr() as u32);
    call3(
        PSMTX_CONCAT,
        body.matrix_addr(),
        scratch.as_ptr() as u32,
        body.matrix_addr(),
    );

    let roll = crate::platform::GuestLocal::new( [rotation[2], 0]);
    call2(M_MTX_ZROT_M, body.matrix_addr(), roll.as_ptr() as u32);

    call2(SCN_LEAF_SET_LOCAL_MTX, head.head_holder_addr(), body.matrix_addr());
    call2(SCN_LEAF_SET_SCALE, head.head_holder_addr(), body.scale().addr);
    call2(SCN_LEAF_CALC, head.head_holder_addr(), 0);
}

/// Binds the `g3d/karon.brres` model and the `karon_head`/`head_anim` clips.
///
/// The model object at `+0x524` is created first, then `g3d/karon.brres` is
/// loaded under the name `karon` and stored at `+0x540`. The `karon_head` mesh
/// is bound to the holder at `+0x544` with animation id `0x20`, the clip
/// `head_anim` is bound to `+0x584`, its key is attached to `+0x544` and the
/// blend at `0x80B2F420` is finally applied.
///
/// # Original
/// - Ghidra: `FUN_80aa2310` at `0x80AA2310` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2310_FUN_80aa2310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor whose `+0x524` sub-object is initialised.
///
/// # Side effects
/// Allocates the model resource and writes `+0x540`; binds two holders.
///
/// # Safety
/// The resource manager at `0x8042A038` and every holder must be valid.
///
/// # Confidence
/// high - both names, the animation id and every holder store are explicit.
pub unsafe fn kanon_head_bind_model_and_clip_80aa2310(actor: usize) {
    let head_v = DaEnKanonHead::at(actor);
    call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        head_v.model_loader_addr(),
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );

    let model = call3(
        D_RES_GET_RES,
        platform::read_u32(0x8042_A038) + 4,
        // "karon"
        crate::platform::rel(MODEL_NAME as u32),
        // "g3d/karon.brres"
        crate::platform::rel(BRRES_PATH as u32),
    );
    head_v.set_brres(model);

    // "karon_head"
    let head = call2(RES_FILE_GET_RES_MDL, (actor + DaEnKanonHead::OFFSET_BRRES) as u32, crate::platform::rel(HEAD_NODE_NAME as u32));
    let mut head_slot = crate::platform::GuestLocal::new( [head]);
    call6(
        MDL_CREATE,
        head_v.head_holder_addr(),
        head_slot.as_mut_ptr() as u32,
        head_v.model_loader_addr(),
        0x20,
        1,
        0,
    );
    call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, head_v.head_holder_addr());

    // "head_anim"
    let clip = call2(RES_FILE_GET_RES_ANM_CHR, (actor + DaEnKanonHead::OFFSET_BRRES) as u32, crate::platform::rel(HEAD_CLIP_NAME as u32));
    let mut body_ref = crate::platform::GuestLocal::new( [head]);
    let mut clip_slot = crate::platform::GuestLocal::new( [clip]);
    call5(
        ANM_CHR_CREATE,
        head_v.clip_holder_addr(),
        body_ref.as_mut_ptr() as u32,
        clip_slot.as_mut_ptr() as u32,
        head_v.model_loader_addr(),
        0,
    );

    let mut clip_ref = crate::platform::GuestLocal::new( [clip]);
    call4(
        ANM_CHR_SET_ANM,
        head_v.clip_holder_addr(),
        head_v.head_holder_addr(),
        clip_ref.as_mut_ptr() as u32,
        0,
    );
    call3_f64(
        MDL_SET_ANM,
        read_f32(crate::platform::rel(BLEND_WEIGHT)) as f64,
        head_v.head_holder_addr(),
        head_v.clip_holder_addr(),
    );
    call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, head_v.model_loader_addr());
}

/// Spawns the `Wm_en_landsmoke_s` landing effect at the actor's feet.
///
/// The effect point is `(x, y, 0x80B2F460)`. When `+0x5CC == 1` the effect also
/// receives a uniform `0x80B2F468` scale, otherwise it is spawned with the
/// default scale.
///
/// # Original
/// - Ghidra: `FUN_80aa2580` at `0x80AA2580` (148 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2580_FUN_80aa2580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor that provides `x`, `y` and `+0x5CC`.
///
/// # Side effects
/// Spawns one effect through `0x8016C890`.
///
/// # Safety
/// The effect system must be initialised.
///
/// # Confidence
/// high - the branch, the two vectors and the five-argument spawn are literal.
pub unsafe fn kanon_head_spawn_landsmoke_at_actor_80aa2580(actor: usize) {
    let body = DBaseActor::at(actor);
    let head = DaEnKanonHead::at(actor);
    let mut position = crate::platform::GuestLocal::new( [
        body.pos().x().to_bits(),
        body.pos().y().to_bits(),
        platform::read_u32(crate::platform::rel(LANDSMOKE_Z)),
    ]);

    if head.unk_5cc() == 1 {
        let mut scale = crate::platform::GuestLocal::new( [platform::read_u32(crate::platform::rel(LANDSMOKE_SCALE)); 3]);
        call5(
            M_EF_CREATE_EFFECT,
            // "Wm_en_landsmoke_s"
            crate::platform::rel(LANDSMOKE_EFFECT as u32),
            0,
            position.as_mut_ptr() as u32,
            0,
            scale.as_mut_ptr() as u32,
        );
    } else {
        call5(
            M_EF_CREATE_EFFECT,
            crate::platform::rel(LANDSMOKE_EFFECT as u32),
            0,
            position.as_mut_ptr() as u32,
            0,
            0,
        );
    }
}

/// Requests the `daEnKanon_c` touch sound at the actor position.
///
/// `+0x5CC == 1` selects sound `0x1D7`, anything else sound `0x1D4`. Both are
/// requested from the sound manager word at `0x80429D5C`, with the first word of
/// the actor as owner and the vector built from `+0xAC`.
///
/// # Original
/// - Ghidra: `FUN_80aa2620` at `0x80AA2620` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa2620_FUN_80aa2620.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnKanon_c` actor; its first word is the request owner.
///
/// # Side effects
/// Copies the position into a stack vector and issues one sound request.
///
/// # Safety
/// The sound manager must be initialised.
///
/// # Confidence
/// high - both sound ids, the owner word and the shared argument tuple are
/// literal.
pub unsafe fn kanon_head_hold_enemy_sound_80aa2620(actor: usize) {
    let body = DBaseActor::at(actor);
    let head = DaEnKanonHead::at(actor);
    let owner = platform::read_u32(actor);
    let mut vector = crate::platform::GuestLocal::new( [0u8; 16]);
    call2(
        D_AUDIO_CVT_SND_OBJCT_POS,
        vector.as_mut_ptr() as u32,
        body.pos().addr,
    );

    let sound = if head.unk_5cc() == 1 {
        0x1D7
    } else {
        0x1D4
    };
    call5(
        SND_OBJCT_CMN_EMY_HOLD_SOUND,
        platform::read_u32(0x8042_9D5C),
        sound,
        owner,
        vector.as_mut_ptr() as u32,
        0,
    );
}

/// `daEnKanon_c` frame handler: integrate the launch velocity, then probe both
/// sides of the head.
///
/// The actor is recovered from the `0x802DCD74` section prologue, runs the two
/// base updates, integrates `+0x5BC..+0x5C4` into the position, and branches on
/// the `+0x1EC` animation/ground query. While that query reports zero the three
/// velocity words are cleared; otherwise `+0xEC` is reset, a four-step counter
/// at `+0x5D4` walks `+0x5DC` down by `0x100` (steps 0 and 1) or zeroes `+0xE8`
/// and `+0x5DC` (steps 2 and up, clamped at 4), the landing effect is spawned
/// while the counter is below 4, and the velocity is re-seeded from
/// `+0x20C..+0x214`. The tail probes the two side offsets of `0x8042C1A0` and
/// ORs both collision masks into `+0x274`.
///
/// # Original
/// - Ghidra: `FUN_80aa26c0` at `0x80AA26C0` (464 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa26c0_FUN_80aa26c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the actor is the incoming `r3`
///   (`mr r31,r3`).
///
/// # Arguments
/// - `actor`: the `daEnKanon_c` actor, passed in `r3`.
///
/// # Side effects
/// Moves the actor, writes `+0xE8`/`+0xEC`/`+0x5BC..+0x5C4`/`+0x5D4`/`+0x5DC`,
/// may spawn the landing effect, and ORs two probe masks into `+0x274`.
///
/// # Safety
/// `actor` must be the live actor.
///
/// # Confidence
/// medium - the frame flow is literal; the `2^52` side conversion is modelled as
/// the signed table value it computes and `0x80072CB0` is left unnamed.
pub unsafe fn kanon_head_integrate_launch_and_probe_walls_80aa26c0(actor: usize) {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    let head = DaEnKanonHead::at(actor);
    call1(D_BASE_ACTOR_CALC_SPEED_Y, actor as u32);
    call1(D_EN_POS_MOVE, actor as u32);

    body.pos().set_x(body.pos().x() + head.launch_vel_x());
    body.pos().set_y(body.pos().y() + head.launch_vel_y());
    body.pos().set_z(body.pos().z() + head.launch_vel_z());

    let zero = read_f32(crate::platform::rel(0x80B2_F430));
    if call1(D_BC_CHECK_FOOT_ENM, act.bc().addr) == 0 {
        head.set_launch_vel_x(zero);
        head.set_launch_vel_y(zero);
        head.set_launch_vel_z(zero);
    } else {
        let mut step = head.step_counter();
        body.speed().set_y(zero);
        if step < 2 {
            head.set_spin_delta(head.spin_delta().wrapping_sub(0x100));
            body.speed().set_y(read_f32(crate::platform::rel(BLEND_WEIGHT)));
            step += 1;
            head.set_step_counter(step);
        } else {
            step += 1;
            if step > 3 {
                step = 4;
            }
            head.set_step_counter(step);
            body.speed().set_x(zero);
            head.set_spin_delta(0);
        }

        if head.step_counter() < 4 {
            platform::in_frame(crate::platform::rel(0x80AA_2580u32), || kanon_head_spawn_landsmoke_at_actor_80aa2580(actor));
        }

        head.set_launch_vel_x(act.bc().unk_20());
        head.set_launch_vel_y(act.bc().unk_24());
        head.set_launch_vel_z(act.bc().unk_28());
    }

    // observed: `clz` of the comparison selects the side row of 0x8042C1A0.
    let behind = body.pos().x() < act.bc().unk_4c();
    let first_side = if behind { 1 } else { 0 };
    // observed: the 2^52 idiom computes the signed table value -1 or +1.
    let first = platform::read_u8(DAT_8042C1A0 + first_side) as i8 as f32;
    let mut first_probe = crate::platform::GuestLocal::new( [first]);
    let mut mask = call2(
        D_BC_CHECK_WALL_ENM,
        act.bc().addr,
        first_probe.as_mut_ptr() as u32,
    );

    let second_side = if behind { 0 } else { 1 };
    let second = platform::read_u8(DAT_8042C1A0 + second_side) as i8 as f32;
    let mut second_probe = crate::platform::GuestLocal::new( [second]);
    mask |= call2(
        D_BC_CHECK_WALL_ENM,
        act.bc().addr,
        second_probe.as_mut_ptr() as u32,
    );

    act.bc().set_unk_88(act.bc().unk_88() | mask);
}

/// State node-arm callback of the `0xA58`-byte `keronpa` plant family.
///
/// A null node is returned untouched. Otherwise `0x8015F800(node, 0)` detaches
/// it and a positive `count` also calls the arm helper `0x802B9280(node)`.
///
/// # Original
/// - Ghidra: `FUN_80aa3190` at `0x80AA3190` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa3190_FUN_80aa3190.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - state link node; may be null.
/// * `count` - arm count; only a positive value arms the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// May detach and re-arm the node through `main.dol`.
///
/// # Safety
/// `node` must be a live state node when non-null.
///
/// # Confidence
/// high - the same three-part body as [`s_f_state_id_da_en_kanon_destruct`], called by the family's
/// own state table.
pub unsafe fn s_f_state_id_da_en_kanon_head_destruct(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(S_STATE_ID_DT, node as u32, 0);
        if count > 0 {
            call1(DL, node as u32);
        }
    }
    node
}

/// `0x802DCBFC` state-destructor forwarder (`keronpa` family copy).
///
/// # Original
/// - Ghidra: `FUN_80aa32b0` at `0x80AA32B0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa32b0_FUN_80aa32b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_kanon_execute_state`].
///
/// # Confidence
/// medium - the three-argument call is literal; the `r12` receiver shuffle is
/// outside the printed body.
pub unsafe fn s_f_state_id_da_en_kanon_head_execute_state(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` state-destructor forwarder (`keronpa` family copy).
///
/// # Original
/// - Ghidra: `FUN_80aa32e0` at `0x80AA32E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80aa32e0_FUN_80aa32e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_kanon_execute_state`].
///
/// # Confidence
/// medium - identical to [`s_f_state_id_da_en_kanon_head_execute_state`]; the call is literal.
pub unsafe fn s_f_state_id_da_en_kanon_head_finalize_state(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
