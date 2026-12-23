//! `dMdCamera_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DMdCamera, SCameraFrameS, SStageOriginS};
use crate::game::bases::*;



/// Allocates `0x29C` bytes and constructs a smaller two-body actor.
///
/// # Original
/// `FUN_807A8110`, `0x807A8110`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a8110_FUN_807a8110.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the allocated object is not returned.
///
/// # Side effects
/// Requests `0x29C` bytes from `0x801628C0` and calls [`md_camera_construct_two_body_actor`] on
/// success.
///
/// # Safety
/// The allocator must be initialised and the resulting block writable.
///
/// # Confidence
/// medium - allocation and constructor call are explicit; the class name is
/// `// unknown:`.
pub unsafe fn md_camera_allocate_two_body_actor() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by the family.
    let object = abi_call1!(0x8016_28C0, 0x29C) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of the constructor.
        let _ = crate::platform::in_frame(crate::platform::rel(0x807A_8140u32), || md_camera_construct_two_body_actor(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}

/// Constructs the two-body actor allocated by [`md_camera_allocate_two_body_actor`].
///
/// Runs the actor base constructor, installs class vtable `0x8081D3D8`, builds
/// the base sub-object at `+0x70` with `0x802D0CC0`, and fills two frame blocks
/// at `+0xF8` and `+0x1E0`. Each block starts with the tag `0x80350078` and
/// copies the shared words `0x807D0670`, `0x807D0674` and `0x807D0678`; the
/// second block also copies `0x807D067C` into `+0x1CC`.
///
/// # Original
/// `FUN_807A8140`, `0x807A8140`, 248 bytes,
/// `work/ghidra/rel-d_basesNP/export/807a8140_FUN_807a8140.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x802D0CC0` and `0x802BF3D0`; writes `+0xF8`,
/// `+0x15C..+0x17C`, `+0x1C8`, `+0x1CC`, `+0x1E0`, `+0x244..+0x28C`.
///
/// # Safety
/// `actor` must point to at least `0x29C` writable bytes and the base/frame
/// constructors must be initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn md_camera_construct_two_body_actor(actor: usize) -> usize {
    let md_camera = DMdCamera::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x8006_C420, actor);
    md_camera.set_unk_60(crate::platform::rel(0x8081_D3D8));
    abi_call1!(0x802D_0CC0, actor + DMdCamera::OFFSET_UNK_70);

    // observed: shared frame defaults at 0x807D0670..0x807D0678.
    let first = platform::read_u32(crate::platform::rel(0x807D_0670));
    let second = platform::read_u32(crate::platform::rel(0x807D_0674));
    let third = platform::read_u32(crate::platform::rel(0x807D_0678));
    md_camera.set_unk_f8(0x8035_0078);
    md_camera.set_unk_15c(first);
    md_camera.set_unk_160(second);
    md_camera.set_unk_164(first);
    md_camera.set_unk_168(first);
    md_camera.set_unk_16c(first);
    md_camera.set_unk_170(first);
    md_camera.set_unk_174(first);
    md_camera.set_unk_178(third);
    md_camera.set_unk_17c(first);
    abi_call1!(0x802B_F3D0, actor + DMdCamera::OFFSET_UNK_180);

    let first = platform::read_u32(crate::platform::rel(0x807D_0670));
    let second = platform::read_u32(crate::platform::rel(0x807D_0674));
    let third = platform::read_u32(crate::platform::rel(0x807D_0678));
    let fourth = platform::read_u32(crate::platform::rel(0x807D_067C));
    md_camera.set_unk_1e0(0x8035_0078);
    md_camera.set_unk_244(first);
    md_camera.set_unk_248(second);
    md_camera.set_unk_24c(first);
    md_camera.set_unk_250(first);
    md_camera.set_unk_254(first);
    md_camera.set_unk_258(first);
    md_camera.set_unk_25c(first);
    md_camera.set_unk_260(third);
    md_camera.set_unk_264(first);
    md_camera.set_unk_26c(first);
    md_camera.set_unk_270(first);
    md_camera.set_unk_274(third);
    md_camera.set_unk_284(first);
    md_camera.set_unk_288(third);
    md_camera.set_unk_28c(first);
    md_camera.set_unk_1c8(third);
    md_camera.set_unk_1cc(fourth);
    actor
}

