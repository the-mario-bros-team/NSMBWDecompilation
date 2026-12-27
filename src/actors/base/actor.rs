//! `dActor_c`, the base of everything that is placed in a level.
//!
//! It adds to `dBaseActor_c` (`base_actor.rs`) the three collision sub-objects
//! (`dCc_c` hits, `dBc_c` background, `dRc_c` riding), the on-screen and
//! out-of-area checks, block hits, the carry bubble and the "eaten by Yoshi"
//! helpers. Position is at `+0xAC`, the vtable at `+0x60`.
//!
//! Start at [`d_actor_ctor`], the constructor, then [`d_actor_pre_execute_800643f0`]
//! (`preExecute`) and [`d_actor_actor_scr_out_check`] (the leave-the-screen check).
//!
//! The functions came from `src/game/stage.rs` and `src/game/player.rs`
//! (docs/LAYOUT.md); constants they share are still there.

#![allow(unused_imports)]

pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::layouts::{DActorCPoint, DBg, DBgParameter, SRangeDataF};
    use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B56E0
// ---------------------------------------------------------------------------

/// `screenCullCheck`: returns 1 when the rectangle at `point` is outside the
/// window of the moving background given by the caller, 0 when visible.
///
/// # Original
/// - Ghidra: `FUN_800b56e0` at `0x800B56E0` (348 bytes)
/// - Symbol: `dActor_c::screenCullCheck(const mVec3_c&, const sRangeDataF&, sRangeDataF, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/800b56e0_FUN_800b56e0.c`
/// - observed: `fVar6 = *(float *)(unaff_r2 + -0x6ae8) / *(float *)(*(int *)
///   (unaff_r13 + -0x58b0) + 0x90028);`, the `fVar5 * fVar7` / `fVar5 * fVar6`
///   blends, and the three `return 1` arms over `-param_3[2] <= ...`.
///
/// # Arguments
/// - `point`: two `f32` values (x, y).
/// - `rect`: four `f32` values (x, y, width, height).
/// - `window`: four `f32` values, the current background window.
///
/// # Returns
/// `1` when the sprite is outside the window, `0` when it is inside.
///
/// # Safety
/// All three pointers must be readable; the BG scene and camera owner must be
/// live.
///
/// # Confidence
/// medium - every product and comparison is literal, but the roles of the two
/// `r13-0x5590`/`r13-0x5594` offsets and of `camera+0x90028` are inferred.
pub unsafe fn d_actor_screen_cull_check(point: usize, rect: usize, window: usize) -> u32 {
    let scene = read_u32(G_BG_SCENE) as usize;
    let right_x = DActorCPoint::at(point).unk_0() + SRangeDataF::at(rect).unk_0();
    let sum_x = right_x - SRangeDataF::at(rect).unk_8();
    let z = DActorCPoint::at(point).unk_4() + SRangeDataF::at(rect).unk_4() + SRangeDataF::at(rect).unk_c();

    let camera = read_u32(G_CAMERA_OWNER) as usize;
    let step = read_f32(W94_F_6AE8) / DBg::at(camera).max_zoom_rate_inverse();
    let blend = read_f32(W94_F_6B08);
    let scroll_x = step * read_f32(W94_F_SCROLL_X);
    let scroll_z = step * read_f32(W94_F_SCROLL_Z);

    let origin_x = DBgParameter::at(scene).width();
    let origin_z = DBgParameter::at(scene).y();
    let limit_z = DBgParameter::at(scene).height();
    // observed: `dVar10` (the wrap result) is used exactly once, in this sum.
    // The wrap test gets `point.x + rect.x`, before the width is subtracted
    // (`0x800B5720 bl 0x80082240` with `f1 = f1 + f0`; the `fsubs` is at
    // `0x800B577C`).
    let wrap = bg_scene_wrap_x(right_x, scene);
    let x = sum_x - ((wrap + blend * origin_x) - blend * scroll_x);
    let z = z - ((origin_z - blend * limit_z) + blend * scroll_z);

    if -SRangeDataF::at(window).unk_8() > x + read_f32(W94_F_SPRITE_MARGIN) * SRangeDataF::at(rect).unk_8() {
        return 1;
    }
    if x > scroll_x + SRangeDataF::at(window).unk_c() {
        return 1;
    }
    if SRangeDataF::at(window).unk_0() < z - read_f32(W94_F_SPRITE_MARGIN) * SRangeDataF::at(rect).unk_c()
        || z < -(scroll_z + SRangeDataF::at(window).unk_4())
    {
        return 1;
    }
    0
}
}

pub use from_player::*;

