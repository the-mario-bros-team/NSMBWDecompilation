//! `dCamera_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DBg, DCamera, SStageOriginS};
use crate::game::bases::*;


/// Installs the class table at `0x8081D290` in an object's first word.
///
/// # Original
/// - Ghidra: `FUN_807a6780` at `0x807a6780` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6780_FUN_807a6780.c`
///
/// # Arguments
/// * `object` - writable object; its first word becomes a vtable/table pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x8081D290` at `+0x00`.
///
/// # Safety
/// `object` must be a writable, aligned word.
///
/// # Confidence
/// high - a single store, literal in the export.
pub unsafe fn camera_install_class_table(object: usize) {
    DCamera::at(object).set_unk_0(crate::platform::rel(0x8081_D290));
}

/// Releases an object through `0x802B9280` when a positive free flag is given.
///
/// # Original
/// - Ghidra: `FUN_807a6790` at `0x807a6790` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6790_FUN_807a6790.c`
///
/// # Arguments
/// * `object` - object to release, or `0`.
/// * `free` - free flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(object)` when `object != 0` and `free > 0`.
///
/// # Safety
/// `object` must be null or a live heap object.
///
/// # Confidence
/// high - the guard and the release call are literal; the export loses the
/// callee argument, which r3 supplies.
pub unsafe fn camera_release_object(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}