/// Seeds the two information panes from a player position and a fixed depth.
///
/// # Original
/// - Ghidra: `FUN_807a8440` at `0x807A8440` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8440_FUN_807a8440.c`
///
/// # Arguments
/// * `offset` - vertical offset added to the constant `0x807D0670`.
/// * `object` - writable screen object; the two triples start at `+0x26C` and
///   `+0x278`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x26C..+0x274` and `+0x278..+0x280` from the source object
/// `0x8042A1B8` (`+0x184`/`+0x188`) plus the stage origin `0x8042A008`
/// (`+0x28`/`+0x2C`), with the depth constant at `+0x274`/`+0x280`; also writes
/// the depth into `+0x290`/`+0x294` and the lifted depth into `+0x298`.
///
/// # Safety
/// Both global pointers must be live and `object` must have at least `0x29C`
/// writable bytes.
///
/// # Confidence
/// medium - every load and store is literal; the two globals are `// inferred:`
/// to be the player view and the stage origin from the same arithmetic as
/// [`camera_write_info_positions`].
pub unsafe fn md_camera_seed_info_panes(offset: f32, object: usize) {
    let md_camera = DMdCamera::at(object);
    let source = platform::read_u32(0x8042_A1B8) as usize;
    let stage = platform::read_u32(0x8042_A008) as usize;
    let depth = platform::read_f32(crate::platform::rel(0x807D_0670));
    let lifted = (depth as f64 + offset as f64) as f32;

    let x = DMdCamera::at(source as usize).unk_184() + SStageOriginS::at(stage as usize).origin_x();
    let y = DMdCamera::at(source as usize).unk_188() + SStageOriginS::at(stage as usize).origin_y();

    md_camera.set_unk_278(x);
    md_camera.set_unk_27c(y);
    md_camera.set_unk_280(depth);
    crate::game::layouts::RecMdCameraSeedInfoPanesObject::at(object as usize).set_unk_26c( x);
    crate::game::layouts::RecMdCameraSeedInfoPanesObject::at(object as usize).set_unk_270( y);
    crate::game::layouts::RecMdCameraSeedInfoPanesObject::at(object as usize).set_unk_274( lifted);
    md_camera.set_unk_290(depth);
    md_camera.set_unk_294(depth);
    md_camera.set_unk_298(lifted);
}