/// The functions that came from `src/game/player.rs`.
mod from_player {
    use crate::game::layouts::{ActUnk800643f0ThisArr, ActUnkDActorActorScrOutCheckObjectArr};
    use crate::game::layouts::{ActUnk800651c0TableArr, RecCueTable80355e40E};
    use crate::game::layouts::{ActUnk800643f0VtableView, ActUnk80064540VtableView, ActUnk800646e0VtableView, ActUnk80064c10VtableView};
    use crate::game::layouts::{ActUnkDActorDeleteActorFlags, ActUnkDActorDeleteActorTimer, DActorCText};
    use crate::game::layouts::{DScStage, MVec2, PlUnkRecord3b0};
    use crate::game::layouts::{DaYoshi};
    use crate::game::layouts::{DAcPy, FBase};
    use crate::game::player::*;
    use crate::game::layouts::{DActor, DBaseActor};


// ---------------------------------------------------------------------------
// 0x80064110 - construct the player actor
// ---------------------------------------------------------------------------

/// Constructs a `dActor_c`: the base class, the collision sub-objects (`dCc_c`
/// at `+0x148`, `dBc_c` at `+0x1EC`, `dRc_c` at `+0x2DC`), the visible and
/// spawn boxes, the link to its stage spawn record and its area number
/// (`+0x349`).
///
/// # Original
/// - Ghidra: `FUN_80064110` at `0x80064110` (412 bytes)
/// - Symbol: `dActor_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/80064110_FUN_80064110.c`
///
/// # Arguments
/// - `this`: freshly allocated, zeroed actor object of at least `0x391` bytes.
///
/// # Returns
/// `this` (`r3` is reloaded from `r29` before the epilogue).
///
/// # Side effects
/// Five stores before the first call, the three sub-object initialisers, four
/// dead `stfs` spills of `256.0f`/`80.0f` to `r1+8..r1+0x14`, eight size
/// floats, seven scalar clears (`+0x34C`, `+0x350`, `+0x368`, `+0x36D`,
/// `+0x380`, `+0x38D`, `+0x390`), `0x800646E0(this, 0)`, eight more size
/// floats, one `0x8008E770` attach that reports the `+0x349` byte, the two
/// sub-object back-pointers, and the `0x80429D10` byte copied into four
/// fields.
///
/// # Safety
/// `this` must be a writable `0x391`-byte actor whose `+0x148`, `+0x1EC` and
/// `+0x2DC` sub-objects are either uninitialised or disposable, and the two
/// `r13` pointers must resolve to the record header/array.
///
/// # Confidence
/// high - every offset, both SDA float groups, the `mulli 0x3B0` record
/// stride, the `+0x2C == 0` null coercion, the zero `r0` register restored
/// from `r30`, and both helper calls are literal. The four `stfs` to the
/// scratch frame at `0x8006420C..0x80064224` are dead (nothing reloads them);
/// they are the compiler's inlined out-parameter scratch and are not
/// reproduced. Prologue 48 bytes, `blr` at `0x800642A8` (real body 408 bytes;
/// 412 in `functions.tsv` with the pad).
pub unsafe fn d_actor_ctor(this: usize) -> usize {
    platform::call1(FN_8006C6D0_B, this as u32);

    platform::write_u32(this + DActor::OFFSET_VPTR, DAT_80309F6C_B as u32);
    crate::game::layouts::DBaseActor::at(this as usize).set_unk_125(0);
    crate::game::layouts::DActor::at(this as usize).set_unk_128(-1);
    crate::game::layouts::DActor::at(this as usize).set_unk_13c(0);
    crate::game::layouts::DActor::at(this as usize).set_unk_140(read_f32(F32_ONE_8042BB28_B));

    // The three collision sub-objects: `dCc_c`, `dBc_c`, `dRc_c`.
    let actor = DActor { addr: this as u32 };
    platform::call1(FN_8008C200_B, actor.cc().addr);
    platform::call1(FN_8006CF40_B, actor.bc().addr);
    crate::engine::display::d_rc_construct(actor.rc().addr as usize);

    // observed 0x800641A0..0x800641B8: one `lfs` of `0.0f` reused for all
    // eight size floats before the eight scalar clears.
    let zero = read_f32(F32_ZERO_8042BB2C_B);
    actor.visible_size().set_x(zero);
    actor.visible_size().set_y(zero);
    actor.visible_offset().set_x(zero);
    actor.visible_offset().set_y(zero);
    crate::game::layouts::DActor::at(this as usize).unk_328().set_x(zero);
    crate::game::layouts::DActor::at(this as usize).unk_328().set_y(zero);
    crate::game::layouts::DActor::at(this as usize).unk_330().set_x(zero);
    crate::game::layouts::DActor::at(this as usize).unk_330().set_y(zero);

    crate::game::layouts::DActor::at(this as usize).set_spawn_flags_ptr(0);
    crate::game::layouts::DActor::at(this as usize).set_respawn_timer_ptr(0);
    crate::game::layouts::DActor::at(this as usize).set_unk_368(0);
    crate::game::layouts::DActor::at(this as usize).set_unk_36d(2);
    crate::game::layouts::DActor::at(this as usize).set_unk_380(0);
    crate::game::layouts::DActor::at(this as usize).set_owner_player(-1);
    crate::game::layouts::DActor::at(this as usize).set_unk_390(false);

    platform::call2(FN_800646E0_B, this as u32, 0);

    // observed 0x800641DC: the `+0x38E` byte is set before the eight size
    // stores (the `li r0,1` it uses is also the stored value).
    crate::game::layouts::DActor::at(this as usize).set_exec_stop_mask(1);

    crate::game::layouts::DActor::at(this as usize).unk_328().set_x(read_f32(F32_EIGHTY_8042BB08_B));
    crate::game::layouts::DActor::at(this as usize).unk_328().set_y(read_f32(F32_256_8042BB0C_B));
    crate::game::layouts::DActor::at(this as usize).unk_330().set_x(read_f32(F32_128_8042BB10_B));
    crate::game::layouts::DActor::at(this as usize).unk_330().set_y(read_f32(F32_128_8042BB14_B));
    crate::game::layouts::DActor::at(this as usize).set_unk_338(read_f32(F32_256_8042BB30_B));
    crate::game::layouts::DActor::at(this as usize).set_unk_33c(read_f32(F32_256_8042BB30_B));
    crate::game::layouts::DActor::at(this as usize).set_unk_340(read_f32(F32_EIGHTY_8042BB34_B));
    crate::game::layouts::DActor::at(this as usize).set_unk_344(read_f32(F32_EIGHTY_8042BB34_B));

    // observed 0x80064200: `lwz r3,r13-0x54B8`; `lwz r4,r13-0x57E8`;
    // `lbz r0,0x120E(r3)`; `mulli r0,r0,0x3B0`; `add r3,r4,r0`; then the
    // `lwz r0,0x2C(r3)` null coercion, which reloads `r3` with 0.
    let header = platform::read_u32(PTR_8042A1C8_B) as usize;
    let table = platform::read_u32(PTR_80429E98_B) as usize;
    let slot = DScStage::at(header).unk_120e() as u32;
    let mut record = table + slot.wrapping_mul(0x3B0) as usize;
    if PlUnkRecord3b0::at(record).unk_2c() == 0 {
        record = 0;
    }

    let attach = platform::call2(FN_8008E770_B, record as u32, (this + crate::game::layouts::DBaseActor::OFFSET_POS) as u32);
    crate::game::layouts::DActor::at(this as usize).set_unk_349(attach as u8);
    DActor::at(this).bc().set_unk_50((this + crate::game::layouts::DActor::OFFSET_RC) as u32);
    crate::engine::display::d_rc_set(this + crate::game::layouts::DActor::OFFSET_RC, this, 1);
    crate::game::layouts::DActor::at(this).rc().set_unk_18((this + crate::game::layouts::DActor::OFFSET_BC) as u32);
    crate::game::layouts::DActor::at(this as usize).set_unk_34a(0);
    crate::game::layouts::DActor::at(this as usize).set_unk_134(0);

    // The spawn layer goes to the actor and to each collision sub-object's
    // own layer byte (`cc + 0xA0`, `bc + 0xEC`, `rc + 0x32`).
    let layer = platform::read_u8(U8_80429D10_B);
    actor.set_layer(layer);
    platform::write_u8(actor.cc().addr as usize + 0xA0, layer);
    platform::write_u8(actor.bc().addr as usize + 0xEC, layer);
    platform::write_u8(actor.rc().addr as usize + 0x32, layer);

    crate::game::layouts::DActor::at(this as usize).set_unk_37c(0);
    crate::game::layouts::DActor::at(this as usize).set_block_hit_pending(false);

    this
}

// ---------------------------------------------------------------------------
// 0x800642B0 - tear the actor down and optionally free it
// ---------------------------------------------------------------------------

/// Destructs a `dActor_c`: releases the collision sub-objects and the base
/// class, freeing it when `count` is positive.
///
/// Returns `this`.
///
/// # Original
/// - Ghidra: `FUN_800642B0` at `0x800642B0` (148 bytes)
/// - Symbol: `dActor_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800642b0_FUN_800642b0.c`
///
/// # Arguments
/// - `this`: actor object, or `0` (the whole body is skipped).
/// - `count`: signed count; only a strictly positive value calls
///   `0x80162920(this)`.
///
/// # Returns
/// `this` unchanged, including the null case.
///
/// # Side effects
/// Re-installs the vtable word, tears down `+0x148` twice (`0x8008C380`
/// followed by `0x8008C260(record, -1)`), releases `+0x2DC`
/// (`0x800D9880(context, -1)`) and `+0x1EC` (`0x8006CFA0(object, -1)`), unlinks
/// with `0x8006C7F0(this, 0)`, then `0x80162920(this)` when `count > 0`.
///
/// # Safety
/// `this` must be a live actor built by [`d_actor_ctor`], or `0`.
///
/// # Confidence
/// high - the null gate, the four release calls with their `-1` selectors, the
/// unlink and the `0 < count` test (`cmpi cr0,31,r31,0` + `bc 4,1`) are
/// literal. Prologue 16 bytes, `blr` at `0x80064340` (real body 144 bytes; 148
/// in `functions.tsv` with the pad).
pub unsafe fn d_actor_dtor(this: usize, count: i32) -> usize {
    if this != 0 {
        platform::write_u32(this + DActor::OFFSET_VPTR, DAT_80309F6C_B as u32);
        platform::call1(FN_8008C380_B, (this + crate::game::layouts::DActor::OFFSET_CC) as u32);
        let _ = crate::engine::display::d_rc_destroy(this + crate::game::layouts::DActor::OFFSET_RC, -1);
        platform::call2(FN_8006CFA0_B, (this + crate::game::layouts::DActor::OFFSET_BC) as u32, 0xFFFF_FFFF);
        platform::call2(FN_8008C260_B, (this + crate::game::layouts::DActor::OFFSET_CC) as u32, 0xFFFF_FFFF);
        platform::call2(FN_8006C7F0_B, this as u32, 0);
        if count > 0 {
            crate::resource::registry::f_base_operator_delete(this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80064380 - three-hop branch thunk
// ---------------------------------------------------------------------------

/// `dActor_c::postCreate`: goes straight to the base class.
///
/// # Original
/// - Ghidra: `thunk_FUN_80161DA0` at `0x80064380` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064380_thunk_FUN_80161da0.c`
///
/// # Arguments
/// - `param_1`, `param_2`: forwarded unchanged to `0x80161DA0`.
///
/// # Returns
/// Nothing (the ultimate callee is declared `void`); its `r3` is discarded.
///
/// # Side effects
/// Whatever `0x80161DA0` does for `param_2 == 2` (two `0x80377A20`/`0x80377A34`
/// record copies and a `+0xC`/`+0xA` flag) or `param_2 == 1`
/// (`0x80162510`).
///
/// # Safety
/// `param_1` must satisfy `0x80161DA0`'s contract (a `+0x24`/`+0x34` object
/// when `param_2 == 2`).
///
/// # Confidence
/// high for the body and the extent - the single word is
/// `0x48008520 b 0x8006C8A0`, and both follow-on thunks are single `b`
/// instructions. medium for the parameter names and the `void` result, which
/// are inherited from Ghidra's typing of the ultimate target. Real extent is
/// the full 4 bytes of `functions.tsv`; the three bytes of pad that follow
/// belong to the next entry at `0x80064390`.
///
/// Symbol: `dActor_c::postCreate(fBase_c::MAIN_STATE_e)`
pub unsafe fn d_actor_post_create(param_1: u32, param_2: u32) {
    platform::call2(FN_80161DA0_B, param_1, param_2);
}

// ---------------------------------------------------------------------------
// 0x800643F0 - one-shot `+0x366` teardown gate
// ---------------------------------------------------------------------------

/// `preExecute`: returns 0 when the actor must not run this frame (the base
/// class says no, the game is stopped, or its exec-stop mask matches).
///
/// Otherwise clears the ride collision's link and, when a block hit is pending
/// (`+0x366` is 1), calls the block-hit handler (virtual slot `+0x64`) and
/// returns 1.
///
/// # Original
/// - Ghidra: `FUN_800643F0` at `0x800643F0` (160 bytes)
/// - Symbol: `dActor_c::preExecute()`
/// - Evidence: `work/ghidra/main-gb/export/800643f0_FUN_800643f0.c`
///
/// # Arguments
/// - `this`: actor object. `+0x366` is the one-shot byte, `+0x38E` the
///   participation byte, `+0x2DC` the display context, `+0x60` the vtable.
///
/// # Returns
/// `1` when the teardown ran, `0` when any of the three gates rejected the
/// call. The export's `uVar2` is `1` only on the path that reaches both the
/// `0x800D9AC0` call and the optional vtable `+0x64` dispatch.
///
/// # Side effects
/// `0x800D9AC0(this + 0x2DC)`, and when `+0x366 == 1`: the byte is cleared and
/// `[[this+0x60]+0x64](this)` runs.
///
/// # Safety
/// `this` must be a live actor; when `+0x366 == 1` the `+0x60` word must be a
/// vtable with a one-argument `+0x64` method.
///
/// # Confidence
/// high - the three gates, the `and` (encoded `7c600039`, i.e. `and r3,r3,r0`
/// in spite of the disassembler's operand print), the byte compare with `1`,
/// the clear and the `+0x64` vtable slot are literal. Prologue 16 bytes, `blr`
/// at `0x8006448C` (real body 156 bytes; 160 in `functions.tsv` with the pad).
pub unsafe fn d_actor_pre_execute_800643f0(this: usize) -> u32 {
    let actor = DActor { addr: this as u32 };
    if platform::call1(FN_8006C8F0_B, this as u32) == 0 {
        return 0;
    }
    if crate::game::stage::d_game_com_is_game_stop(0xFFFF_FFFF) != 0 {
        return 0;
    }
    if platform::read_u8(U8_80429CFA_B) & actor.exec_stop_mask() != 0 {
        return 0;
    }

    crate::engine::display::d_rc_clr_link(actor.rc().addr as usize);

    // Exactly 1, not merely non-zero (`0x80064454 cmpli r0,1` / `bc 4,2`).
    if ActUnk800643f0ThisArr::at(this).unk_366() == 1 {
        actor.set_block_hit_pending(false);
        let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
        let method = ActUnk800643f0VtableView::at(vtable).unk_64() as usize;
        platform::call1(method, this as u32);
    }

    1
}

// ---------------------------------------------------------------------------
// 0x80064490 - mode-2 per-frame hook
// ---------------------------------------------------------------------------

/// `postExecute`: after a successful execute, wraps the x position in looping
/// levels and updates the collision sub-objects, then runs
/// `dBaseActor_c::postExecute`.
///
/// # Original
/// - Ghidra: `FUN_80064490` at `0x80064490` (168 bytes)
/// - Symbol: `dActor_c::postExecute(fBase_c::MAIN_STATE_e)`
/// - Evidence: `work/ghidra/main-gb/export/80064490_FUN_80064490.c`
///
/// # Arguments
/// - `this`: actor object.
/// - `mode`: the `fBase_c::MAIN_STATE_e`; only `SUCCESS` (2) runs the block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// The stores and calls listed above, then `0x8006C980(this, mode)`.
///
/// # Safety
/// `this` must be a live actor whose `+0x148`, `+0x1EC` and `+0x2DC`
/// sub-objects are initialised.
///
/// # Confidence
/// high - both `rlwinm` bit extracts (`0x400` at CR bit 21, `8` at CR bit 28)
/// with their record-form `Rc`, the float round trip through `0x80101AA0`, the
/// `r13-0x5930` manager load and the `"*param_1"` vtable word argument are
/// literal. Prologue 16 bytes, `blr` at `0x80064534` (real body 164 bytes; 168
/// in `functions.tsv` with the pad).
pub unsafe fn d_actor_post_execute(this: usize, mode: u32) {
    let actor = DActor { addr: this as u32 };
    let base = actor.as_d_base_actor();
    if mode == MAIN_STATE_SUCCESS {
        if base.flags_120() & 0x400 == 0 {
            // observed 0x800644C0: `lfs f1,0xAC(r3)` -> `bl getLoopPosX` ->
            // `stfs f1,0xAC(r30)`, a single-precision in/out call.
            let pos = base.pos();
            pos.set_x(crate::game::worldmap::sc_stage_get_loop_pos_x(pos.x() as f64) as f32);
        }

        platform::call1(FN_8008C2C0_B, actor.cc().addr); // dCc_c::clear

        if !base.as_d_base().as_f_base().delete_request() {
            crate::game::stage::d_bc_check_link(actor.bc().addr as usize); // dBc_c::checkLink
            let _ = crate::engine::display::d_rc_chk_link(actor.rc().addr as usize); // dRc_c::chkLink
        }

        if base.flags_120() & 8 != 0 {
            let attention = platform::read_u32(PTR_80429D50_B);
            let id = base.as_d_base().as_f_base().id();
            platform::call2(FN_80069240_B, attention, id); // dAttention_c::entry
        }

        // The word is copied as is (`lwz`/`stw`), so keep its bits.
        let zero = f32::from_bits(platform::read_u32(F32_ZERO_8042BB2C_B));
        actor.unk_310().set_x(zero);
        actor.unk_310().set_y(zero);
    }

    // dBaseActor_c::postExecute, whose Rust body the gate checks.
    d_base_actor_post_execute_8006c980(this, mode);
}

// ---------------------------------------------------------------------------
// 0x80064540 - "may step" predicate
// ---------------------------------------------------------------------------

/// `preDraw`: returns 1 when the actor should go on to draw this frame.
///
/// # Original
/// - Ghidra: `FUN_80064540` at `0x80064540` (160 bytes)
/// - Symbol: `dActor_c::preDraw()`
/// - Evidence: `work/ghidra/main-gb/export/80064540_FUN_80064540.c`
///
/// # Arguments
/// - `this`: actor object. `+0x38C` is the player index (a shift count),
///   `+0x36C` the state byte, `+0x120` the flags, `+0x60` the vtable.
///
/// # Returns
/// `1` when the step is allowed, `0` otherwise. Note the inverted vtable test:
/// a **zero** result from the `+0x60` method means "allowed".
///
/// # Side effects
/// At most one virtual call through `[[this+0x60]+0x60]`.
///
/// # Safety
/// `this` must be a live actor; the `+0x60` method must accept `this` as its
/// only argument.
///
/// # Confidence
/// high - the `slw` shift (whose count is masked to six bits, hence the
/// zero-above-31 helper), the `rlwinm ... 0,24,31` byte mask, the `and` with
/// the `r13` byte, the `cmpwi` against `2`, the `Rc` bit-1 extract and the
/// two `+0x60` vtable reads are literal. Prologue 16 bytes, `blr` at
/// `0x800645DC` (real body 156 bytes; 160 in `functions.tsv` with the pad).
pub unsafe fn d_actor_pre_draw_80064540(this: usize) -> u32 {
    let actor = DActor { addr: this as u32 };
    if platform::call1(FN_8006C9F0_B, this as u32) == 0 {
        return 0;
    }

    let mask = w211b_shift_one(actor.kind() & 63) & 0xFF;
    if mask & platform::read_u8(U8_80429CFB_B) as u32 != 0 {
        return 0;
    }

    if actor.unk_36c() == 2 {
        return 0;
    }

    if actor.as_d_base_actor().flags_120() & 2 == 0 {
        return 1;
    }

    let vtable = platform::read_u32(this + DActor::OFFSET_VPTR) as usize;
    let method = ActUnk80064540VtableView::at(vtable).unk_60() as usize;
    if platform::call1(method, this as u32) == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80064600 - store the spawn tag byte
// ---------------------------------------------------------------------------

/// `setTmpCtData`: stores the layer byte that the next actor's constructor
/// copies into its layer fields.
///
/// # Original
/// - Ghidra: `FUN_80064600` at `0x80064600` (8 bytes)
/// - Symbol: `dActor_c::setTmpCtData(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80064600_FUN_80064600.c`
///
/// The whole body is `stb r3,0xffffa690(r13)` followed by `blr`; the 8 bytes
/// are the real extent.
///
/// # Arguments
/// - `tag`: the byte to latch (the stored value is `r3 & 0xFF`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one SDA byte.
///
/// # Safety
/// The SDA byte must be writable; it is BSS and always is.
///
/// # Confidence
/// high - one store, one branch, and the offset resolves to `0x80429D10` with
/// the module's `r13`.
pub unsafe fn d_actor_set_tmp_ct_data(tag: u8) {
    platform::write_u8(SPAWN_TAG_BYTE_80429D10, tag);
}

// ---------------------------------------------------------------------------
// 0x80064610 - latch the tag, then run the four-argument spawn
// ---------------------------------------------------------------------------

/// Spawns an actor: `construct(profile, param, position, angle, layer)`.
///
/// This
/// is the usual way actors are created.
///
/// # Original
/// - Ghidra: `FUN_80064610` at `0x80064610` (104 bytes)
/// - Symbol: `dActor_c::construct(unsigned short, unsigned long, const mVec3_c*, const mAng3_c*, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80064610_FUN_80064610.c`
///
/// The prologue saves `r28..r31` (`stwu`/`mfspr`/`stw` + four `stw`), the fifth
/// argument goes to [`d_actor_set_tmp_ct_data`], the first four are shuffled into
/// `r3..r6` for `0x8006CA80`, and the `blr` at `0x80064674` closes the 104-byte
/// extent.
///
/// # Arguments
/// - `arg1`, `arg2`, `arg3`, `arg4`: forwarded unchanged to `0x8006CA80`.
/// - `tag`: forwarded to [`d_actor_set_tmp_ct_data`] as a byte.
///
/// # Returns
/// The word `0x8006CA80` leaves in `r3` (the new actor, or `0`). The export
/// types both functions `void`; the value is the callee's surviving `r3`, which
/// every caller in the image tests.
///
/// # Side effects
/// Writes the SDA tag byte and creates one actor.
///
/// # Safety
/// The first four arguments must be accepted by `0x8006CA80`.
///
/// # Confidence
/// medium - the instruction sequence is literal; only the return type is
/// inferred from the callers, because the export prints `void`.
pub unsafe fn d_actor_construct_80064610(arg1: u32, arg2: u32, arg3: u32, arg4: u32, tag: u32) -> u32 {
    d_actor_set_tmp_ct_data(tag as u8);
    platform::call4(FN_8006CA80_C, arg1, arg2, arg3, arg4)
}

// ---------------------------------------------------------------------------
// 0x80064680 - latch the tag, then run the five-argument spawn
// ---------------------------------------------------------------------------

/// Spawns an actor with a parent: `construct(profile, parent, param, position,
/// angle, layer)`.
///
/// # Original
/// - Ghidra: `FUN_80064680` at `0x80064680` (96 bytes)
/// - Symbol: `dActor_c::construct(unsigned short, dBase_c*, unsigned long, const mVec3_c*, const mAng3_c*, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80064680_FUN_80064680.c`
///
/// Ghidra prints the prologue as `FUN_802dcd74()` returning a pair; that call is
/// the `__savegprlr_27` register-save stub, so its "result" is just the incoming
/// `r3`/`r4`. The disassembly is `stwu`/`mfspr`/`stw`, save `r27..r31`, tag from
/// `r8`, `0x8006CBA0(r3..r7)`, restore, and the `blr` at `0x800646DC` - the
/// 96-byte extent matches exactly.
///
/// # Arguments
/// - `arg1`..`arg5`: forwarded unchanged to `0x8006CBA0`.
/// - `tag`: forwarded to [`d_actor_set_tmp_ct_data`] as a byte.
///
/// # Returns
/// The word `0x8006CBA0` leaves in `r3`. Both exports are typed `void` and
/// neither caller reads the result, so the value is carried for fidelity only.
///
/// # Side effects
/// Writes the SDA tag byte and creates one actor.
///
/// # Safety
/// The first five arguments must be accepted by `0x8006CBA0`.
///
/// # Confidence
/// medium - the save-stub prologue had to be read from the disassembly, since
/// the export turns it into a bogus 64-bit return value.
pub unsafe fn d_actor_construct_80064680(arg1: u32, arg2: u32, arg3: u32, arg4: u32, arg5: u32, tag: u32) -> u32 {
    d_actor_set_tmp_ct_data(tag as u8);
    platform::call5(FN_8006CBA0_C, arg1, arg2, arg3, arg4, arg5)
}

// ---------------------------------------------------------------------------
// 0x800646E0 - set the object kind byte and refresh the derived index
// ---------------------------------------------------------------------------

/// `setKind`: sets the actor's kind byte (`+0x38C`) and stores the kind string
/// for it (virtual slot `+0x4C`) in `+0x68`.
///
/// # Original
/// - Ghidra: `FUN_800646E0` at `0x800646E0` (64 bytes)
/// - Symbol: `dActor_c::setKind(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/800646e0_FUN_800646e0.c`
///
/// `stb r4,0x38c(r3)`; `lwz r12,0x60(r3)`; `lwz r12,0x4c(r12)`;
/// `mtspr CTR`; `bcctr`; `stw r3,0x68(r31)`; epilogue; `blr` at `0x8006471C`.
/// The 64 bytes are the real extent.
///
/// # Arguments
/// - `object`: the object whose vtable is at `+0x60`.
/// - `kind`: the `+0x38C` byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38C` and `+0x68` and makes one virtual call.
///
/// # Safety
/// `object` must be a live object with a readable `+0x60` vtable whose `+0x4C`
/// entry is a callable `(object) -> u32`.
///
/// # Confidence
/// high - the offsets, the call order and the sole argument are literal; only
/// the "kind" reading of `+0x38C` is inferred, from `src/game/display.rs`.
pub unsafe fn d_actor_set_kind(object: usize, kind: u8) {
    crate::game::layouts::DActor::at(object as usize).set_kind(kind);
    let vtable = platform::read_u32(object + DActor::OFFSET_VPTR) as usize;
    let method = ActUnk800646e0VtableView::at(vtable).unk_4c() as usize;
    let derived = platform::call1(method, object as u32);
    crate::game::layouts::DBase::at(object as usize).set_kind_string(derived);
}

// ---------------------------------------------------------------------------
// 0x80064720 - install the find policy for a mode
// ---------------------------------------------------------------------------

/// `setSearchNearPlayerFunc`: chooses how [`d_actor_search_near_player`] finds the nearest
/// player.
///
/// # Original
/// - Ghidra: `FUN_80064720` at `0x80064720` (24 bytes)
/// - Symbol: `dActor_c::setSearchNearPlayerFunc(int)`
/// - Evidence: `work/ghidra/main-gb/export/80064720_FUN_80064720.c`
///
/// `lis r4,0x802f`; `rlwinm r0,r3,2,0,29`; `addi r4,r4,-3288`;
/// `lwzx r0,r4,r0`; `stw r0,0xffffa67c(r13)`; `blr` at `0x80064734`. Six
/// instructions, 24 bytes. Ghidra prints `r13` as `unaff_r13`, hence the `&PTR_FUN` name.
///
/// # Arguments
/// - `mode`: table index; the `rlwinm` keeps its low 30 bits
///   (`(mode & 0x3FFFFFFF) * 4`), with no bounds check.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the SDA word.
///
/// # Safety
/// `mode` must be `0..=2` or the read falls outside the table; the SDA word must
/// be writable.
///
/// # Confidence
/// medium - the store and index mask are literal; that the word is the "find"
/// policy is inferred from the table contents and from `0x80064B10`, which
/// installs this and [`d_actor_set_get_trg_to_src_dir_func`] together for one mode.
pub unsafe fn d_actor_set_search_near_player_func(mode: u32) {
    let entry = platform::read_u32(FIND_POLICY_TABLE_802EF328 + (mode & 0x3FFF_FFFF) as usize * 4);
    platform::write_u32(FIND_POLICY_80429CFC, entry);
}

// ---------------------------------------------------------------------------
// 0x80064740 - probe an object and run the find policy on it
// ---------------------------------------------------------------------------

/// `searchNearPlayer`: finds the player nearest to the centre of `object` with
/// the chosen method, writes the offset to it into `out` and returns that
/// player.
///
/// # Original
/// - Ghidra: `FUN_80064740` at `0x80064740` (80 bytes)
/// - Symbol: `dActor_c::searchNearPlayer(mVec2_c&)`
/// - Evidence: `work/ghidra/main-gb/export/80064740_FUN_80064740.c`
///
/// `stwu`; save `r31`; `mr r4,r3`; `addi r3,r1,16`; `bl 0x8006CED0`; two
/// `lfs`/two `stfs`; `mr r3,r31`; `addi r4,r1,8`; `bl 0x80064790`; epilogue;
/// `blr` at `0x8006478C`. The 80 bytes are the real extent.
///
/// # Arguments
/// - `object`: the object to probe (first argument, forwarded to the prober).
/// - `out`: the two-float block the policy writes (second argument, forwarded
///   as the first argument of the tail call).
///
/// # Returns
/// Whatever the policy returns in `r3` (the found actor, or `0`); no caller in
/// the image reads it.
///
/// # Side effects
/// One probe call, one policy call and the policy's writes through `out`.
///
/// # Safety
/// `object` must be readable at `+0xAC..+0xD8`; `out` must allow two `f32`
/// writes; a policy must be installed.
///
/// # Confidence
/// medium - the buffers and call order are literal; that the block is the
/// policy's origin (rather than a destination) comes from the policy's own
/// argument use in [`d_actor_search_near_player_normal`].
pub unsafe fn d_actor_search_near_player(object: usize, out: *mut f32) -> u32 {
    let mut centre = crate::platform::GuestLocal::new( [0.0f32; 3]);
    platform::call2(FN_8006CED0_C, centre.as_mut_ptr() as u32, object as u32);
    let origin = crate::platform::GuestLocal::new( [centre[0], centre[1]]);
    d_actor_search_near_player_main(out, origin.as_ptr())
}

// ---------------------------------------------------------------------------
// 0x80064790 - tail jump through the find policy
// ---------------------------------------------------------------------------

/// `searchNearPlayer_Main`: calls the chosen nearest-player method with a
/// starting position.
///
/// # Original
/// - Ghidra: `FUN_80064790` at `0x80064790` (12 bytes)
/// - Symbol: `dActor_c::searchNearPlayer_Main(mVec2_c&, const mVec2_c&)`
/// - Evidence: `work/ghidra/main-gb/export/80064790_FUN_80064790.c`
///
/// Three words: the load, the `mtspr` and the `bcctr`. The `functions.tsv`
/// size of 12 is the real extent; the jump table warning in the export is the
/// decompiler giving up on the indirect branch.
///
/// # Arguments
/// - `out`: forwarded in `r3`; the policy writes two floats through it.
/// - `origin`: forwarded in `r4`; the policy reads two floats from it.
///
/// # Returns
/// The policy's `r3` (the found actor, or `0`).
///
/// # Side effects
/// One indirect call; the policy's own effects follow.
///
/// # Safety
/// A policy must be installed at [`FIND_POLICY_80429CFC`] and must accept the
/// `(out, origin)` argument pair.
///
/// # Confidence
/// high - a three-instruction tail jump; the argument roles are confirmed by
/// both call sites.
pub unsafe fn d_actor_search_near_player_main(out: *mut f32, origin: *const f32) -> u32 {
    let policy = platform::read_u32(FIND_POLICY_80429CFC) as usize;
    platform::call2(policy, out as u32, origin as u32)
}

// ---------------------------------------------------------------------------
// 0x800647A0 - nearest present player to an origin
// ---------------------------------------------------------------------------

/// The normal nearest-player method: the present player closest to `origin` in
/// X and Y.
///
/// Writes the offset to that player into `out` and returns it.
///
/// # Original
/// - Ghidra: `FUN_800647A0` at `0x800647A0` (212 bytes)
/// - Symbol: `dActor_c::searchNearPlayerNormal(mVec2_c&, const mVec2_c&)`
/// - Evidence: `work/ghidra/main-gb/export/800647a0_FUN_800647a0.c`
///
/// Ghidra prints the prologue as `FUN_802dcd74()` plus two bogus `ldexpf`
/// blocks (a `GQR0` reading of the save stub). The disassembly is the
/// `__savegprlr_27` stub, `lfs f31,0xffff8ab8(r2)`, then a `0x0..0x3` loop with
/// the two mask tests, the centre subtraction, `fmuls f1,f2,f2` /
/// `fmuls f0,f3,f3` / `fadds f0,f1,f0`, `fcmpu`+`bf`, the two `stfs` and the
/// best update; `psq_l`/`lfd` restore, `bl 0x802DCDC0`, `blr` at `0x80064870`.
/// The 212-byte `functions.tsv` size is the real extent (Ghidra's "removing
/// unreachable block at 0x80064850" warning is a mis-read of the loop exit).
///
/// # Arguments
/// - `out`: two `f32` slots; on a hit they receive `(dx, dy)` of the winner.
/// - `origin`: the two-`f32` reference point (`origin[0]` = X, `origin[1]` = Y).
///
/// # Returns
/// The winning actor word, or `0` when no present slot qualifies.
///
/// # Side effects
/// Up to four lookups, four mask reads, and two `f32` writes on a hit.
///
/// # Safety
/// Every resolved slot must be readable at `+0xAC..+0xD4`; `origin` must allow
/// two reads and `out` two writes.
///
/// # Confidence
/// high - the loop, both guards, the strict comparison and the two stores are
/// literal. The starting best distance is the constant 1.0e9 at `0x8042BB38`.
pub unsafe fn d_actor_search_near_player_normal(out: *mut f32, origin: *const f32) -> u32 {
    let mut best = platform::read_f32(SEARCH_START_DISTANCE_8042BB38);
    let mut winner = 0u32;
    let mut index = 0u32;
    while index < 4 {
        let actor = da_py_mng_get_player(index as usize) as usize;
        let bit = (1u8).checked_shl(index).unwrap_or(0);
        if actor != 0 && platform::read_u8(SDA_SLOT_MASK_80429CA8) & bit != 0 {
            // The player's centre: `pos + center_offset`.
            let player = DBaseActor { addr: actor as u32 };
            let dx = (player.pos().x() + player.center_offset().x())
                - MVec2::at(origin as usize).x();
            let dy = (player.pos().y() + player.center_offset().y())
                - MVec2::at(origin as usize).y();
            let distance = dx * dx + dy * dy;
            if best > distance {
                best = distance;
                platform::write_f32(out as usize, dx);
                platform::write_f32(out as usize + 4, dy);
                winner = actor as u32;
            }
        }
        index += 1;
    }
    winner
}

// ---------------------------------------------------------------------------
// 0x80064A10 - install the compare policy for a mode
// ---------------------------------------------------------------------------

/// `setGetTrgToSrcDirFunc`: chooses how [`d_actor_get_trg_to_src_dir_main`] compares two x
/// positions.
///
/// # Original
/// - Ghidra: `FUN_80064A10` at `0x80064A10` (24 bytes)
/// - Symbol: `dActor_c::setGetTrgToSrcDirFunc(int)`
/// - Evidence: `work/ghidra/main-gb/export/80064a10_FUN_80064a10.c`
///
/// Byte-for-byte the twin of [`d_actor_set_search_near_player_func`] with `addi r4,r4,-3276` (`0x802EF334`)
/// and `stw r0,0xffffa680(r13)`; `blr` at `0x80064A24`. Six instructions, 24 bytes.
///
/// # Arguments
/// - `mode`: table index, masked by the same `rlwinm` to its low 30 bits.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the SDA word.
///
/// # Safety
/// `mode` must be `0..=2`; the SDA word must be writable.
///
/// # Confidence
/// medium - the store and index mask are literal; the "compare" role is
/// inferred from the table entries and [`d_actor_get_trg_to_src_dir_main`]'s two float arguments.
pub unsafe fn d_actor_set_get_trg_to_src_dir_func(mode: u32) {
    let entry = platform::read_u32(COMPARE_POLICY_TABLE_802EF334 + (mode & 0x3FFF_FFFF) as usize * 4);
    platform::write_u32(COMPARE_POLICY_80429D00, entry);
}

// ---------------------------------------------------------------------------
// 0x80064A30 - tail jump through the compare policy
// ---------------------------------------------------------------------------

/// `getTrgToSrcDir_Main`: which side of the target the source is on, by the
/// chosen method.
///
/// The plain method answers `a < b`.
///
/// # Original
/// - Ghidra: `FUN_80064A30` at `0x80064A30` (12 bytes)
/// - Symbol: `dActor_c::getTrgToSrcDir_Main(float, float)`
/// - Evidence: `work/ghidra/main-gb/export/80064a30_FUN_80064a30.c`
///
/// `lwz r12,0xffffa680(r13)`; `mtspr CTR,r12`; `bcctr 20,0`; one padding word.
/// The 12-byte size is the real extent. Ghidra's "could not recover jumptable"
/// note is the indirect branch.
///
/// # Arguments
/// - `a`, `b`: forwarded in `f1` and `f2`.
///
/// # Returns
/// The policy's `r3`. Mode `0` (`0x80064A40`) returns `1` when `a < b` and `0`
/// otherwise.
///
/// # Side effects
/// None beyond the policy's own.
///
/// # Safety
/// A policy must be installed at [`COMPARE_POLICY_80429D00`] and must take
/// `(f32, f32)` in `f1`/`f2`.
///
/// # Confidence
/// medium - the tail jump is literal; the float-register argument class was
/// recovered from the callers and from `0x80064A40`'s `fcmpu f1,f2`, and is
/// modelled with the same `transmute` idiom the module uses for FPR-argument
/// calls.
pub unsafe fn d_actor_get_trg_to_src_dir_main(a: f32, b: f32) -> u32 {
    let policy = platform::read_u32(COMPARE_POLICY_80429D00) as usize;
    wave211c_call_f32x2(policy, a, b)
}

// ---------------------------------------------------------------------------
// 0x80064A50 - signed wrapped-angle difference gate
// ---------------------------------------------------------------------------

/// `getTrgToSrcDirLoop`, the method for looping levels: wraps both x positions
/// and, when they are more than half a level apart, takes the shorter way
/// round.
///
/// # Original
/// - Ghidra: FUN_80064a50 at 0x80064A50 (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064a50_FUN_80064a50.c`
///
/// The lane brief quoted this entry as 16 bytes; the function table and the code
/// both say 156 (prologue at `0x80064A50`, `blr` at `0x80064AE8`, four bytes of
/// padding before `0x80064AF0`).
///
/// # Arguments
/// - `object`: actor whose stage rotation range is used, forwarded to
///   `0x80101AA0` in `r3`.
/// - `from`: first angle, forwarded in `f1`.
/// - `to`: second angle, forwarded in `f1` for the second call.
///
/// # Returns
/// `1` or `0` from the two branches described above.
///
/// # Side effects
/// Only the two `0x80101AA0` calls, which are pure reads of the stage record.
///
/// # Safety
/// `object` must be a live actor and `0x80429DD0` must hold a readable world
/// object with a `f32` at `+0x8FEA0`.
///
/// # Confidence
/// medium - the float plumbing, the tolerance and both branch directions are
/// read off the disassembly; the asymmetric tolerance is what the `fcmpo` /
/// `mfcr` / `rlwinm` / `cntlzw` idiom encodes, not a simplification of a
/// symmetric `|diff| <= tolerance` test. The `0x80101AA0` argument order
/// (`r3` plus `f1`) is confirmed by the `fmr f1,f30` before the second call.
///
/// Symbol: `dActor_c::getTrgToSrcDirLoop(float, float)`
pub unsafe fn d_actor_get_trg_to_src_dir_loop(object: usize, from: f32, to: f32) -> u32 {
    let wrap = crate::platform::guest_fn!(FN_80101AA0_D, fn(u32, f32) -> f32);
    let first = wrap(object as u32, from);
    let second = wrap(object as u32, to);
    let difference = first - second;
    let tolerance =
        platform::read_f32(platform::read_u32(W97_EFFECT_POS_80429DD0) as usize + 0x8FEA0)
            * W211_HALF_8042BB3C_D;
    if difference >= 0.0 {
        (difference > tolerance) as u32
    } else {
        (difference >= -tolerance) as u32
    }
}

// ---------------------------------------------------------------------------
// 0x80064AF0 - tail jump through the installed collision backend
// ---------------------------------------------------------------------------

/// `changePosAngle`: applies the position and angle transform chosen with
/// [`d_actor_set_change_pos_angle_func`].
///
/// # Original
/// - Ghidra: FUN_80064af0 at 0x80064AF0 (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064af0_FUN_80064af0.c`
///
/// # Arguments
/// - `out`: destination float block (forwarded in `r3`).
/// - `input`: source float block (forwarded in `r4`).
/// - `mode`: selector (forwarded in `r5`; every call site passes `1`).
///
/// # Returns
/// Whatever the backend leaves in `r3`; the tail jump forwards it to the outer
/// caller, so the value is returned rather than dropped.
///
/// # Side effects
/// Whatever the backend does; the installed entries are the `blr` stub
/// `0x80101BE0` and the push-out routine `0x80101BF0`.
///
/// # Safety
/// `0x8042A228` must hold a valid code address. It is only written by
/// [`d_actor_set_change_pos_angle_func`].
///
/// # Confidence
/// high - three instructions, no computation, and the installer target is known.
///
/// Symbol: `dActor_c::changePosAngle(mVec3_c*, mAng3_c*, int)`
pub unsafe fn d_actor_change_pos_angle(out: usize, input: usize, mode: u32) -> u32 {
    let backend = platform::read_u32(FN_BACKEND_8042A228_D) as usize;
    platform::call3(backend, out as u32, input as u32, mode)
}

// ---------------------------------------------------------------------------
// 0x80064B00 - install one of the three collision backends
// ---------------------------------------------------------------------------

/// `setChangePosAngleFunc`: chooses the transform that [`d_actor_change_pos_angle`] applies.
///
/// # Original
/// - Ghidra: thunk_FUN_80101bc0 at 0x80064B00 (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064b00_thunk_FUN_80101bc0.c`
///
/// # Arguments
/// - `index`: selects the backend (`0`, `1` = none, `2` = push-out).
///
/// # Returns
/// Nothing; the callee leaves the resolved pointer in `r3` as well, but the one
/// caller (`0x80064B10`) ignores it.
///
/// # Side effects
/// writes the SDA word at `0x8042A228`.
///
/// # Safety
/// The index must stay inside the three-entry table `0x802F4A18`.
///
/// # Confidence
/// high - the tail call and the whole callee body are visible, and the table
/// contents were read from the image.
///
/// Symbol: `dActor_c::setChangePosAngleFunc(int)`
pub unsafe fn d_actor_set_change_pos_angle_func(index: u32) {
    // `b 0x80101BC0` - the thunk stores `FN_BACKEND_TABLE_802F4A18_D[index]`
    // into `FN_BACKEND_8042A228_D`.
    let _ = platform::call1(FN_80101BC0_D, index);
    let _ = FN_BACKEND_TABLE_802F4A18_D;
}

// ---------------------------------------------------------------------------
// 0x80064BD0..0x80064C00 - handle broadcast tail jumps
// ---------------------------------------------------------------------------

/// `setSoftLight_Enemy`: passes the model to the soft light list for enemies.
///
/// # Original
/// - Ghidra: FUN_80064bd0 at 0x80064BD0 (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064bd0_FUN_80064bd0.c`
///
/// # Arguments
/// - `handle`: identifier forwarded in `r3`.
///
/// # Returns
/// The callee's `r3`, forwarded by the tail jump (`li r4,0` / `b 0x800B4170`).
///
/// # Side effects
/// `0x800B4170` walks its SDA list heads (`0x80427AF8` first) and calls
/// `0x80164C50(list, handle, 0)` for each.
///
/// # Safety
/// `handle` must be a handle value the walkers accept.
///
/// # Confidence
/// high - eight bytes: `li r4,0` plus one `b`.
///
/// Symbol: `dActor_c::setSoftLight_Enemy(m3d::bmdl_c&)`
pub unsafe fn d_actor_set_soft_light_enemy(handle: u32) -> u32 {
    platform::call2(FN_HANDLE_WALK_A_800B4170_D, handle, 0)
}

/// `setSoftLight_Map`: passes the model to the soft light list for the map.
///
/// # Original
/// - Ghidra: FUN_80064be0 at 0x80064BE0 (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064be0_FUN_80064be0.c`
///
/// # Arguments
/// - `handle`: identifier forwarded in `r3`.
///
/// # Returns
/// The callee's `r3`, forwarded by the tail jump.
///
/// # Side effects
/// `0x800B3F50` walks its list heads (`0x80427AC8` first) with
/// `0x80164C50(list, handle, 0)`.
///
/// # Safety
/// `handle` must be a handle value the walkers accept.
///
/// # Confidence
/// high - eight bytes: `li r4,0` plus one `b`.
///
/// Symbol: `dActor_c::setSoftLight_Map(m3d::bmdl_c&)`
pub unsafe fn d_actor_set_soft_light_map(handle: u32) -> u32 {
    platform::call2(FN_HANDLE_WALK_B_800B3F50_D, handle, 0)
}

/// `setSoftLight_MapObj`: passes the model to the soft light list for map
/// objects.
///
/// # Original
/// - Ghidra: FUN_80064bf0 at 0x80064BF0 (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064bf0_FUN_80064bf0.c`
///
/// # Arguments
/// - `handle`: identifier forwarded in `r3`.
///
/// # Returns
/// The callee's `r3`, forwarded by the tail jump.
///
/// # Side effects
/// `0x800B42B0` walks its list heads (`0x80427B28` first) with
/// `0x80164C50(list, handle, 0)`.
///
/// # Safety
/// `handle` must be a handle value the walkers accept.
///
/// # Confidence
/// high - eight bytes: `li r4,0` plus one `b`.
///
/// Symbol: `dActor_c::setSoftLight_MapObj(m3d::bmdl_c&)`
pub unsafe fn d_actor_set_soft_light_map_obj(handle: u32) -> u32 {
    platform::call2(FN_HANDLE_WALK_C_800B42B0_D, handle, 0)
}

/// `setSoftLight_Boss`: passes the model to the soft light list for bosses.
///
/// # Original
/// - Ghidra: FUN_80064c00 at 0x80064C00 (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064c00_FUN_80064c00.c`
///
/// # Arguments
/// - `handle`: identifier forwarded in `r3`.
///
/// # Returns
/// The callee's `r3`, forwarded by the tail jump.
///
/// # Side effects
/// `0x800B4050` walks its list heads (`0x80427AD8` first) with
/// `0x80164C50(list, handle, 0)`.
///
/// # Safety
/// `handle` must be a handle value the walkers accept.
///
/// # Confidence
/// high - eight bytes: `li r4,0` plus one `b`.
///
/// Symbol: `dActor_c::setSoftLight_Boss(m3d::bmdl_c&)`
pub unsafe fn d_actor_set_soft_light_boss(handle: u32) -> u32 {
    platform::call2(FN_HANDLE_WALK_D_800B4050_D, handle, 0)
}

// ---------------------------------------------------------------------------
// 0x80064D10 - arm or disarm the "just got hit" pair
// ---------------------------------------------------------------------------

/// `deleteActor`: requests deletion (`fBase_c::deleteRequest`) and updates the
/// stage spawn record so the actor can return: with `flag` 0 it clears bit 0 of
/// the spawn flags, otherwise it sets bit 3 and starts a 300-frame respawn
/// timer.
///
/// # Original
/// - Ghidra: FUN_80064d10 at 0x80064D10 (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064d10_FUN_80064d10.c`
///
/// # Arguments
/// - `object`: gameplay actor.
/// - `flag`: `0` clears bit `0`, anything else sets bit `0x08` and the timer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// calls `0x80162510(object)`; may write `object + 0x34C` (`u8`) and
/// `object + 0x350` (`u16`).
///
/// # Safety
/// `object` must be readable at `+0x34C`, `+0x350`; the two stored pointers must
/// be null or writable for 1 and 2 bytes.
///
/// # Confidence
/// high - every branch of the disassembly is a plain null test plus a bit
/// operation; the `300` constant is literal (`li r0,0x12C`).
///
/// Symbol: `dActor_c::deleteActor(unsigned char)`
pub unsafe fn d_actor_delete_actor(object: usize, flag: u32) {
    let _ = platform::call1(FN_80162510_B, object as u32);
    let flags = crate::game::layouts::DActor::at(object as usize).spawn_flags_ptr() as usize;
    let timer = crate::game::layouts::DActor::at(object as usize).respawn_timer_ptr() as usize;
    if flags == 0 || timer == 0 {
        return;
    }
    if flag == 0 {
        let value = ActUnkDActorDeleteActorFlags::at(flags).unk_0();
        ActUnkDActorDeleteActorFlags::at(flags).set_unk_0(value & 0xFE);
    } else {
        let value = ActUnkDActorDeleteActorFlags::at(flags).unk_0();
        ActUnkDActorDeleteActorFlags::at(flags).set_unk_0(value | 0x08);
        ActUnkDActorDeleteActorTimer::at(timer).set_unk_0(300);
    }
}

// ---------------------------------------------------------------------------
// 0x80064F50 - combined hit test and hit-flag update
// ---------------------------------------------------------------------------

/// `ActorScrOutCheck`: returns 1 when the actor has left its area or screen,
/// and then deletes it.
///
/// `flags`: 2 keeps the actor, 4 skips the second box
/// test, 8 also checks actors that are riding something.
///
/// # Original
/// - Ghidra: FUN_80064f50 at 0x80064F50 (300 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064f50_FUN_80064f50.c`
///
/// The function table's 300 covers four bytes of padding: the `blr` is at
/// `0x80065078`, so the real extent is 296 bytes and `0x80065080` is the next
/// body.
///
/// # Arguments
/// - `object`: gameplay actor.
/// - `flags`: bit `0x08` skips the riding test, bit `0x04` skips the second
///   box, bit `0x02` skips the deletion.
///
/// # Returns
/// `1` when either box test recorded a hit, `0` otherwise.
///
/// # Side effects
/// may call [`d_actor_delete_actor`], which writes `object + 0x34C`/`+0x350`.
///
/// # Safety
/// The actor must be readable through `+0x394` and its animation controller at
/// `+0x1EC` must be a live object.
///
/// # Confidence
/// high - the flag bits, the two box layouts and the call order all come from
/// the disassembly; the only inference is the role name of the return value.
///
/// Symbol: `dActor_c::ActorScrOutCheck(unsigned short)`
pub unsafe fn d_actor_actor_scr_out_check(object: usize, flags: u32) -> u32 {
    if crate::game::layouts::DActor::at(object as usize).unk_36c() == 2 {
        return 0;
    }
    if (flags & 0x08) == 0 {
        let animation_flags = crate::platform::guest_fn!(FN_ANIM_FLAGS_80070CA0_D, fn(u32) -> u32);
        if animation_flags((object + crate::game::layouts::DActor::OFFSET_BC) as u32) != 0 {
            return 0;
        }
    }
    // The visible box: its centre offset and half its size.
    let actor = DActor { addr: object as u32 };
    let mut region = crate::platform::GuestLocal::new( [0u32; 4]);
    region[0] = actor.visible_offset().x().to_bits();
    region[1] = actor.visible_offset().y().to_bits();
    region[2] = (W211_HALF_8042BB3C_D * actor.visible_size().x()).to_bits();
    region[3] = (W211_HALF_8042BB3C_D * actor.visible_size().y()).to_bits();
    let owner = crate::game::layouts::DActor::at(object as usize).unk_349() as u32;
    let mut hit = 0u32;
    if d_stage_actor_out_of_zone(object, object + crate::game::layouts::DBaseActor::OFFSET_POS, region.as_ptr() as usize, owner) != 0 {
        hit = 1;
    } else if (flags & 0x04) == 0 {
        let mut second = crate::platform::GuestLocal::new( [0u32; 4]);
        second[0] = crate::game::layouts::DActor::at(object as usize).unk_338().to_bits();
        second[1] = crate::game::layouts::DActor::at(object as usize).unk_33c().to_bits();
        second[2] = crate::game::layouts::DActor::at(object as usize).unk_340().to_bits();
        second[3] = crate::game::layouts::DActor::at(object as usize).unk_344().to_bits();
        if platform::call4(
            W92_HIT_TEST_800B56E0,
            (object + crate::game::layouts::DBaseActor::OFFSET_POS) as u32,
            region.as_ptr() as u32,
            second.as_ptr() as u32,
            owner,
        ) != 0
        {
            hit = 1;
        }
    }
    if hit != 0 && (flags & 0x02) == 0 {
        d_actor_delete_actor(object, ActUnkDActorActorScrOutCheckObjectArr::at(object).unk_390() as u32);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x80065080 - place the player's marker sprite and cull-test it
// ---------------------------------------------------------------------------

/// `ActorDrawCullCheck`: returns 1 when the actor's visible box is off screen,
/// so it need not be drawn.
///
/// # Original
/// - Ghidra: `FUN_80065080` at `0x80065080` (132 bytes)
/// - Symbol: `dActor_c::ActorDrawCullCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80065080_FUN_80065080.c`
/// - Extent: prologue `stwu r1,-0x30` at `0x80065080`, epilogue
///   `addi r1,r1,0x30` / `bclr` at `0x800650FC`, so the real extent is
///   `0x80065080..0x80065100` = 132 bytes, exactly the `functions.tsv` size.
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// The `0x800B55F0` cull flag: `1` when the marker sprite is off-screen, `0`
/// when it is visible.
///
/// # Side effects
/// Two stack blocks only; `0x80064AF0` rewrites the position block in place.
///
/// # Safety
/// `player` must be live and the BG scene read by `0x800B55F0` must be mapped.
///
/// # Confidence
/// high - the rect terms (`+0x320`,`+0x324`, `0.5*+0x318`,
/// `16.0 + 0.5*+0x31C`), both call shapes and the surviving `r3` were checked in
/// `0x80065080..0x80065100`; only the sprites' gameplay meaning is inferred.
pub unsafe fn d_actor_actor_draw_cull_check(player: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    let actor = DActor::at(player);
    let pos = actor.as_d_base_actor().pos();
    position[0] = pos.x();
    position[1] = pos.y();
    position[2] = pos.z();

    // observed: r1+0x18 keeps `(x, y, width, height)`; Ghidra types the first
    // two words `undefined4` because they are copied verbatim, but they land in
    // the same `f32[4]` block the cull test reads as the sprite rectangle.
    let mut rect = crate::platform::GuestLocal::new( [
        actor.visible_offset().x(),
        actor.visible_offset().y(),
        0.5 * actor.visible_size().x(),
        16.0 + 0.5 * actor.visible_size().y(),
    ]);

    // observed: `bl 0x80064AF0` with `r4 = 0` (no angle triple) and `r5 = 1`.
    platform::call3(0x8006_4AF0, position.as_mut_ptr() as u32, 0, 1);

    // observed: `bl 0x800B55F0(point, rect)`; `r3` survives to the caller.
    platform::call2(
        0x800B_55F0,
        position.as_mut_ptr() as u32,
        rect.as_mut_ptr() as u32,
    )
}

// ---------------------------------------------------------------------------
// 0x80065110 - four-way "attachment is occupied" predicate
// ---------------------------------------------------------------------------

/// `HasamareBgCheck` ("squeezed by the background"): whether collision presses
/// on the sides selected by the `+0x34A` flags.
///
/// # Original
/// - Ghidra: `FUN_80065110` at `0x80065110` (176 bytes)
/// - Symbol: `dActor_c::HasamareBgCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80065110_FUN_80065110.c`
/// - Extent: prologue `stwu r1,-0x10` at `0x80065110`, `bclr` at
///   `0x800651BC`, so the real extent is `0x80065110..0x800651C0` = 176 bytes,
///   the `functions.tsv` size (the 16-byte frame is genuine here, not an
///   artefact: the body keeps `r31` and the LR).
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// `1` when any enabled bit matches, else `0`.
///
/// # Side effects
/// One `0x80070CB0` sub-object probe; nothing is written.
///
/// # Safety
/// `player` must be live and readable through `+0x34A`.
///
/// # Confidence
/// high - all four masks, the short-circuit order and the second `+0x34A` load
/// were checked in `0x80065110..0x800651BC`.
pub unsafe fn d_actor_hasamare_bg_check(player: usize) -> u32 {
    let actor = DActor::at(player);
    let flags = actor.unk_34a();
    if flags == 0 {
        return 0;
    }

    if (flags & 0x01) != 0 && (actor.bc().unk_88() & 0x15) != 0 {
        return 1;
    }
    if (flags & 0x02) != 0 && (actor.bc().unk_88() & 0x2A) != 0 {
        return 1;
    }
    if (flags & 0x08) != 0
        && platform::call1(0x8007_0CB0, actor.bc().addr()) != 0
    {
        return 1;
    }
    if (actor.unk_34a() & 0x04) != 0
        && (actor.bc().unk_88() & 0x3C00_0000) != 0
    {
        return 1;
    }

    0
}

// ---------------------------------------------------------------------------
// 0x800651C0 - resolve/keep the carried slot by box overlap
// ---------------------------------------------------------------------------

/// `carryFukidashiCheck`: decides which player sees the carry bubble over this
/// object (`+0x128`, -1 when none).
///
/// Keeps the current player while the boxes
/// overlap, otherwise picks the nearest player in range.
///
/// # Original
/// - Ghidra: `FUN_800651c0` at `0x800651c0` (700 bytes in
///   `work/ghidra/main-gb/export/functions.tsv`)
/// - Symbol: `dActor_c::carryFukidashiCheck(int, mVec2_c)`
/// - Evidence: `work/ghidra/main-gb/export/800651c0_FUN_800651c0.c`
/// - Extent: prologue `stwu r1,-0xD0` at `0x800651C0`, epilogue
///   `addi r1,r1,0xD0` / `bclr` at `0x80065478`, so the real extent is
///   `0x800651C0..0x8006547C` = 700 bytes, ending exactly where `0x80065480`
///   begins. The older `work/ghidra/main/export/functions.tsv` lists only
///   16 bytes for this address - a prologue artefact that stops at the first
///   `stwu`; the `main-gb` value (700) is the `# Original` size above.
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `index`: player/port index added to the `+0xAFE` record byte and passed to
///   `0x800B3600`/`0x800B3750`.
/// - `extent`: two `f32` half extents for the player's own box.
///
/// # Returns
/// Always `0` (`li r3,0` in the epilogue).
///
/// # Side effects
/// May rewrite `+0x128` and, through `0x800B3600`/`0x800B3750`, the shared
/// slot bookkeeping.
///
/// # Safety
/// `player` and `extent` must be readable, the SDA tables at `0x80429F7C` and
/// `0x8042A320` must be live, and the actors returned by `0x8005F900` /
/// `0x80065520` must have a `+0x60` vtable.
///
/// # Confidence
/// high - the two paths, both box constructions (the `+/-2.0` x margin is only
/// in the tracked-actor path), the record byte offsets and every call argument
/// were verified in `0x800651C0..0x8006547C`. The original also copies the
/// candidate's centre into stack slots `r1+0x58..0x60`, which nothing reads;
/// those dead stores are not reproduced.
pub unsafe fn d_actor_carry_fukidashi_check(player: usize, index: u32, extent: usize) -> u32 {
    // observed: `0x8006CED0(&centre, player)` then the player's own box.
    let mut centre = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(0x8006_CED0, centre.as_mut_ptr() as u32, player as u32);

    let half_x = MVec2::at(extent).x();
    let half_y = MVec2::at(extent).y();
    let actor = DActor::at(player);
    let z = actor.as_d_base_actor().pos().z();
    let mut player_min = crate::platform::GuestLocal::new( [centre[0] - half_x, centre[1] - half_y, z]);
    let mut player_max = crate::platform::GuestLocal::new( [centre[0] + half_x, centre[1] + half_y, z]);

    // observed: the `0x80429F7C` record byte (stride 0x16, byte `+0xAFE+index`)
    // invalidates a live slot.
    if (actor.unk_128() as u32) < 4 {
        let table = platform::read_u32(W98_NOTICE_80429F7C) as usize;
        let slot = actor.unk_128() as u32 as usize;
        if platform::read_u8(table + slot * 0x16 + index as usize + 0xAFE) != 0 {
            actor.set_unk_128(-1);
        }
    }

    let slot = actor.unk_128() as u32;
    if slot < 4 {
        // observed: `bl 0x8005F900` with `r3 = [player+0x128]`.
        let other = platform::call1(0x8005_F900, slot) as usize;
        if other != 0 {
            // observed 0x8006528C/0x8006538C: `r3` still holds `other` (`dAcPy_c::isDrawingCarryFukidashi`, `mr r31,r3`).
            let root = platform::call1(0x8014_7B60, other as u32);
            let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
            platform::call2(0x8014_1F70, other as u32, rect.as_mut_ptr() as u32);

            let x = f32_of_f32_E(0x8010_1AA0, rect[0] + DBaseActor::at(other).pos().x());
            let y = rect[1] + DBaseActor::at(other).pos().y();
            let other_z = DBaseActor::at(other).pos().z();
            // observed: `fsubs` twice (x), then `- 2.0`; `+ 2.0` on the max side.
            let mut other_min = crate::platform::GuestLocal::new( [x - rect[2] - 2.0, y - rect[3], other_z]);
            let mut other_max = crate::platform::GuestLocal::new( [2.0 + (x + rect[2]), y + rect[3], other_z]);

            let table = platform::read_u32(TABLE_8042A320_E) as usize;
            if ActUnk800651c0TableArr::at(table).arr_381_x23c(slot as usize) == 0 {
                platform::call2(0x800B_3600, slot, index);
            }

            let hit = rect_overlap_E(
                player_min.as_mut_ptr() as usize,
                player_max.as_mut_ptr() as usize,
                other_min.as_mut_ptr() as usize,
                other_max.as_mut_ptr() as usize,
            );
            if root == 0 || hit == 0 {
                platform::call3(0x800B_3750, slot, index, 0);
                actor.set_unk_128(-1);
            }
        }
    } else {
        // observed: `bl 0x80065520` with `r3 = player`, `r4 = index`.
        let other = platform::call2(0x8006_5520, player as u32, index) as usize;
        if other != 0 {
            // observed 0x8006528C/0x8006538C: `r3` still holds `other` (`dAcPy_c::isDrawingCarryFukidashi`, `mr r31,r3`).
            let root = platform::call1(0x8014_7B60, other as u32);
            let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
            platform::call2(0x8014_1F70, other as u32, rect.as_mut_ptr() as u32);

            let x = f32_of_f32_E(0x8010_1AA0, rect[0] + DBaseActor::at(other).pos().x());
            let y = rect[1] + DBaseActor::at(other).pos().y();
            let other_z = DBaseActor::at(other).pos().z();
            let mut other_min = crate::platform::GuestLocal::new( [x - rect[2], y - rect[3], other_z]);
            let mut other_max = crate::platform::GuestLocal::new( [x + rect[2], y + rect[3], other_z]);

            let hit = rect_overlap_E(
                player_min.as_mut_ptr() as usize,
                player_max.as_mut_ptr() as usize,
                other_min.as_mut_ptr() as usize,
                other_max.as_mut_ptr() as usize,
            );
            if root != 0 && hit != 0 {
                // observed: interface slot `+0x6C` returns the id string; its
                // first byte is sign-extended (`extsb`) into `+0x128`.
                let text = call_actor_slot1(other, 0x6C) as usize;
                actor.set_unk_128((DActorCText::at(text).unk_0()) as i8 as i32);
            }
        }
    }

    0
}

// ---------------------------------------------------------------------------
// 0x80065480 - release or promote one index over all four slots
// ---------------------------------------------------------------------------

/// `carryFukidashiCancel`: ends the carry bubble after a pick-up.
///
/// It is hidden
/// for the rest of the level and session for player `chosen` and only
/// temporarily for the others; `+0x128` becomes -1.
///
/// # Original
/// - Ghidra: `FUN_80065480` at `0x80065480` (152 bytes)
/// - Symbol: `dActor_c::carryFukidashiCancel(int, int)`
/// - Evidence: `work/ghidra/main-gb/export/80065480_FUN_80065480.c`
/// - Extent: prologue `stwu r1,-0x20` at `0x80065480`, `bclr` at
///   `0x80065514`, so the real extent is `0x80065480..0x80065518` = 152 bytes,
///   the `functions.tsv` size.
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `arg`: forwarded as the second argument of all three slot helpers.
/// - `chosen`: the slot to promote; a value outside `0..4` promotes nothing.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four slot operations plus `+0x128 = -1`.
///
/// # Safety
/// `player` must be writable and the slot helpers must accept `arg`.
///
/// # Confidence
/// high - the loop bound, the `i == chosen` branch and all three call shapes
/// are literal.
pub unsafe fn d_actor_carry_fukidashi_cancel(player: usize, arg: u32, chosen: i32) {
    let mut i = 0i32;
    while i < 4 {
        if i == chosen {
            platform::call3(0x800B_3720, i as u32, arg, 0);
            platform::call2(0x800B_3780, i as u32, arg);
        } else {
            platform::call3(0x800B_3750, i as u32, arg, 0);
        }
        i += 1;
    }
    DActor::at(player).set_unk_128(-1);
}

// ---------------------------------------------------------------------------
// 0x80065A00 - three-step ramp from the `+0x1530` counter
// ---------------------------------------------------------------------------

/// `calcEatScaleRate`: how large an actor Yoshi is eating should be, from
/// Yoshi's counter at `+0x1530`: 0, then 0.8, then 1.
///
/// # Original
/// - Ghidra: `FUN_80065a00` at `0x80065a00` (64 bytes)
/// - Symbol: `dActor_c::calcEatScaleRate(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80065a00_FUN_80065a00.c`
/// - Extent: `stwu r1,-0x10` at `0x80065A00`, `bclr` at `0x80065A3C`, so the
///   real extent is `0x80065A00..0x80065A40` = 64 bytes, the `functions.tsv`
///   size. The frame is never used and the LR is not saved (leaf body).
///
/// # Arguments
/// - `_unused`: the Ghidra export's `param_1`; the body never reads `r3`.
/// - `player`: object holding the counter at `+0x1530`.
///
/// # Returns
/// `1.0` for a counter of `2` or more, else `counter / 1.25`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `player + 0x1530` must be readable.
///
/// # Confidence
/// high - `0x80065A14..0x80065A30` is the compiler's signed-int-to-float
/// conversion (`as i32 as f32`). `xoris r3,r0,0x8000` swaps the sign bit of the
/// counter and `lis 0x4330` + `stw` build the double `2^52 + 2^31 + state`,
/// which stays positive for every `state`; `fsubs` against the
/// `0x43300000_80000000` double at `0x8042BB78` therefore returns the signed
/// counter exactly. Single-precision ops keep the full double value held in the
/// FPR and round only the result, so a counter of `1` converts to `1.0f` and
/// `fdivs` by the `1.25f` (`0x3FA00000`) at `0x8042BB74` yields `0.8f`
/// (`0x3F4CCCCD`), not `0.0f`. The same idiom at `0x8022F428..0x8022F450`
/// scales a converted counter by a per-object rate, so the conversion cannot be
/// degenerate. `cmpwi` + `bgt` is a signed test, so the `1.0f`
/// (`0x3F800000`) at `0x8042BB28` is returned only for `state as i32 >= 2`.
pub unsafe fn d_actor_calc_eat_scale_rate(_unused: u32, player: usize) -> f32 {
    let state = DaYoshi::at(player).unk_1530();
    if (state as i32) < 2 {
        // observed: `(double)CONCAT44(0x43300000, state ^ 0x80000000)` minus
        // the double at `0x8042BB78`, divided by the `1.25f` at `0x8042BB74`.
        let converted = f64::from_bits(0x4330_0000_0000_0000 | (state as u64 ^ 0x8000_0000))
            - f64::from_bits(0x4330_0000_8000_0000);
        return (converted as f32) / 1.25;
    }
    1.0
}

// ---------------------------------------------------------------------------
// 0x80065A40 - seed the effect vector from +0x370 and scale it down
// ---------------------------------------------------------------------------

/// `calcEatInScale`: sets the eaten actor's scale from its saved scale
/// (`+0x370`), shrunk by the virtual rate (slot `+0xA8`) while that is below 1.
///
/// # Original
/// - Ghidra: `FUN_80065a40` at `0x80065a40` (128 bytes)
/// - Symbol: `dActor_c::calcEatInScale(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80065a40_FUN_80065a40.c`
/// - Extent: prologue `stwu r1,-0x10` at `0x80065A40`, `bclr` at
///   `0x80065ABC`, so the real extent is `0x80065A40..0x80065AC0` = 128 bytes,
///   the `functions.tsv` size.
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three writes to `+0xDC..+0xE4` and one virtual call (`player + 0x60`
/// vtable, slot `+0xA8`).
///
/// # Safety
/// `player` and its `+0x60` vtable must be live, and slot `+0xA8` must return
/// a single-precision value in `f1`.
///
/// # Confidence
/// high - the three copies, the `1.0` threshold at `0x8042BB28`, the
/// `fcmpo` guard and the three `fmuls` were verified in
/// `0x80065A40..0x80065ABC`. The virtual slot is called as
/// `call_actor_slot_f32_ret`, matching the single-precision `fmuls` that
/// consume it.
pub unsafe fn d_actor_calc_eat_in_scale(player: usize) {
    let actor = DActor::at(player);
    let scale_out = actor.as_d_base_actor().scale();
    scale_out.set_x(actor.unk_370().x());
    scale_out.set_y(actor.unk_370().y());
    scale_out.set_z(actor.unk_370().z());

    let scale = call_actor_slot_f32_ret(player, 0xA8);
    if scale < 1.0 {
        scale_out.set_x(scale_out.x() * scale);
        scale_out.set_y(scale_out.y() * scale);
        scale_out.set_z(scale_out.z() * scale);
    }
}

// ---------------------------------------------------------------------------
// 0x80065AC0 - copy a matrix translation into +0xAC/+0xB0
// ---------------------------------------------------------------------------

/// `eatMove`: moves the eaten actor to the tip of Yoshi's tongue, allowing for
/// the actor's centre offset.
///
/// # Original
/// - Ghidra: `FUN_80065ac0` at `0x80065ac0` (116 bytes)
/// - Symbol: `dActor_c::eatMove(dActor_c*)`
/// - Evidence: `work/ghidra/main-gb/export/80065ac0_FUN_80065ac0.c`
/// - Extent: prologue `stwu r1,-0x60` at `0x80065AC0`, `bclr` at
///   `0x80065B30`, so the real extent is `0x80065AC0..0x80065B34` = 116 bytes,
///   the `functions.tsv` size. The `0x60`-byte frame holds a `0x40`-byte
///   matrix at `r1+0x20`, which is how the three `+0xC`-strided loads
///   (`+0x2C`, `+0x3C`, `+0x4C`) are read as matrix elements.
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `source`: first argument of `0x80152480`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One matrix build plus writes to `+0xAC` and `+0xB0`.
///
/// # Safety
/// `player` must be writable and `0x80152480` must be able to write a `4x4`
/// matrix through the pointer.
///
/// # Confidence
/// high - both stores, the `+0xD4` subtraction and the element offsets were
/// verified in `0x80065AC0..0x80065B30`; the z element's dead copy is noted
/// above.
pub unsafe fn d_actor_eat_move(player: usize, source: u32) {
    let mut matrix = crate::platform::GuestLocal::new( [0f32; 16]);
    platform::call2(0x8015_2480, source, matrix.as_mut_ptr() as u32);

    let actor = DBaseActor::at(player);
    actor.pos().set_x(matrix[3]);
    actor.pos().set_y(matrix[7] - actor.center_offset().y());
}

// ---------------------------------------------------------------------------
// 0x80065B80 - play one of the nine character cue ids
// ---------------------------------------------------------------------------

/// `slideComboSE`: plays the combo sound for step `cue` of a slide chain at the
/// player's position; from a certain step on, also plays the other players'
/// clap sound.
///
/// # Original
/// - Ghidra: `FUN_80065b80` at `0x80065b80` (292 bytes)
/// - Symbol: `dActor_c::slideComboSE(int, bool)`
/// - Evidence: `work/ghidra/main-gb/export/80065b80_FUN_80065b80.c`
/// - Extent: prologue `stwu r1,-0x30` at `0x80065B80`, `bclr` at
///   `0x80065CA0`, so the real extent is `0x80065B80..0x80065CA4` = 292 bytes,
///   the `functions.tsv` size.
///
/// # Arguments
/// - `player`: gameplay player object.
/// - `cue`: cue index; clamped to `8`.
/// - `flag`: selects the notification threshold (`4` when non-zero, else `7`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Seeds nine BSS words and one BSS byte, may notify `0x800CE8C0`, and posts
/// one `0x80197F00` request.
///
/// # Safety
/// `player` must be live; the BSS cells and the managers at `0x80429FB0` /
/// `0x80429D5C` must be mapped.
///
/// # Confidence
/// high - the nine seed values, the unsigned clamp (`< 9`), the two thresholds
/// and all four call shapes were verified in `0x80065B80..0x80065CA0`.
pub unsafe fn d_actor_slide_combo_se(player: usize, cue: u32, flag: i32) {
    if platform::read_u8(CUE_READY_80429D29_E) == 0 {
        let cues = [0x196u32, 0x197, 0x198, 0x199, 0x19A, 0x19B, 0x19C, 0x19C, 0x19C];
        let mut i = 0usize;
        while i < cues.len() {
            RecCueTable80355e40E::at(CUE_TABLE_80355E40_E).set_arr_0_x4(i, cues[i]);
            i += 1;
        }
        platform::write_u8(CUE_READY_80429D29_E, 1);
    }

    let kind = DActor::at(player).owner_player() as u8;
    if kind >= 4 {
        return;
    }

    // observed: `cmplwi cue,9` keeps 9 and above at 8.
    let mut index = cue;
    if index > 8 {
        index = 8;
    }
    let threshold = if flag != 0 { 4 } else { 7 };
    if index as i32 >= threshold {
        platform::call1(
            0x800C_E8C0,
            platform::read_u32(W18_SOUND_80429FB0),
        );
    }

    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(0x8006_CED0, position.as_mut_ptr() as u32, player as u32);

    // observed: `lwz r3,0x38d` / `extsb` before `0x80069530`.
    let mask = platform::call1(
        W210_SLOT_MASK_80069530_A,
        (kind as i8) as i32 as u32,
    );
    let manager = platform::read_u32(SOUND_HANDLE_80429D5C_E);

    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    platform::call2(
        0x8006_A4B0,
        sample.as_mut_ptr() as u32,
        position.as_mut_ptr() as u32,
    );
    platform::call4(
        0x8019_7F00,
        manager,
        RecCueTable80355e40E::at(CUE_TABLE_80355E40_E).arr_0_x4(index as usize),
        sample.as_mut_ptr() as u32,
        mask,
    );
}

// ---------------------------------------------------------------------------
// 0x80065CB0 - clear the +0x134 timer
// ---------------------------------------------------------------------------

/// `clrComboCnt`: resets the combo counter at `+0x134`.
///
/// # Original
/// - Ghidra: `FUN_80065cb0` at `0x80065cb0` (12 bytes)
/// - Symbol: `dActor_c::clrComboCnt()`
/// - Evidence: `work/ghidra/main-gb/export/80065cb0_FUN_80065cb0.c`
/// - Extent: `li r0,0` / `stw r0,0x134(r3)` / `bclr` at
///   `0x80065CB0..0x80065CBC` = 12 bytes, the `functions.tsv` size. There is no
///   stack frame and no LR save (leaf body).
///
/// # Arguments
/// - `player`: gameplay player object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `player + 0x134` must be writable.
///
/// # Confidence
/// high - three instructions.
pub unsafe fn d_actor_clr_combo_cnt(player: usize) {
    DActor::at(player).set_unk_134(0);
}

// ---------------------------------------------------------------------------
// 0x80065FC0 - resolve a player index by slot id
// ---------------------------------------------------------------------------

/// `checkCarried`: whether any player is carrying the actor with this ID.
///
/// Writes that player's number to `out`, or -1.
///
/// # Original
/// - Ghidra: `FUN_80065fc0` at `0x80065fc0` (188 bytes)
/// - Symbol: `dActor_c::checkCarried(int*)`
/// - Evidence: `work/ghidra/main-gb/export/80065fc0_FUN_80065fc0.c`
/// - Extent: prologue `stwu r1,-0x20` at `0x80065FC0`, `bclr` at
///   `0x80066078`, so the real extent is `0x80065FC0..0x8006607C` = 188 bytes,
///   the `functions.tsv` size.
///
/// # Arguments
/// - `id`: actor id to match against `0x80162D00([slot + 0x2A78])`.
/// - `out`: optional `*mut i32` result word; `0` means "no result wanted".
///
/// # Returns
/// `1` when a slot matched, else `0`.
///
/// # Side effects
/// Up to four `0x8005F900` probes and, when `out` is non-null, one store.
///
/// # Safety
/// `out` must be writable when non-null and the matching slot must have a
/// `+0x60` vtable.
///
/// # Confidence
/// high - the loop bound (`3 < i` exits), the unsigned `cmpl` of the ids and
/// both `out` stores were verified in `0x80065FC0..0x80066078`.
pub unsafe fn d_actor_check_carried(id: u32, out: usize) -> u32 {
    let mut index = 0u32;
    loop {
        let slot = platform::call1(0x8005_F900, index) as usize;
        if slot != 0
            && platform::call1(0x8016_2D00, DAcPy::at(slot).unk_2a78()) == id
        {
            if out != 0 {
                let text = call_actor_slot1(slot, 0x6C) as usize;
                platform::write_u32(out, ((DActorCText::at(text).unk_0()) as i8 as i32) as u32);
            }
            return 1;
        }

        index += 1;
        if index > 3 {
            if out != 0 {
                platform::write_u32(out, 0xFFFF_FFFF);
            }
            return 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80064C10 - rebuild one list group and post a message per entry
// ---------------------------------------------------------------------------

/// `setSoftLight_Item`: rebuilds the two soft light lists for a model and sends
/// message 6 to each entry.
///
/// # Original
/// - Ghidra: `FUN_80064C10` at `0x80064C10` (248 bytes)
/// - Symbol: `dActor_c::setSoftLight_Item(m3d::bmdl_c&)`
/// - Evidence: `work/ghidra/main-gb/export/80064c10_FUN_80064c10.c`
/// - observed: `stwu`/save stub at `0x802DCD74`, epilogue at `0x802DCDC0`, the
///   `blr` at `0x80064D04`; 248 bytes exact.
///
/// # Arguments
/// - `object`: the owner object. `+0x04` holds the word that is type-tested;
///   the `+0xE8` field of the object behind it is the list handle.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites both SDA groups, fills a 13-word stack view per entry, and posts
/// message `6` through `0x8023D120` for each entry with a non-zero word.
///
/// # Safety
/// `object + 4` must be readable and hold either `0` or an object whose class
/// vtable has a readable slot `+8`; the two SDA groups must be initialised.
///
/// # Confidence
/// high - every call, the loop bound and the two guards are literal. The
/// descriptor literal is `0x80308FF0` (see the cluster note above), and the
/// view is 13 words because the callee's highest store is `param_1[0xC]`.
pub unsafe fn d_actor_set_soft_light_item(object: usize) {
    let mut handle = crate::platform::GuestLocal::<u32>::new( platform::call1(FN_80168400_A, object as u32));
    platform::call3(FN_80164C50_A, SDA_80427910_A as u32, object as u32, 0);
    platform::call3(FN_80164C50_A, SDA_80427918_A as u32, object as u32, 0);

    let mut index: u32 = 0;
    loop {
        let count = platform::call1(FN_8023B8C0_A, (handle.as_mut_ptr() as *mut u32) as u32);
        if index >= count {
            break;
        }

        let entry = FBase::at(object).params() as usize;
        let mut accepted: u32 = 0;
        if entry != 0 {
            let descriptor_slot = crate::platform::GuestLocal::<u32>::new( DAT_802F8FF0_A as u32);
            let vtable = platform::read_u32(entry) as usize;
            let method = ActUnk80064c10VtableView::at(vtable).unk_8() as usize;
            accepted = platform::call2(
                method,
                entry as u32,
                (descriptor_slot.as_ptr() as *const u32) as u32,
            );
        }

        let mut view = crate::platform::GuestLocal::new( [0u32; 13]);
        platform::call3(
            FN_8025C660_A,
            view.as_mut_ptr() as u32,
            if accepted != 0 { entry as u32 } else { 0 },
            index,
        );
        let mut word = crate::platform::GuestLocal::new( platform::call2(FN_8025C510_A, view.as_mut_ptr() as u32, 0));
        if *word != 0 {
            platform::call2(FN_8023D120_A, (word.as_mut_ptr() as *mut u32) as u32, 6);
        }

        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80065520 - nearest unsuppressed player to a position
// ---------------------------------------------------------------------------

/// `searchCarryFukidashiPlayer`: the nearest present player who may be shown
/// this carry bubble, or 0.
///
/// # Original
/// - Ghidra: `FUN_80065520` at `0x80065520` (244 bytes)
/// - Symbol: `dActor_c::searchCarryFukidashiPlayer(int)`
/// - Evidence: `work/ghidra/main-gb/export/80065520_FUN_80065520.c`
/// - observed: prologue through the `psq_st`/`stfd` saves of `f31`, the `blr`
///   at `0x80065610`; 244 bytes exact. The `GQR0`/`ldexpf` prologue Ghidra
///   prints is the paired-single save/restore of `f31`, not arithmetic.
///
/// # Arguments
/// - `object`: the object whose `(+0xAC + +0xD0, +0xB0 + +0xD4)` position is
///   the query point.
/// - `offset`: added to the slot stride before indexing the suppression table.
///
/// # Returns
/// The winning player address, or `0` when no slot qualified. The value travels
/// home in `r3` across the epilogue (`mr r3,r29` at `0x800655F4`).
///
/// # Side effects
/// One position query and up to four slot lookups; no stores.
///
/// # Safety
/// `object` must be a live actor-like object, the `0x80429F7C` word must hold a
/// readable table long enough for `offset + 3*0x16 + 0xAFE`, and every present
/// slot must resolve to a readable player.
///
/// # Confidence
/// high - the guards, the two squared axes, the strict `<` and the seed are
/// literal; the stride `0x16` matches the `addi r30,r30,22` at `0x800655E4`.
pub unsafe fn d_actor_search_carry_fukidashi_player(object: usize, offset: u32) -> usize {
    let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(
        FN_8006CED0_A,
        position.as_mut_ptr() as u32,
        object as u32,
    );

    let mut best = read_f32(F32_ONE_E9_8042BB38_A);
    let mut best_player: usize = 0;
    let mut index: u32 = 0;
    let mut stride: u32 = 0;
    while index < 4 {
        let present = u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8));
        if present & (1u32 << index) != 0 {
            let table = platform::read_u32(W98_NOTICE_80429F7C) as usize;
            let suppressed =
                platform::read_u8(table + (stride + offset) as usize + 0xAFE) != 0;
            if !suppressed {
                let player = da_py_mng_get_player(index as usize) as usize;
                if player != 0 {
                    let actor = DBaseActor::at(player);
                    let dx = (actor.pos().x() + actor.center_offset().x()) - position[0];
                    let dy = (actor.pos().y() + actor.center_offset().y()) - position[1];
                    let distance = dx * dx + dy * dy;
                    if distance < best {
                        best_player = player;
                        best = distance;
                    }
                }
            }
        }
        index += 1;
        stride += 0x16;
    }
    best_player
}
}