/// Allocates `0x384` bytes and constructs a two-body actor.
///
/// # Original
/// `FUN_807A67D0`, `0x807A67D0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a67d0_FUN_807a67d0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Requests `0x384` bytes from `0x801628C0` and calls [`camera_construct_two_body_actor`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn camera_allocate_two_body_actor() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0x384) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of the constructor.
        let _ = crate::platform::in_frame(crate::platform::rel(0x807A_6800u32), || camera_construct_two_body_actor(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Constructs the two-body actor allocated by [`camera_allocate_two_body_actor`].
///
/// Runs the actor base constructor, installs class vtable `0x8081D2A0`, builds
/// the base sub-object at `+0x70` with `0x802D0CC0`, and fills three frame
/// blocks at `+0xF8`, `+0x1E0` and `+0x2C8`. Each block starts with the tag
/// `0x80350078` and copies the shared words `0x807D0580`, `0x807D0584` and
/// `0x807D0588`; the third block also copies `0x807D058C` into `+0x1CC` and
/// `+0x2B4`. The frame sub-objects at `+0x180` and `+0x268` are constructed
/// with `0x802BF3D0`.
///
/// # Original
/// `FUN_807A6800`, `0x807A6800`, 316 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a6800_FUN_807a6800.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x802D0CC0` and two `0x802BF3D0` constructors; writes
/// the frame blocks at `+0xF8`, `+0x15C..+0x17C`, `+0x1C8`, `+0x1CC`,
/// `+0x1E0`, `+0x244..+0x264`, `+0x2B0`, `+0x2B4`, `+0x2C8` and
/// `+0x32C..+0x374`.
///
/// # Safety
/// `actor` must point to at least `0x384` writable bytes and the base/frame
/// constructors must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn camera_construct_two_body_actor(actor: usize) -> usize {
    let camera = DCamera::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    camera.set_unk_60(crate::platform::rel(0x8081_D2A0));
    abi_call1!(0x802D_0CC0, actor + DCamera::OFFSET_UNK_70);

    // observed: shared frame defaults at 0x807D0580..0x807D0588.
    let first = platform::read_u32(crate::platform::rel(0x807D_0580));
    let second = platform::read_u32(crate::platform::rel(0x807D_0584));
    let third = platform::read_u32(crate::platform::rel(0x807D_0588));
    camera.set_unk_f8(0x8035_0078);
    camera.set_unk_15c(first);
    camera.set_unk_160(second);
    camera.set_unk_164(first);
    camera.set_unk_168(first);
    camera.set_unk_16c(first);
    camera.set_unk_170(first);
    camera.set_unk_174(first);
    camera.set_unk_178(third);
    camera.set_unk_17c(first);
    abi_call1!(0x802B_F3D0, actor + DCamera::OFFSET_UNK_180);

    let first = platform::read_u32(crate::platform::rel(0x807D_0580));
    let second = platform::read_u32(crate::platform::rel(0x807D_0584));
    let third = platform::read_u32(crate::platform::rel(0x807D_0588));
    camera.set_unk_1e0(0x8035_0078);
    camera.set_unk_244(first);
    camera.set_unk_248(second);
    camera.set_unk_24c(first);
    camera.set_unk_250(first);
    camera.set_unk_254(first);
    camera.set_unk_258(first);
    camera.set_unk_25c(first);
    camera.set_unk_260(third);
    camera.set_unk_264(first);
    abi_call1!(0x802B_F3D0, actor + DCamera::OFFSET_UNK_268);

    let first = platform::read_u32(crate::platform::rel(0x807D_0580));
    let second = platform::read_u32(crate::platform::rel(0x807D_0584));
    let third = platform::read_u32(crate::platform::rel(0x807D_0588));
    let fourth = platform::read_u32(crate::platform::rel(0x807D_058C));
    camera.set_unk_2c8(0x8035_0078);
    camera.set_unk_32c(first);
    camera.set_unk_330(second);
    camera.set_unk_334(first);
    camera.set_unk_338(first);
    camera.set_unk_33c(first);
    camera.set_unk_340(first);
    camera.set_unk_344(first);
    camera.set_unk_348(third);
    camera.set_unk_34c(first);
    camera.set_unk_354(first);
    camera.set_unk_358(first);
    camera.set_unk_35c(third);
    crate::game::layouts::RecCameraConstructTwoBodyActorActor::at(actor as usize).set_unk_36c( first);
    crate::game::layouts::RecCameraConstructTwoBodyActorActor::at(actor as usize).set_unk_370( third);
    crate::game::layouts::RecCameraConstructTwoBodyActorActor::at(actor as usize).set_unk_374( first);
    camera.set_unk_1c8(third);
    camera.set_unk_1cc(fourth);
    camera.set_unk_2b0(third);
    camera.set_unk_2b4(fourth);
    actor
}

// ---------------------------------------------------------------------------
// Wave 73 - `0x807a` bucket
//
// Two clusters from the tail of the REL:
//
// 1. `0x807A6B20..0x807A7A20` - four helpers of the screen that owns the
//    global object pointers `0x80429E00` (camera view), `0x8042A008` (stage
//    origin) and `0x8042A1AC` (published instance). The bodies write projected
//    positions into `+0x354..+0x380`, bind three animation holders, install the
//    `0x8081D360` vtable and run the global-gated reset.
// 2. `0x807A8DB0..0x807A9970` - the `dOtasukeInfo_c` help screen whose state
//    table is [`register_otasuke_info_states_807a9bc0`] and whose in-place constructor is [`otasuke_info_construct`].
//    The layout is `otasukeInfo/otasukeInfo.arc` with the `otasukeInfo_18.brlyt`
//    root, six message textboxes at `+0x248`, two yes/no panes at `+0x260`, a
//    pane handle at `+0x244` and the interface/state object at `+0x208`.
//
// `0x807A84B0` (1124) is rejected: its export starts with the paired-single
// block (`unaff_GQR0`, `ldexpf`, `CONCAT44`) that earlier waves also rejected
// for `0x80728CC0` and `0x80730360`. `0x807A9B60`/`0x807A9B90` (48 each) are
// the `0x802DCBFC` indirect-jump stubs, untranslated for the same reason as in
// waves 3, 71 and 72.
// ---------------------------------------------------------------------------

/// Writes the two projected position triples of the info screen.
///
/// The first triple `+0x354..+0x35C` is the camera-relative point: the camera
/// x (`0x80429E00 + 0x38`) plus the stage origin x (`0x8042A008 + 0x28`) plus
/// `scale * camera width` (`0x807D05A0 * +0x40`) on x, and the matching
/// y/z combination on y. The second triple `+0x378..+0x380` is the same point
/// with the vertical offset added.
///
/// # Original
/// - Ghidra: `FUN_807a6b20` at `0x807A6B20` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6b20_FUN_807a6b20.c`
///
/// # Arguments
/// * `offset` - vertical offset added to the base constant `0x807D0580`
///   (single precision even though the C prints `double`).
/// * `object` - writable screen object; the six float slots start at `+0x354`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the floats `+0x354`, `+0x358`, `+0x35C`, `+0x360`, `+0x364`,
/// `+0x368`, `+0x378`, `+0x37C` and `+0x380`.
///
/// # Safety
/// The camera pointer `0x80429E00` and the stage pointer `0x8042A008` must be
/// live, and `object` must have at least `0x384` writable bytes.
///
/// # Confidence
/// medium - every load, product and store is literal; the roles of the two
/// globals and of `0x807D05A0`/`0x807D0580` are `// inferred:` from the
/// camera/world arithmetic used by [`test_remo_line_lift_in_view_80728ed0`] and [`md_camera_seed_info_panes`].
pub unsafe fn camera_write_info_positions(offset: f32, object: usize) {
    let camera_view = DCamera::at(object);
    // inferred: 0x80429E00 holds the camera view record (left edge +0x38,
    // width +0x40, near/far pair +0x3C/+0x44) and 0x8042A008 the stage origin
    // (+0x28/+0x2C).
    let camera = platform::read_u32(0x8042_9E00) as usize;
    let stage = platform::read_u32(0x8042_A008) as usize;
    let scale = platform::read_f32(crate::platform::rel(0x807D_05A0));
    let base = platform::read_f32(crate::platform::rel(0x807D_0580)) as f64;

    let x = DBg::at(camera as usize).unk_38()
        + SStageOriginS::at(stage as usize).origin_x()
        + scale * DBg::at(camera as usize).unk_40();
    let y = SStageOriginS::at(stage as usize).origin_y()
        + (DBg::at(camera as usize).unk_3c() - DBg::at(camera as usize).unk_44())
        + scale * DBg::at(camera as usize).unk_44();
    let lifted = (base + offset as f64) as f32;

    camera_view.set_unk_368(base as f32);
    camera_view.set_unk_364(y);
    crate::game::layouts::RecCameraWriteInfoPositionsObject::at(object as usize).set_unk_358( y);
    camera_view.set_unk_360(x);
    crate::game::layouts::RecCameraWriteInfoPositionsObject::at(object as usize).set_unk_354( x);
    crate::game::layouts::RecCameraWriteInfoPositionsObject::at(object as usize).set_unk_35c( lifted);
    camera_view.set_unk_378(// observed 0x807A6B9C..0x807A6BAC: f4 is reloaded as `camera+0x38`
        // before `fadds f0,f4,f0`.
        DBg::at(camera as usize).unk_38() + scale * DBg::at(camera as usize).unk_40(),
    );
    camera_view.set_unk_380(lifted);
    camera_view.set_unk_37c(DBg::at(camera as usize).unk_3c() - scale * DBg::at(camera as usize).unk_44());
}

/// Writes the cut-scene sequence manager's two 3D layer screens and fade rects.
///
/// The per-frame layout writer for the `dCsSeqMng_c` pair of 3D screens at
/// `+0x180` and `+0x268`. It copies the nine-float source pose `+0x354` into
/// the published pose `+0x15C`, derives a camera-relative quad from
/// `[0x80429E00] + 0x40/+0x44` and the `0.5` half-extent, builds the NW4R
/// matrix at `+0x70` through the dSys stack, pushes the two layer transforms,
/// writes the five-word fade rect at `+0x244` and the cached layer vector at
/// `+0x32C`, and marks the object dirty (`+0xA4 |= 1`).
///
/// # Original
/// - Ghidra: `FUN_807a6be0` at `0x807A6BE0` (680 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6be0_FUN_807a6be0.c`
///
/// # Arguments
/// * `this` - the sequence manager; matrix `+0x70`, translation `+0x78`,
///   layer words `+0x98`, dirty flags `+0xA4`, camera y `+0xB4`, pose
///   `+0x15C`/`+0x354`, screens `+0x180`/`+0x268`, fade rects
///   `+0x244`/`+0x32C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the published pose, the layer translation, the fade rect, the
/// cached layer vector and the dirty halfword, updates three NW4R nodes and may
/// initialise the BSS layer cache `0x808333A0`.
///
/// # Safety
/// `this` must be a live sequence manager whose `+0xF8`/`+0x1E0`/`+0x2C8`
/// node vtables are valid and whose camera pointer at `0x80429E00` is live.
///
/// # Confidence
/// medium - every store, both `0x802BF420` calls and the four constants at
/// `0x807D0580` are literal, and the body contains no data-side `psq` at all
/// (only the `qr0` scalar spill of `f31..f28`). The two words `0x800E2580`
/// returns are kept as floats because `0x800E26F0` re-reads them, but their
/// dSys meaning is `// unknown:`.
pub unsafe fn camera_write_cutscene_layers(this: usize) {
    let camera_view = DCamera::at(this);
    /// `dCsSeqMng_c` resource/literal block: `+0x00` 0.0, `+0x20` 0.5,
    /// `+0x24` 100.0, `+0x28` 512.0, `+0x2C` -640.0.
    const SEQ_BLOCK: usize = 0x807D_0580;
    /// BSS layer cache: `+0x00` flag, `+0x04..+0x0C` three floats.
    const LAYER_CACHE: usize = 0x8083_33A0;

    let camera = platform::read_u32(0x8042_9E00) as usize;

    // 1. Publish the nine-float source pose.
    for i in 0..9 {
        crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_15c(i,
            crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).unk_354(i),
        );
    }

    // 2. Update the first screen node (the `lwzu` hidden-`this` form).
    vmethod0(this + DCamera::OFFSET_UNK_F8, 0x14);

    // 3. Camera-relative quad: 0.5 * (cy, -cx) and its negations.
    let half = crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(SEQ_BLOCK) as usize).unk_20(); // 0.5
    let cx = DBg::at(camera as usize).unk_40();
    let cy = DBg::at(camera as usize).unk_44();
    let f31 = half * cy;
    let f29 = half * -cx;
    let f30 = -f31;
    let f28 = -f29;
    call_f32x6_u32(
        0x802C_6AE0,
        f31,
        f30,
        f29,
        f28,
        crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(SEQ_BLOCK) as usize).unk_8(),
        crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(SEQ_BLOCK) as usize).unk_c(),
        (this + DCamera::OFFSET_UNK_70) as u32,
    );

    // 4. dSys matrix stack: push, transform, pop. `0x800E2580` returns two
    // floats in `r3:r4`; the body keeps both and `0x800E26F0` writes three
    // more at `r1+0x18`.
    let pair = platform::call_u64(0x800E_2580);
    let pair_r3 = f32::from_bits((pair >> 32) as u32);
    let pair_r4 = f32::from_bits(pair as u32);
    let mut quad = crate::platform::GuestLocal::new( [0f32; 3]);
    call_f32x4_u32(
        0x800E_26F0,
        f31,
        f30,
        f29,
        f28,
        (quad.as_mut_ptr() as *mut [f32; 3]) as u32,
    );
    let camera_y = call0_f32(0x800E_27C0);

    // 5. Layer translation, dirty flag and the fade-rect constants.
    let zero = platform::read_f32(crate::platform::rel(SEQ_BLOCK)); // 0.0
    camera_view.set_unk_b4(camera_y);
    camera_view.set_unk_78(pair_r3);
    camera_view.set_unk_7c(pair_r4);
    camera_view.set_unk_98(quad[0]);
    camera_view.set_unk_9c(quad[1]);
    camera_view.set_unk_a0(quad[2]);
    camera_view.set_unk_a4(camera_view.unk_a4() | 1);
    let offset = crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(SEQ_BLOCK) as usize).unk_24(); // 100.0
    let plane_z = camera_view.unk_36c();
    let plane_y = camera_view.unk_370();
    let plane_x = camera_view.unk_374();
    for i in 0..5 {
        crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_244(i, zero);
    }
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_258( zero - offset); // -100.0
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_25c( plane_z);
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_260( plane_y);
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_264( plane_x);

    // 6. Update the matrix node and push screen A.
    vmethod0(this + DCamera::OFFSET_UNK_1E0, 0x14);
    let fade = platform::read_f32(0x8042_A0F0);
    call_f32x4_u32(
        0x802B_F420,
        fade,
        0.0,
        0.0,
        fade,
        (this + DCamera::OFFSET_UNK_180) as u32,
    );

    // 7. One-time global layer cache.
    if platform::read_u8(crate::platform::rel(LAYER_CACHE)) == 0 {
        crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(LAYER_CACHE) as usize).set_unk_4( crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(SEQ_BLOCK) as usize).unk_28()); // 512.0
        crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(LAYER_CACHE) as usize).set_unk_8( crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(SEQ_BLOCK) as usize).unk_2c()); // -640.0
        crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(LAYER_CACHE) as usize).set_unk_c( zero);
        platform::write_u8(crate::platform::rel(LAYER_CACHE), 1);
    }

    // 8. Cached layer vector, its z - 100 tail and screen B.
    let a = crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(LAYER_CACHE) as usize).unk_4();
    let b = crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(LAYER_CACHE) as usize).unk_8();
    let c = crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(LAYER_CACHE) as usize).unk_c();
    for i in 0..3 {
        crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_32c(i, [a, b, c][i]);
    }
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_338( a);
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_33c( b);
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_340(
        c - crate::game::layouts::RecCameraWriteCutsceneLayersBlock::at(crate::platform::rel(SEQ_BLOCK) as usize).unk_24(),
    );
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_344( camera_view.unk_36c());
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_348( camera_view.unk_370());
    crate::game::layouts::RecCameraWriteCutsceneLayersThis::at(this as usize).set_unk_34c( camera_view.unk_374());
    vmethod0(this + DCamera::OFFSET_UNK_2C8, 0x14);
    let fade = platform::read_f32(0x8042_A0F0);
    call_f32x4_u32(
        0x802B_F420,
        fade,
        0.0,
        0.0,
        fade,
        (this + DCamera::OFFSET_UNK_268) as u32,
    );
}

