//! daEnJimenPakkunBase_c: the shared body of the ground piranha plant family (unit piranha_plant_ground_base). Its file holds 19 functions; own fields start at 0x524 (base dEn_c, as the death block accessors show).
//! It owns a resource accessor, a part object, an attack animation holder and a damage animation holder, and a four-point hit window.
//! Its death states are die_other (plays the dead clip) and die_ice_break (plays the ice clip after a freeze); the fire and hip-attack contact replies are the two callbacks.
//! Start at da_en_jimen_pakkun_base_final_update for the per-frame update and da_en_jimen_pakkun_base_create_mdl for model setup.

#![allow(unused_imports)]

use crate::game::layouts::{Tbl802EE5E8};
use crate::game::layouts::{ChainNode};
use crate::game::layouts::{ActorManager, ContactRec, DBaseActor, DEn, DaEnJimenPakkunBase};
use crate::platform::GuestLocal;
use crate::enemies::common_ag::{S_STATE_ID_DT, BANM_SET_RATE, DL, STRCMP, STRRCHR};
use crate::ui::hud::*;


// ---------------------------------------------------------------------------
// Model load and per-frame body
// ---------------------------------------------------------------------------

/// Loads the pakkun model archive, resolves the model and the attack and damage clips, builds the
/// part adapter and the two animation holders, links them, applies a zero rate and finalises the
/// resource accessor.
///
/// # Original
/// - Ghidra: `FUN_8002f0e0` at `0x8002F0E0` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f0e0_FUN_8002f0e0.c`
/// - observed: the prologue opens at `0x8002F0E0` and the only `blr` is at
///   `0x8002F240`, so the real extent is `0x160` (352 bytes); the
///   `functions.tsv` size is four bytes larger.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x524`, `+0x540`,
///   `+0x544`, `+0x584` and `+0x5BC` are written.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one BRRES archive, allocates the model and two clip holders, and
/// links them into the adapter. The resource system must already be up.
///
/// # Safety
/// `actor` must be a live actor and the archive/resource system initialised;
/// `+0x544` must be a valid object whose vtable holds slot `+0x18`.
///
/// # Confidence
/// high - every call, offset, name string and constant is literal; the
/// adapter/holder roles come from the identical big-shell body in
/// `crate::game::bases`.
pub unsafe fn da_en_jimen_pakkun_base_create_mdl(actor: usize) {
    let pk = DaEnJimenPakkunBase::at(actor);
    call5(
        FN_800690C0_F,
        pk.accessor_addr(),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48_F),
        0,
        0x20,
    );

    // +0x540: archive/model slot filled by the loader.
    let mut model = GuestLocal::new(platform::call3(
        FN_800DF180_F,
        platform::read_u32(G_SDA_5648_F) + 4,
        S_PAKKUN_F as u32,
        S_G3D_PAKKUN_BRRES_F as u32,
    ));
    pk.set_unk_540(*model);

    *model = platform::call2(FN_80239E30_F, (actor + 0x540) as u32, S_PAKKUN_F as u32);
    platform::call6(
        FN_80169D90_F,
        pk.part_addr(),
        p32((model.as_ptr() as *const u32) as usize),
        pk.accessor_addr(),
        0x120,
        1,
        0,
    );
    platform::call1(FN_80064BD0_F, pk.part_addr());

    let attack = GuestLocal::new(platform::call2(FN_8023A0B0_F, (actor + 0x540) as u32, S_ATTACK_F as u32));
    platform::call5(
        FN_801650D0_F,
        pk.attack_anim_addr(),
        p32((model.as_ptr() as *const u32) as usize),
        p32((attack.as_ptr() as *const u32) as usize),
        pk.accessor_addr(),
        0,
    );

    let damage = GuestLocal::new(platform::call2(FN_8023A190_F, (actor + 0x540) as u32, S_DAMAGE_F as u32));
    platform::call6(
        FN_80165C30_F,
        pk.damage_anim_addr(),
        p32((model.as_ptr() as *const u32) as usize),
        p32((damage.as_ptr() as *const u32) as usize),
        pk.accessor_addr(),
        0,
        1,
    );

    platform::call5(
        FN_80165FD0_F,
        pk.damage_anim_addr(),
        pk.part_addr(),
        p32((damage.as_ptr() as *const u32) as usize),
        0,
        1,
    );

    // observed: `(**(code **)(*(int *)(actor + 0x544) + 0x18))(...)`
    // receives the part object and the `+0x5BC` holder.
    let attach = vtable_method(pk.part_addr() as usize, 0, 0x18);
    platform::call2(attach, pk.part_addr(), pk.damage_anim_addr());

    w205f_call_f32_u32x2(
        FN_801662F0_F,
        read_f32(F32_SDA2_7C14_F),
        pk.damage_anim_addr(),
        0,
    );
    w205f_call_f32_u32x2(
        FN_80166310_F,
        read_f32(F32_SDA2_7C14_F),
        pk.damage_anim_addr(),
        0,
    );

    platform::call1(FN_8016A8E0_F, pk.accessor_addr());
}