/// Rebuilds the `otasukeInfo` help-screen backdrop: samples the two BG colours
/// and the camera depth, snaps the texel counts to a multiple of four in "wide"
/// mode, republishes the transform block and re-runs both layout owners.
///
/// The quad extents are `w = depth * 0.5 * K1` and `h = depth * 0.5 * K2`, where
/// `K1`/`K2` are the two stage BG colours at `0x8042A0F0`/`0x8042A0EC`. The
/// "narrow" arm (`0x800B54B0` returns non-zero) publishes the raw screen
/// rectangle; the "wide" arm divides it down by the frame counter and rounds
/// both counts up to a multiple of four with the `{0, 3, 2, 1}` table.
///
/// # Original
/// - Ghidra: `FUN_807a84b0` at `0x807A84B0` (1,124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a84b0_FUN_807a84b0.c`
///
/// # Arguments
/// * `this` - the backdrop object; transform source `+0x26C..+0x28C`, published
///   copy `+0x15C..+0x17C`, quad `+0x70`, counts `+0x78`/`+0x7C`, UV steps
///   `+0x98..+0xA0`, flags `+0xA4`, top snap `+0xB4`, rect `+0x180`, owners
///   `+0xF8` and `+0x1E0`.
///
/// # Returns
/// Nothing; the export's `void` is accurate.
///
/// # Side effects
/// Writes the quad, the nine-word transform copy, the count/UV block, the five
/// zero slots `+0x244..+0x254`, `-100.0` at `+0x258`, the rect at `+0x180`, and
/// calls the two owner slots `+0xF8[0x14]` / `+0x1E0[0x14]`.
///
/// # Safety
/// `this` and `[0x8042A1B8]` must be live; the quad builder `0x802C6AE0`
/// writes eight floats at `this + 0x70`.
///
/// # Confidence
/// medium - the arithmetic and both arms are literal in the image;
/// `0x802C6AE0` is unclaimed and is described by its six arguments only.
pub unsafe fn md_camera_rebuild_help_backdrop(this: usize) {
    let md_camera = DMdCamera::at(this);
    let camera = platform::read_u32(0x8042_A1B8) as usize;
    let depth = DMdCamera::at(camera as usize).unk_18c();
    let half = platform::read_f32(crate::platform::rel(0x807D_06A0)); // 0.5
    let w = depth * (half * platform::read_f32(0x8042_A0F0));
    let h = depth * (half * platform::read_f32(0x8042_A0EC));

    // observed: nine words +0x26C..+0x28C copied verbatim to +0x15C..+0x17C.
    for index in 0..9usize {
        let word = crate::game::layouts::RecMdCameraRebuildHelpBackdropThis::at(this as usize).unk_26c(index);
        crate::game::layouts::RecMdCameraRebuildHelpBackdropThis::at(this as usize).set_unk_15c(index, word);
    }

    // observed: the +0xF8 owner is ticked before the new extents are published.
    let vtable = md_camera.unk_f8() as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + DMdCamera::OFFSET_UNK_F8);

    // observed: quad builder (w, -w, -h, h, 1.0, 20000.0) writing +0x70.
    // unknown: 0x802C6AE0 is unclaimed; only its six argument slots are known.
    call_f32x6_u32(
        0x802C_6AE0,
        w,
        -w,
        -h,
        h,
        platform::read_f32(crate::platform::rel(0x807D_0678)), // 1.0
        platform::read_f32(crate::platform::rel(0x807D_067C)), // 20000.0
        (this + DMdCamera::OFFSET_UNK_70) as u32,
    );

    // observed: the fixed-point screen rectangle from main.dol BSS, widened with
    // the 0x43300000 unsigned ladder.
    let a = platform::read_u16(0x8035_04E0) as f32;
    let b = platform::read_u16(0x8035_04E2) as f32;
    let c = platform::read_u16(0x8035_04EC) as f32;
    let d = platform::read_u16(0x8035_04EE) as f32;

    let settings = call0_ret(0x800B_54B0) as u8;
    let mut s58 = c;
    let mut s5c = d;
    let mut s60 = (2.0 * h).abs() / c;
    let mut s64 = (2.0 * w).abs() / d;
    let mut top = None;
    if settings == 0 {
        // "wide" arm: shrink the rectangle by the frame-counter ratio.
        let holder = platform::read_u32(0x8042_A480) as usize;
        let frame = platform::read_u32(holder) as usize;
        let e = SCameraFrameS::at(frame as usize).frames() as f32;
        let ratio = e / c;
        let n = (d * ratio) as i32;
        let m = (half * (b - b * ratio)) as i32;
        let n_even = n & !1;
        let round = |value: i32| -> f32 {
            let table = crate::platform::rel(0x807D_0690usize);
            let adjust = platform::read_u32(table + ((value & 3) as usize) * 4) as i32;
            value as f32 + adjust as f32
        };
        s58 = round(a as i32);
        s5c = round(n_even);
        s60 = (2.0 * h).abs() / s58;
        s64 = (2.0 * w).abs() / s5c;
        top = Some(m as f32 + (m & 1) as f32);
    }

    let zero = platform::read_f32(crate::platform::rel(0x807D_0670)); // 0.0
    md_camera.set_unk_78(s58);
    md_camera.set_unk_7c(s5c);
    md_camera.set_unk_98(s60);
    md_camera.set_unk_9c(s64);
    md_camera.set_unk_a0(platform::read_f32(crate::platform::rel(0x807D_0678))); // 1.0
    let flags = md_camera.unk_a4();
    md_camera.set_unk_a4(flags | 1);
    if let Some(value) = top {
        md_camera.set_unk_b4(value);
    }

    for index in 0..5usize {
        crate::game::layouts::RecMdCameraRebuildHelpBackdropThis::at(this as usize).set_unk_244(index, zero);
    }
    crate::game::layouts::RecMdCameraRebuildHelpBackdropThis::at(this as usize).set_unk_258(
        zero - platform::read_f32(crate::platform::rel(0x807D_06A4)), // 0.0 - 100.0
    );
    for index in 0..3usize {
        let word = crate::game::layouts::RecMdCameraRebuildHelpBackdropThis::at(this as usize).unk_284(index);
        crate::game::layouts::RecMdCameraRebuildHelpBackdropThis::at(this as usize).set_unk_25c(index, word);
    }

    // observed: the +0x1E0 owner is ticked last, with the object as `r3`.
    let vtable = md_camera.unk_1e0() as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + DMdCamera::OFFSET_UNK_1E0);

    // observed: four-float rectangle (K1, 0.0, 0.0, K1) at +0x180.
    let k1 = platform::read_f32(0x8042_A0F0);
    call_f32x4_u32(0x802B_F420, k1, zero, zero, k1, (this + DMdCamera::OFFSET_UNK_180) as u32);
}