/// Binds the three animation holders of the info screen from resource ids.
///
/// # Original
/// - Ghidra: `FUN_807a6e90` at `0x807A6E90` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6e90_FUN_807a6e90.c`
///
/// # Arguments
/// * `actor` - screen object; model holder `+0x350`, layout at `+0x70` with its
///   vtable word at `+0xA8`, animation blocks `+0x180` and `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `0x80164B20` for the id at `+0x350` and for the literal ids `1` and
/// `2`; stores each result with `0x802BE880` into `+0xF8`, `+0x1E0` and
/// `+0x2C8`; and forwards the first two through the layout slot `+0x10` and the
/// `+0x180` slot `+0x28`.
///
/// # Safety
/// `+0x350` must hold a valid resource id, the layout at `+0x70` must be
/// constructed and its vtable must expose slot `+0x10`.
///
/// # Confidence
/// medium - every call, slot and store is literal; the role of `0x80164B20`
/// (resource id to animation handle) is `// inferred:` from the call shape.
pub unsafe fn camera_bind_info_animations(actor: usize) {
    let camera = DCamera::at(actor);
    // unknown: 0x80164B20 maps a resource id to an animation handle.
    let first = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, camera.unk_350()));
    abi_call2!(0x802B_E880, actor + DCamera::OFFSET_UNK_F8, (first.as_ptr() as *const u32) as u32);

    // observed: the layout object starts at +0x70 but its vtable word is at
    // +0xA8, so the slot is read from there while `this` stays +0x70.
    let layout_vtable = camera.unk_a8() as usize;
    let set_animation = platform::read_u32(layout_vtable + crate::game::vslot::EGG_SCREEN_COPY_TO_G3_D) as usize;
    abi_call2!(set_animation, actor + DCamera::OFFSET_UNK_70, (first.as_ptr() as *const u32) as u32);

    let second = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, 1));
    vmethod1(actor + DCamera::OFFSET_UNK_180, 0x28, (second.as_ptr() as *const u32) as u32);
    abi_call2!(0x802B_E880, actor + DCamera::OFFSET_UNK_1E0, (second.as_ptr() as *const u32) as u32);

    let third = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, 2));
    vmethod1(actor + DCamera::OFFSET_UNK_268, 0x28, (third.as_ptr() as *const u32) as u32);
    abi_call2!(0x802B_E880, actor + DCamera::OFFSET_UNK_2C8, (third.as_ptr() as *const u32) as u32);
}

/// Detaches an object (`0x8006C490`) and then frees it when asked.
///
/// # Original
/// - Ghidra: `FUN_807a6f50` at `0x807a6f50` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a6f50_FUN_807a6f50.c`
///
/// # Arguments
/// * `object` - object to detach, or `0`.
/// * `free` - free flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// When `object != 0`, calls `0x8006C490(object, 0)`; when `free > 0`, then
/// calls the allocator release `0x80162920(object)`.
///
/// # Safety
/// `object` must be null or a live object.
///
/// # Confidence
/// high - the C's comma expression keeps the detach call outside the free
/// guard, and both calls are literal.
pub unsafe fn camera_detach_and_free(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_C490, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}
