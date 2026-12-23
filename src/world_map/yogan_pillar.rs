//! `daWmYoganPillar_c`: the lava pillar of the world map, 16 functions.
//!
//! Start at [`da_wm_yogan_pillar_create_model`] (it loads the model resources). The fields are
//! typed by the [`DaWmYoganPillar`] view of guest memory
//! (`layouts/worldmap/daWmYoganPillar_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DBaseActor, DWmActor, DaWmYoganPillar, FBase, Rec80786980Curve, Ret802B9210, WmYoganPillarUnk2b8};
use super::engine::*;

/// Data table at `0x807C_F960`, indexed by `initialize_firepillar_state_80786980`.
const TBL_807CF960: usize = 0x807C_F960;

/// Data table at `0x807C_F962`, indexed by `initialize_firepillar_state_80786980`.
const TBL_807CF962: usize = 0x807C_F962;

/// Data table at `0x807C_F96C`, indexed by `da_wm_yogan_pillar_initialize_state_wait`.
const TBL_807CF96C: usize = 0x807C_F96C;

/// Data table at `0x807C_F984`, indexed by `initialize_firepillar_state_80786980`.
const TBL_807CF984: usize = 0x807C_F984;

/// Data table at `0x807C_F990`, indexed by `da_wm_yogan_pillar_initialize_state_wait`.
const TBL_807CF990: usize = 0x807C_F990;

/// Data table at `0x807C_F99C`, indexed by `da_wm_yogan_pillar_execute_state_wait`.
const TBL_807CF99C: usize = 0x807C_F99C;

/// Data table at `0x807C_F9B4`, indexed by `da_wm_yogan_pillar_execute_state_wait`.
const TBL_807CF9B4: usize = 0x807C_F9B4;

/// Data table at `0x807C_F9C0`, indexed by `da_wm_yogan_pillar_execute_state_wait`.
const TBL_807CF9C0: usize = 0x807C_F9C0;

/// Data table at `0x807C_F9CC`, indexed by `initialize_firepillar_state_80786980`.
const TBL_807CF9CC: usize = 0x807C_F9CC;

/// `"cobfirepillar"`
const STR_COBFIREPILLAR: usize = 0x8081_8E78;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_8E68;
/// `"daWmYoganPillar_c::StateID_InitializeWait"`
const STR_DAWMYOGANPILLAR_C_STATEID_INITIALIZEWAIT: usize = 0x8081_9140;
/// `"daWmYoganPillar_c::StateID_Wait"`
const STR_DAWMYOGANPILLAR_C_STATEID_WAIT: usize = 0x8081_9170;
/// `"firepillar"`
const STR_FIREPILLAR: usize = 0x8081_8E88;
/// `"Wm_cs_magmasign"`
const STR_WM_CS_MAGMASIGN: usize = 0x8081_8E98;
/// `"ef_firepillar"`
const STR_EF_FIREPILLAR: usize = 0x8081_8EA8;
/// `"Wm_cs_firespillar"`
const STR_WM_CS_FIRESPILLAR: usize = 0x8081_8EB8;
/// `daWmYoganPillar_c`'s vtable.
const VTABLE: u32 = 0x8081_8ED0;