/// Rebuilds the actor's transform from its position, which is lowered by one unit, and its three
/// angles, applies the two 16-unit offsets, pushes the transform and translation to the part
/// object, and then samples the joints.
///
/// # Original
/// - Ghidra: `FUN_8002f3f0` at `0x8002F3F0` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f3f0_FUN_8002f3f0.c`
/// - observed: the only `blr` is at `0x8002F53C`, so the real extent is
///   `0x150` (336 bytes), the same as the `functions.tsv` size.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; reads `+0xAC..+0xB4`,
///   `+0x100..+0x104` and `+0x464..+0x46C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 0x30-byte matrix at `+0x7C`, three halfword angles are
/// rewritten in place by `0x80064AF0`, and the `+0x544` part object is
/// updated twice by [`da_en_jimen_pakkun_base_calc_jnt`].
///
/// # Safety
/// `actor` must be live; `+0x7C` must address 0x30 writable bytes and
/// `+0x544` must be a constructed part object.
///
/// # Confidence
/// high - every constant, rotation slot and copy is literal; the
/// Z/Y/X attribution of `0x8016EEF0`/`0x8016EDD0`/`0x8016ECB0` follows the
/// already-translated call site in `crate::engine::display`.
pub unsafe fn da_en_jimen_pakkun_base_calc_mdl(actor: usize) {
    let pos = DBaseActor::at(actor).pos();
    let pk = DaEnJimenPakkunBase::at(actor);
    let mut point = GuestLocal::new([
        pos.x(),
        pos.y() - read_f32(F32_SDA2_7C18_F),
        pos.z(),
    ]);
    let mut angles = GuestLocal::new([
        (DBaseActor::at(actor).angle().x() as u16),
        (DBaseActor::at(actor).angle().y() as u16),
        (DBaseActor::at(actor).angle().z() as u16),
    ]);
    platform::call3(
        FN_80064AF0_F,
        p32(point.as_mut_ptr() as usize),
        p32(angles.as_mut_ptr() as usize),
        1,
    );

    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        point[0] as f64,
        point[1] as f64,
        point[2] as f64,
        DBaseActor::at(actor).matrix_addr(),
    );

    // observed: the Z angle (`+0x104`) is applied first, then Y (`+0x102`).
    let mut angle_z = GuestLocal::new([angles[2]]);
    platform::call2(FN_8016EEF0_F, DBaseActor::at(actor).matrix_addr(), p32(angle_z.as_mut_ptr() as usize));
    let mut angle_y = GuestLocal::new([angles[1]]);
    platform::call2(FN_8016EDD0_F, DBaseActor::at(actor).matrix_addr(), p32(angle_y.as_mut_ptr() as usize));

    let mut offset = crate::platform::GuestLocal::at_frame_unwritten(0x68, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7C10_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        DBaseActor::at(actor).matrix_addr(),
        p32(offset.as_ptr() as usize),
        DBaseActor::at(actor).matrix_addr(),
    );

    let mut angle_x = GuestLocal::new([angles[0]]);
    platform::call2(FN_8016ECB0_F, DBaseActor::at(actor).matrix_addr(), p32(angle_x.as_mut_ptr() as usize));

    let mut back = crate::platform::GuestLocal::at_frame_unwritten(0x38, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7C0C_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(back.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        DBaseActor::at(actor).matrix_addr(),
        p32(back.as_ptr() as usize),
        DBaseActor::at(actor).matrix_addr(),
    );

    platform::call2(FN_8016A170_F, pk.part_addr(), DBaseActor::at(actor).matrix_addr());

    let mut translation = GuestLocal::new([
        DEn::at(actor).boyo_scale().x(),
        DEn::at(actor).boyo_scale().y(),
        DEn::at(actor).boyo_scale().z(),
    ]);
    platform::call2(
        FN_8016A150_F,
        pk.part_addr(),
        p32(translation.as_mut_ptr() as usize),
    );
    platform::call2(FN_8016A1A0_F, pk.part_addr(), 0);

    platform::in_frame(0x8002_F730u32, || da_en_jimen_pakkun_base_calc_jnt(actor));
}

/// Derives the hit-box window from the current position and the two sampled nodes. The half height
/// is clamped to at least 3.0, and the vertical centre is offset by a constant chosen from the
/// direction flag.
///
/// # Original
/// - Ghidra: `FUN_8002f540` at `0x8002F540` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f540_FUN_8002f540.c`
/// - observed: the only `blr` is at `0x8002F5E8`, so the real extent is
///   `0xA8` (168 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; reads `+0xAC..+0xB0`,
///   `+0x73C`, `+0x740` and `+0x764`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six floats at `+0x164`, `+0x168` and `+0x6A8..+0x6B4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the fsubs/fadds order, the `fabs`+`frsp` clamp and the
/// `-28.0`/`+28.0` select are all read directly from the instruction words.
pub unsafe fn da_en_jimen_pakkun_base_calc_cc_info(actor: usize) {
    let pos = DBaseActor::at(actor).pos();
    let pk = DaEnJimenPakkunBase::at(actor);
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_1c(pk.unk_730() - pos.x());
    crate::game::layouts::DActor::at(actor as usize).cc().set_unk_20(pk.unk_734() - pos.y());

    // observed: `+0x764 == 1` selects -28.0f, every other value +28.0f.
    let direction = if (pk.unk_764() as i32) == 1 {
        read_f32(F32_SDA2_7C08_F)
    } else {
        read_f32(F32_SDA2_7C04_F)
    };

    let x = pos.x();
    let y = pos.y();
    let scale = read_f32(F32_SDA2_7C00_F);

    let mut half_height = (scale * (pk.node_b_x() - x)).abs();
    if half_height < read_f32(F32_SDA2_7BFC_F) {
        half_height = read_f32(F32_SDA2_7BFC_F);
    }

    pk.set_window_0(scale * (pk.node_b_x() + x) - x);
    pk.set_unk_6ac(// observed: `fadds f2,+0x740,y` first, then `direction +`.
        scale * (direction + (pk.node_b_y() + y)) - y);
    pk.set_window_half_height(half_height);
    pk.set_window_3((scale * (pk.node_b_y() - y)).abs());
}