/// Binds the layout, the two model holders and the textbox animation.
///
/// # Original
/// - Ghidra: `FUN_807a8920` at `0x807A8920` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a8920_FUN_807a8920.c`
///
/// # Arguments
/// * `actor` - screen object; layout at `+0x70` (vtable word `+0xA8`), model
///   holders `+0xF8`, `+0x180` and `+0x1E0`, resource id `+0x268`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `0x80164B20` for the id at `+0x268` and for id `1`, stores the
/// handles at `+0xF8`/`+0x1E0`, and starts the layout slot `+0x10` and the
/// `+0x180` slot `+0x28`.
///
/// # Safety
/// `+0x268` must hold a valid resource id and the layout must be constructed.
///
/// # Confidence
/// medium - every call and slot is literal; `0x80164B20` is `// unknown:` and
/// the class identity is not recoverable from this body.
pub unsafe fn md_camera_bind_layout_and_anims(actor: usize) {
    let md_camera = DMdCamera::at(actor);
    // unknown: 0x80164B20 maps a resource id to an animation handle.
    let first = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, md_camera.unk_268()));
    abi_call2!(0x802B_E880, actor + DMdCamera::OFFSET_UNK_F8, (first.as_ptr() as *const u32) as u32);

    // observed: the layout vtable sits at +0xA8 while `this` is +0x70.
    let layout_vtable = md_camera.unk_a8() as usize;
    let set_animation = platform::read_u32(layout_vtable + crate::game::vslot::EGG_SCREEN_COPY_TO_G3_D) as usize;
    abi_call2!(set_animation, actor + DMdCamera::OFFSET_UNK_70, (first.as_ptr() as *const u32) as u32);

    let second = crate::platform::GuestLocal::new( abi_call1!(0x8016_4B20, 1));
    vmethod1(actor + DMdCamera::OFFSET_UNK_180, 0x28, (second.as_ptr() as *const u32) as u32);
    abi_call2!(0x802B_E880, actor + DMdCamera::OFFSET_UNK_1E0, (second.as_ptr() as *const u32) as u32);
}

/// Releases one `otasukeInfo` sub-object with `0x80162920`.
///
/// # Original
/// - Ghidra: `FUN_807a89b0` at `0x807A89B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a89b0_FUN_807a89b0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the storage must be freed.
///
/// # Returns
/// `object` unchanged.
///
/// # Side effects
/// When non-null runs `0x8006C490(object, 0)` unconditionally; when `free > 0`
/// also runs `0x80162920(object)`.
///
/// # Safety
/// `object` must be zero or a live sub-object whose vtable matches the
/// `0x8006C490` destructor.
///
/// # Confidence
/// high - the comma expression, the two guards and the returned pointer are
/// literal.
pub unsafe fn md_camera_release_info_subobject(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8006_C490, object, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, object);
        }
    }
    object
}

/// Installs the class table at `0x8081D3C8` in an object's first word.
///
/// # Original
/// - Ghidra: `FUN_807a80c0` at `0x807a80c0` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a80c0_FUN_807a80c0.c`
///
/// # Arguments
/// * `object` - writable object; its first word becomes a vtable/table pointer.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `0x8081D3C8` at `+0x00`.
///
/// # Safety
/// `object` must be a writable, aligned word.
///
/// # Confidence
/// high - a single store, literal in the export.
pub unsafe fn md_camera_install_class_table(object: usize) {
    DMdCamera::at(object).set_unk_0(crate::platform::rel(0x8081_D3C8));
}

/// Releases an object through `0x802B9280` when a positive free flag is given.
///
/// # Original
/// - Ghidra: `FUN_807a80d0` at `0x807a80d0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807a80d0_FUN_807a80d0.c`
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
/// high - the guard and the release call are literal; the callee's argument is
/// supplied by r3.
pub unsafe fn md_camera_release_object(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}