/// Constructs the actor whose class vtable is `0x80818ED0`.
///
/// # Original
/// `FUN_80786540`, `0x80786540`, 352 bytes,
/// `work/ghidra/rel-d_basesNP/export/80786540_FUN_80786540.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0`, `0x80168D10`,
/// `0x8016A5E0`, `0x8015FC90`, `0x802D7AA0` twice; writes `+0x60`,
/// `+0x184..+0x278`, `+0x2BC`, `+0x3D0..+0x508`.
///
/// # Safety
/// `actor` must be writable and the base/NW4R constructors initialised.
///
/// # Confidence
/// high - every call and store is explicit; the class identity is
/// `// unknown:`.
pub unsafe fn da_wm_yogan_pillar_ctor(actor: usize) {
    let yogan_pillar = DaWmYoganPillar::at(actor);
    // observed: 0x802DCD74 supplies `this`; omitted.
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    yogan_pillar.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmYoganPillar::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, yogan_pillar.heap_allocator_addr());
    yogan_pillar.set_unk_1a8(0);
    abi_call1!(MDL_CT, yogan_pillar.model_addr());
    abi_call1!(FANM_CT, yogan_pillar.chr_anim_addr());
    platform::write_u32(yogan_pillar.chr_anim_addr() as usize, crate::platform::rel(0x807E_3E98));
    yogan_pillar.set_unk_224(0);
    yogan_pillar.set_unk_228(0x8032_95D8);
    yogan_pillar.set_unk_22c(0);
    yogan_pillar.set_unk_230(0);
    abi_call1!(M_ALLOCATOR_CT, actor + 0x234);
    yogan_pillar.set_unk_228(0x8032_9578);
    yogan_pillar.set_unk_250(0);

    yogan_pillar.set_unk_260(crate::platform::rel(0x8081_8F78));
    yogan_pillar.set_unk_264(crate::platform::rel(0x807D_1018));
    yogan_pillar.set_unk_268(crate::platform::rel(0x8081_8FA8));
    yogan_pillar.set_unk_26c(crate::platform::rel(0x8081_8FC0));
    yogan_pillar.set_unk_270(actor as u32);
    yogan_pillar.set_unk_274(0);
    abi_call4!(
        S_STATE_METHOD_USR_FI_CT,
        actor + 0x278,
        actor + 0x264,
        actor + 0x268,
        crate::platform::rel(0x8083_2C90u32)
    );
    yogan_pillar.set_unk_260(crate::platform::rel(0x8081_8F48));

    abi_call1!(EFFECT_CT, actor + 0x2BC);
    yogan_pillar.set_unk_2bc(0x8032_9958);
    yogan_pillar.set_unk_3d0(0);
    yogan_pillar.set_unk_3d4(0);
    yogan_pillar.set_unk_3d8(0);
    yogan_pillar.set_unk_3d9(0);
    yogan_pillar.set_unk_3dc(0);
    yogan_pillar.set_unk_3e0(0);
    abi_call1!(EFFECT_CT, actor + 0x3E4);
    yogan_pillar.set_unk_3e4(0x8032_9958);
    yogan_pillar.set_unk_4f8(0);
    yogan_pillar.set_unk_4fc(0);
    yogan_pillar.set_unk_500(0);
    yogan_pillar.set_unk_501(0);
    yogan_pillar.set_unk_504(0);
    yogan_pillar.set_unk_508(0);
    // observed: 0x802DCDC0 is a compiler save/restore thunk; omitted.
}