/// Samples two nodes of the part object and stores four points: the first node, the second node,
/// and the two later points that are taken from them with offsets.
///
/// # Original
/// - Ghidra: `FUN_8002f730` at `0x8002F730` (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f730_FUN_8002f730.c`
/// - observed: the only `blr` is at `0x8002F860`, so the real extent is
///   `0x130` (304 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x544` is the part object
///   and `+0x730..+0x754` receive the five points.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five 3-float stores, plus whatever `0x80168180`/`0x8016F150` do to the
/// part object and the scratch matrix.
///
/// # Safety
/// `actor` must be live; nodes `6` and `8` of `+0x544` must exist.
///
/// # Confidence
/// high - the five offsets and their order are literal; the node indices and
/// the 0x30-byte matrix block are the ones the export shows.
pub unsafe fn da_en_jimen_pakkun_base_calc_jnt(actor: usize) {
    let pk = DaEnJimenPakkunBase::at(actor);
    // The original's stack slots: the matrix at `r1 + 0xF8`, the offsets at
    // `0xC8`, `0x98`, `0x68`, `0x38` and `0x08`.
    let mut matrix = crate::platform::GuestLocal::at_frame_unwritten(0xF8, [0u8; 0x30]);

    platform::call3(
        FN_80168180_F,
        pk.part_addr(),
        6,
        p32(matrix.as_mut_ptr() as usize),
    );

    // observed: the five offsets sit in five distinct stack slots of the
    // original, so they stay five distinct blocks here.
    let mut offset_a = crate::platform::GuestLocal::at_frame_unwritten(0xC8, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BF0_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_a.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_a.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );
    platform::call2(
        FN_8016F130_F,
        p32(matrix.as_ptr() as usize),
        (actor + 0x730) as u32,
    );

    let mut offset_b = crate::platform::GuestLocal::at_frame_unwritten(0x98, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BEC_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_b.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_b.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );

    let mut offset_c = crate::platform::GuestLocal::at_frame_unwritten(0x68, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BF8_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_c.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_c.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );
    platform::call2(
        FN_8016F130_F,
        p32(matrix.as_ptr() as usize),
        (actor + 0x73C) as u32,
    );

    let mut offset_d = crate::platform::GuestLocal::at_frame_unwritten(0x38, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BE8_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_d.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_d.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );

    let mut offset_e = crate::platform::GuestLocal::at_frame_unwritten(0x08, [0u8; 0x30]);
    w205f_call_f64x3_u32(
        FN_801C0BD0_F,
        read_f32(F32_SDA2_7C14_F) as f64,
        read_f32(F32_SDA2_7BF0_F) as f64,
        read_f32(F32_SDA2_7C14_F) as f64,
        p32(offset_e.as_mut_ptr() as usize),
    );
    platform::call3(
        FN_801C0540_F,
        p32(matrix.as_mut_ptr() as usize),
        p32(offset_e.as_ptr() as usize),
        p32(matrix.as_mut_ptr() as usize),
    );
    platform::call2(
        FN_8016F130_F,
        p32(matrix.as_ptr() as usize),
        pk.unk_748_addr(),
    );
    platform::call1(FN_8016F150_F, p32(matrix.as_mut_ptr() as usize));

    platform::call3(
        FN_80168180_F,
        pk.part_addr(),
        8,
        p32(matrix.as_mut_ptr() as usize),
    );
    platform::call2(
        FN_8016F130_F,
        p32(matrix.as_ptr() as usize),
        pk.unk_754_addr(),
    );
}

// ---------------------------------------------------------------------------
// Contact handlers and the clip blend
// ---------------------------------------------------------------------------

/// Calls the collision response with its three words unless the predicate for those words reports a
/// hit.
///
/// # Original
/// - Ghidra: `FUN_8002f910` at `0x8002F910` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f910_FUN_8002f910.c`
/// - observed: the only `blr` is at `0x8002F96C`, so the real extent is
///   `0x5C` (92 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `a`, `b`, `c`: the three words the C forwards unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the collision response only when the predicate is clear.
///
/// # Safety
/// The forwarded words must be valid for `0x80095C80`.
///
/// # Confidence
/// medium - guard and forwarding are literal, but both callees are
/// unprototyped, so the meaning of the three words stays `unknown:`; the
/// body is byte-identical to `0x80688860` in `crate::game::bases`.
pub unsafe fn da_en_jimen_pakkun_base_normal_vs_yoshi_hit_check(a: u32, b: u32, c: u32) {
    if crate::platform::call4(FN_800964A0_F, a, b, c, 1) == 0 {
        platform::call3(FN_80095C80_F, a, b, c);
    }
}

/// Handles a hip attack from a player. It reads the player's class byte and checks the cooldown
/// slot for that class; if the slot is clear, it arms the slot, calls the actor's hit virtual with
/// the player, and plays sound 0x161 at the actor's position. Always returns 1.
///
/// # Original
/// - Ghidra: `FUN_8002f970` at `0x8002F970` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002f970_FUN_8002f970.c`
/// - observed: the only `blr` is at `0x8002FA4C`, so the real extent is
///   `0xDC` (220 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x60` is the vtable slot
///   holder, `+0x504` the cooldown array and `+0xAC` the position.
/// - `_unused`: the export's second word (`r4`), never read.
/// - `contact`: contact record; `+0x04` is the player object.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Writes one `u16` cooldown, calls one virtual method and posts one sound.
///
/// # Safety
/// `actor` and `contact` must be live; the player object must have the `+0x60`
/// vtable and the cooldown index must stay inside the `+0x504` array.
///
/// # Confidence
/// medium - the guard, the `0x10`, the two virtual slots and the `0x161` sound
/// are literal; the `+0x504` array's element type and the class byte's
/// meaning are inferred from their use.
pub unsafe fn da_en_jimen_pakkun_base_hit_callback_yoshi_hip_attk(actor: usize, _unused: u32, contact: usize) -> u32 {
    let other = ContactRec::at(contact).player() as usize;

    let name = platform::call1(
        vtable_method(other, 0x60, 0x6C),
        other as u32,
    ) as usize;
    // observed: extsb + `<<1` gives the signed byte index times two.
    let index = (platform::read_u8(name) as i8 as i32) as u32;
    let slot = actor
        .wrapping_add(index.wrapping_mul(2) as usize)
        .wrapping_add(0x504);

    if platform::read_u16(slot) == 0 {
        // observed: the accessor is re-invoked, so the store recomputes the
        // index instead of reusing the compare's slot.
        let name = platform::call1(
            vtable_method(other, 0x60, 0x6C),
            other as u32,
        ) as usize;
        let index = (platform::read_u8(name) as i8 as i32) as u32;
        let store = actor
            .wrapping_add(index.wrapping_mul(2) as usize)
            .wrapping_add(0x504);
        platform::write_u16(store, 0x10);

        let answer = vtable_method(actor, 0x60, 0x258);
        platform::call2(answer, actor as u32, other as u32);

        let mut record = GuestLocal::new([0u32; 3]);
        platform::call2(
            FN_8006A4B0_F,
            p32(record.as_mut_ptr() as usize),
            (actor + 0xAC) as u32,
        );
        platform::call4(
            FN_80197F00_F,
            platform::read_u32(G_SDA_5924_F),
            0x161,
            p32(record.as_mut_ptr() as usize),
            0,
        );
    }
    1
}