/// Releases one member object, then the class itself when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_807866A0` at `0x807866A0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807866a0_FUN_807866a0.c`
///
/// # Arguments
/// - `object`: object pointer; the function is a no-op when it is null.
/// - `size`: the deleting-destructor flag; only `> 0` triggers teardown.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls the class teardown helper `0x802B9280` when both guards hold. The
/// export prints no arguments for that call, so the receiver is passed from `r3`
/// as in every sibling release wrapper.
///
/// # Safety
/// `object` must be null or a live instance of this class.
///
/// # Confidence
/// medium - the guards are literal; the teardown helper's identity is unknown
/// and its dropped receiver is restored from the call site.
pub unsafe fn release_pillar_member_807866a0(object: usize, size: i32) -> usize {
    if object != 0 && size > 0 {
        // unknown: 0x802B9280 is the class teardown helper; the export drops
        // its receiver, which is still the object in r3.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Releases one member object, then the class itself when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_807866E0` at `0x807866E0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807866e0_FUN_807866e0.c`
///
/// # Arguments
/// - `object`: object pointer; null is allowed.
/// - `size`: the deleting-destructor flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Identical to [`release_pillar_member_807866a0`]: calls `0x802B9280` only for a live object with
/// `size > 0`.
///
/// # Safety
/// `object` must be null or a live instance of this class.
///
/// # Confidence
/// high - byte-identical to [`release_pillar_member_807866a0`].
pub unsafe fn release_second_pillar_member_807866e0(object: usize, size: i32) -> usize {
    if object != 0 && size > 0 {
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Destroys the `+0x18` member, then the object when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_80786720` at `0x80786720` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786720_FUN_80786720.c`
///
/// # Arguments
/// - `object`: object pointer; null is allowed.
/// - `size`: the deleting-destructor flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(object + 0x18, 0)` for the embedded member, then
/// `0x802B9280(object)` when `size > 0`.
///
/// # Safety
/// `object + 0x18` must be a live member when `object` is non-null.
///
/// # Confidence
/// high - both guards and both calls are literal.
pub unsafe fn destroy_pillar_member_80786720(object: usize, size: i32) -> usize {
    if object != 0 {
        abi_call2!(S_STATE_METHOD_DT, object + 0x18, 0);
        if size > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Destroys the `+0x18` member, then the object when `size > 0`.
///
/// # Original
/// - Ghidra: `FUN_80786780` at `0x80786780` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786780_FUN_80786780.c`
///
/// # Arguments
/// - `object`: object pointer; null is allowed.
/// - `size`: the deleting-destructor flag.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Identical to [`destroy_pillar_member_80786720`].
///
/// # Safety
/// `object + 0x18` must be a live member when `object` is non-null.
///
/// # Confidence
/// high - byte-identical to [`destroy_pillar_member_80786720`].
pub unsafe fn destroy_second_pillar_member_80786780(object: usize, size: i32) -> usize {
    if object != 0 {
        abi_call2!(S_STATE_METHOD_DT, object + 0x18, 0);
        if size > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Initialises the firepillar's transform, per-player constants and two runtime
/// objects.
///
/// # Original
/// - Ghidra: `FUN_80786980` at `0x80786980` (360 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786980_FUN_80786980.c`
///
/// # Arguments
/// - `actor`: the object; transform at `+0x7C`, position `+0xAC..+0xB4`,
///   player/variant byte at `+0x04`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs the model setup [`da_wm_yogan_pillar_create_model`] and the matrix reset [`da_wm_yogan_pillar_calc_model`],
/// copies the position into the shadow records at `+0x128` and `+0x254`,
/// clamps y to `table[+0x807CF984] - table[+0x807CF9CC]`, allocates the
/// `0x1C`-byte and `0x40`-byte objects at `+0x2B4`/`+0x2B8`, installs vtables
/// `0x803214B0` and `0x80814A34`, and clears the `+0x50C`/`+0x514`/`+0x515`
/// state bytes.
///
/// # Safety
/// `actor` must be a live, writable object; the pool tables at `0x807CF960`
/// and `0x807CF984` must be readable.
///
/// # Confidence
/// high - every store, table index and allocator size is literal.
pub unsafe fn initialize_firepillar_state_80786980(actor: usize) -> u32 {
    let yogan_pillar = DaWmYoganPillar::at(actor);
    let wm = DWmActor::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    crate::platform::in_frame(crate::platform::rel(0x8078_6CF0u32), || da_wm_yogan_pillar_create_model(actor));
    let initial = platform::read_u32(crate::platform::rel(0x807C_F9D8));
    wm.saved_pos().set_x(body.pos().x());
    wm.saved_pos().set_y(body.pos().y());
    wm.saved_pos().set_z(body.pos().z());
    wm.set_unk_134(f32::from_bits(initial));
    crate::platform::in_frame(crate::platform::rel(0x8078_6C00u32), || da_wm_yogan_pillar_calc_model(actor));

    let index = (fbase.params() & 0xFF) as usize * 4;
    yogan_pillar.set_unk_254(body.pos().x().to_bits());
    let high = platform::read_f32(crate::platform::rel(TBL_807CF984) + index);
    let low = platform::read_f32(crate::platform::rel(TBL_807CF9CC) + index);
    yogan_pillar.set_unk_25c(body.pos().z().to_bits());
    yogan_pillar.set_unk_515(0);
    body.pos().set_y(high - low);
    yogan_pillar.set_unk_258(high - low);

    // unknown: 0x802B9210 is the fixed-size allocator; 0x1C is the record size.
    let record = abi_call1!(0x802B_9210, 0x1C) as usize;
    let record_obj = Ret802B9210::at(record);
    if record != 0 {
        platform::write_u32(record, 0x8032_14B0);
        record_obj.set_unk_4(0);
        record_obj.set_unk_8(0);
        record_obj.set_unk_c(0);
        record_obj.set_unk_d(0);
        record_obj.set_unk_e(0);
        record_obj.set_unk_18(0);
    }
    yogan_pillar.set_unk_2b4(record as u32);

    let index = (fbase.params() & 0xFF) as usize * 4;
    let first = platform::read_u16(crate::platform::rel(TBL_807CF960) + index) as i16;
    record_obj.set_unk_18((crate::platform::rel(0x807C_F960) + index) as u32);
    let second = platform::read_u16(crate::platform::rel(TBL_807CF962) + index) as i16;
    record_obj.set_unk_4((first as i32 - 1) as u32);
    record_obj.set_unk_8(second as i32 as u32);

    // unknown: 0x802B9210 again, now for the 0x40-byte colour/curve record.
    let curve = abi_call1!(0x802B_9210, 0x40) as usize;
    let curve_obj = Ret802B9210::at(curve);
    let colour = platform::read_u32(crate::platform::rel(0x807C_F9DC));
    if curve != 0 {
        platform::write_u32(curve, crate::platform::rel(0x8081_4A34));
        Rec80786980Curve::at(curve).set_unk_c(colour);
        curve_obj.set_unk_20(0);
        curve_obj.set_unk_28(0);
    }
    yogan_pillar.set_unk_2b8(curve as u32);
    curve_obj.set_unk_3c((crate::platform::rel(0x807C_F96C) + (fbase.params() & 0xFF) as usize * 8) as u32);
    yogan_pillar.set_unk_510((0) as i32);
    yogan_pillar.set_unk_50c(0);
    yogan_pillar.set_unk_514(0);
    1
}

/// Rebuilds the firepillar's `+0x7C` matrix from the current position and angle.
///
/// # Original
/// - Ghidra: `FUN_80786C00` at `0x80786C00` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786c00_FUN_80786c00.c`
///
/// # Arguments
/// - `actor`: object; position `+0xAC..+0xB4`, angles `+0x100..+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resets the part at `+0x1AC`, builds the matrix at `+0x7C` with
/// `0x8016EF50`, then rebinds the part with `0x8016A170`/`0x8016A1A0`.
///
/// # Safety
/// `actor` must be live and the part adapter at `+0x1AC` initialised.
///
/// # Confidence
/// high - the three angle copies, the helper pair and the constants are literal.
pub unsafe fn da_wm_yogan_pillar_calc_model(actor: usize) {
    let yogan_pillar = DaWmYoganPillar::at(actor);
    let body = DBaseActor::at(actor);
    let mut x = crate::platform::GuestLocal::new(body.angle().x() as u16);
    let mut y = crate::platform::GuestLocal::new(body.angle().y() as u16);
    let mut z = crate::platform::GuestLocal::new(body.angle().z() as u16);
    // observed: 0x801C0BD0 takes the translation in f1..f3 (+0xAC..+0xB4).
    call_f32x3_u32(
        PSMTX_TRANS,
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
        body.matrix_addr(),
    );
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        (x.as_mut_ptr() as *mut u16) as u32,
        (y.as_mut_ptr() as *mut u16) as u32,
        (z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, yogan_pillar.model_addr(), body.matrix_addr());
    abi_call2!(SCN_LEAF_CALC, yogan_pillar.model_addr(), 0);
}

/// Loads `g3d_model.brres`/`cobfirepillar` and builds the animated part.
///
/// # Original
/// - Ghidra: `FUN_80786CF0` at `0x80786CF0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786cf0_FUN_80786cf0.c`
///
/// # Arguments
/// - `actor`: object; resource accessor `+0x18C`, holder `+0x1A8`, part
///   `+0x1AC`, animation wrapper `+0x224` and `+0x228`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mounts the stage archive (`0x800DF180`, strings `0x80818E78` and
/// `0x80818E68`), constructs the part and its animation, binds the pane at
/// `0x80169F80` and releases the accessor. The class name is inferred from the
/// exported strings.
///
/// # Safety
/// `actor` must be live and the archive system initialised.
///
/// # Confidence
/// medium - all calls and offsets are literal; the two strings are cited by
/// address and the class name is inferred.
pub unsafe fn da_wm_yogan_pillar_create_model(actor: usize) {
    let yogan_pillar = DaWmYoganPillar::at(actor);
    // unknown: 0x800690C0 builds a resource accessor; G_GAME_HEAP is the arena
    // handle and 0x20 the alignment.
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        yogan_pillar.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20,
    );
    let holder = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBFIREPILLAR),
        crate::platform::rel(STR_G3D_MODEL_BRRES),
    );
    yogan_pillar.set_unk_1a8(holder);
    let mut model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x1A8, crate::platform::rel(STR_COBFIREPILLAR)));
    abi_call6!(
        MDL_CREATE,
        yogan_pillar.model_addr(),
        (model.as_mut_ptr() as *mut u32) as u32,
        yogan_pillar.heap_allocator_addr(),
        0x27,
        1,
        0
    );
    let mut pane = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_ANM_TEX_SRT, actor + 0x1A8, crate::platform::rel(STR_COBFIREPILLAR)));
    yogan_pillar.set_unk_224(*pane);
    abi_call6!(
        ANM_TEX_SRT_CREATE,
        actor + 0x228,
        (model.as_mut_ptr() as *mut u32) as u32,
        (pane.as_mut_ptr() as *mut u32) as u32,
        yogan_pillar.heap_allocator_addr(),
        0,
        1
    );
    abi_call5!(
        ANM_TEX_SRT_SET_ANM,
        actor + 0x228,
        yogan_pillar.model_addr(),
        (pane.as_mut_ptr() as *mut u32) as u32,
        0,
        0
    );
    call_f32_u32x2(
        MDL_SET_ANM,
        platform::read_f32(crate::platform::rel(0x807C_F9E0)),
        yogan_pillar.model_addr(),
        (actor + 0x228) as u32,
    );
    abi_call1!(0x800F_2A20, yogan_pillar.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, yogan_pillar.heap_allocator_addr());
}

/// Starts the firepillar's animation on the two runtime objects.
///
/// # Original
/// - Ghidra: `FUN_80786E10` at `0x80786E10` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786e10_FUN_80786e10.c`
///
/// # Arguments
/// - `actor`: object; records at `+0x2B4`/`+0x2B8`, variant byte at `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stops the `+0x2B4` record, re-arms the `+0x2B8` curve with
/// `0x801038F0`, then sets its two rates from the per-player tables
/// `0x807CF96C` (stride `8`) and `0x807CF990` (stride `4`), and marks
/// `+0x510` started.
///
/// # Safety
/// `actor` must be live with both records allocated.
///
/// # Confidence
/// high - the table strides, stores and three calls are literal.
pub unsafe fn da_wm_yogan_pillar_initialize_state_wait(actor: usize) {
    let yogan_pillar = DaWmYoganPillar::at(actor);
    let fbase = FBase::at(actor);
    // observed: 0x80102E00's f1 result is still in f1 for 0x801038F0, which
    // compares it with its 'no frame' value.
    let frame = crate::platform::guest_fn!(0x8010_2E00usize, fn(u32) -> f32)(yogan_pillar.unk_2b4());
    crate::platform::guest_fn!(0x8010_38F0usize, fn(u32, u32, u32, f32))(
        yogan_pillar.unk_2b8(),
        0,
        0xFFFF_FFFF,
        frame,
    );
    let index = (fbase.params() & 0xFF) as usize;
    call_f32_u32(
        0x8010_3A10,
        platform::read_f32(crate::platform::rel(TBL_807CF96C) + index * 8),
        yogan_pillar.unk_2b8(),
    );
    call_f32_u32(
        0x8010_3A20,
        platform::read_f32(crate::platform::rel(TBL_807CF990) + index * 4),
        yogan_pillar.unk_2b8(),
    );
    yogan_pillar.set_unk_510((1) as i32);
}

/// Advances the point-result date-file model's spin and state transition.
///
/// The spin follows the per-index target angle `-35/-5/130` with the speed
/// `220/260/280` and stops on the target. The transform vector is
/// `{ +0xDC, +0xE0 + obj[+0x0C], +0xE4 }` handed to `0x8016A150`. The two
/// transition arms use the 90/270 degree windows on `obj[+0x38]-obj[+0x34]`
/// and the next-state arms compare the `+0x510` frame counter with the per-index
/// frame tables `{2,1,2}` and `{2,3,2}`.
///
/// # Original
/// - Ghidra: `FUN_80786ea0` at `0x80786EA0` (1,008 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786ea0_FUN_80786ea0.c`
///
/// # Arguments
/// * `this` - the date-file screen object; tables at `0x807CF960`, transform
///   object `+0x2B8`, angle `+0x258`, scratch `+0x50C..+0x515`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the spin angle, the model position and the transition block; calls the
/// two angle setters on `+0x2B8`.
///
/// # Safety
/// `this` and `[this+0x2B8]` must be live.
///
/// # Confidence
/// medium - the two spin arms, the two transition arms and all seven per-index
/// tables are literal; `0x801037C0`, `0x80103A10`, `0x80103A20` stay
/// address-only. The export's `unaff_GQR0`/`ldexpf` is the `f31` `qr0` spill,
/// not paired-single math. The pool labels of the spec are swapped:
/// `0x807CF9E4 = 90.0` and `0x807CF9E8 = 270.0`.
pub unsafe fn da_wm_yogan_pillar_execute_state_wait(this: usize) {
    let yogan_pillar = DaWmYoganPillar::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let index = (fbase.params() & 0xFF) as usize;
    let object = yogan_pillar.unk_2b8() as usize;
    let object_obj = WmYoganPillarUnk2b8::at(object);

    // observed: spin - run to the per-index target angle, or step by the speed.
    if yogan_pillar.unk_515() != 0 {
        let target = platform::read_f32(crate::platform::rel(TBL_807CF984) + index * 4);
        let angle = yogan_pillar.unk_258();
        if target <= angle {
            yogan_pillar.set_unk_258(target);
        } else {
            let angular_speed = call_u32_f64(0x8010_2E00, yogan_pillar.unk_2b4());
            let step =
                platform::read_f32(crate::platform::rel(TBL_807CF9CC) + index * 4) as f64 / angular_speed;
            yogan_pillar.set_unk_258(angle + step as f32);
        }
    }

    abi_call1!(0x8010_37C0, object);
    let position = crate::platform::GuestLocal::new( [
        body.scale().x(),
        body.scale().y() + object_obj.unk_c(),
        body.scale().z(),
    ]);
    abi_call2!(SCN_LEAF_SET_SCALE, yogan_pillar.model_addr(), position.as_ptr());
    if object_obj.unk_14() != 0 {
        let frame = yogan_pillar.unk_510() + 1;
        yogan_pillar.set_unk_510(frame);
    }

    let base_angle = platform::read_f32(crate::platform::rel(TBL_807CF96C) + index * 8);
    if yogan_pillar.unk_514() != 0 {
        if yogan_pillar.unk_50c() == 0 {
            // observed: 270-degree window, angle A (0.8 / 1.0 / 2.25).
            let threshold = platform::read_f32(crate::platform::rel(0x807C_F9E8));
            let top = object_obj.unk_38();
            let low = object_obj.unk_34();
            if top - low < threshold && threshold <= top {
                call_f32_u32(0x8010_3A10, base_angle, object as u32);
                yogan_pillar.set_unk_514(0);
                call_f32_u32(
                    0x8010_3A20,
                    platform::read_f32(crate::platform::rel(TBL_807CF990) + index * 4),
                    object as u32,
                );
            }
        } else {
            // observed: 90-degree window, angle B (2.0 / 2.5 / 3.25).
            let threshold = platform::read_f32(crate::platform::rel(0x807C_F9E4));
            let top = object_obj.unk_38();
            let low = object_obj.unk_34();
            if top - low < threshold && threshold <= top {
                call_f32_u32(0x8010_3A10, base_angle, object as u32);
                yogan_pillar.set_unk_514(0);
                call_f32_u32(
                    0x8010_3A20,
                    platform::read_f32(crate::platform::rel(TBL_807CF99C) + index * 4),
                    object as u32,
                );
            }
        }
    }

    if yogan_pillar.unk_514() == 0 {
        let step = (platform::read_f32(crate::platform::rel(TBL_807CF99C) + index * 4)
            - platform::read_f32(crate::platform::rel(TBL_807CF990) + index * 4))
            * platform::read_f32(crate::platform::rel(0x807C_F9EC)); // observed: 0.5
        if yogan_pillar.unk_50c() != 0 {
            // observed: frame table {2, 1, 2} at +0x54, 90-degree window.
            if yogan_pillar.unk_510()
                == platform::read_u32(crate::platform::rel(TBL_807CF9B4) + index * 4) as i32
            {
                let threshold = platform::read_f32(crate::platform::rel(0x807C_F9E4));
                let top = object_obj.unk_38();
                let low = object_obj.unk_34();
                if top - low < threshold && threshold <= top {
                    call_f32_u32(0x8010_3A10, step + base_angle, object as u32);
                    yogan_pillar.set_unk_510(0);
                    yogan_pillar.set_unk_50c(0);
                    yogan_pillar.set_unk_514(1);
                    call_f32_u32(
                        0x8010_3A20,
                        step + platform::read_f32(crate::platform::rel(TBL_807CF990) + index * 4),
                        object as u32,
                    );
                }
            }
        } else {
            // observed: frame table {2, 3, 2} at +0x60, 270-degree window.
            if yogan_pillar.unk_510()
                == platform::read_u32(crate::platform::rel(TBL_807CF9C0) + index * 4) as i32
            {
                let threshold = platform::read_f32(crate::platform::rel(0x807C_F9E8));
                let top = object_obj.unk_38();
                let low = object_obj.unk_34();
                if top - low < threshold && threshold <= top {
                    call_f32_u32(0x8010_3A10, step + base_angle, object as u32);
                    yogan_pillar.set_unk_510(0);
                    yogan_pillar.set_unk_50c(1);
                    yogan_pillar.set_unk_514(1);
                    call_f32_u32(
                        0x8010_3A20,
                        step + platform::read_f32(crate::platform::rel(TBL_807CF990) + index * 4),
                        object as u32,
                    );
                }
            }
        }
    }
}


/// Registers the two `daWmYoganPillar_c` states and its tuning block.
///
/// The states are `StateID_Initi...` and `StateID_Wait...`; both share the
/// state vtable `0x80819190`, the destructor `0x80787870`, and the parameter
/// blocks at `0x808190F8` and `0x8081911C`. Before the first state the
/// function installs a class-name node at `0x80832C70` and copies
/// `0x8042CF6C` to `0x80818E44`, `0x807CF9F8` to `0x80818E50`,
/// `0x807CF9FC` to `0x80818E54`, `0x807CFA00` to `0x80818E58`, and
/// `0x8042CF84` to `0x80832C7C`.
///
/// # Original
/// `FUN_80787630`, `0x80787630`, 540 bytes,
/// `work/ghidra/rel-d_basesNP/export/80787630_FUN_80787630.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies five configuration words, builds a class-name node, builds two
/// state descriptors, and links their nodes; the save/restore thunk is
/// omitted.
///
/// # Safety
/// The REL data and BSS descriptors must be readable/writable; run once.
///
/// # Confidence
/// high - every name, descriptor, parameter and copied word is explicit.
pub unsafe fn register_firepillar_states_80787630() {
    platform::write_u32(crate::platform::rel(0x8081_8E44), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_8E50), platform::read_u32(crate::platform::rel(0x807C_F9F8)));
    platform::write_u32(crate::platform::rel(0x8081_8E54), platform::read_u32(crate::platform::rel(0x807C_F9FC)));
    platform::write_u32(crate::platform::rel(0x8081_8E58), platform::read_u32(crate::platform::rel(0x807C_FA00)));
    push_registry_node_80600160(0, crate::platform::rel(0x8078_7850), crate::platform::rel(0x8083_2C70));
    platform::write_u32(crate::platform::rel(0x8083_2C7C), platform::read_u32(0x8042_CF84));
    register_state_desc(
        crate::platform::rel(0x8083_2C90),
        crate::platform::rel(STR_DAWMYOGANPILLAR_C_STATEID_INITIALIZEWAIT),
        crate::platform::rel(0x8081_9190),
        crate::platform::rel(0x8081_90F8),
        crate::platform::rel(0x8078_7870),
        crate::platform::rel(0x8083_2C80),
    );
    register_state_desc(
        crate::platform::rel(0x8083_2CD0),
        crate::platform::rel(STR_DAWMYOGANPILLAR_C_STATEID_WAIT),
        crate::platform::rel(0x8081_9190),
        crate::platform::rel(0x8081_911C),
        crate::platform::rel(0x8078_7870),
        crate::platform::rel(0x8083_2CC0),
    );
}

/// Destroys one registered `daWmYoganPillar_c` state object.
///
/// # Original
/// `FUN_80787870`, `0x80787870`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80787870_FUN_80787870.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_firepillar_state_80787870(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(S_STATE_ID_DT, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Spawns the `Wm_cs_magmasign` effect for the firepillar.
///
/// # Original
/// - Ghidra: `FUN_80787330` at `0x80787330` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80787330_FUN_80787330.c`
///
/// # Arguments
/// - `actor`: object; effect host at `+0x2BC`, part at `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the placement record with `0x800FC4F0` (string `firepillar`) and
/// calls slot `+0xA0` of the `+0x2BC` host with `Wm_cs_magmasign`.
///
/// # Safety
/// `actor + 0x2BC` must be a live effect host.
///
/// # Confidence
/// high - the two strings, the slot and the call arguments are literal.
pub unsafe fn spawn_magma_sign_effect_80787330(actor: usize) {
    let yogan_pillar = DaWmYoganPillar::at(actor);
    let mut placement = crate::platform::GuestLocal::new( [0u32; 5]);
    abi_call3!(
        D_WM_LIB_GET_MODEL_NODE_POS,
        placement.as_mut_ptr() as u32,
        yogan_pillar.model_addr(),
        crate::platform::rel(STR_FIREPILLAR)
    );
    let vtable = ptr_at(actor + 0x2BC);
    let spawn = ptr_at(vtable + 0xA0);
    abi_call6!(
        spawn,
        actor + 0x2BC,
        crate::platform::rel(STR_WM_CS_MAGMASIGN),
        0,
        placement.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Spawns the `Wm_cs_firespillar` effect for the firepillar.
///
/// # Original
/// - Ghidra: `FUN_807873A0` at `0x807873A0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807873a0_FUN_807873a0.c`
///
/// # Arguments
/// - `actor`: object; effect host at `+0x3E4`, part at `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the placement record with `0x800FC4F0` (string `ef_firepillar`) and
/// calls slot `+0xA0` of the `+0x3E4` host with `Wm_cs_firespillar`.
///
/// # Safety
/// `actor + 0x3E4` must be a live effect host.
///
/// # Confidence
/// high - the two strings, the slot and the call arguments are literal.
pub unsafe fn spawn_firespillar_effect_807873a0(actor: usize) {
    let yogan_pillar = DaWmYoganPillar::at(actor);
    let mut placement = crate::platform::GuestLocal::new( [0u32; 5]);
    abi_call3!(
        D_WM_LIB_GET_MODEL_NODE_POS,
        placement.as_mut_ptr() as u32,
        yogan_pillar.model_addr(),
        crate::platform::rel(STR_EF_FIREPILLAR)
    );
    let vtable = ptr_at(actor + 0x3E4);
    let spawn = ptr_at(vtable + 0xA0);
    abi_call6!(
        spawn,
        actor + 0x3E4,
        crate::platform::rel(STR_WM_CS_FIRESPILLAR),
        0,
        placement.as_mut_ptr() as u32,
        0,
        0
    );
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_807875d0` at `0x807875D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807875d0_FUN_807875d0.c`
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
/// - Ghidra: `FUN_807875d0` at `0x807875D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807875d0_FUN_807875d0.c`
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
pub unsafe fn call_interface_slot_18_807875d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80787600` at `0x80787600` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80787600_FUN_80787600.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80787600` at `0x80787600` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80787600_FUN_80787600.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_80787600(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