/// Handles a fire contact. Once the fire latch is set it does nothing; otherwise it sets the latch,
/// runs the start virtual, requests the contact effect, plays a sound, spawns a contact effect for
/// player classes 0 to 3, and calls the finish virtual with the player. Always returns 1.
///
/// # Original
/// - Ghidra: `FUN_8002fa50` at `0x8002FA50` (324 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8002fa50_FUN_8002fa50.c`
/// - observed: the only `blr` is at `0x8002FB90`, so the real extent is
///   `0x140` (320 bytes); `functions.tsv` counts four padding bytes after it.
///
/// # Arguments
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x760` is the latch,
///   `+0x510` the attack word and `+0xAC` the position.
/// - `_unused`: the export's second word (`r4`), never read.
/// - `contact`: contact record; `+0x04` is the player object.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Latches `+0x760`, requests one effect and one sound, calls two virtual
/// slots and may spawn one contact effect.
///
/// # Safety
/// `actor` and `contact` must be live; the two managers must be initialised
/// before the effect/sound requests.
///
/// # Confidence
/// medium - all calls, offsets, constants and both virtual slots are literal;
/// the effect manager identities are the ones already documented in
/// `crate::game::enemies` for the identical REL body `0x80AE6D70`, while the
/// two manager roles themselves stay inferred.
pub unsafe fn da_en_jimen_pakkun_base_hit_callback_fire(actor: usize, _unused: u32, contact: usize) -> u32 {
    let pk = DaEnJimenPakkunBase::at(actor);
    if pk.unk_760() != 0 {
        return 1;
    }
    pk.set_unk_760(1);

    // observed: slot +0x224 is entered with the actor in `r3`.
    let start = vtable_method(actor, 0x60, 0x224);
    platform::call1(start, actor as u32);

    let other = ContactRec::at(contact).player() as usize;
    // observed: `fcmpo` + `cror 2,1,2` (GT|EQ) + `mfcr`/`rlwinm 3,31,31` +
    // `cntlzw` gives 1 exactly when the merged bit is clear, i.e. for
    // `v < 0.0` **and for unordered**.  `v < 0.0` alone would answer 0 for
    // NaN, so the exact form is `!(v >= 0.0)`.
    let side = (!(DBaseActor::at(other).speed().x() >= read_f32(F32_SDA2_7C14_F))) as u32;

    let mut position = GuestLocal::new([0u32; 4]);
    platform::call2(
        FN_8006CED0_F,
        p32(position.as_mut_ptr() as usize),
        actor as u32,
    );
    platform::call5(
        FN_80066630_F,
        platform::read_u32(G_SDA_5940_F),
        p32(position.as_ptr() as usize),
        side,
        1,
        0,
    );

    let name = platform::call1(
        vtable_method(other, 0x60, 0x6C),
        other as u32,
    ) as usize;
    let class_byte = platform::read_u8(name) as i8;
    if (class_byte as i32 as u32) < 4 {
        let attack = platform::call1(FN_8009F6D0_F, (actor + 0x510) as u32);
        w205f_call_f64x2_u32x4(
            FN_800E20A0_F,
            read_f32(F32_SDA2_63F8_F) as f64,
            read_f32(F32_SDA2_63F4_F) as f64,
            platform::read_u32(G_SDA_5630_F),
            actor as u32,
            attack,
            class_byte as i32 as u32,
        );
    }

    let mut record = GuestLocal::new([0u32; 2]);
    platform::call2(
        FN_8006A4B0_F,
        p32(record.as_mut_ptr() as usize),
        (actor + 0xAC) as u32,
    );
    platform::call4(
        FN_80197F00_F,
        platform::read_u32(G_SDA_5924_F),
        0x17B,
        p32(record.as_mut_ptr() as usize),
        0,
    );

    let finish = vtable_method(actor, 0x60, 0x140);
    platform::call2(finish, actor as u32, other as u32);
    1
}

/// Binds a named clip to the animation holder with the given loop flag, then applies the blend to
/// the part object.
///
/// # Original
/// - Ghidra: `FUN_80030140` at `0x80030140` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030140_FUN_80030140.c`
/// - observed: the prologue saves `f31` with `stfd r31` and copies `f1` into
///   it (`fmr f31,f1`), which proves the double argument; the only `blr` is
///   at `0x800301AC`, so the real extent is `0x6C` (108 bytes), four bytes
///   short of the `functions.tsv` size.
///
/// # Arguments
/// - `blend`: the `f64` blend weight.
/// - `actor`: the `daEnJimenFPakkun_c` instance; `+0x540` is the model bank,
///   `+0x544` the part object and `+0x584` the clip holder.
/// - `clip`: the clip-name string address.
/// - `loop_flag`: the fourth argument of `0x801651F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the holder's clip and starts the blend.
///
/// # Safety
/// `actor` must be live, `clip` must point to a NUL-terminated name and the
/// model bank must be initialised.
///
/// # Confidence
/// high - three calls and the `f64` receiver are literal; the call shape is
/// the one already documented for the identical REL body `0x80A8F330`'s
/// callees in `crate::game::enemies`.
pub unsafe fn da_en_jimen_pakkun_base_set_anm(blend: f64, actor: usize, clip: u32, loop_flag: u32) {
    let pk = DaEnJimenPakkunBase::at(actor);
    let handle = GuestLocal::new(platform::call2(FN_8023A0B0_F, (actor + 0x540) as u32, clip));
    platform::call4(
        FN_801651F0_F,
        pk.attack_anim_addr(),
        pk.part_addr(),
        p32((handle.as_ptr() as *const u32) as usize),
        loop_flag,
    );
    w205f_call_f64_u32x2(FN_80169F80_F, blend, pk.part_addr(), pk.attack_anim_addr());
}

// ---------------------------------------------------------------------------
// Bodies
// ---------------------------------------------------------------------------

/// Freezes the actor: binds the freeze clip with a zero blend, zeroes the animation rate, sets the
/// facing from the sign of the angle, and re-latches the angle from a two-entry table.
///
/// # Original
/// - Ghidra: `FUN_800301b0` at `0x800301B0` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800301b0_FUN_800301b0.c`
/// - observed: the only `blr` is at `0x80030228`, so the real extent is `0x7C`
///   (124 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0x102` is the signed angle halfword, `+0x348` the
///   owner index and `+0x584` the clip holder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the `+0x584` clip, sets its scale to `0.0`, and rewrites `+0x348`
/// and `+0x102`.
///
/// # Safety
/// `this` must be a live actor record and the model bank behind `+0x540` must
/// be initialised.
///
/// # Confidence
/// high - two calls, the `lha`/`cmpi`/`sth` sequence and the `lhzx` into
/// `0x8042C1A4` are literal; the clip name `"freeze"` and the `{8192, -8192}`
/// table pair were read out of the ELF image.
///
/// Ghidra: 800301b0 800301b0_FUN_800301b0.c
pub unsafe fn da_en_jimen_pakkun_base_set_ice_anm(this: usize) {
    let pk = DaEnJimenPakkunBase::at(this);
    platform::in_frame(0x8003_0140u32, || da_en_jimen_pakkun_base_set_anm(read_f32(F32_SDA2_7C14_F) as f64, this, S_FREEZE_A as u32, 1));
    call_f32_u32(BANM_SET_RATE, read_f32(F32_SDA2_7C14_F), p32(pk.attack_anim_addr() as usize));

    let limit = ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16) < 0;
    crate::game::layouts::DActor::at(this as usize).set_facing(limit as u8);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(TABLE_ANGLE_LIMITS + (limit as usize) * 2)) as i16);
}

/// Posts the death sound for the current counter and advances the counter. It then stamps the death
/// motion fields (speeds, fall limit, acceleration, death state, variant and killer slot) from a
/// static block, with the controller's index taken from the actor.
///
/// # Original
/// - Ghidra: `FUN_80030310` at `0x80030310` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030310_FUN_80030310.c`
/// - observed: the only `blr` is at `0x8003043C`, so the real extent is `0x130`
///   (304 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0xAC..+0xB4` is the position, `+0xD0`/`+0xD4` the
///   per-actor offset, `+0x348` the owner byte and `+0x510` the attack word.
/// - `mode`: `0` or `1` selects the extra `0x800943D0` effect request.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May post one effect, posts one sound and advances the sound counter, then
/// rewrites `+0x414..+0x432`.
///
/// # Safety
/// `this` must be writable through `+0x432` and the sound manager behind
/// `r13 - 0x5770` must be initialised.
///
/// # Confidence
/// high - every offset, the `fadds` pair, the two mode tests and the nine
/// stamped fields are literal. The one place Ghidra differs from the
/// disassembly is `+0x428`: the export stores the `0x8009F6F0` result there,
/// but `r3` is reloaded with `lfs r3,0x18(r1)` (the block's `+0x00` word) before
/// the `stw`, so the result is discarded and `+0x428` receives `0`. That
/// matches lane E's sibling block `0x802EE538`, whose `+0x14` word
/// (`0xFFFFFFFF`) `da_en_dpakkun_base_set_death_info_vanish` stores into the same field, so `+0x428` is a
/// signed index that this class initialises to `0` and that
/// [`da_en_jimen_pakkun_base_initialize_state_die_other`]/[`da_en_jimen_pakkun_base_initialize_state_die_ice_break`] guard with `>= 0`. The block, SDA2 and
/// table bytes were read out of `sys/main.dol`.
///
/// Ghidra: 80030310 80030310_FUN_80030310.c
pub unsafe fn da_en_jimen_pakkun_base_set_death_info_quake(this: usize, mode: u32) {
    let pos = DBaseActor::at(this).pos();
    let en = DEn::at(this);
    let mut point = GuestLocal::new([
        pos.x() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x(),
        pos.y() + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y(),
        read_f32(F32_SDA2_7BE4_A),
    ]);
    if mode == 0 || mode == 1 {
        platform::call1(FN_800943D0_A, p32(point.as_mut_ptr() as usize));
    }

    let manager = platform::read_u32(W203_ACTOR_MANAGER) as usize;
    platform::call3(
        FN_800A7C60_A,
        manager as u32,
        ActorManager::at(manager).death_sound_counter(),
        (this + 0xAC) as u32,
    );
    platform::call2(FN_800A7C00_A, manager as u32, 0);

    // observed: the counter is re-read after 0x800A7C00 advanced it, and the
    // clamped result is not stored anywhere.
    // `stw r3,0x428`: the call's result is stored.
    let kind = platform::call2(
        FN_8009F6F0_A,
        (this + 0x510) as u32,
        ActorManager::at(manager).death_sound_counter(),
    );

    en.set_death_pending(1);
    en.set_death_speed_x(read_f32(BLOCK_802EE5E8_A));
    en.set_death_speed_y(Tbl802EE5E8::at(BLOCK_802EE5E8_A).unk_4());
    en.set_death_fall_limit(read_f32(F32_SDA2_6DA8));
    en.set_death_accel(read_f32(F32_SDA2_6DB0));
    en.set_death_state(Tbl802EE5E8::at(BLOCK_802EE5E8_A).unk_10());
    en.set_death_unk_428(kind);
    en.set_death_unk_42c(Tbl802EE5E8::at(BLOCK_802EE5E8_A).unk_18());
    en.set_death_variant(crate::game::layouts::DActor::at(this as usize).facing());
    en.set_death_killer_slot((Tbl802EE5E8::at(BLOCK_802EE5E8_A).unk_1c() >> 16) as u8);
}

/// Starts the dead clip with a full blend, runs the two state virtuals, plays the death effect for
/// a non-negative kind when the controller type is in range, and sets the action state to 1.
///
/// # Original
/// - Ghidra: `FUN_80030440` at `0x80030440` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030440_FUN_80030440.c`
/// - observed: the only `blr` is at `0x800304F4`, so the real extent is `0xB8`
///   (184 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0x428` is the effect/kind index, `+0x431` the
///   controller-type byte and `+0x360` the latched reply flag.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the clip, calls two virtual slots, may spawn one effect and writes
/// `+0x360`.
///
/// # Safety
/// `this` must be a live actor record whose `+0x60` vtable has valid `+0x98`
/// and `+0x2B0` slots.
///
/// # Confidence
/// high - the two `bcctr` sites, the `extsb` on the type byte, the unsigned
/// `cmpli ... ,3`, the `cmpi ... ,50` and the final `li r0,1`/`stw r0,0x360`
/// are literal; the SDA2 floats are `0.0`/`24.0` in the image.
///
/// Ghidra: 80030440 80030440_FUN_80030440.c
pub unsafe fn da_en_jimen_pakkun_base_initialize_state_die_other(this: usize) {
    let en = DEn::at(this);
    platform::in_frame(0x8003_0140u32, || da_en_jimen_pakkun_base_set_anm(read_f32(F32_SDA2_7C18_F) as f64, this, S_DEAD_A as u32, 1));

    let slot_98 = vtable_method(this, 0x60, 0x98);
    platform::call1(slot_98, p32(this));
    let slot_2b0 = vtable_method(this, 0x60, 0x2B0);
    platform::call1(slot_2b0, p32(this));

    let kind = en.death_unk_428() as i32;
    // observed: `lbz` + `extsb`, so the byte is sign-extended before the
    // (unsigned) three-way bound and the signed equality test.
    let controller = en.death_killer_slot() as i8 as i32;
    if kind >= 0 {
        if (controller as u32) <= 3 {
            w205f_call_f64x2_u32x4(
                FN_800E20A0_F,
                read_f32(F32_SDA2_63F8_F) as f64,
                read_f32(F32_SDA2_63F4_F) as f64,
                platform::read_u32(G_SDA_A9D0_A),
                this as u32,
                kind as u32,
                controller as u32,
            );
        } else if controller == 0x32 {
            // observed: r5 (kind) and r6 (controller) are still set here.
            w205f_call_f64x2_u32x4(
                FN_800E23C0_A,
                read_f32(F32_SDA2_7C14_F) as f64,
                read_f32(F32_SDA2_7BC8_A) as f64,
                platform::read_u32(G_SDA_A9D0_A),
                this as u32,
                kind as u32,
                controller as u32,
            );
        }
    }

    crate::game::layouts::DActor::at(this as usize).set_action_state(1);
}

/// Posts sound 0x1A8 at the actor's position.
///
/// # Original
/// - Ghidra: `FUN_80030540` at `0x80030540` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030540_FUN_80030540.c`
/// - observed: the only `blr` is at `0x80030588`, so the real extent is `0x4C`
///   (76 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0xAC..+0xB4` is the position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One sound event at the actor position.
///
/// # Safety
/// The sound manager behind `r13 - 0x5924` must be initialised and `this + 0xAC`
/// must be a readable three-float vector.
///
/// # Confidence
/// high - the two calls, the `0x1A8` identifier and the zeroed fourth argument
/// are literal; the frame reserves the same 20-byte record the export prints.
///
/// Ghidra: 80030540 80030540_FUN_80030540.c
pub unsafe fn da_en_jimen_pakkun_base_down_se(this: usize) {
    let mut record = GuestLocal::new([0u32; 5]);
    platform::call2(FN_8006A4B0_F, p32(record.as_mut_ptr() as usize), (this + 0xAC) as u32);
    platform::call4(
        FN_80197F00_F,
        platform::read_u32(G_SDA_5924_F),
        0x1A8,
        p32(record.as_mut_ptr() as usize),
        0,
    );
}

/// Starts the ice-death clip with a zero blend and no loop, runs the state virtual, copies the
/// stamped death motion into the speeds, fall limit and acceleration, re-latches the angle limit,
/// optionally plays the death effect, and sets the height from the height selector.
///
/// # Original
/// - Ghidra: `FUN_80030680` at `0x80030680` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030680_FUN_80030680.c`
/// - observed: the only `blr` is at `0x80030798`, so the real extent is `0x11C`
///   (284 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; `+0x102` the signed angle halfword, `+0x348` the
///   owner byte, `+0x391` the height selector, `+0x414..+0x432` the stamped
///   block and `+0x459` its copy of the owner byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the clip, calls one virtual slot, rewrites `+0xE8..+0xFC`,
/// `+0x114..+0x11C`, `+0x274`, `+0x348`, `+0x102`, `+0x459` and `+0xB4`, and may
/// spawn one effect.
///
/// # Safety
/// `this` must be a live actor record whose `+0x60` vtable has a valid `+0x98`
/// slot.
///
/// # Confidence
/// high - the `lfs` sources (`+0x414`, `+0x418`, `+0x41C`, `+0x420`, `0.0f`),
/// the three `stfs` groups, the `lha`/`sth` angle pair and the two height
/// constants are literal. Ghidra prints `+0x274 = 0`; the disassembly shows
/// `lfs f3,0x41C(r31)` followed by `stw r3,0x274(r31)`, i.e. the word form of
/// `+0x41C`, which is what is reconstructed.
///
/// Ghidra: 80030680 80030680_FUN_80030680.c
pub unsafe fn da_en_jimen_pakkun_base_initialize_state_die_ice_break(this: usize) {
    let speed = DBaseActor::at(this).speed();
    let pk = DaEnJimenPakkunBase::at(this);
    let en = DEn::at(this);
    platform::in_frame(0x8003_0140u32, || da_en_jimen_pakkun_base_set_anm(
        read_f32(F32_SDA2_7C14_F) as f64,
        this,
        S_DEAD_ICE_A as u32,
        0,
    ));

    let slot_98 = vtable_method(this, 0x60, 0x98);
    platform::call1(slot_98, p32(this));

    // observed: the four loads below all read the stamped block, then f0 is
    // reused for the two `0.0f` stores.
    let f414 = en.death_speed_x();
    let f418 = en.death_speed_y();
    let f41c = en.death_fall_limit();
    let zero = read_f32(F32_SDA2_7C14_F);
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_88(0); // `li r3,0` at 0x800306C0
    speed.set_x(f414);
    speed.set_y(f418);
    speed.set_z(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(f41c);
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(zero);
    en.set_unk_459(en.death_variant());

    let limit = ((crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16) < 0;
    crate::game::layouts::DActor::at(this as usize).set_facing(limit as u8);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((platform::read_u16(TABLE_ANGLE_LIMITS + (limit as usize) * 2)) as i16);

    crate::game::layouts::DBaseActor::at(this as usize).set_accel(zero);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(en.death_accel());

    let kind = en.death_unk_428() as i32;
    let controller = en.death_killer_slot() as i8 as i32;
    if kind >= 0 && (controller as u32) <= 3 {
        w205f_call_f64x2_u32x4(
            FN_800E20A0_F,
            read_f32(F32_SDA2_63F8_F) as f64,
            read_f32(F32_SDA2_63F4_F) as f64,
            platform::read_u32(G_SDA_A9D0_A),
            this as u32,
            kind as u32,
            controller as u32,
        );
    }

    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(if pk.unk_391() == 1 {
            read_f32(F32_SDA2_7BC4_A)
        } else {
            read_f32(F32_SDA2_7BC0_A)
        });
}

/// Runs the per-frame model update and then the hit-window update.
///
/// # Original
/// - Ghidra: `FUN_80030910` at `0x80030910` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030910_FUN_80030910.c`
/// - observed: the only `blr` is at `0x80030940`, so the real extent is `0x34`
///   (52 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: actor record; forwarded to both helpers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Exactly the side effects of [`da_en_jimen_pakkun_base_calc_mdl`] and [`da_en_jimen_pakkun_base_calc_cc_info`].
///
/// # Safety
/// `this` must be a live actor record of the family those two helpers expect.
///
/// # Confidence
/// high - `mr r31,r3` / `bl 0x8002f3f0` / `mr r3,r31` / `bl 0x8002f540` is the
/// whole body, and both callees are already translated in this file.
///
/// Ghidra: 80030910 80030910_FUN_80030910.c
pub unsafe fn da_en_jimen_pakkun_base_final_update(this: usize) {
    platform::in_frame(0x8002_F3F0u32, || da_en_jimen_pakkun_base_calc_mdl(this));
    da_en_jimen_pakkun_base_calc_cc_info(this);
}

/// Destroys a state object, and frees it as well when the flag is positive.
///
/// # Original
/// - Ghidra: `FUN_80030e90` at `0x80030E90` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030e90_FUN_80030e90.c`
/// - observed: the only `blr` is at `0x80030EE8`, so the real extent is `0x5C`
///   (92 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: record to release; `0` is accepted and skipped.
/// - `free`: when greater than zero the storage is deallocated.
///
/// # Returns
/// `this`, so the caller can keep using the pointer value.
///
/// # Side effects
/// One `0x8015F800` destruction for a non-null record and at most one
/// `0x802B9280` release.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - `cmpi cr0,3,r3,0` / `beq` / `li r4,0` / `bl 0x8015f800` /
/// `cmpi cr0,31,r31,0` / `ble` / `bl 0x802b9280` / `mr r3,r30` reproduce the
/// body, and the same shape is already documented for [`s_f_state_fct_dt_80015e80`].
///
/// Ghidra: 80030e90 80030e90_FUN_80030e90.c
pub unsafe fn s_f_state_virtual_id_da_en_jimen_pakkun_base_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if free > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Walks up to five links of the child chain, asking each child in turn through its virtual. It
/// returns the parent of the first child that answers nonzero; when the fifth child also answers
/// zero, it continues the same walk from that child.
///
/// # Original
/// - Ghidra: `FUN_80030fe0` at `0x80030FE0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80030fe0_FUN_80030fe0.c`
/// - observed: the only `blr` is at `0x800310BC`, so the real extent is `0xE0`
///   (224 bytes) and matches `functions.tsv`. The recursive call is the
///   `bl 0x80030fe0` at `0x80031098`; both `return` paths (`0x800310A0` and
///   `0x800310A8`) load `r31`.
///
/// # Arguments
/// - `this`: the node whose children are tested.
///
/// # Returns
/// The deepest node whose child test reported non-zero, or the result of the
/// recursive call.
///
/// # Side effects
/// Up to five virtual calls through slot `+0x0C`.
///
/// # Safety
/// Every `+0x30` link must point to a readable object with a readable vtable and
/// a valid `+0x0C` slot.
///
/// # Confidence
/// high - the five `lwz r3,0x30(...)` / `lwz r12,0x0(r3)` / `lwz r12,0xc(r12)` /
/// `bcctr` groups, the four `lwz r31,0x30(r31)` advances and the `bl` at
/// `0x80031098` map one-to-one onto the loop below, which keeps `node` at the
/// parent of the child being tested so the failure return is exact.
///
/// Ghidra: 80030fe0 80030fe0_FUN_80030fe0.c
pub unsafe fn s_f_state_virtual_id_da_en_jimen_pakkun_base_super_id(this: usize) -> usize {
    let mut node = this;
    let mut level = 0u32;
    loop {
        let child = ChainNode::at(node).child() as usize;
        let matched = platform::call1(vtable_method(child, 0x00, 0x0C), p32(child));
        if matched != 0 {
            return node;
        }
        if level == 4 {
            // 0x80031094: after the fifth zero the recursion gets the child
            // just tested, loaded again from the parent.
            let next = ChainNode::at(node).child() as usize;
            return platform::in_frame(0x8003_0FE0u32, || s_f_state_virtual_id_da_en_jimen_pakkun_base_super_id(next));
        }
        // 0x80031010: `+0x30` is loaded again after the probe.
        node = ChainNode::at(node).child() as usize;
        level += 1;
    }
}

/// Compares the part of this object's name after its separator with the part of the key after its
/// separator, and reports whether they are equal.
///
/// # Original
/// - Ghidra: `FUN_800310c0` at `0x800310C0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800310c0_FUN_800310c0.c`
/// - observed: the only `blr` is at `0x80031144`, so the real extent is `0x88`
///   (136 bytes) and matches `functions.tsv`. The body is a byte-for-byte
///   duplicate of [`s_f_state_id_da_en_dpakkun_base_is_same_name`] at `0x8002EE30`.
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the name string.
/// - `key`: reference name string.
///
/// # Returns
/// `true` when `0x802E1AB4` reports the two tails equal.
///
/// # Side effects
/// One virtual call and two string scans; no writes.
///
/// # Safety
/// `this` must hold a readable vtable with a valid `+0x20` slot, and `key` must
/// be a valid NUL-terminated string.
///
/// # Confidence
/// high - `li r4,58` / `bl 0x802e1c40` / `cmpi` / `addi r31,r3,1` /
/// `lwz r12,0x20(r12)` / `mr r3,r30` / `bl 0x802e1c40` / `addi r3,r3,1` /
/// `bl 0x802e1ab4` / `cmpi` / `li r3,1` / `li r3,0` map one-to-one.
///
/// # Note
/// When the first search finds no separator the key pointer stays at `key`
/// (`addi r31,r3,1` is skipped by the `beq`), while the name tail is advanced
/// unconditionally (`addi r3,r3,1` is not guarded); the reconstruction keeps
/// both behaviours rather than guarding them.
///
/// Ghidra: 800310c0 800310c0_FUN_800310c0.c
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_base_is_same_name(this: usize, key: u32) -> bool {
    let hit = platform::call2(STRRCHR, key, 0x3A);
    let key_tail = if hit != 0 { hit.wrapping_add(1) } else { key };

    let name = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(STRRCHR, name, 0x3A);

    platform::call2(STRCMP, tail.wrapping_add(1), key_tail) == 0
}

// ---------------------------------------------------------------------------
// Bodies
// ---------------------------------------------------------------------------

/// Forwards the state's execute call through the state's vtable.
///
/// # Original
/// - Ghidra: `FUN_80031180` at `0x8003_1180` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80031180_FUN_80031180.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` / `bl 0x802dcbfc`;
///   the export prints `FUN_802dcbfc(b, b, a)` because it drops `r12`.
///
/// # Arguments
/// - `a`: object whose interface descriptor lives at `+0x18`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` dispatches to; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must address a live three-word descriptor and the resolved
/// method must accept `r3 = r4 = b`, `r5 = a`.
///
/// # Confidence
/// high - five literal instructions; the `r12` selector is the one documented
/// at `0x802DCBFC` (`lwz r0,0(r12)` / `lwz r11,4(r12)` / `lwz r12,8(r12)`).
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_base_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Forwards the state's finalize call through the state's vtable.
///
/// # Original
/// - Ghidra: `FUN_800311b0` at `0x8003_11B0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800311b0_FUN_800311b0.c`
/// - observed: byte-identical apart from `addi r12,r5,0x24`.
///
/// # Arguments
/// - `a`: object whose interface descriptor lives at `+0x24`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` dispatches to.
///
/// # Safety
/// `a + 0x24` must address a live three-word descriptor.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_id_da_en_jimen_pakkun_base_execute_state`] modulo the `r12` immediate.
pub unsafe fn s_f_state_id_da_en_jimen_pakkun_base_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
