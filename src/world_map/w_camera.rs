//! `dWCamera_c`: the world-map camera actor, 41 functions.
//!
//! Start at [`d_wcamera_ctor`] (its first function). The fields are typed by the
//! [`DWCamera`] view of guest memory (`layouts/worldmap/dWCamera_c.json`);
//! engine calls are named in [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmFloatCell;
use crate::game::layouts::Obj80429F50;
use crate::game::layouts::RecApplyStickToAimPairCrateRel0x80834470;
use crate::game::layouts::RecGrowAimWindowFromPointPoint;
use crate::game::layouts::RecRunAimStateMachineFrameCrateRel0x80834470;
use crate::game::layouts::RecStepAimFrameAndFinishRidePtrAtCrateRel0x8083;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::{DCourseSelectManager, DWCamera, DWmDemoActor, DaWmPlayer, FBase, Rec807be750Row, Rec807bea40State, Rec807bef60Frame, Rec807bf760Offset, Rec807bffa0Area, Rec807c0600Pad, Rec807c0a80Record, Rec807c1130Display, RetFManagerSearchBaseById, SceneA18C, WCameraUnk71c, WmPlayerUnk29c};
use super::engine::*;

/// Data table at `0x8082_152C`, indexed by `check_special_course_point_name_807c09b0`.
const TBL_8082152C: usize = 0x8082_152C;


/// Constructs the object registered at `0x8042A284` (the player class).
///
/// Runs the shared base constructor, installs vtable `0x808218C8` and the
/// three `0x80350078`-tagged sub-blocks at `+0x184`, `+0x294` and `+0x404`
/// (each a ten-word `0.0`/`10.0`/`1.0` record behind a `0x802D0CC0` /
/// `0x802BFF30` initialiser), builds the 12x4 array at `+0x6C8`, installs the
/// `+0x4F8` collision table, clears the two flags at `+0x6C0`/`+0x6C4`, and
/// publishes the huge `-100000.0`/`100000.0` bound pair.
///
/// # Original
/// - Ghidra: `FUN_807be4c0` at `0x807BE4C0` (428 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be4c0_FUN_807be4c0.c`
///
/// # Arguments
/// * `this` - storage for the new object; the caller owns the allocation.
///
/// # Returns
/// `this`, as the C does.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x802D0CC0` twice, `0x802BF3D0`, `0x802BFF30`,
/// `0x802DC9A0` and writes `0x8042A284`, the global player pointer that
/// [`check_any_cannon_in_view_80768680`] and [`check_cannon_can_fire_80768590`] later read as
/// `0x8042A284 + 0x4F8`.
///
/// # Safety
/// `this` must be a live, aligned object of at least `0x744` bytes.
///
/// # Confidence
/// high - all four shared blocks, every field offset and all six float
/// constants were re-read from the raw words; `0x80834440..0x80834448` are
/// three words of this REL's own bss (copied, not invented).
pub unsafe fn d_wcamera_ctor(this: usize) -> usize {
    let camera = DWCamera::at(this);
    // observed: 0x800F5FD0 is the shared actor base constructor and loses its
    // `this` in the export, exactly as in da_wm_anchor_ctor.
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);

    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
    let ten = platform::read_f32(crate::platform::rel(0x807D_0ACC)); // 10.0
    let one = platform::read_f32(crate::platform::rel(0x807D_0AC8)); // 1.0

    platform::write_u32(this + DWCamera::OFFSET_VPTR, crate::platform::rel(0x8082_18C8));
    camera.set_unk_184(0x8035_0078);
    camera.set_unk_1e8(zero);
    camera.set_unk_1ec(ten);
    camera.set_unk_1f0(zero);
    camera.set_unk_1f4(zero);
    camera.set_unk_1f8(zero);
    camera.set_unk_1fc(zero);
    camera.set_unk_200(zero);
    camera.set_unk_204(one);
    camera.set_unk_208(zero);
    abi_call1!(SCREEN_CT, this + 0x20C);

    camera.set_unk_294(0x8035_0078);
    camera.set_unk_2f8(zero);
    camera.set_unk_2fc(ten);
    camera.set_unk_300(zero);
    camera.set_unk_304(zero);
    camera.set_unk_308(zero);
    camera.set_unk_30c(zero);
    camera.set_unk_310(zero);
    camera.set_unk_314(one);
    camera.set_unk_318(zero);
    abi_call1!(SCREEN_CT, this + 0x31C);

    abi_call1!(ORTHO_DATA_CT, this + 0x3A4);

    camera.set_unk_404(0x8035_0078);
    camera.set_unk_468(zero);
    camera.set_unk_46c(ten);
    camera.set_unk_470(zero);
    camera.set_unk_474(zero);
    camera.set_unk_478(zero);
    camera.set_unk_47c(zero);
    camera.set_unk_480(zero);
    camera.set_unk_484(one);
    camera.set_unk_488(zero);
    abi_call1!(VIEWPORT_CT, this + 0x48C);

    camera.set_unk_4b0(zero);
    camera.set_unk_4b4(zero);
    camera.set_unk_4b8(one);
    // observed: the three words copied into the +0x4C8 vector are the REL's own
    // bss words at 0x80834440..0x80834448 (zero until something writes them).
    camera.set_unk_4c8(platform::read_f32(crate::platform::rel(0x8083_4440)));
    camera.set_unk_4cc(platform::read_f32(crate::platform::rel(0x8083_4444)));
    camera.set_unk_4d0(platform::read_f32(crate::platform::rel(0x8083_4448)));
    camera.set_unk_4f8(crate::platform::rel(0x8082_1938));
    camera.set_unk_5ec(platform::read_f32(crate::platform::rel(0x807D_0AD0))); // 2400.0

    camera.set_unk_6c0(0);
    camera.set_unk_6c4(0);
    // 0x802DC9A0 constructs four 12-byte elements.
    // the callbacks are 0x80601E60 and 0x80601CD0, as in d_stock_item_c.
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x6C8,
        crate::platform::rel(0x8060_1E60u32),
        crate::platform::rel(0x8060_1CD0u32),
        0xC,
        4
    );
    camera.set_unk_740(-1);
    camera.set_unk_3ec(platform::read_f32(crate::platform::rel(0x807D_0AD4))); // -100000.0
    camera.set_unk_3f0(platform::read_f32(crate::platform::rel(0x807D_0AD8))); // 100000.0

    platform::write_u32(0x8042_A284, this as u32);
    this
}

/// Releases the `+0x6C8` array, the `+0x158`/`+0x13C` handles and the object
/// itself, optionally freeing the allocation.
///
/// # Original
/// - Ghidra: `FUN_807be6b0` at `0x807BE6B0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be6b0_FUN_807be6b0.c`
///
/// # Arguments
/// * `this` - object to tear down; `0` is accepted and returned unchanged.
/// * `flag` - when greater than `0`, the storage is released through
///   `0x80162920`. `ble` at `0x807BE728` skips the call for `flag <= 0`.
///
/// # Returns
/// `this`, so the caller can chain `delete`-style helpers.
///
/// # Side effects
/// Clears the global word `0x8042A284`, runs the array destructor
/// `0x802DCA98(this + 0x6C8, 0x80601CD0, 12, 4)` (twelve elements of four
/// bytes), invalidates both handles with `-1`
/// (`0x8016A340(this + 0x158, -1)`, `0x8016A780(this + 0x13C, -1)`), and calls
/// `0x800F2770(this, 0)`.
///
/// # Safety
/// `this` must be a live object of this class when non-zero; the `+0x6C8`
/// array must hold twelve constructed four-byte elements.
///
/// # Confidence
/// high - the only merge is the second `cmpwi r30,0`, which re-tests the same
/// register already proven non-zero at `0x807BE6B8`, so it is folded; the
/// destructor arguments `12`/`4` are the literal `li r5,12` / `li r6,4`.
pub unsafe fn d_w_camera_dtor(this: usize, flag: i32) -> usize {
    let demo = DWmDemoActor::at(this);
    if this == 0 {
        return this;
    }
    platform::write_u32(0x8042_A284, 0);
    abi_call4!(0x802D_CA98, this + 0x6C8, crate::platform::rel(0x8060_1CD0u32), 12, 4);
    // observed: the second `cmpwi r30,0` at 0x807BE6F8 re-tests `this`, which the
    // entry guard already proved non-zero, so its body is unconditional here.
    abi_call2!(SMDL_DT, demo.model_smdl_addr(), 0xFFFF_FFFFu32);
    abi_call2!(M_HEAP_ALLOCATOR_DT, demo.heap_view_addr(), 0xFFFF_FFFFu32);
    abi_call2!(D_WM_ACTOR_DT, this, 0);
    if flag > 0 {
        abi_call1!(F_BASE_DL, this);
    }
    this
}

/// Creates the world-map ribbon screen: state, layout, transforms and two ortho
/// cameras.
///
/// Decodes the parameter word `+0x04` into `+0x4A8`/`+0x4AC`, runs the state
/// body `0x807BEAF0` and the layout builder, registers the screen in the global
/// slot table, seeds the two transform pairs from the `main.dol` `u16` table at
/// `0x803504E0`, initialises the ribbon record, builds orthographic cameras `5`
/// and `6` from the per-course table at `0x80821540`, and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807be750` at `0x807BE750` (580 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807be750_FUN_807be750.c`
///
/// # Arguments
/// * `screen` - the screen object; parameters `+0x04`, state `+0x604`,
///   animations `+0x20C`/`+0x31C`, colour block `+0x468..+0x488`,
///   registry id `+0x4A8`, rects `+0x6F8`/`+0x71C`/`+0x720`/`+0x730`,
///   effect handle `+0x740`.
///
/// # Returns
/// `1` - create success.
///
/// # Safety
/// `*(u32*)0x8042AF08` must be a world index in `0..=3`,
/// `*(u8*)0x8042A24D` a course id in `0..=3`, and the two slot tables
/// (`0x80821540`, `0x808215F0`) must be readable.
///
/// # Confidence
/// medium - all 145 words decode and both `main.dol` tables plus all six floats
/// are read; medium because `0x807BEAF0`, `0x807C1220`/`0x807C1380` and
/// `0x80258BD0` stay address-only.
pub unsafe fn create_world_map_camera_807be750(screen: usize) -> u32 {
    let camera = DWCamera::at(screen);
    let fbase = FBase::at(screen);
    let params = fbase.params();
    camera.set_unk_4a8(params & 0xF);
    camera.set_unk_4ac((params >> 4) & 0xF);

    // observed: `0x807BEAF0` is the ten-way state dispatch; it takes `screen`
    // in `r3` even though Ghidra types the call as `void f(void)`.
    abi_call1!(crate::platform::rel(0x807B_EAF0), screen);
    crate::platform::in_frame(crate::platform::rel(0x807B_EF60u32), || rebuild_world_map_camera_807bef60(screen));
    abi_call3!(
        0x8010_2660,
        platform::read_u32(0x8042_A234),
        camera.unk_4a8(),
        screen
    );

    // 3. transforms. The same `u16` pair feeds both pairs.
    camera.set_unk_20c(1);
    let world = platform::read_u32(0x8042_AF08) as usize;
    let row = 0x8035_04E0 + world * 12;
    let x = platform::read_u16(row) as f32;
    let z = Rec807be750Row::at(row).unk_2() as f32;

    camera.set_unk_240(camera.unk_240() | 1);
    camera.set_unk_214(x);
    camera.set_unk_218(z);
    // observed: `0x807D0AC8` is 1.0f; `0x807D0ADC` is 20000.0f.
    camera.set_unk_224(platform::read_f32(crate::platform::rel(0x807D_0AC8)));
    camera.set_unk_228(platform::read_f32(crate::platform::rel(0x807D_0ADC)));

    camera.set_unk_31c(1);
    camera.set_unk_350(camera.unk_350() | 1);
    camera.set_unk_324(x);
    camera.set_unk_328(z);
    camera.set_unk_334(platform::read_f32(crate::platform::rel(0x807D_0AC8)));
    camera.set_unk_338(platform::read_f32(crate::platform::rel(0x807D_0ADC)));

    // 4. ribbon/trail seed. `0x80377DC8..D0` is `main.dol` BSS (zero at file
    // level) and is read as the origin triple.
    camera.set_unk_71c(0);
    camera.set_unk_730(platform::read_f32(0x8037_7DC8));
    camera.set_unk_734(platform::read_f32(0x8037_7DCC));
    camera.set_unk_738(platform::read_f32(0x8037_7DD0));
    camera.set_unk_720((0) as i32);
    camera.set_unk_724(0.0);
    camera.set_unk_728(0.0);
    camera.set_unk_72c((2) as i32);
    camera.set_unk_6f8(0.0);
    camera.set_unk_6fc(0.0);

    // 5. two orthographic cameras, ids 5 and 6, from the per-course rows.
    let course = platform::read_u8(0x8042_A24D) as usize;
    let camera_a = crate::platform::rel(0x8082_1540) + course * 0x40;
    let camera_b = crate::platform::rel(0x8082_15F0) + course * 0x40;
    for i in 0..2usize {
        let mut holder = crate::platform::GuestLocal::new( [abi_call1!(M3D_GET_CAMERA, (i + 5) as u32)]);
        // observed: `0x807D0AC0` is 0.5f, so the half-extent is half the table
        // value; element 0 is 300.0 and element 1 is 170.0.
        let half = platform::read_f32(crate::platform::rel(0x807D_0AC0)) * WmFloatCell::at(camera_a + 0xA8 + i * 0x20).value();
        let ratio = WmFloatCell::at(camera_a + 0xAC + i * 0x20).value();
        call_f32x6_u32(
            CAMERA_SET_ORTHO,
            half,
            -half,
            -(half * ratio),
            half * ratio,
            platform::read_f32(crate::platform::rel(0x807D_0AC8)),
            platform::read_f32(crate::platform::rel(0x807D_0AE0)),
            holder.as_ptr() as u32,
        );
        abi_call2!(0x8025_3950, holder.as_ptr() as u32, camera_b + i * 0x20);

        // observed: words +0x1C/+0x20/+0x24 of this 44-byte record are never
        // written by this body; mode 2 reads only +0x10..+0x18 and +0x28.
        let mut record = crate::platform::GuestLocal::new( [0u32; 11]);
        record[4] = WmWordCell::at(camera_a + 0xBC + i * 0x20).value();
        record[5] = WmWordCell::at(camera_a + 0xC0 + i * 0x20).value();
        record[6] = WmWordCell::at(camera_a + 0xC4 + i * 0x20).value();
        record[0] = 2;
        record[10] = platform::read_u32(crate::platform::rel(0x807D_0A6C));
        abi_call2!(
            0x8025_39C0,
            holder.as_ptr() as u32,
            record.as_ptr() as u32
        );
    }

    camera.set_unk_740(-1);
    1
}

/// Formats the `+0x4A8` record plus the constant record `1` into `+0x4F8`.
///
/// # Original
/// - Ghidra: `FUN_807bea40` at `0x807BEA40` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bea40_FUN_807bea40.c`
///
/// # Arguments
/// * `this` - object owning the record word `+0x4A8` and the destination block
///   `+0x4F8`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Builds a two-word record from `0x80164B20([this+0x4A8])` and
/// `0x80164B20(1)`, optionally re-binds both words through `0x80253E20` when
/// `0x8024D5D0()`'s `+0x18` byte is non-zero, renders them into the local
/// 60-byte block with `0x802540B0`, and passes that block to
/// `0x800FE030(16.0, [0x8043A0F4], 1.0, 20000.0, this + 0x4F8, block)`.
///
/// # Safety
/// `this` must be live; `0x80164B20`, `0x80253E20`, `0x802540B0` and
/// `0x800FE030` must be the matching library routines.
///
/// # Confidence
/// high - the record is written at `r1+0xC` then `r1+0x8`, both `0x80253E20`
/// sites take `r4 = 0x801BDEE0()` and the matching half of the pair, and the
/// four `lfs` operands are `0x80821548 = 16.0`, `[0x8043A0F4]` (main.dol
/// global), `0x807D0AC8 = 1.0` and `0x807D0ADC = 20000.0`. The frame is
/// `0x50` bytes: pair at `r1+0x8`, 60-byte scratch at `r1+0x10`.
pub unsafe fn setup_camera_view_matrices_807bea40(this: usize) -> u32 {
    let camera = DWCamera::at(this);
    // observed: `r1+0x8` / `r1+0xC` are the two record words and `r1+0x10` is the
    // 60-byte render buffer that `0x802540B0` fills; all three are contiguous.
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 17]);
    let base = scratch.as_mut_ptr();

    scratch[1] = abi_call1!(M3D_GET_CAMERA, camera.unk_4a8());
    scratch[0] = abi_call1!(M3D_GET_CAMERA, 1);

    let state = call0_ret(0x8024_D5D0) as usize;
    if Rec807bea40State::at(state).unk_18() != 0 {
        abi_call2!(0x8025_3E20, base.add(1) as u32, call0_ret(0x801B_DEE0));
        abi_call2!(0x8025_3E20, base as u32, call0_ret(0x801B_DEE0));
    }
    abi_call2!(CAMERA_GET_CAMERA_MTX, base.add(1) as u32, base.add(2) as u32);

    call_f32x4_u32x2(
        0x800F_E030,
        platform::read_f32(crate::platform::rel(0x8082_1548)), // 16.0
        platform::read_f32(0x8042_A0F4), // main.dol global
        platform::read_f32(crate::platform::rel(0x807D_0AC8)), // 1.0
        platform::read_f32(crate::platform::rel(0x807D_0ADC)), // 20000.0
        (this + 0x4F8) as u32,
        base.add(2) as u32,
    );
    1
}

/// Dispatches the world-map ride's per-state body, then updates the trail.
///
/// The state word `+0x604` selects one of ten bodies (states `3` and `4` are
/// swapped relative to their source order - the jump table at `0x8082187C`
/// maps `3` to `0x807BFB20` and `4` to `0x807BF930`; state `9` runs the state-0
/// body and then feeds weight `1.0` to the trail). Every path falls through to
/// [`update_camera_shake_807c1220`], then the `+0x6C0` latch is armed once and the
/// [`check_camera_shake_is_zero_807c1380`] speed test chooses the `1.0` or `0.3` trail weight.
///
/// # Original
/// - Ghidra: `FUN_807beaf0` at `0x807B_EAF0` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807beaf0_FUN_807beaf0.c`
/// - Raw words: the `cmpli 9` bound and the table load `lwzx` from
///   `0x8082187C` confirm the ten entries; `lwz r0,0x6C0` / `stb 1` and the
///   `0x807C1380` result gate the two trail weights (`0x80821878` = `1.0`,
///   `0x80821558` = `0.3`).
///
/// # Arguments
/// * `this` - the world-map ride object; state `+0x604`, latch `+0x6C0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs one state body, [`update_camera_shake_807c1220`], and up to three
/// [`smooth_camera_points_with_sound_807bec10`] trail updates; writes the `+0x6C0` latch.
///
/// # Safety
/// `this` must be a live object of the `0x807BF...` family and the selected
/// state body must accept it.
///
/// # Confidence
/// high - the switch bound, the jump-table targets, the latch write and the
/// three trail weights are literal; `0x80821870`/`0x80821874` read `1.0`.
pub unsafe fn dispatch_camera_mode_807beaf0(this: usize) {
    let camera = DWCamera::at(this);
    match camera.unk_604() {
        0 => crate::platform::in_frame(crate::platform::rel(0x807B_F6B0u32), || update_camera_target_from_player_807bf6b0(this)),
        1 => {
            abi_call1!(crate::platform::rel(0x807B_F760), this);
        }
        2 => {
            abi_call1!(crate::platform::rel(0x807B_F860), this);
        }
        // observed: jump table 0x80821888 -> 0x807BEB54 -> 0x807BFB20.
        3 => crate::platform::in_frame(crate::platform::rel(0x807B_FB20u32), || integrate_position_triples_807bfb20(this)),
        // observed: jump table 0x8082188C -> 0x807BEB4C -> 0x807BF930.
        4 => crate::platform::in_frame(crate::platform::rel(0x807B_F930u32), || ease_camera_to_target_807bf930(this)),
        5 => crate::platform::in_frame(crate::platform::rel(0x807B_FBE0u32), || run_lazy_init_then_frame_807bfbe0(this)),
        6 => {
            crate::platform::in_frame(crate::platform::rel(0x807B_FC20u32), || ease_camera_to_actor_807bfc20(this));
        }
        7 => crate::platform::in_frame(crate::platform::rel(0x807B_FD00u32), || ease_camera_to_anchor_then_reset_807bfd00(this)),
        8 => crate::platform::in_frame(crate::platform::rel(0x807B_FE20u32), || ease_camera_back_to_player_807bfe20(this)),
        9 => {
            crate::platform::in_frame(crate::platform::rel(0x807B_F6B0u32), || update_camera_target_from_player_807bf6b0(this));
            // observed: 0x80821870 holds 1.0.
            crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || smooth_camera_points_with_sound_807bec10(this, crate::platform::rel(0x8082_1870u32) as *const f32));
        }
        _ => {}
    }

    crate::platform::in_frame(crate::platform::rel(0x807C_1220u32), || update_camera_shake_807c1220(this));

    if camera.unk_6c0() == 0 {
        // observed: 0x80821874 holds 1.0.
        crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || smooth_camera_points_with_sound_807bec10(this, crate::platform::rel(0x8082_1874u32) as *const f32));
        camera.set_unk_6c0(1);
    }
    if camera.unk_6c0() != 0 {
        if check_camera_shake_is_zero_807c1380(this) == 0 {
            // observed: 0x80821878 holds 1.0.
            crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || smooth_camera_points_with_sound_807bec10(this, crate::platform::rel(0x8082_1878u32) as *const f32));
        } else {
            // observed: 0x80821558 holds 0.3.
            crate::platform::in_frame(crate::platform::rel(0x807B_EC10u32), || smooth_camera_points_with_sound_807bec10(this, crate::platform::rel(0x8082_1558u32) as *const f32));
        }
    }
}

/// Updates the two-point trail/ribbon of a world-map object.
///
/// Lerps both trail endpoints toward a three-term position sum with the caller's
/// weight, snaps the endpoint back and releases the effect when it moved less
/// than `0.1` units, and allocates the preset-B trail effect (id `0x6D`)
/// otherwise.
///
/// # Original
/// - Ghidra: `FUN_807bec10` at `0x807BEC10` (848 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bec10_FUN_807bec10.c`
///
/// # Arguments
/// * `this` - trail owner; sources `+0x4B0..+0x4C4`, endpoints `+0x4D4..+0x4E8`,
///   previous endpoint `+0x4EC..+0x4F4`, state `+0x6A0`, offsets `+0x6A4`/`+0x730`,
///   effect handle `+0x740`.
/// * `weight` - pointer to the caller-supplied `f32` lag/snap weight.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the six endpoint floats, the three previous-endpoint copies, the effect
/// handle at `+0x740`, and allocates/releases through `0x80105440`/`0x801055D0`.
///
/// # Safety
/// `this` must be live through `+0x740`, `weight` must be readable, and
/// `0x8042A27C` must hold the world-map effect pool when the effect arms run.
///
/// # Confidence
/// medium - the arithmetic, the six stores and both branch conditions are
/// literal; `0x802BE470` is inferred to be the square-root wrapper (its export
/// is `(double)(float)thunk_FUN_802e8620()`, and the only value in `f1` is
/// `0x801C1650`'s squared distance), which makes the `0.1` test a distance test.
pub unsafe fn smooth_camera_points_with_sound_807bec10(this: usize, weight: *const f32) {
    let camera = DWCamera::at(this);
    let t = platform::read_f32(weight as usize);
    let u = platform::read_f32(crate::platform::rel(0x807D_0AC8)) - t; // 1.0 - t

    // observed: remember the previous endpoint B before the lerp.
    camera.set_unk_4ec(camera.unk_4e0());
    camera.set_unk_4f0(camera.unk_4e4());
    camera.set_unk_4f4(camera.unk_4e8());

    // observed: 0x8082154C..0x80821554 are three zero floats in the REL `.data`.
    let zero = [
        platform::read_f32(crate::platform::rel(0x8082_154C)),
        platform::read_f32(crate::platform::rel(0x8082_1550)),
        platform::read_f32(crate::platform::rel(0x8082_1554)),
    ];
    let target_a = [
        camera.unk_4b0()
            + zero[0]
            + camera.unk_6a4()
            + camera.unk_730(),
        camera.unk_4b4()
            + zero[1]
            + camera.unk_6a8()
            + camera.unk_734(),
        camera.unk_4b8()
            + zero[2]
            + camera.unk_6ac()
            + camera.unk_738(),
    ];
    let target_b = [
        camera.unk_4bc()
            + zero[0]
            + camera.unk_6a4()
            + camera.unk_730(),
        camera.unk_4c0()
            + zero[1]
            + camera.unk_6a8()
            + camera.unk_734(),
        camera.unk_4c4()
            + zero[2]
            + camera.unk_6ac()
            + camera.unk_738(),
    ];

    // observed: single-precision lerp, `(old * u) + (target * t)`.
    camera.set_unk_4d4(camera.unk_4d4() * u + target_a[0] * t);
    camera.set_unk_4d8(camera.unk_4d8() * u + target_a[1] * t);
    camera.set_unk_4dc(camera.unk_4dc() * u + target_a[2] * t);
    camera.set_unk_4e0(camera.unk_4e0() * u + target_b[0] * t);
    camera.set_unk_4e4(camera.unk_4e4() * u + target_b[1] * t);
    camera.set_unk_4e8(camera.unk_4e8() * u + target_b[2] * t);

    // observed: squared distance (f64) in f1, then the float-rounded square
    // root wrapper; `fcmpu f1,f0` at 0x807BEE58 compares the double result.
    let distance_squared =
        call_u32x2_f64(0x801C_1650, (this + 0x4EC) as u32, (this + 0x4E0) as u32);
    let distance = call_f64_f64(MATH_FLOAT_SQRT, distance_squared);

    // observed 0x807C1470: `cntlzw(x - 3)` + `rlwinm 27,5,31` is `x == 3`.
    let may_trail = camera.unk_6a0() == 3; // 0x807C1470
    if distance < platform::read_f32(crate::platform::rel(0x807D_0AF0)) as f64 {
        // 0.1: snap back to the previous endpoint and release the effect.
        camera.set_unk_4e0(camera.unk_4ec());
        camera.set_unk_4e4(camera.unk_4f0());
        camera.set_unk_4e8(camera.unk_4f4());
        if may_trail && camera.unk_740() >= 0 {
            abi_call2!(D_WM_SE_MANAGER_END_SOUND, platform::read_u32(0x8042_A27C), camera.unk_740() as u32);
            camera.set_unk_740(-1);
        }
    } else if may_trail && camera.unk_740() < 0 {
        // observed: preset-B world-map effect pool, id 0x6D, anchored at +0x4B0.
        let handle = abi_call6!(
            D_WM_SE_MANAGER_PLAY_SOUND_80105440,
            platform::read_u32(0x8042_A27C),
            0x6Du32,
            0u32,
            this + 0x4B0,
            1u32,
            1u32
        );
        camera.set_unk_740(handle as i32);
    }
}

/// Rebuilds the 0x807BE screen: rotates the source transform block, binds two
/// layout owners plus a third clip owner, republishes both transform blocks,
/// emits the two rectangles and the colour block, and drives both animation
/// owners.
///
/// The `+0x4C8..+0x4E8` block is copied to `+0x1E8..+0x208` rotated by three
/// floats (`+0x1E8..+0x1FC` receive `+0x4D4..+0x4E8`, `+0x200..+0x208` receive
/// `+0x4C8..+0x4D0`); `+0x628..+0x63C` is copied straight to `+0x2F8..+0x30C`.
/// In the "wide" arm (`0x800B54B0` returns 0) both animation owners receive
/// `0x802D1210(obj, 1, 0.0, 0.5*(E - n4), A, n4)` with `n4 = 4*(n>>2)` and
/// `n = (int)(A * D/C)`; in the "narrow" arm the raw counts are published.
///
/// # Original
/// - Ghidra: `FUN_807bef60` at `0x807BEF60` (1,096 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bef60_FUN_807bef60.c`
///
/// # Arguments
/// * `this` - the screen object: layout owner A `+0x184`, animation A `+0x20C`
///   and its clip list `+0x244`, owner B `+0x294` with clip `+0x354`,
///   animation B `+0x31C`, rects `+0x3A4`/`+0x48C`, third owner `+0x404`,
///   registry id `+0x4A8`, colour block `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both transform copies, both count pairs (`+0x214`/`+0x218`,
/// `+0x324`/`+0x328`), both dirty flags (`+0x240`, `+0x350`), the colour block
/// `+0x468..+0x488`, and calls `0x802BE880`, `0x802C6C70`, `0x802D1210`,
/// `0x802BF420`, `0x802BFFF0`, `0x802C0150`.
///
/// # Safety
/// `this` and `[0x8042A480]` must be live; the four owners at `+0x184`,
/// `+0x294`, `+0x3A4` and `+0x404` are dispatched through `ptr_at`.
///
/// # Confidence
/// medium - every offset, copy and constant is literal. The wave-143 prose
/// listed four layout owners and left their pane roles open; this body
/// transcribes the calls without assigning a role to `0x802D1210`'s argument
/// tail, which is why the row is `medium` rather than `high`.
pub unsafe fn rebuild_world_map_camera_807bef60(this: usize) {
    let camera = DWCamera::at(this);
    // observed: +0x4C8..+0x4E8 -> +0x1E8..+0x208, rotated by three floats.
    for index in 0..9usize {
        let source = this + 0x4C8 + ((index + 3) % 9) * 4;
        let word = platform::read_u32(source);
        WmWordCell::at(this + DWCamera::OFFSET_UNK_1E8 + index * 4).set_value(word);
    }
    for index in 0..6usize {
        let word = WmWordCell::at(this + DWCamera::OFFSET_UNK_628 + index * 4).value();
        WmWordCell::at(this + DWCamera::OFFSET_UNK_2F8 + index * 4).set_value(word);
    }
    for index in 0..3usize {
        let word = WmWordCell::at(this + DWCamera::OFFSET_UNK_4C8 + index * 4).value();
        WmWordCell::at(this + DWCamera::OFFSET_UNK_310 + index * 4).set_value(word);
    }

    let mut handle = crate::platform::GuestLocal::new( [abi_call1!(M3D_GET_CAMERA, camera.unk_4a8())]);
    let vtable = camera.unk_184() as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x184);
    abi_call2!(BASE_CAMERA_SET_G3_D_CAMERA, this + 0x184, handle.as_mut_ptr());

    let a = platform::read_u16(0x8035_04E0) as f32;
    let b = platform::read_u16(0x8035_04E2) as f32;
    let c = platform::read_u16(0x8035_04EC) as f32;
    let d = platform::read_u16(0x8035_04EE) as f32;

    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
    let settings = call0_ret(0x800B_54B0) as u8;
    if settings == 0 {
        // "wide" arm: shrink both animations to a multiple of four texels.
        let holder = platform::read_u32(0x8042_A480) as usize;
        let frame = platform::read_u32(holder) as usize;
        let e = Rec807bef60Frame::at(frame).unk_6() as f32;
        let n = (a * (d / c)) as i32;
        let n4 = (n / 4) as f32 * platform::read_f32(crate::platform::rel(0x807D_0AF4)); // 4.0
        let f = platform::read_f32(crate::platform::rel(0x807D_0AC0)) * (e - n4); // 0.5
        call_f32x4_u32x2(
            0x802D_1210,
            zero,
            f,
            a,
            n4,
            (this + 0x20C) as u32,
            1u32,
        );
        call_f32x4_u32x2(
            0x802D_1210,
            zero,
            f,
            a,
            n4,
            (this + 0x31C) as u32,
            1u32,
        );
    } else {
        // "narrow" arm: publish the raw rectangle counts.
        let flags = camera.unk_240();
        camera.set_unk_240(flags | 1);
        let flags = camera.unk_350();
        camera.set_unk_350(flags | 1);
        camera.set_unk_214(c);
        camera.set_unk_218(d);
        camera.set_unk_324(c);
        camera.set_unk_328(d);
    }

    // observed: animation owner A is ticked at 16.0 and its clip list run.
    let rate = platform::read_f32(crate::platform::rel(0x8082_1548)); // 16.0
    call_f32_u32(0x802C_6C70, rate, (this + 0x20C) as u32);
    let clip_vtable = camera.unk_244() as usize;
    abi_call2!(
        ptr_at(clip_vtable + 0x10),
        this + 0x20C,
        handle.as_mut_ptr()
    );

    handle[0] = abi_call1!(M3D_GET_CAMERA, 3u32);
    let vtable = camera.unk_294() as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x294);
    abi_call2!(BASE_CAMERA_SET_G3_D_CAMERA, this + 0x294, handle.as_mut_ptr());
    call_f32_u32(0x802C_6C70, rate, (this + 0x31C) as u32);
    let clip_vtable = camera.unk_354() as usize;
    abi_call2!(
        ptr_at(clip_vtable + 0x10),
        this + 0x31C,
        handle.as_mut_ptr()
    );

    let mut rect_handle = crate::platform::GuestLocal::new( [abi_call1!(M3D_GET_CAMERA, 1u32)]);
    let holder = platform::read_u32(0x8042_A480) as usize;
    let frame = platform::read_u32(holder) as usize;
    let e = Rec807bef60Frame::at(frame).unk_6() as f32;
    let f = Rec807bef60Frame::at(frame).unk_4() as f32;
    let scaled = if call0_ret(0x800B_54B0) as u8 == 0 {
        f
    } else {
        call_f32_i32(0x802D_CC4C, f * platform::read_f32(0x8042_8750)) as u32 as f32
    };
    call_f32x4_u32(ORTHO_DATA_SET_TBLR, e, zero, zero, scaled, (this + 0x3A4) as u32);
    call_f32x4_u32(0x802B_FFF0, zero, zero, f, e, (this + 0x48C) as u32);

    // observed: colour block: 0, 0, 6000, 0, 0, 0, 0, 1, 0.
    camera.set_unk_468(zero);
    camera.set_unk_46c(zero);
    camera.set_unk_470(platform::read_f32(crate::platform::rel(0x807D_0AF8))); // 6000.0
    camera.set_unk_474(zero);
    camera.set_unk_478(zero);
    camera.set_unk_47c(zero);
    camera.set_unk_480(zero);
    camera.set_unk_484(platform::read_f32(crate::platform::rel(0x807D_0AC8))); // 1.0
    camera.set_unk_488(zero);

    abi_call2!(0x802C_0150, this + 0x48C, rect_handle.as_ptr());
    let vtable = camera.unk_3a4() as usize;
    abi_call2!(
        ptr_at(vtable + 0x28),
        this + 0x3A4,
        rect_handle.as_ptr()
    );
    let vtable = camera.unk_404() as usize;
    abi_call1!(ptr_at(vtable + 0x14), this + 0x404);
    abi_call2!(BASE_CAMERA_SET_G3_D_CAMERA, this + 0x404, rect_handle.as_ptr());
}


/// Snapshots the actor's start position and arms the interpolation state.
///
/// # Original
/// - Ghidra: `FUN_807bf560` at `0x807bf560` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf560_FUN_807bf560.c`
///
/// # Arguments
/// * `actor` - object built by the `0x807BF...` family; position at
///   `+0x4BC..+0x4C4`, saved copy at `+0x610..+0x618`, extra word `+0x5EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies the float constant at `0x807D0A6C` into `+0x60C` and `+0x620`, the
/// position `+0x4BC..+0x4C4` into `+0x610..+0x618`, `+0x5EC` into `+0x61C`,
/// and sets the state word `+0x608` to `1`.
///
/// # Safety
/// `actor` must point to at least `0x624` writable bytes.
///
/// # Confidence
/// high - all seven stores and the constant address are literal; the constant
/// is copied as a raw word because the C does not convert it.
pub unsafe fn snapshot_start_position_807bf560(actor: usize) {
    let camera = DWCamera::at(actor);
    let constant = platform::read_u32(crate::platform::rel(0x807D_0A6C));
    camera.set_unk_60c(f32::from_bits(constant));
    camera.set_unk_620(f32::from_bits(constant));
    camera.set_unk_610(camera.unk_4bc());
    camera.set_unk_614(camera.unk_4c0());
    camera.set_unk_618(camera.unk_4c4());
    camera.set_unk_61c(camera.unk_5ec());
    camera.set_unk_608((1) as i32);
}

/// Rebuilds both position triples from the aim reach and angle.
///
/// The reach is `+0x6FC + 2400.0`; the angle is
/// `0x807D0B08 (0.7111111) * 0x80821544 (28.0)`. The cosine term is added to
/// the z pair (`+0x4B8`, `+0x630`) and the sine term to the y pair (`+0x4B4`,
/// `+0x62C`); the x pair copies `+0x4BC`/`+0x634` with `0.0` added.
///
/// # Original
/// - Ghidra: `FUN_807bf5a0` at `0x807B_F5A0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807bf5a0_FUN_807bf5a0.c`
/// - Raw words: the export's `ldexpf`/`GQR` lines are the `psq_st`/`psq_l`
///   register saves (GQR0 scalar `f32`), not arithmetic. `lfs 0x1540(r5)` is
///   `2400.0`, `lfs 0x4(r4)` is `28.0`; `fmuls f2,f31,f1` (first call,
///   `0x80237C40`) lands in `0x4B8`/`0x630` and `fmuls f4,f31,f1` (second
///   call, `0x80237BD0`) lands in `0x4B4`/`0x62C`.
///
/// # Arguments
/// * `this` - object whose aim reach is `+0x6FC`; source triples
///   `+0x4BC..+0x4C4` and `+0x634..+0x63C`; outputs `+0x4B0..+0x4B8` and
///   `+0x628..+0x630`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes six floats.
///
/// # Safety
/// `this` must expose all twelve floats and both trig helpers must be callable.
///
/// # Confidence
/// medium - every load, store and constant is literal; which of
/// `0x80237BD0`/`0x80237C40` is sine follows the `da_wm_island_calc_sway_offset` convention
/// (sine feeds the rotated axis), and the axis assignment here is read directly
/// from the store order.
pub unsafe fn rebuild_aim_position_triples_807bf5a0(this: usize) {
    let camera = DWCamera::at(this);
    let reach = camera.unk_6fc() + platform::read_f32(crate::platform::rel(0x8082_1540)); // 2400.0
    let angle = platform::read_f32(crate::platform::rel(0x807D_0B08)) * platform::read_f32(crate::platform::rel(0x8082_1544)); // 28.0
    // inferred: 0x80237C40 is the cosine helper (it feeds the z pair).
    let cosine = f32_of_f32(0x8023_7C40, angle);
    // inferred: 0x80237BD0 is the sine helper (it feeds the y pair).
    let sine = f32_of_f32(0x8023_7BD0, angle);
    let dy = reach * sine;
    let dz = reach * cosine;
    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0

    camera.set_unk_4b0(camera.unk_4bc() + zero);
    camera.set_unk_4b4(camera.unk_4c0() + dy);
    camera.set_unk_4b8(camera.unk_4c4() + dz);
    camera.set_unk_628(camera.unk_634() + zero);
    camera.set_unk_62c(camera.unk_638() + dy);
    camera.set_unk_630(camera.unk_63c() + dz);
}

/// Re-samples the ride pose on a fresh state and always runs the tail update.
///
/// States `0` and `1` of `+0x608` reach the body (state `0` first snapshots the
/// start pose through [`snapshot_start_position_807bf560`]); every other state skips the body and
/// runs only the tail call `0x807BF5A0`. The body resolves the shared context
/// object from `0x8042A1A0` and samples its `+0x29C` record twice through
/// [`copy_node_position_words_8079a310`] and [`copy_node_position_words_twin_8079a330`], publishing the first sample to
/// `+0x4BC..+0x4C4` and the second to `+0x634..+0x63C`.
///
/// # Original
/// - Ghidra: `FUN_807bf6b0` at `0x807B_F6B0` (164 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf6b0_FUN_807bf6b0.c`
///
/// # Arguments
/// * `this` - the ride actor; state `+0x608`, position `+0x4BC..+0x4C4`,
///   second sample `+0x634..+0x63C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`snapshot_start_position_807bf560`] on state `0`, writes the two three-word samples, and
/// always calls `0x807BF5A0(this)` (not yet translated; it is the family's
/// per-frame update).
///
/// # Safety
/// `this` must be a live actor with at least `0x640` writable bytes and
/// `0x8042A1A0` must hold a live context object whose `+0x29C` record is live.
///
/// # Confidence
/// high - the two-state gate, both sample calls (`&local, context` in `r3`/`r4`)
/// and the six word stores are literal; the shared tail is unconditional on the
/// `beq` at `0x807BF6E0`, exactly as `ease_camera_back_to_player_807bfe20` models it.
pub unsafe fn update_camera_target_from_player_807bf6b0(this: usize) {
    let camera = DWCamera::at(this);
    let context = platform::read_u32(0x8042_A1A0);
    let state = camera.unk_608();
    if state == 0 {
        snapshot_start_position_807bf560(this);
    } else if state != 1 {
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    }

    let mut pose = crate::platform::GuestLocal::new( [0u32; 3]);
    copy_node_position_words_8079a310(pose.as_mut_ptr() as usize, context as usize);
    camera.set_unk_4bc(f32::from_bits(pose[0]));
    camera.set_unk_4c0(f32::from_bits(pose[1]));
    camera.set_unk_4c4(f32::from_bits(pose[2]));

    let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
    copy_node_position_words_twin_8079a330(sample.as_mut_ptr() as usize, context as usize);
    camera.set_unk_634(f32::from_bits(sample[0]));
    camera.set_unk_638(f32::from_bits(sample[1]));
    camera.set_unk_63c(f32::from_bits(sample[2]));

    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Follows a tracked actor and publishes the smoothed ride position.
///
/// States `0`/`1` of `+0x608` run the body (state `0` first snapshots the pose
/// through [`snapshot_start_position_807bf560`]); every other state skips to the tail. The actor
/// behind `+0x5F0` is resolved with `0x80162D00`; its position `+0xAC..+0xB4`
/// (plus the offset triple at `+0x5F4` when that pointer is non-null) is
/// written into `+0x4BC..+0x4C4`. With byte `+0x624` clear the write goes
/// through `0x80160AE0(0.1, 5.0, 1.0, &+0x4BC, &local)`, otherwise the three
/// floats are copied directly. [`rebuild_aim_position_triples_807bf5a0`] always runs last.
///
/// # Original
/// - Ghidra: `FUN_807bf760` at `0x807B_F760` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf760_FUN_807bf760.c`
/// - Raw words: the state gate is `lwz 0x608` + `cmpi 0/1` + `beq` to the tail;
///   the constant base is `0x807D0A68`, so the three `lfs` are `+0x88`
///   (`0x807D0AF0`, `0.1`), `+0xA4` (`0x807D0B0C`, `5.0`) and `+0x60`
///   (`0x807D0AC8`, `1.0`); `addi r3,r30,0x4BC` / `addi r4,r1,8` fix the
///   destination/source pair; the else arm is three `stfs` to `+0x4BC`.
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, target `+0x5F0`, offset `+0x5F4`,
///   position `+0x4BC..+0x4C4`, direct-copy flag `+0x624`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the target actor and writes `+0x4BC..+0x4C4`, then runs
/// [`rebuild_aim_position_triples_807bf5a0`].
///
/// # Safety
/// `this` must be live and `0x80162D00` must return a valid actor whose
/// `+0xAC..+0xB4` is readable whenever the body runs.
///
/// # Confidence
/// high - the state gate, the three tuning constants, the offset add and the
/// direct-copy arm are literal; the `0x80160AE0` destination/source order
/// matches the already-translated [`ease_camera_to_anchor_then_reset_807bfd00`].
pub unsafe fn follow_tracked_actor_807bf760(this: usize) {
    let camera = DWCamera::at(this);
    let state = camera.unk_608();
    if state == 0 {
        snapshot_start_position_807bf560(this);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || rebuild_aim_position_triples_807bf5a0(this));
        return;
    }

    let target = abi_call1!(F_MANAGER_SEARCH_BASE_BY_ID, camera.unk_5f0() as u32) as usize;
    let target_obj = RetFManagerSearchBaseById::at(target);
    if target != 0 {
        let mut position = crate::platform::GuestLocal::new( [
            target_obj.unk_ac(),
            target_obj.unk_b0(),
            target_obj.unk_b4(),
        ]);
        let offset = (camera.unk_5f4() as u32) as usize;
        if offset != 0 {
            position[0] += platform::read_f32(offset);
            position[1] += Rec807bf760Offset::at(offset).unk_4();
            position[2] += Rec807bf760Offset::at(offset).unk_8();
        }

        if camera.unk_624() == 0 {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x807D_0AF0)), // 0.1
                platform::read_f32(crate::platform::rel(0x807D_0B0C)), // 5.0
                platform::read_f32(crate::platform::rel(0x807D_0AC8)), // 1.0
                (this + 0x4BC) as u32,
                position.as_mut_ptr() as u32,
            );
        } else {
            camera.set_unk_4bc(position[0]);
            camera.set_unk_4c0(position[1]);
            camera.set_unk_4c4(position[2]);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || rebuild_aim_position_triples_807bf5a0(this));
}

/// Measures the pending ride target and releases it on arrival.
///
/// States `0`/`1` of `+0x608` run the body (state `0` first snapshots through
/// [`snapshot_start_position_807bf560`]); every other state skips to the tail. While `+0x5F4` is
/// set, `0x80160AE0` is fed either the triple at `0x808215B4..0x808215BC`
/// (`0.1`, `10.0`, `1.0`) when `+0x71C` is null, or the three floats behind
/// `+0x71C`; it writes `+0x4BC..+0x4C4`. When the returned length, as `f32`,
/// is within `FLT_EPSILON` of zero, `+0x5F4` and `+0x71C` are cleared.
/// [`rebuild_aim_position_triples_807bf5a0`] always runs last.
///
/// # Original
/// - Ghidra: `FUN_807bf860` at `0x807B_F860` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf860_FUN_807bf860.c`
/// - Raw words: `lis/addi 0x8082,0x1540` makes the constant triple `+0x74`,
///   `+0x78`, `+0x7C` (`0x808215B4/B8/BC`); `lfs r0,0xB10(0x807D)` is
///   `1.1920929e-7`; the compare is `fabs` + `frsp` + `fcmpo` + `cror 2,0,2`
///   + `rlwinm ... 3,31,31` + `beq`, i.e. `<=`; the two clears are `stw 0` to
///   `+0x5F4` and `+0x71C`. `r3 = this+0x4BC` and `r4 = [+0x5F4]` fix the
///   `0x80160AE0` destination/source pair, which Ghidra omits.
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, gate `+0x5F4`, anchor `+0x71C`,
///   position `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Possibly one `0x80160AE0` measure (which rewrites `+0x4BC..+0x4C4`), two
/// clears, and always one [`rebuild_aim_position_triples_807bf5a0`] call.
///
/// # Safety
/// `this` must be live; the `+0x5F4` and `+0x71C` triples must be readable
/// whenever they are non-null.
///
/// # Confidence
/// high - the state gate, both constant sources, the `FLT_EPSILON` fold and the
/// two clears are literal; the source pointer is the still-live `r4`.
pub unsafe fn chase_pending_camera_target_807bf860(this: usize) {
    let camera = DWCamera::at(this);
    let state = camera.unk_608();
    if state == 0 {
        snapshot_start_position_807bf560(this);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || rebuild_aim_position_triples_807bf5a0(this));
        return;
    }

    if (camera.unk_5f4() as u32) != 0 {
        let anchor = camera.unk_71c() as usize;
    let anchor_obj = WCameraUnk71c::at(anchor);
        let distance = if anchor == 0 {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x8082_15B4)), // 0.1
                platform::read_f32(crate::platform::rel(0x8082_15B8)), // 10.0
                platform::read_f32(crate::platform::rel(0x8082_15BC)), // 1.0
                (this + 0x4BC) as u32,
                camera.unk_5f4() as u32,
            )
        } else {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(anchor),
                anchor_obj.unk_4(),
                anchor_obj.unk_8(),
                (this + 0x4BC) as u32,
                camera.unk_5f4() as u32,
            )
        };

        if (distance as f32).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            camera.set_unk_5f4((0) as i32);
            camera.set_unk_71c(0);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || rebuild_aim_position_triples_807bf5a0(this));
}

/// Advances the `cobKoopaShip` ride interpolation state machine.
///
/// State `0` snapshots the start pose through [`snapshot_start_position_807bf560`] and switches to
/// state `2` unless the saved speed `+0x5EC` is still the `2750.0` sentinel.
/// States `0` and `1` drive the parameter block at `+0x60C` with
/// `0x8015F140(1.0, 0.03, 0.07, 0.015, +0x60C)` and complete when
/// `|+0x60C - 1.0| <= FLT_EPSILON`. State `2` either runs
/// `0x8015F140(1.0, 0.05, 0.09, 0.03, +0x60C)` when the byte at `0x80821568`
/// is clear, or ramps `+0x620` by `1 / 30` and feeds the `0x807BE3D0` ease
/// curve into `+0x60C`; it then drives `0x801610B0`, republishes the speed
/// `+0x5EC = +0x61C + +0x60C * (2750.0 - +0x61C)` and runs the same completion
/// test. Every path ends in `0x807BF5A0`.
///
/// # Original
/// - Ghidra: `FUN_807bf930` at `0x807BF930` (488 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bf930_FUN_807bf930.c`
///
/// # Arguments
/// * `this` - the ship ride actor; state `+0x608`, active word `+0x5F4`,
///   parameter block `+0x60C`, matrix `+0x610`, speed `+0x5EC`, history
///   `+0x61C`, accumulator `+0x620`, pose source `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC`, `+0x5F4`, `+0x608`, `+0x60C` and `+0x620`, runs up to
/// three `0x8015F140`/`0x801610B0`/`0x807BE3D0` calls and the `0x807BF5A0`
/// tail.
///
/// # Safety
/// `this` must be a live actor with at least `0x624` bytes.
///
/// # Confidence
/// high - the state ladder, the `2750.0` (`0x8082155C`) sentinel, the two
/// tint tuples, the `30` (`0x8082156C`) ramp divisor and the
/// `|anim - 1.0| <= 0x807D0B10` completion folds are literal; the export
/// swaps the two `0x8015F140` argument tuples (`0x807BF9A4` and `0x807BFA78`)
/// and drops the `f2` operand of `0x80070BA0`-style calls, so the words were
/// used. The `0x807BE3D0` second argument (`0.2` at `0x807D0B20`) is loaded
/// but never read, as in the translated sibling [`ease_camera_back_to_player_807bfe20`].
pub unsafe fn ease_camera_to_target_807bf930(this: usize) {
    let camera = DWCamera::at(this);
    let state = camera.unk_608();
    if state == 0 {
        snapshot_start_position_807bf560(this);
        // observed: the 2750.0 is loaded from the data word `0x8082155C`.
        if camera.unk_5ec() != platform::read_f32(crate::platform::rel(0x8082_155C)) {
            camera.set_unk_608(2);
            abi_call1!(crate::platform::rel(0x807B_F5A0), this);
            return;
        }
    } else if state == 2 {
        if camera.unk_5f4() == 0 {
            abi_call1!(crate::platform::rel(0x807B_F5A0), this);
            return;
        }

        if platform::read_u8(crate::platform::rel(0x8082_1568)) == 0 {
            // observed: 0x807D0B24 is 0x3D4CCCCC, one step below `0.05f32`.
            call_f32x4_u32(S_LIB_ADD_CALC, 1.0, f32::from_bits(0x3D4C_CCCC), 0.09, 0.03, (this + 0x60C) as u32);
        } else {
            // observed: fctiwz truncates the 30.0 at 0x8082156C to an int.
            let length = platform::read_f32(crate::platform::rel(0x8082_156C));
            let frames = if length.is_nan() { i32::MIN } else { length as i32 };
            let value = camera.unk_620() + 1.0 / frames as f32;
            camera.set_unk_620(value);
            let eased = crate::platform::guest_fn!(crate::platform::rel(0x807B_E3D0usize), fn(f64, f64, u32) -> f64)(value as f64, platform::read_f32(crate::platform::rel(0x807D_0B20usize)) as f64, 0) as f32;
            camera.set_unk_60c(eased);
        }

        call_f32_u32x3(
            0x8016_10B0,
            camera.unk_60c(),
            (this + 0x610) as u32,
            camera.unk_5f4() as u32,
            (this + 0x4BC) as u32,
        );
        // observed: `+0x60C` is loaded again after the call.
        let anim = camera.unk_60c();
        let base = camera.unk_61c();
        camera.set_unk_5ec(base + anim * (platform::read_f32(crate::platform::rel(0x8082_155C)) - base));
        if (anim - 1.0).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            camera.set_unk_5f4(0);
        }
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    } else if state != 1 {
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    }

    // State 0 with the untouched sentinel speed, and state 1.
    if camera.unk_5f4() != 0 {
        call_f32x4_u32(S_LIB_ADD_CALC, 1.0, 0.03, 0.07, 0.015, (this + 0x60C) as u32);
        call_f32_u32x3(
            0x8016_10B0,
            camera.unk_60c(),
            (this + 0x610) as u32,
            camera.unk_5f4() as u32,
            (this + 0x4BC) as u32,
        );
        if (camera.unk_60c() - 1.0).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            camera.set_unk_5f4(0);
        }
    }
    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Integrates the two position triples by the pending step and clears the step.
///
/// States `0` and `1` of `+0x608` reach the body (state `0` first arms the ride
/// through [`snapshot_start_position_807bf560`]); every other state returns immediately. The body
/// adds the pending step `+0x5F8..+0x600` to both the `+0x4B0..+0x4B8` and the
/// `+0x4BC..+0x4C4` triples, then resets the step from the zero vector
/// `0x80377DC8..0x80377DD0`.
///
/// # Original
/// - Ghidra: `FUN_807bfb20` at `0x807B_FB20` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfb20_FUN_807bfb20.c`
///
/// # Arguments
/// * `this` - the ride actor; state `+0x608`, previous position
///   `+0x4B0..+0x4B8`, current position `+0x4BC..+0x4C4`, pending step
///   `+0x5F8..+0x600`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`snapshot_start_position_807bf560`] on state `0` and writes six floats plus the three-word
/// step.
///
/// # Safety
/// `this` must be a live actor with at least `0x604` writable bytes.
///
/// # Confidence
/// high - the six `fadds` pairs, the three reset loads from
/// `0x80377DC8..0x80377DD0` (the family's zero vector, a `main.dol` cell copied
/// as raw words because its value is not in the REL image) and the early
/// `bclr` for the other states are literal.
pub unsafe fn integrate_position_triples_807bfb20(this: usize) {
    let camera = DWCamera::at(this);
    let state = camera.unk_608();
    if state == 0 {
        snapshot_start_position_807bf560(this);
    } else if state != 1 {
        return;
    }

    let dx = camera.unk_5f8();
    let dy = camera.unk_5fc();
    let dz = camera.unk_600();

    camera.set_unk_4b0(camera.unk_4b0() + dx);
    camera.set_unk_4b4(camera.unk_4b4() + dy);
    camera.set_unk_4b8(camera.unk_4b8() + dz);
    camera.set_unk_4bc(camera.unk_4bc() + dx);
    camera.set_unk_4c0(camera.unk_4c0() + dy);
    camera.set_unk_4c4(camera.unk_4c4() + dz);

    camera.set_unk_5f8(f32::from_bits(platform::read_u32(0x8037_7DC8)));
    camera.set_unk_5fc(f32::from_bits(platform::read_u32(0x8037_7DCC)));
    camera.set_unk_600(f32::from_bits(platform::read_u32(0x8037_7DD0)));
}

/// Runs the lazy initialiser once, then the per-frame body.
///
/// The word at `+0x608` is the "initialised" state: while it is zero,
/// `0x807BF560` runs with `this` (the export loses the argument but the
/// register is untouched). `0x807BF5A0` then always runs with `this`.
///
/// # Original
/// - Ghidra: `FUN_807bfbe0` at `0x807BFBE0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfbe0_FUN_807bfbe0.c`
///
/// # Arguments
/// * `this` - actor: state word `+0x608`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one initialiser and always one update call.
///
/// # Safety
/// `this` must be a live actor accepted by both callees.
///
/// # Confidence
/// medium - both calls and the gate are literal; the initialiser's argument is
/// recovered from `r3`, which Ghidra prints as absent.
pub unsafe fn run_lazy_init_then_frame_807bfbe0(this: usize) {
    let camera = DWCamera::at(this);
    if camera.unk_608() == 0 {
        abi_call1!(crate::platform::rel(0x807B_F560), this);
    }
    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Eases the ride along the actor's `+0x10C` value and releases on arrival.
///
/// States `0`/`1` of `+0x608` run the body (state `0` first snapshots through
/// [`snapshot_start_position_807bf560`]); every other state skips to the tail. The actor behind
/// `+0x5F0` is resolved with `0x80162D00`. While `+0x5F4` is set, its
/// `+0x10C` float is compared with `FLT_EPSILON`: above it the pair
/// `(value, 0.1 * value)` is used, otherwise `(5.0, 1.0)`. The pair is fed to
/// `0x80160AE0(0.05, pair.0, pair.1, &+0x4BC, [+0x5F4])`; when the returned
/// length is within `FLT_EPSILON`, `+0x5F4` is cleared. [`rebuild_aim_position_triples_807bf5a0`] always
/// runs last.
///
/// # Original
/// - Ghidra: `FUN_807bfc20` at `0x807B_FC20` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfc20_FUN_807bfc20.c`
/// - Raw words: the constant base is `0x807D0A68`, so `+0xA8` is
///   `0x807D0B10` (`1.1920929e-7`), `+0xA4` is `0x807D0B0C` (`5.0`), `+0x60`
///   is `0x807D0AC8` (`1.0`), `+0x88` is `0x807D0AF0` (`0.1`) and `+0xC4` is
///   `0x807D0B2C` (`0.05`); the two multiplies are
///   `fmuls f3,f0,f2` (0.1 * value) and the two `fcmpo`+`cror`+`mfcr` folds are
///   `<=` and `>`; `r4` still holds `[+0x5F4]` at the `bl`, giving the fifth
///   argument Ghidra drops.
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, target `+0x5F0`, gate `+0x5F4`,
///   position `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Possibly one `0x80160AE0` step (rewriting `+0x4BC..+0x4C4`), one clear, and
/// always one [`rebuild_aim_position_triples_807bf5a0`] call.
///
/// # Safety
/// `this` must be live, `0x80162D00` must resolve the target (it is
/// dereferenced without a null test), and `[+0x5F4]` must be a readable
/// `Vec3` while set.
///
/// # Confidence
/// high - the state gate, the epsilon branch, both tuning pairs, the `0.05`
/// rate and the release test are literal; the dropped fifth argument is
/// recovered from the live `r4`.
pub unsafe fn ease_camera_to_actor_807bfc20(this: usize) {
    let camera = DWCamera::at(this);
    let state = camera.unk_608();
    if state == 0 {
        snapshot_start_position_807bf560(this);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || rebuild_aim_position_triples_807bf5a0(this));
        return;
    }

    let target = abi_call1!(F_MANAGER_SEARCH_BASE_BY_ID, camera.unk_5f0() as u32) as usize;
    let target_obj = RetFManagerSearchBaseById::at(target);
    if (camera.unk_5f4() as u32) != 0 {
        let value = target_obj.unk_10c();
        // 0x807BFC84: `cror` folds `<=`, so a NaN value takes this arm too.
        let (rate, step) = if !(value.abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10))) {
            (value, platform::read_f32(crate::platform::rel(0x807D_0AF0)) * value) // (value, 0.1 * value)
        } else {
            (
                platform::read_f32(crate::platform::rel(0x807D_0B0C)), // 5.0
                platform::read_f32(crate::platform::rel(0x807D_0AC8)), // 1.0
            )
        };

        let distance = call_f32x3_u32x2_f64(
            0x8016_0AE0,
            platform::read_f32(crate::platform::rel(0x807D_0B2C)), // 0.05
            rate,
            step,
            (this + 0x4BC) as u32,
            camera.unk_5f4() as u32,
        );
        if (distance as f32).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            camera.set_unk_5f4((0) as i32);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || rebuild_aim_position_triples_807bf5a0(this));
}

/// Arms the ride state, measures the aim distance and releases on arrival.
///
/// State `0` of `+0x608` is promoted to `1`; any other state except `1` skips
/// straight to the position refresh. While `+0x5F4` is set, the anchor pair
/// `+0x610..+0x618` (or the three floats behind `+0x71C` when that pointer is
/// non-null) is measured against `+0x4BC` through `0x80160AE0`; when the result
/// is within `FLT_EPSILON` the ride releases: `+0x71C`, `+0x604`, `+0x5F4`,
/// `+0x5F0`, byte `+0x624` and `+0x608` are cleared. [`rebuild_aim_position_triples_807bf5a0`] always
/// runs last.
///
/// # Original
/// - Ghidra: `FUN_807bfd00` at `0x807B_FD00` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807bfd00_FUN_807bfd00.c`
/// - Raw words: the two `0x80160AE0` argument tuples are `(0.1, 12.0, 1.0)`
///   from `0x808215C0..0x808215C8` and `([pf], [pf+4], [pf+8])`; the compare is
///   `fabs` + `frsp` + `fcmpo` + `cror 2,0,2` + `bne`, i.e. `<=`, against
///   `0x807D0B10` (`1.1920929e-7`).
///
/// # Arguments
/// * `this` - ride actor; state `+0x608`, gate `+0x5F4`, anchor pointer
///   `+0x71C`, anchor `+0x610..+0x618`, position `+0x4BC..+0x4C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Possibly one `0x80160AE0` measure (which rewrites the output vector) plus
/// six clears, and always one [`rebuild_aim_position_triples_807bf5a0`] call.
///
/// # Safety
/// `this` must be live; `0x80160AE0` must be callable and the anchor must be
/// readable whenever `+0x5F4` is set.
///
/// # Confidence
/// high - the two-state gate, both argument tuples, the `FLT_EPSILON` compare
/// and the six clears are literal.
pub unsafe fn ease_camera_to_anchor_then_reset_807bfd00(this: usize) {
    let camera = DWCamera::at(this);
    let state = camera.unk_608();
    if state == 0 {
        camera.set_unk_608((1) as i32);
    } else if state != 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || rebuild_aim_position_triples_807bf5a0(this));
        return;
    }

    if (camera.unk_5f4() as u32) != 0 {
        let target = camera.unk_71c() as usize;
    let target_obj = WCameraUnk71c::at(target);
        let mut anchor = crate::platform::GuestLocal::new( [
            camera.unk_610(),
            camera.unk_614(),
            camera.unk_618(),
        ]);
        let distance = if target == 0 {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(crate::platform::rel(0x8082_15C0)), // 0.1
                platform::read_f32(crate::platform::rel(0x8082_15C4)), // 12.0
                platform::read_f32(crate::platform::rel(0x8082_15C8)), // 1.0
                (this + 0x4BC) as u32,
                anchor.as_mut_ptr() as u32,
            )
        } else {
            call_f32x3_u32x2_f64(
                0x8016_0AE0,
                platform::read_f32(target),
                target_obj.unk_4(),
                target_obj.unk_8(),
                (this + 0x4BC) as u32,
                anchor.as_mut_ptr() as u32,
            )
        };

        if (distance.abs() as f32) <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            camera.set_unk_71c(0);
            camera.set_unk_604((0) as i32);
            camera.set_unk_5f4((0) as i32);
            camera.set_unk_5f0((0) as i32);
            camera.set_unk_624(0);
            camera.set_unk_608((0) as i32);
        }
    }

    crate::platform::in_frame(crate::platform::rel(0x807B_F5A0u32), || rebuild_aim_position_triples_807bf5a0(this));
}

/// Advances the `cobKoopaShip` ride animation and clears it when it completes.
///
/// States `0` and `1` of `+0x608` reach the body (state `0` first calls
/// `0x807BF560`); every other state skips straight to the tail call
/// `0x807BF5A0`. While `+0x5F4` is set the routine either drives the parameter
/// block at `+0x60C` through `0x8015F140` (fast path, gated by the byte at
/// `0x80821568` being zero) or ramps `+0x620` by `1 / (int)0x8082156C` and runs
/// the `0x807BE3D0` ease curve into `+0x60C`.
///
/// # Original
/// - Ghidra: `FUN_807bfe20` at `0x807BFE20` (372 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bfe20_FUN_807bfe20.c`
///
/// # Arguments
/// * `this` - the ship ride actor; state `+0x608`, active flag `+0x5F4`, timer
///   `+0x604`, parameter block `+0x60C`, matrix `+0x610`, history `+0x61C`,
///   accumulator `+0x620`, ready byte `+0x624`, speed `+0x5EC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x5EC..+0x624`, updates the `+0x60C` animation, and may reset the
/// five completion fields.
///
/// # Safety
/// `this` must be a live actor and `0x8042A1A0` a live render object.
///
/// # Confidence
/// high - the state gate, the two tuning paths and the completion test
/// (`abs(this[+0x60C] - 1.0) <= 1.1920929e-7`) are literal. `0x807BE3D0` takes a
/// single `f64`; the caller's dead `0.2` (`f2` at `0x807BFEAC`) is not read by
/// the callee and is dropped here.
pub unsafe fn ease_camera_back_to_player_807bfe20(this: usize) {
    let camera = DWCamera::at(this);
    let context = platform::read_u32(0x8042_A1A0);
    let state = camera.unk_608();
    if state == 0 {
        snapshot_start_position_807bf560(this);
    } else if state != 1 {
        abi_call1!(crate::platform::rel(0x807B_F5A0), this);
        return;
    }

    if camera.unk_5f4() != 0 {
        if platform::read_u8(crate::platform::rel(0x8082_1568)) == 0 {
            call_f32x4_u32(
                S_LIB_ADD_CALC,
                1.0,
                // observed: 0x807D0B24 is 0x3D4CCCCC, one step below `0.05f32`.
                f32::from_bits(0x3D4C_CCCC),
                0.09,
                0.03,
                (this + 0x60C) as u32,
            );
        } else {
            // observed: fctiwz turns the float at 0x8082156C into an int.
            let length = platform::read_f32(crate::platform::rel(0x8082_156C));
            let frames = if length.is_nan() { i32::MIN } else { length as i32 };
            let value = camera.unk_620() + 1.0f32 / frames as f32;
            camera.set_unk_620(value);
            let eased = crate::platform::guest_fn!(crate::platform::rel(0x807B_E3D0usize), fn(f64, f64, u32) -> f64)(value as f64, platform::read_f32(crate::platform::rel(0x807D_0B20usize)) as f64, 0) as f32;
            camera.set_unk_60c(eased);
        }

        let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
        copy_node_position_words_8079a310(sample.as_mut_ptr() as usize, context as usize);
        call_f32_u32x3(
            0x8016_10B0,
            camera.unk_60c(),
            (this + 0x610) as u32,
            sample.as_mut_ptr() as u32,
            (this + 0x4BC) as u32,
        );

        let base = camera.unk_61c();
        camera.set_unk_5ec(base + camera.unk_60c() * (2400.0 - base));

        if (camera.unk_60c() - 1.0).abs() <= platform::read_f32(crate::platform::rel(0x807D_0B10)) {
            camera.set_unk_604(0);
            camera.set_unk_5f4(0);
            camera.set_unk_5f0(0);
            camera.set_unk_624(0);
            camera.set_unk_608(0);
        }
    }

    abi_call1!(crate::platform::rel(0x807B_F5A0), this);
}

/// Rebuilds the world-map object's six-float bounds box and hands it to the
/// display object.
///
/// The box `+0x658..+0x66C` is seeded with the `±99999` sentinels, refreshed
/// from one position per area slot (`area->+0x33A0`), then from the area's own
/// two probe points when `0x807C13A0` is true, copied into the previous-frame
/// box `+0x670..+0x684` and handed to the display object's vtable slot `+0x28`
/// with the `150`/`300` clamps. A `±30`/`±40` clamp pass against `0x807C0C10`
/// follows, and the body ends by poking audio bank 6.
///
/// # Original
/// - Ghidra: `FUN_807bffa0` at `0x807BFFA0` (904 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bffa0_FUN_807bffa0.c`
///
/// # Arguments
/// * `this` - object; box `+0x658..+0x66C`, previous box `+0x670..+0x684`,
///   vectors `+0x688`/`+0x694`, cleared word `+0x6A0`, tail vector `+0x6A4`.
///
/// # Returns
/// `1`. The export's `void` is the `__savegprlr_26` artefact.
///
/// # Side effects
/// Writes the whole bounds block, the display object's state through its vtable,
/// the three `0x80377DC8..0x80377DD0` copies and audio bank 6.
///
/// # Safety
/// `this` must be live; the scene at `0x8042A18C` and the controller at
/// `0x8042A1A0` must be mapped and the display object must be live.
///
/// # Confidence
/// medium - the seed, the sweep, both probe paths and all ten clamps are literal;
/// `0x807C0B20`/`0x807C0330`/`0x807C13A0`/`0x807C1410`/`0x807C0C10` stay
/// address-only and are called with explicit registers.
pub unsafe fn rebuild_camera_bounds_box_807bffa0(this: usize) -> u32 {
    let camera_view = DWCamera::at(this);
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let controller = platform::read_u32(0x8042_A1A0) as usize;
    let wm_player = DaWmPlayer::at(controller);
    let plus = platform::read_f32(crate::platform::rel(0x807D_0B30)); // 99999.0
    let minus = platform::read_f32(crate::platform::rel(0x807D_0B34)); // -99999.0
    let zero = platform::read_f32(crate::platform::rel(0x807D_0A6C));

    // observed: sentinel seed of the box and of the two helper vectors.
    camera_view.set_unk_658(plus);
    camera_view.set_unk_65c(plus);
    camera_view.set_unk_660(minus);
    camera_view.set_unk_664(minus);
    camera_view.set_unk_668(minus);
    camera_view.set_unk_66c(plus);
    camera_view.set_unk_688(plus);
    camera_view.set_unk_68c(minus);
    camera_view.set_unk_690(zero);
    camera_view.set_unk_694(minus);
    camera_view.set_unk_698(plus);
    camera_view.set_unk_69c(zero);

    // observed: area record stride 0x16518, slot count at +0x33A0.
    let area = scene + world_scene.unk_338c() as usize * 0x16518;
    let mut index = 0usize;
    // observed: 0x807C00A4 loads the count again after every point.
    while (index as i32) < Rec807bffa0Area::at(area).unk_33a0() {
        if abi_call2!(crate::platform::rel(0x807C_0B20), this, index as u32) != 0 {
            let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call3!(
                0x8010_0200,
                point.as_mut_ptr() as u32,
                scene,
                index as u32
            );
            abi_call2!(crate::platform::rel(0x807C_0330), this, point.as_ptr() as u32);
        }
        index += 1;
    }

    if abi_call1!(crate::platform::rel(0x807C_13A0), this) != 0 {
        // observed: the camera record uses the 0xBF8 stride, not 0x16518.
        let camera = scene + world_scene.unk_338c() as usize * 0xBF8 + 0x1A0;
        let mut origin = crate::platform::GuestLocal::new( [0.0f32; 3]);
        let mut probe = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call2!(0x800F_1040, camera, origin.as_mut_ptr() as u32);
        // observed: 0x807C00D8 loads the map index again, 0x807C00FC the player.
        let camera = scene + world_scene.unk_338c() as usize * 0xBF8 + 0x1A0;
        abi_call2!(0x800F_1160, camera, probe.as_mut_ptr() as u32);
        abi_call2!(crate::platform::rel(0x807C_0330), this, probe.as_ptr() as u32);
        let display = DaWmPlayer::at(platform::read_u32(0x8042_A1A0) as usize).unk_29c() as usize;
        let display_obj = WmPlayerUnk29c::at(display);
        let kind = display_obj.unk_8();
        if kind == 2 || kind == 4 {
            // observed: raw `lfs 84(r1)` / `lfs 72(r1)` - the second component
            // of each probe vector.
            camera_view.set_unk_668(probe[1]);
            camera_view.set_unk_65c(origin[1]);
        }
    }

    if abi_call1!(crate::platform::rel(0x807C_1410), this) != 0 {
        camera_view.set_unk_668(zero);
        camera_view.set_unk_65c(zero);
    }

    // observed: publish the live box into the previous-frame copy.
    camera_view.set_unk_670(camera_view.unk_658().to_bits());
    camera_view.set_unk_674(camera_view.unk_65c().to_bits());
    camera_view.set_unk_678(camera_view.unk_660().to_bits());
    camera_view.set_unk_67c(camera_view.unk_664().to_bits());
    camera_view.set_unk_680(camera_view.unk_668().to_bits());
    camera_view.set_unk_684(camera_view.unk_66c().to_bits());

    // observed: display object - its vtable pointer lives at `display + 4`.
    let display = wm_player.unk_29c() as usize;
    let display_obj2 = WmPlayerUnk29c::at(display);
    let vtable = display_obj2.unk_4() as usize;
    call_f32x2_u32x3(
        ptr_at(vtable + 0x28),
        150.0,
        300.0,
        display as u32,
        (this + 0x658) as u32,
        (this + 0x664) as u32,
    );

    camera_view.set_unk_6a0(0);
    camera_view.set_unk_6a4(platform::read_f32(0x8037_7DC8));
    camera_view.set_unk_6a8(platform::read_f32(0x8037_7DCC));
    camera_view.set_unk_6ac(platform::read_f32(0x8037_7DD0));

    // observed: clamp pass. The last four tests are the `cror 2,0,2` /
    // `cror 2,1,2` NaN-safe idioms, i.e. `<=` and `>=` against the constants.
    let clamp = call_f32_1(crate::platform::rel(0x807C_0C10), this as u32);
    let thirty = platform::read_f32(crate::platform::rel(0x8082_15DC)); // 30.0
    let forty = platform::read_f32(crate::platform::rel(0x8082_15E0)); // 40.0
    if clamp < zero && camera_view.unk_66c() > clamp {
        camera_view.set_unk_66c(clamp - forty);
    }
    if clamp > zero && camera_view.unk_660() < clamp {
        camera_view.set_unk_660(clamp + forty);
    }
    if camera_view.unk_658() > zero {
        camera_view.set_unk_658(zero);
    }
    if camera_view.unk_664() < zero {
        camera_view.set_unk_664(zero);
    }
    if camera_view.unk_65c() > zero {
        camera_view.set_unk_65c(zero);
    }
    if camera_view.unk_668() < zero {
        camera_view.set_unk_668(zero);
    }
    if camera_view.unk_664() <= thirty {
        camera_view.set_unk_664(thirty);
    }
    if camera_view.unk_658() >= -thirty {
        camera_view.set_unk_658(-thirty);
    }
    if camera_view.unk_66c() >= -forty {
        camera_view.set_unk_66c(-forty);
    }
    if camera_view.unk_660() <= forty {
        camera_view.set_unk_660(forty);
    }

    abi_call2!(0x8019_CA00, platform::read_u32(0x8042_A4A8), 6u32);
    1
}

/// Grows the world-map aim window from one transformed probe point.
///
/// Copies the probe through `0x800F9CD0(&local, point)`, zeroes the local z
/// slot (`0x807D0A6C` is `0.0`), transforms both `point` and the local copy with
/// `0x80238540(ptr, 1, 0)` and then widens the axis-aligned window:
/// `+0x658`/`+0x664` track the min/max x, `+0x660`/`+0x66C` the min/max z, and
/// `+0x65C`/`+0x668` remember the y paired with the current max-z/min-z.
///
/// # Original
/// - Ghidra: `FUN_807c0330` at `0x807C_0330` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0330_FUN_807c0330.c`
/// - Raw words: `addi r3,r1,8` + `bl 0x800F9CD0` (the second argument is the
///   still-live `r4`, i.e. `point`, as in the already-translated caller at
///   `0x807C05xx`); `lfs r0,0xA6C(0x807D)` then `stfs` to `r1+0x10`; two
///   `bl 0x80238540(ptr, 1, 0)`; the four compare/branch pairs use
///   `bc 4,0`/`bc 4,1` and the `+0x658`/`+0x660`/`+0x664`/`+0x66C` fields with
///   the y copies to `+0x65C`/`+0x668`.
///
/// # Arguments
/// * `this` - aim object; window `+0x658..+0x66C`.
/// * `point` - a `Vec3` (12 bytes) transformed in place and folded into the
///   window.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F9CD0` and twice `0x80238540`; writes up to six window floats.
///
/// # Safety
/// `point` must point at three writable floats and the `0x80238540` transform
/// must accept the `(ptr, 1, 0)` triple.
///
/// # Confidence
/// high - both call tuples, the zero store and all four window updates are
/// literal; the local copy is transformed but never read again, exactly as in
/// the raw words.
pub unsafe fn grow_aim_window_from_point_807c0330(this: usize, point: usize) {
    let camera = DWCamera::at(this);
    let mut local = crate::platform::GuestLocal::new( [0u32; 3]);
    abi_call2!(D_WM_LIB_PROJECT_SCREEN_POS, local.as_mut_ptr() as u32, point as u32);
    local[2] = platform::read_u32(crate::platform::rel(0x807D_0A6C)); // 0.0
    abi_call3!(0x8023_8540, point as u32, 1, 0);
    abi_call3!(0x8023_8540, local.as_mut_ptr() as u32, 1, 0);

    let x = platform::read_f32(point);
    let y = RecGrowAimWindowFromPointPoint::at(point).unk_4();
    let z = RecGrowAimWindowFromPointPoint::at(point).unk_8();

    if x < camera.unk_658() {
        camera.set_unk_658(x);
    }
    if camera.unk_660() < z {
        camera.set_unk_660(z);
        camera.set_unk_65c(y);
    }
    if camera.unk_664() < x {
        camera.set_unk_664(x);
    }
    if z < camera.unk_66c() {
        camera.set_unk_66c(z);
        camera.set_unk_668(y);
    }
}

/// Runs one frame of the world-map aim object's eight-state machine.
///
/// The state word is `+0x6A0`. State `0` seeds the three floats at
/// `+0x6B0..+0x6B8` from `0x80377DC8..0x80377DD0` and arms the object through
/// [`start_map_view_mode_807c0d30`]. State `1` waits for `0x807C0EB0(this)`, state `2` waits
/// until the five bytes `+0x511..+0x515` of the singleton at `0x80834470` are
/// all clear (publishing `0xF` to its `+0x4FC` byte every frame), state `3`
/// clears `+0x604` and waits for `0x807C0600(this)`, then runs `0x807C0FD0(this)`.
/// State `4` waits for `0x807C10A0(this)`, derives the tolerance `+0x73C` from
/// the aim-vector length, resets the manager through `0x807C3A10`/`0x807C3A90`
/// and advances. State `5` waits for `0x807C07A0(this)` and loads the `20`-frame
/// delay `+0x720`; state `6` counts it down and advances when it reaches zero
/// and `+0x511` is clear; state `7` reports completion.
///
/// # Original
/// - Ghidra: `FUN_807c0400` at `0x807C_0400` (500 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0400_FUN_807c0400.c`
///
/// # Arguments
/// * `this` - aim object (`+0x6A0` state, `+0x6A4..+0x6AC` aim vector,
///   `+0x604`, `+0x6FC`, `+0x720` delay, `+0x73C` tolerance).
///
/// # Returns
/// `1` in state `7`, otherwise `0`.
///
/// # Side effects
/// Writes the state and aim words, the manager byte `+0x4FC`, and calls
/// [`start_map_view_mode_807c0d30`], `0x807C0EB0`, [`apply_stick_to_aim_pair_807c0600`], `0x807C0FD0`,
/// `0x807C10A0`, `0x801C14C0`, `0x807C07A0`, [`open_guide_state_zero_latch_807c3a10`] and
/// [`open_guide_second_half_807c3a90`].
///
/// # Safety
/// `this` must be live and `[0x80834470]` must point to the live manager.
///
/// # Confidence
/// high - the jump table at `0x808218A4` maps indices `0..7` onto
/// `0x807C043C`, `0x807C046C`, `0x807C0484`, `0x807C04D4`, `0x807C04FC`,
/// `0x807C0570`, `0x807C0590`, `0x807C05D0`, matching the eight arms; every
/// offset, constant and call target was read from the raw words. `0x807C0AC4`
/// is `2.0`, `0x807D0A6C` is `0.0`, and the flag byte `0x808215E4` is read at
/// runtime.
pub unsafe fn run_map_view_state_machine_807c0400(this: usize) -> u32 {
    let camera = DWCamera::at(this);
    let state = camera.unk_6a0();
    match state {
        0 => {
            // observed: the three floats come from the main-DOL vector.
            camera.set_unk_6b0(platform::read_f32(0x8037_7DC8));
            camera.set_unk_6b4(platform::read_f32(0x8037_7DCC));
            camera.set_unk_6b8(platform::read_f32(0x8037_7DD0));
            crate::platform::in_frame(crate::platform::rel(0x807C_0D30u32), || start_map_view_mode_807c0d30(this));
            camera.set_unk_6a0(1);
            0
        }
        1 => {
            if abi_call1!(crate::platform::rel(0x807C_0EB0), this) != 0 {
                camera.set_unk_6a0(2);
            }
            0
        }
        2 => {
            let manager = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
            let manager_obj = DCourseSelectManager::at(manager);
            // observed: a byte-wise OR of `+0x511..+0x515`.
            let busy = manager_obj.guide().unk_449()
                | manager_obj.guide().unk_44a()
                | manager_obj.guide().unk_44b()
                | manager_obj.guide().unk_44c()
                | manager_obj.guide().unk_44d();
            if busy == 0 {
                camera.set_unk_6a0(3);
            }
            manager_obj.guide().set_unk_434(0xF);
            0
        }
        3 => {
            camera.set_unk_604((0) as i32);
            if crate::platform::in_frame(crate::platform::rel(0x807C_0600u32), || apply_stick_to_aim_pair_807c0600(this)) != 0 {
                camera.set_unk_6a0(4);
                abi_call1!(crate::platform::rel(0x807C_0FD0), this);
            }
            0
        }
        4 => {
            if abi_call1!(crate::platform::rel(0x807C_10A0), this) != 0 {
                // observed: `0x801C14C0` returns the f32 length of the
                // three-float vector at `+0x6A4`.
                let length = call_f32_1(0x801C_14C0, (this + 0x6A4) as u32);
                let mut ratio = (platform::read_f32(crate::platform::rel(0x807D_0AC4)) // 2.0
                    * camera.unk_6fc()
                    / length)
                    .abs();
                if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
                    ratio = platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
                }
                camera.set_unk_73c(ratio);
                let manager = platform::read_u32(crate::platform::rel(0x8083_4470)) as usize;
                let manager_obj2 = DCourseSelectManager::at(manager);
                open_guide_state_zero_latch_807c3a10(manager);
                open_guide_second_half_807c3a90(manager);
                camera.set_unk_6a0(5);
            }
            0
        }
        5 => {
            if abi_call1!(crate::platform::rel(0x807C_07A0), this) != 0 {
                camera.set_unk_720((0x14) as i32);
                camera.set_unk_6a0(6);
            }
            0
        }
        6 => {
            if camera.unk_720() > 0 {
                camera.set_unk_720(camera.unk_720() - 1);
            }
            if camera.unk_720() == 0
                && RecRunAimStateMachineFrameCrateRel0x80834470::at(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize).unk_511() == 0
            {
                camera.set_unk_6a0(7);
            }
            0
        }
        7 => 1,
        _ => 0,
    }
}

/// View of the whole map: A or 1 closes it, the stick or cross moves the camera.
///
/// The `+0x1C` status word of the active pad rejects the frame with
/// `0x8019CC70([0x8042A4A8])` and result `1` when bit `0x800` or bit `0x200` is
/// set. Otherwise the horizontal step is `[0x808215B0]` (`11.0`), or `4.0` at
/// `0x807D0AF4` while `[0x8042A24D] == 6`, and the vertical step is `10.0` at
/// `0x808215AC`; `+0x6AC` moves on buttons `0x2`/`0x1` and `+0x6A4` on
/// `0x8`/`0x4`. When the two angle words `+0x66C` and `+0x660` differ, `+0x6A8`
/// is refreshed from `0x807C1130(this)`, and the `0x807C08B0(this, 0xF)`
/// classification byte is published to `[0x80834470] + 0x4FC`.
///
/// # Original
/// - Ghidra: `FUN_807c0600` at `0x807C_0600` (416 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0600_FUN_807c0600.c`
///
/// # Arguments
/// * `this` - aim object; X `+0x6AC`, Y `+0x6A4`, angle `+0x6A8`, window
///   `+0x660`/`+0x66C`.
///
/// # Returns
/// `1` on the rejected frame, otherwise `0`.
///
/// # Side effects
/// Moves up to both aim axes, may run `0x8019CC70` and `0x807C1130`, and writes
/// one byte of the player record.
///
/// # Safety
/// `this` must be live and `[0x80429F50]` must hold the pad table with a live
/// `+4 + index*4` entry.
///
/// # Confidence
/// high - the four `rlwinm` bit tests, the two `0x800`/`0x200` reject masks, the
/// pad record chain (`[0x80429F50] + [0x8042A464]*4 + 4`), the `0x1C`/`0x14`
/// fields, the `0x807C1130` store and the `stb` to `+0x4FC` all decode
/// literally. `0x808215B0`, `0x808215AC` and `0x807D0AF4` were read out of the
/// image (`11.0`, `10.0`, `4.0`). `0x807C1130` is a void wrapper whose live `f1`
/// is the `0x807C1190` result, so it is called as an `f32` return.
pub unsafe fn apply_stick_to_aim_pair_807c0600(this: usize) -> u32 {
    let camera = DWCamera::at(this);
    let pads = platform::read_u32(0x8042_9F50) as usize;
    let index = platform::read_u32(0x8042_A464) as usize;
    let pad = WmWordCell::at(pads + Obj80429F50::OFFSET_UNK_4 + index * 4).value() as usize;

    let status = Rec807c0600Pad::at(pad).unk_1c();
    if (status & 0x800) != 0 || (status & 0x200) != 0 {
        abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
        return 1;
    }

    let mut step = platform::read_f32(crate::platform::rel(0x8082_15B0)); // 11.0
    if platform::read_u8(0x8042_A24D) == 6 {
        step = platform::read_f32(crate::platform::rel(0x807D_0AF4)); // 4.0
    }
    let buttons = Rec807c0600Pad::at(pad).unk_14();

    if (buttons & 2) != 0 {
        camera.set_unk_6ac(camera.unk_6ac() - step);
    }
    if (buttons & 1) != 0 {
        camera.set_unk_6ac(camera.unk_6ac() + step);
    }
    let rise = platform::read_f32(crate::platform::rel(0x8082_15AC)); // 10.0
    if (buttons & 8) != 0 {
        camera.set_unk_6a4(camera.unk_6a4() - rise);
    }
    if (buttons & 4) != 0 {
        camera.set_unk_6a4(camera.unk_6a4() + rise);
    }

    if camera.unk_660() != camera.unk_66c() {
        camera.set_unk_6a8(call_f32_1(crate::platform::rel(0x807C_1130), this as u32));
    }

    let class = abi_call2!(crate::platform::rel(0x807C_08B0), this, 0xF);
    RecApplyStickToAimPairCrateRel0x80834470::at(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize).set_unk_4fc(class as u8);
    0
}

/// Decays the aim offset and reports when the aim has settled.
///
/// Every offset component (`+0x6A4`, `+0x6A8`, `+0x6AC`) and the interpolated
/// frame `+0x6FC` are scaled by `1.0 - 0.2`; the scaled vector is measured with
/// `0x801C14C0` and, when the length is below `2.0` and the remaining frame
/// delta `|+0x6F8 - +0x6FC|` is at most `+0x73C`, the offset is reset from the
/// `0x80377DC8..0x80377DD0` zero vector, `+0x6FC` is set to `0.0` and the body
/// returns `1`.
///
/// # Original
/// - Ghidra: `FUN_807c07a0` at `0x807C_07A0` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c07a0_FUN_807c07a0.c`
/// - Raw words: `lfd 0x8(r31)` (`r31 = 0x807D0A68`) is the double `1.0` and
///   `lfs 0x68(r4)` (`r4 = 0x80821540`) is `0.2`; the single multiplies
///   (`fmuls`) decay the vector, the `fmul`/`frsp` pair decays `+0x6F8` into
///   `+0x6FC` in double then rounds. The two branch tests are `bge` on
///   `length < 2.0` (`lfs 0x5c(r31)` = `0x807D0AC4`) and `bne` on the
///   `cror 2,0,2` `<=` fold against `+0x73C`.
///
/// # Arguments
/// * `this` - world-map aim object; offset `+0x6A4..+0x6AC`, frame
///   `+0x6F8`/`+0x6FC`, tolerance `+0x73C`.
///
/// # Returns
/// `1` when the aim settled and the offset was reset, `0` otherwise.
///
/// # Side effects
/// Scales four floats, possibly resets the offset vector and `+0x6FC`.
///
/// # Safety
/// `this` must expose the seven floats and `0x801C14C0` must be callable.
///
/// # Confidence
/// high - the decay factor, the `2.0` length gate, the `<=` tolerance fold and
/// the zero-vector reset are literal.
pub unsafe fn decay_aim_offset_807c07a0(this: usize) -> u32 {
    let camera = DWCamera::at(this);
    let decay = 1.0f64 - platform::read_f32(crate::platform::rel(0x8082_15A8)) as f64; // 1.0 - 0.2
    let decay32 = decay as f32;

    camera.set_unk_6ac(camera.unk_6ac() * decay32);
    camera.set_unk_6a8(camera.unk_6a8() * decay32);
    camera.set_unk_6a4(camera.unk_6a4() * decay32);
    // observed: `fmul` (double) + `frsp`, not an `fmuls`.
    camera.set_unk_6fc((camera.unk_6f8() as f64 * decay) as f32);

    let length = call_f32_1(0x801C_14C0, (this + 0x6A4) as u32);
    if length < platform::read_f32(crate::platform::rel(0x807D_0AC4)) // 2.0
        && (camera.unk_6f8() - camera.unk_6fc()).abs()
            <= camera.unk_73c()
    {
        camera.set_unk_6a4(platform::read_f32(0x8037_7DC8));
        camera.set_unk_6a8(platform::read_f32(0x8037_7DCC));
        camera.set_unk_6ac(platform::read_f32(0x8037_7DD0));
        camera.set_unk_6fc(platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
        return 1;
    }
    0
}

/// Clamps the aim offset to the tracked window and returns the class mask.
///
/// The cached offset (`+0x6A4` x, `+0x6AC` z, `+0x6A8` y) is clamped with the
/// cached value itself against the window `+0x658..+0x66C`, then the live
/// offset is compared for equality with all four window edges: `+0x6A4` clear
/// of max-x drops bit `0x08`, clear of min-x drops `0x04`; `+0x6AC` clear of
/// max-z drops `0x02`, clear of min-z drops `0x01`. When max-z differs from
/// min-z, the cached y is clamped against `+0x668`/`+0x65C`.
///
/// # Original
/// - Ghidra: `FUN_807c08b0` at `0x807C_08B0` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c08b0_FUN_807c08b0.c`
/// - Raw words: the three initial `lfs` are cached in `f3`/`f2`/`f1` and
///   spilled to `r1+8`/`r1+0xC`/`r1+0x10`, and every clamp re-loads the spill
///   (`lfs r1,0x8(r1)` etc.), so all four bounds tests use the pre-clamp value;
///   the equality block re-loads `+0x6A4`/`+0x6AC` from the object. The mask
///   updates are `andi. 0xF7`, `andi. 0xFB`, `andi. 0xFD` and
///   `rlwinm r4,r4,0,24,30` (`&= 0xFE`); the z-window guard is
///   `fcmpo` + `bc 12,2` (skip when equal).
///
/// # Arguments
/// * `this` - aim object; offset `+0x6A4..+0x6AC`, window `+0x658..+0x66C`.
/// * `mask` - incoming class bits.
///
/// # Returns
/// `mask` with the bits of every offset axis that ended up on a window edge
/// cleared.
///
/// # Side effects
/// May write up to three offset floats.
///
/// # Safety
/// `this` must expose the two float blocks.
///
/// # Confidence
/// high - the spills prove the cached-value semantics, and all four mask
/// constants and both clamp pairs are literal.
pub unsafe fn clamp_aim_offset_to_window_807c08b0(this: usize, mut mask: u32) -> u32 {
    let camera = DWCamera::at(this);
    let x = camera.unk_6a4();
    let z = camera.unk_6ac();
    let y = camera.unk_6a8();

    if camera.unk_664() < x {
        camera.set_unk_6a4(camera.unk_664());
    }
    if x < camera.unk_658() {
        camera.set_unk_6a4(camera.unk_658());
    }
    if z < camera.unk_66c() {
        camera.set_unk_6ac(camera.unk_66c());
    }
    if camera.unk_660() < z {
        camera.set_unk_6ac(camera.unk_660());
    }

    if camera.unk_6a4() == camera.unk_664() {
        mask &= 0xF7;
    }
    if camera.unk_6a4() == camera.unk_658() {
        mask &= 0xFB;
    }
    if camera.unk_6ac() == camera.unk_660() {
        mask &= 0xFD;
    }
    if camera.unk_6ac() == camera.unk_66c() {
        mask &= 0xFE;
    }

    if camera.unk_660() != camera.unk_66c() {
        if camera.unk_668() < y {
            camera.set_unk_6a8(camera.unk_668());
        }
        if y < camera.unk_65c() {
            camera.set_unk_6a8(camera.unk_65c());
        }
    }

    mask
}

/// Tests whether the current course object's 4-byte name is one of the three
/// "W4A0" / "W6A0" / "W8C0" table entries and its id resolves through the
/// per-player table.
///
/// Exact signature: `(u32, u32) -> u32`. The caller `probe_scene_tags_until_match_807c0a80` passes
/// `(r3 = its own first argument, r4 = loop index)`; `r3` is dead because
/// `lis r3,1` at `0x807C09C8` overwrites it before any read, while `r4` is
/// forwarded untouched as the second argument of `0x800F56B0`.
///
/// # Original
/// - Ghidra: `FUN_807c09b0` at `0x807C09B0` (196 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c09b0_FUN_807c09b0.c`
/// - Raw words: `lwz r0,0x1538(r31)` (`0x80821538` = count 3) bounds the
///   `lwz r27,0(r28)` / `addi r28,r28,4` walk over `0x8082152C`; `bl 0x802E1BD0`
///   with `r5=4` is the 4-byte compare; `bc 4,2` after `cmpi cr0,3` is the
///   "continue when non-zero" arm.
///
/// # Arguments
/// * `_unused` - dead first argument (the original `this` of `probe_scene_tags_until_match_807c0a80`).
/// * `id` - course-object id forwarded to `0x800F56B0`.
///
/// # Returns
/// `1` when a table entry matches and `0x800FAD10` answers `0`, else `0`.
///
/// # Side effects
/// Reads the scene at `0x8042A18C`, the name table at `0x8082152C`, its count at
/// `0x80821538` and the byte at `0x8042A24D`; calls `0x800F56B0`,
/// `0x802E1BD0`, `0x800F9530` and `0x800FAD10`.
///
/// # Safety
/// The scene and its per-course block must be initialised and
/// `0x8042A24D` must be readable.
///
/// # Confidence
/// high - the three fixed 8-byte names (`W4A0`, `W6A0`, `W8C0`), the count and
/// every branch are literal; only the meaning of the `0x800FAD10` lookup is
/// unnamed.
pub unsafe fn check_special_course_point_name_807c09b0(_unused: u32, id: u32) -> u32 {
    // observed: `r3` is overwritten by `lis r3,1` before use, so the first
    // argument never reaches `0x800F56B0`; `r4` is still the incoming `id`.
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = world_scene.unk_338c() as usize;
    let course = scene + index * 0x16518 + 0x3394;
    let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, course, id);

    // observed: the bound at `0x80821538` is re-read on every iteration
    // (`lwz r0,0x1538(r31)` sits at the loop condition).
    let mut slot = 0usize;
    while slot < platform::read_u32(crate::platform::rel(0x8082_1538)) as usize {
        let candidate = platform::read_u32(crate::platform::rel(TBL_8082152C) + slot * 4);
        if abi_call3!(0x802E_1BD0, name, candidate, 4) == 0 {
            let token = abi_call1!(D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME, candidate);
            if abi_call2!(D_WM_LIB_IS_COURSE_OPENED, platform::read_u8(0x8042_A24D), token) == 0 {
                return 1;
            }
        }
        slot += 1;
    }
    0
}

/// Repeats the scene tag probe until it succeeds or the record's count runs out.
///
/// Resolves the active stage record `scene + scene[+0x338C] * 0x16518` from the
/// scene singleton `0x8042A18C` and calls `0x807C09B0` at most
/// `record[+0x33A0]` times, returning `1` at the first non-zero result and `0`
/// once the counter reaches the bound. `0x807C09B0` loads its own scene name and
/// the four-entry tag table at `0x8082152C`, and overwrites `r3`/`r4` before
/// using them (`lis r3,0x1` at `0x807C09C8`), so the two forwarded arguments are
/// dead at the call but are still passed to match the C.
///
/// # Original
/// - Ghidra: `FUN_807c0a80` at `0x807C_0A80` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0a80_FUN_807c0a80.c`
///
/// # Arguments
/// * `this` - forwarded unchanged to `0x807C09B0`.
///
/// # Returns
/// `1` as soon as `0x807C09B0` returns non-zero, otherwise `0`.
///
/// # Side effects
/// Up to `record[+0x33A0]` calls to `0x807C09B0`; no stores of its own.
///
/// # Safety
/// `0x8042A18C` must hold the live scene manager and its `+0x338C` index must
/// select a live record.
///
/// # Confidence
/// high - the `lis 0x1`/`addi 0x6518` stride product, the `+0x33A0` bound and
/// the unsigned `blt` back edge at `0x807C0AF0` are literal; the dead arguments
/// are proven from the callee's first six words.
pub unsafe fn probe_scene_tags_until_match_807c0a80(this: usize) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let record = scene + world_scene.unk_338c() as usize * 0x16518;
    let count = Rec807c0a80Record::at(record).unk_33a0();

    let mut index = 0i32;
    while index < count {
        if crate::platform::in_frame(crate::platform::rel(0x807C_09B0u32), || check_special_course_point_name_807c09b0(this as u32, index as u32)) != 0 {
            return 1;
        }
        index += 1;
    }
    0
}

/// Decides whether the course object for `id` is a "W" course in one of the
/// three special states.
///
/// # Original
/// - Ghidra: `FUN_807c0b20` at `0x807C0B20` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0b20_FUN_807c0b20.c`
/// - Raw words: `bl 0x800F56B0` with `r3 = scene + idx*0x16518 + 0x3394` and
///   the incoming `r4` still live; `bl 0x807C09B0`; `addi r0,r3,-2` +
///   `cmpli cr0,0,r0,2` + `bc 4,1` is the unsigned `kind - 2 <= 2` window;
///   the two `bl 0x800F57A0` calls pass `0x400` then `0x800`.
///
/// # Arguments
/// * `unused` - forwarded unchanged to [`check_special_course_point_name_807c09b0`]'s dead first slot.
/// * `id` - course-object id.
///
/// # Returns
/// `1` when [`check_special_course_point_name_807c09b0`] rejects the object and the kind is `2..=4` or one
/// of the `0x400`/`0x800` anchor probes hits; `0` otherwise.
///
/// # Side effects
/// Same scene reads as [`check_special_course_point_name_807c09b0`], plus `0x800F9970` and two
/// `0x800F57A0` probes.
///
/// # Safety
/// The scene and its per-course block must be initialised; `id` must name a
/// live course object.
///
/// # Confidence
/// high - the call order, both masks and the unsigned window test are literal.
pub unsafe fn check_course_special_state_807c0b20(unused: u32, id: u32) -> u32 {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let index = world_scene.unk_338c() as usize;
    let course = scene + index * 0x16518 + 0x3394;
    let element = abi_call2!(D_CSV_DATA_GET_POINT_NAME, course, id);

    if crate::platform::in_frame(crate::platform::rel(0x807C_09B0u32), || check_special_course_point_name_807c09b0(unused, id)) != 0 {
        return 0;
    }
    let kind = abi_call1!(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, element);
    if kind.wrapping_sub(2) < 3 {
        return 1;
    }
    if abi_call3!(0x800F_57A0, course, id, 0x400) != 0 {
        return 1;
    }
    if abi_call3!(0x800F_57A0, course, id, 0x800) != 0 {
        return 1;
    }
    0
}

/// Solves the crossing of two aim lines and returns the remaining z gap.
///
/// Two slopes are formed from the previous/current position pairs:
/// `m1 = (+0x4C0 - +0x4B4) / (+0x4C4 - +0x4B8)` along the travel axis and
/// `m2 = (+0x668 - +0x65C) / (+0x66C - +0x660)` along the aim axis, with
/// intercept `c1 = +0x4C0 - m1 * +0x4C4`. The aim frame is sampled twice
/// through [`interpolate_aim_float_from_frame_807c1190`] (frame `0`), the previous x is copied to `+0x710`,
/// and the crossing `z` is stored in `+0x718` with `c1 + m1 * z` in `+0x714`.
/// The return value is `z - +0x4B8`, or `0.0` when `+0x66C == +0x660`.
///
/// # Original
/// - Ghidra: `FUN_807c0c10` at `0x807C_0C10` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0c10_FUN_807c0c10.c`
/// - Raw words: `fcmpu`/`bne` guards the degenerate span; `fdivs f31,f5,f3` is
///   `m1`, `fdivs f30,f2,f1` is `m2`, `fsubs f29,f6,f0` is `c1`; the two
///   `bl 0x807C1190` calls pass `r4 = 0` and only the second result is used;
///   `stfs 0x710` precedes `0x718`/`0x714`; the `ldexpf`/`GQR` lines are the
///   `psq_st`/`psq_l` float saves (GQR0 scalar).
///
/// # Arguments
/// * `this` - world-map object; travel pair `+0x4B0..+0x4C4`, aim pair
///   `+0x65C..+0x66C`, outputs `+0x710`/`+0x714`/`+0x718`.
///
/// # Returns
/// `z - +0x4B8` in `f1`, or `0.0` when `+0x66C == +0x660`.
///
/// # Side effects
/// Two [`interpolate_aim_float_from_frame_807c1190`] samples and three stores.
///
/// # Safety
/// `this` must expose the floats and `+0x66C != +0x660` must imply
/// `m1 != m2` for the final divide.
///
/// # Confidence
/// high - the two slopes, the intercept, the two calls with frame `0`, the
/// three stores and the single-precision arithmetic are literal; the export's
/// `double` is the missing-prototype artefact (`rebuild_camera_bounds_box_807bffa0` reads the result
/// with `call_f32_1`).
pub unsafe fn solve_aim_line_crossing_807c0c10(this: usize) -> f32 {
    let camera = DWCamera::at(this);
    let top = camera.unk_66c();
    let bottom = camera.unk_660();
    if top == bottom {
        return platform::read_f32(crate::platform::rel(0x807D_0A6C)); // 0.0
    }

    let travel_z = camera.unk_4c4() - camera.unk_4b8();
    let m1 = (camera.unk_4c0() - camera.unk_4b4()) / travel_z;
    let m2 = (camera.unk_668() - camera.unk_65c()) / (top - bottom);
    let c1 = camera.unk_4c0() - m1 * camera.unk_4c4();

    interpolate_aim_float_from_frame_807c1190(this, 0);
    let lift = interpolate_aim_float_from_frame_807c1190(this, 0);

    camera.set_unk_710(camera.unk_4b0());
    let z =
        ((camera.unk_4b4() + lift) - m2 * camera.unk_4b8() - c1)
            / (m1 - m2);
    camera.set_unk_718(z);
    camera.set_unk_714(c1 + m1 * z);

    z - camera.unk_4b8()
}

/// Re-seeds the world-map object's floor probe and spin state.
///
/// # Original
/// - Ghidra: `FUN_807c0d30` at `0x807C_0D30` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0d30_FUN_807c0d30.c`
///
/// # Arguments
/// * `this` - world-map object; probe words `+0x660`/`+0x66C`, previous copy
///   `+0x4B0..+0x4B8`, current copy `+0x710..+0x718`, state `+0x6B8`,
///   `+0x6F8`, `+0x6FC`, `+0x700`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits audio bank event `0x6B` through `0x80105240`, writes the state words and
/// re-arms the object through `0x807C3A70`/`0x807C3B00`/`0x807C3AF0`.
///
/// # Safety
/// `this` must be live; `0x801C1650`, `0x802BE470` and `0x807C0C10` must be
/// callable.
///
/// # Confidence
/// medium - every offset, the `0x6B` event and the three `0x807D_0AC8`/
/// `0x807D_0B38` signs are literal; `0x807C0C10` returns in `f1` and is called
/// through `call_f32_1`. The `fcmpo` at `0x807C0E44` is a plain `fcmpu`, so the
/// factor is `+1.0` when the first `0x802BE470` result exceeds the second.
pub unsafe fn start_map_view_mode_807c0d30(this: usize) {
    let camera = DWCamera::at(this);
    let zero = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_SOUND,
        platform::read_u32(0x8042_A27C),
        0x6B,
        zero.as_ptr() as u32,
        1
    );

    if platform::read_u8(crate::platform::rel(0x8082_15E4)) != 0 {
        camera.set_unk_6f8(-platform::read_f32(crate::platform::rel(0x8082_1594))); // 600.0
    }

    let left = camera.unk_66c();
    let right = camera.unk_660();
    camera.set_unk_6fc(platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
    camera.set_unk_700(0);

    if left == right {
        camera.set_unk_710(camera.unk_4b0());
        camera.set_unk_714(camera.unk_4b4());
        camera.set_unk_718(camera.unk_4b8());
        camera.set_unk_6b8(platform::read_f32(crate::platform::rel(0x807D_0A6C)));
        return;
    }

    camera.set_unk_6b8(call_f32_1(crate::platform::rel(0x807C_0C10), this as u32));
    if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
        // observed: each 0x801C1650 returns a squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x710) as u32, (this + 0x4BC) as u32);
        let first = f32_of_f32(0x802B_E470, squared);
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x4B0) as u32, (this + 0x4BC) as u32);
        let second = f32_of_f32(0x802B_E470, squared);
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x710) as u32, (this + 0x4B0) as u32);
        let distance = f32_of_f32(0x802B_E470, squared);
        let factor = if first > second {
            platform::read_f32(crate::platform::rel(0x807D_0AC8)) // 1.0
        } else {
            platform::read_f32(crate::platform::rel(0x807D_0B38)) // -1.0
        };
        camera.set_unk_700(1);
        camera.set_unk_6f8(factor * distance);
    }

    abi_call1!(crate::platform::rel(0x807C_3A70), platform::read_u32(crate::platform::rel(0x8083_4470)));
    if abi_call1!(crate::platform::rel(0x807C_3B00), platform::read_u32(crate::platform::rel(0x8083_4470))) != 0 {
        abi_call1!(crate::platform::rel(0x807C_3AF0), platform::read_u32(crate::platform::rel(0x8083_4470)));
    }
}

/// Steps the aim frame and finishes the ride when it stops changing.
///
/// Runs `0x8015F140(+0x6F8, 0.4, 100.0, 0.5, &+0x6FC)`. When `+0x6FC` equals
/// `+0x6F8` it first pokes the world object through `0x807C3B10` (only when
/// `0x808215E4` is clear), then either completes the ride (byte `+0x700` set):
/// snap `+0x6AC` to `+0x6B8`, `+0x6A8 = interpolate_aim_float_from_frame_807c1190(this, trunc(+0x6B8))`,
/// `+0x6FC = 0.0`, `+0x604 = 9` and `[0x80834470]+0x4FC = 0x0F`, returning `1`;
/// or (byte clear) copy `+0x4B0` into `+0x710` through `0x801C1650`, add the
/// `0x802BE470` length to `+0x6F8`, set `+0x700` and re-arm the world object.
/// While `+0x700` is set the display byte `[0x80834470]+0x4FC` is set to `0x0F`
/// and the body returns `0`.
///
/// # Original
/// - Ghidra: `FUN_807c0eb0` at `0x807C_0EB0` (288 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c0eb0_FUN_807c0eb0.c`
/// - Raw words: `lfs 0x58/0x5c/0x60(r31)` (`r31 = 0x80821540`) are
///   `0.4`/`100.0`/`0.5`; `fctiwz` + `stfd`/`lwz 0xc(r1)` build the signed
///   frame for `0x807C1190`; `li r5,9` stores the state; `li r0,15`
///   (`0x0F`) is the display byte; `lbz 0xa4(r31)` is `0x808215E4`.
///
/// # Arguments
/// * `this` - world-map object; aim frame `+0x6F8`/`+0x6FC`, snapped angle
///   `+0x6B8`/`+0x6AC`, output `+0x6A8`, positions `+0x4B0`/`+0x710`, mode
///   `+0x700`, state `+0x604`.
///
/// # Returns
/// `1` when the ride completed, `0` otherwise.
///
/// # Side effects
/// One `0x8015F140` step, one `0x807C3B10` arming at most twice, optionally one
/// `0x801C1650` copy and one `0x802BE470` length, and four field stores.
///
/// # Safety
/// `this` must be live, `0x80834470` must hold the world/display object, and
/// `0x8015F140`/`0x801C1650`/`0x802BE470`/`0x807C3B10` must be callable.
///
/// # Confidence
/// high - the tuple, the equality gate, the `fctiwz` truncation, the `9`/`0x0F`
/// stores and the two `+0x700` branches are literal; `0x802BE470` is
/// address-only (see [`smooth_camera_points_with_sound_807bec10`]), the added value is its `f1` result.
pub unsafe fn step_aim_frame_and_finish_ride_807c0eb0(this: usize) -> u32 {
    let camera = DWCamera::at(this);
    call_f32x4_u32(
        S_LIB_ADD_CALC,
        camera.unk_6f8(),
        platform::read_f32(crate::platform::rel(0x8082_1598)), // 0.4
        platform::read_f32(crate::platform::rel(0x8082_159C)), // 100.0
        platform::read_f32(crate::platform::rel(0x8082_15A0)), // 0.5
        (this + 0x6FC) as u32,
    );

    if camera.unk_6fc() == camera.unk_6f8() {
        if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
            open_guide_state_pairs_807c3b10(ptr_at(crate::platform::rel(0x8083_4470)));
        }

        if camera.unk_700() != 0 {
            camera.set_unk_6ac(camera.unk_6b8());
            // observed: `fctiwz` rounds toward zero into the integer frame.
            let frame = crate::rel_fill::fctiwz(camera.unk_6b8());
            camera.set_unk_6a8(interpolate_aim_float_from_frame_807c1190(this, frame));
            camera.set_unk_6fc(platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
            camera.set_unk_604((9) as i32);
            // observed: `li r0,15` stored into the display byte.
            RecStepAimFrameAndFinishRidePtrAtCrateRel0x8083::at(ptr_at(crate::platform::rel(0x8083_4470))).set_unk_4fc(0x0F);
            return 1;
        }

        // observed: 0x801C1650 returns the squared distance in f1, and
        // 0x802BE470 (a square root) takes it straight from f1.
        let squared = call_u32x2_f32(0x801C_1650, (this + 0x710) as u32, (this + 0x4B0) as u32);
        let step = f32_of_f32(0x802B_E470, squared);
        camera.set_unk_700(1);
        camera.set_unk_6f8(camera.unk_6f8() + step);
        open_guide_state_pairs_807c3b10(ptr_at(crate::platform::rel(0x8083_4470)));
    }

    if camera.unk_700() != 0 {
        RecStepAimFrameAndFinishRidePtrAtCrateRel0x8083::at(ptr_at(crate::platform::rel(0x8083_4470))).set_unk_4fc(0x0F);
    }
    0
}

/// Resets the `dCourseSelectManager_c` view state after a selection change.
///
/// # Original
/// - Ghidra: `FUN_807c0fd0` at `0x807C0FD0` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c0fd0_FUN_807c0fd0.c`
/// - Raw words: three `stfs` of `0x807D0A6C` (= `0.0`) to `r1+8/+0xc/+0x10`
///   feed `bl 0x80105240` with `r4 = 0x6C`; `lbz r0,0xA4(r3)` on the
///   `0x80821540` block is the `0x808215E4` test; `fc000050 fneg` negates the
///   `+0x54` (`0x80821594` = 600.0) copy; `cmpi cr0,4` + `bc 12,0` is the
///   `>= 0` guard around `0x801055D0`.
///
/// # Arguments
/// * `this` - `dCourseSelectManager_c`; the singleton at `0x80834470` is the
///   same object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Pushes a zero vector to sound slot `0x6C` through `0x80105240`, writes
/// `+0x6F8`, `+0x6FC`, `+0x700` and `+0x604`, stops the `+0x740` handle via
/// `0x801055D0` and raises `+0x507`/`+0x50F` of the singleton with
/// [`set_fields_507_50f_807c3b30`].
///
/// # Safety
/// `this` must be the live manager and `0x80834470` must point at it.
///
/// # Confidence
/// high - every store, both guards and both globals are literal.
pub unsafe fn reset_course_select_view_state_807c0fd0(this: usize) {
    let camera = DWCamera::at(this);
    let mut angles = crate::platform::GuestLocal::new( [platform::read_f32(crate::platform::rel(0x807D_0A6C)); 3]);
    abi_call4!(
        D_WM_SE_MANAGER_PLAY_SOUND,
        platform::read_u32(0x8042_A27C),
        0x6C,
        angles.as_mut_ptr() as u32,
        1
    );

    if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
        camera.set_unk_6f8(platform::read_f32(crate::platform::rel(0x807D_0A6C)));
    } else {
        // observed: `+0x54` of the `0x80821540` block is 600.0.
        camera.set_unk_6f8(-platform::read_f32(crate::platform::rel(0x8082_1594)));
    }

    if camera.unk_740() >= 0 {
        abi_call2!(D_WM_SE_MANAGER_END_SOUND, platform::read_u32(0x8042_A27C), camera.unk_740() as u32);
        camera.set_unk_740(-1);
    }

    camera.set_unk_6fc(platform::read_f32(crate::platform::rel(0x807D_0A6C)));
    camera.set_unk_700(0);
    camera.set_unk_604((0) as i32);
    set_fields_507_50f_807c3b30(platform::read_u32(crate::platform::rel(0x8083_4470)) as usize);
}

/// Steps the aim parameter and reports when it has stopped changing.
///
/// Returns `1` immediately while the 3D-mode byte `0x808215E4` is clear.
/// Otherwise it advances `+0x6F8` with `0x8015F140(value, 0.4, 100.0, 0.5,
/// &+0x6FC)`; when the produced `+0x6FC` equals the old `+0x6F8` the routine
/// writes `0.0` into `+0x6F8` and returns `1`, else it returns `0`.
///
/// # Original
/// - Ghidra: `FUN_807c10a0` at `0x807C_10A0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c10a0_FUN_807c10a0.c`
///
/// # Arguments
/// * `this` - the world-map aim object; the parameter lives at `+0x6F8` and the
///   scratch result at `+0x6FC`.
///
/// # Returns
/// `1` when the 3D mode is off or the step produced no change, `0` otherwise.
///
/// # Side effects
/// One `0x8015F140` call that writes `+0x6FC`, and the `0.0` reset of `+0x6F8`.
///
/// # Safety
/// `this` must be live; `0x8015F140` must be callable.
///
/// # Confidence
/// high - the `lbz` gate, the `f1..f4` tuple `(+0x6F8, 0.4, 100.0, 0.5)` read
/// from `0x80821598..0x808215A0`, the `r3` output pointer `+0x6FC` and the
/// `fcmpu`/`bne` pair at `0x807C10F0` are literal; the reset word is
/// `0x807D0A6C` (= `0.0`), copied as a raw float load/store.
pub unsafe fn step_aim_parameter_until_settled_807c10a0(this: usize) -> u32 {
    let camera = DWCamera::at(this);
    if platform::read_u8(crate::platform::rel(0x8082_15E4)) == 0 {
        return 1;
    }

    call_f32x4_u32(
        S_LIB_ADD_CALC,
        camera.unk_6f8(),
        platform::read_f32(crate::platform::rel(0x8082_1598)), // 0.4
        platform::read_f32(crate::platform::rel(0x8082_159C)), // 100.0
        platform::read_f32(crate::platform::rel(0x8082_15A0)), // 0.5
        (this + 0x6FC) as u32,
    );

    if camera.unk_6fc() == camera.unk_6f8() {
        camera.set_unk_6f8(platform::read_f32(crate::platform::rel(0x807D_0A6C))); // 0.0
        return 1;
    }
    0
}

/// Recomputes the player's aim offset from the current display mode.
///
/// # Original
/// - Ghidra: `FUN_807c1130` at `0x807C_1130` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1130_FUN_807c1130.c`
///
/// # Arguments
/// * `this` - player; frame position `+0x6AC`.
///
/// # Returns
/// The [`interpolate_aim_float_from_frame_807c1190`] interpolation for `trunc(this + 0x6AC)` in `f1`, or `0.0`
/// (`0x807D0A6C`) when the display mode is not `1`, `2` or `4`.
///
/// # Side effects
/// None; reads the mode word at `[0x8042A1A0] + 0x29C + 8` and the `+0x6AC`
/// float only.
///
/// # Safety
/// `[0x8042A1A0]` and its `+0x29C` display object must be live; `this` must
/// expose the `0x65C..0x66C` floats used by [`interpolate_aim_float_from_frame_807c1190`].
///
/// # Confidence
/// high - the mode chain, the `blt`/`bng`/`bne` combination
/// (`1..=2` or `4`), the `lfs 0x6AC` + `fctiwz` + `lwz` low-word truncation and
/// the `bl 0x807C1190` are literal. The export types the function `void`; the
/// live `f1` after the `bl` is the callee result, which is why
/// [`apply_stick_to_aim_pair_807c0600`] consumes it through `call_f32_1`.
pub unsafe fn recompute_aim_offset_from_mode_807c1130(this: usize) -> f32 {
    let camera = DWCamera::at(this);
    let display = ptr_at(ptr_at(0x8042_A1A0) + 0x29C);
    let kind = Rec807c1130Display::at(display).unk_8();
    if (1..=2).contains(&kind) || kind == 4 {
        // observed: `fctiwz` - round toward zero into the 32-bit GPR.
        let frame = crate::rel_fill::fctiwz(camera.unk_6ac());
        return interpolate_aim_float_from_frame_807c1190(this, frame);
    }
    0.0 // observed: 0x807D0A6C
}

/// Interpolates one of the player's aim floats from a frame count.
///
/// # Original
/// - Ghidra: `FUN_807c1190` at `0x807C_1190` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1190_FUN_807c1190.c`
///
/// # Arguments
/// * `this` - player; window `+0x660`/`+0x66C`, output range `+0x65C`/`+0x668`.
/// * `frame` - frame counter, converted through the `xoris`/`0x4330` ladder.
///
/// # Returns
/// `0.0` when `+0x66C == +0x660`; otherwise
/// `+0x65C + ((frame - +0x660) / (+0x66C - +0x660)) * (+0x668 - +0x65C)` in `f1`.
///
/// # Side effects
/// None; leaf, no stores.
///
/// # Safety
/// `this` must expose the six floats.
///
/// # Confidence
/// high - the `lfs 0xA6C = 0.0` seed, the `fcmpu cr0,f1,f5` `beq` guard, the
/// `xoris 0x8000`/`0x4330`/`fsubs` signed-integer conversion and the
/// `fsubs`/`fdivs`/`fmuls`/`fadds` sequence in instruction order are literal.
/// The export types the result `double`; the arithmetic is single precision and
/// `f1` is the return register.
pub unsafe fn interpolate_aim_float_from_frame_807c1190(this: usize, frame: u32) -> f32 {
    let camera = DWCamera::at(this);
    let start = camera.unk_660();
    let span = camera.unk_66c() - start;
    if span == 0.0 {
        return 0.0; // observed: 0x807D0A6C
    }
    let low = camera.unk_65c();
    // observed: `xoris`/`0x4330` ladder = `(i32)frame as f32`.
    let ratio = (frame as i32 as f32 - start) / span;
    low + ratio * (camera.unk_668() - low)
}

/// Stores the `1.0f32` constant at `+0x720`, `+0x724` and `+0x72C`.
///
/// # Original
/// - Ghidra: `FUN_807c1200` at `0x807C1200` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1200_FUN_807c1200.c`
///
/// # Arguments
/// * `this` - object with the three fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two word stores and one `stfs`, all from `0x807D0AC8`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the constant is exactly `1.0f32`; the dead `li r0,0` is
/// overwritten by the `lfs` and is omitted.
pub unsafe fn init_camera_shake_fields_807c1200(this: usize) {
    let camera = DWCamera::at(this);
    let bits = platform::read_u32(crate::platform::rel(0x807D_0AC8));
    camera.set_unk_720(0);
    camera.set_unk_724(f32::from_bits(bits));
    camera.set_unk_72c(0);
}

/// Ramps the per-frame aim speed and derives the three random offsets.
///
/// Mode `2` of `+0x72C` returns immediately. Mode `0` bumps the counter
/// `+0x720`; once it exceeds `10` it adds `1.0` to `+0x724`, clamps it to `8.0`
/// and subtracts `10` from the counter. Every other mode (the `1` arm) decays
/// `+0x724` by `+0x728` while it is positive and clamps at `0.0`. The three
/// offsets `+0x730`/`+0x734`/`+0x738` are then `+0x724 * rand()`.
///
/// # Original
/// - Ghidra: `FUN_807c1220` at `0x807C_1220` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1220_FUN_807c1220.c`
/// - Raw words: `lha 0x8c(r4)` (`r4 = 0x80821540`) is the signed halfword `10`
///   at `0x808215CC`; `lfs 0x90` is `1.0` and `lfs 0x94` is `8.0`; the clamps
///   are `bng` on `+0x724 > 0.0` and `bge` on `speed < 0.0` (mode `1`) and
///   `bng` on `speed > 8.0` (mode `0`); `bl 0x800B2F00` supplies `f1` three
///   times and `0x807D0A6C` is the `0.0` seed.
///
/// # Arguments
/// * `this` - world-map object; mode `+0x72C`, counter `+0x720`, speed
///   `+0x724`, step `+0x728`, offsets `+0x730..+0x738`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the counter, speed and three offsets; three `0x800B2F00` calls.
///
/// # Safety
/// `this` must expose the six words and `0x800B2F00` must be callable.
///
/// # Confidence
/// high - the mode gates, the `10` halfword, the `1.0`/`8.0` clamps, the
/// counter subtraction and the three multiplies are literal; the counter is
/// compared with a signed `cmp` and the mode-1 arm is the fall-through case.
pub unsafe fn update_camera_shake_807c1220(this: usize) {
    let camera = DWCamera::at(this);
    let mode = camera.unk_72c();
    if mode == 2 {
        return;
    }

    if mode == 0 {
        let count = camera.unk_720() + 1;
        camera.set_unk_720(count);
        if count > 10 {
            // observed: signed halfword 10 at 0x808215CC.
            let mut speed = camera.unk_724() + platform::read_f32(crate::platform::rel(0x8082_15D0)); // 1.0
            camera.set_unk_724(speed);
            let cap = platform::read_f32(crate::platform::rel(0x8082_15D4)); // 8.0
            if speed > cap {
                speed = cap;
            }
            camera.set_unk_724(speed);
            camera.set_unk_720(count - 10);
        }
    } else if camera.unk_724() > platform::read_f32(crate::platform::rel(0x807D_0A6C)) {
        let mut speed = camera.unk_724() - camera.unk_728();
        camera.set_unk_724(speed);
        if speed < platform::read_f32(crate::platform::rel(0x807D_0A6C)) {
            speed = platform::read_f32(crate::platform::rel(0x807D_0A6C));
        }
        camera.set_unk_724(speed);
    }

    camera.set_unk_730(camera.unk_724() * call0_f32(0x800B_2F00));
    camera.set_unk_734(camera.unk_724() * call0_f32(0x800B_2F00));
    camera.set_unk_738(camera.unk_724() * call0_f32(0x800B_2F00));
}

/// Starts the frame-counter ramp-down of the per-frame aim speed.
///
/// # Original
/// - Ghidra: `FUN_807c1330` at `0x807C_1330` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807c1330_FUN_807c1330.c`
///
/// # Arguments
/// * `this` - player; speed `+0x724`, step `+0x728`, mode `+0x72C`.
///
/// # Returns
/// Nothing (`f1` holds the `60.0` conversion; no caller consumes it).
///
/// # Safety
/// `this` must expose the three words.
///
/// # Side effects
/// Writes mode `1` to `+0x72C` and `+0x724 / 60.0` to `+0x728`, so the
/// [`update_camera_shake_807c1220`] mode-1 arm subtracts one sixtieth of the current speed per
/// frame and returns to `0.0` after about 60 frames.
///
/// # Confidence
/// high - the `li r0,1` store to `+0x72C`, the `lfs 0x724` / `lfd`+`fsubs` 60.0
/// conversion of the `lha` at `0x808215D8` (= `60`), the `fdivs` and the
/// `stfs 0x728` are literal, as is the `0x807C1220` mode-1 consumer.
pub unsafe fn set_unk_72c_and_unk_728_807c1330(this: usize) {
    let camera = DWCamera::at(this);
    camera.set_unk_72c((1) as i32);
    // observed: `lha 0x98(0x80821540)` = s16 60 at 0x808215D8.
    camera.set_unk_728(camera.unk_724() / 60.0);
}

/// Tests whether `+0x724` is exactly `0.0f32`.
///
/// # Original
/// - Ghidra: `FUN_807c1380` at `0x807C1380` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1380_FUN_807c1380.c`
///
/// # Arguments
/// * `this` - object with the float at `+0x724`.
///
/// # Returns
/// `1` when the field is `0.0`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `fcmpu`, `mfcr` and the `rlwinm` bit extract implement equality
/// against the zero constant at `0x807D0A6C`; the export agrees.
pub unsafe fn check_camera_shake_is_zero_807c1380(this: usize) -> u32 {
    let camera = DWCamera::at(this);
    if camera.unk_724() == 0.0 {
        1
    } else {
        0
    }
}

/// Returns 1 when the boss/level probe fails or the world id is 3 or 5.
///
/// # Original
/// - Ghidra: `FUN_807c13a0` at `0x807C13A0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c13a0_FUN_807c13a0.c`
///
/// # Arguments
/// * `this` - object forwarded unchanged to `0x807C0A80`.
///
/// # Returns
/// `1` when `0x807C0A80(this)` returns 0, or when the byte at `0x8042A24D`
/// equals the word at `0x807D0B40` (=3) or `0x807D0B44` (=5); otherwise `0`.
///
/// # Side effects
/// Calls `0x807C0A80(this)`, which scans the `0x16518`-stride scene records.
///
/// # Safety
/// `this` must be valid for `0x807C0A80`; the scene manager global at
/// `0x8042A18C` must hold a live object.
///
/// # Confidence
/// high - the `beq` guard, the `lbz`/`cmp` pairs and both table words are
/// literal; the caller `rebuild_camera_bounds_box_807bffa0` confirms the single `r3` argument.
pub unsafe fn check_probe_or_excluded_world_807c13a0(this: usize) -> u32 {
    if abi_call1!(crate::platform::rel(0x807C_0A80), this) == 0 {
        return 1;
    }
    let world = platform::read_u8(0x8042_A24D) as u32;
    if world == platform::read_u32(crate::platform::rel(0x807D_0B40)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B44)) {
        return 1;
    }
    0
}

/// Returns 1 when the world id at `0x8042A24D` is 0, 2, 3 or 4.
///
/// # Original
/// - Ghidra: `FUN_807c1410` at `0x807C1410` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1410_FUN_807c1410.c`
///
/// # Arguments
/// * `_this` - unused; the caller (`rebuild_camera_bounds_box_807bffa0`) passes the object in `r3` but
///   the body only reads the global world byte.
///
/// # Returns
/// `1` on a match against any of the four words at `0x807D0B48..0x807D0B54`
/// (0, 2, 3, 4), otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements; the global is always mapped.
///
/// # Confidence
/// high - four `lbz`/`cmp`/`bclr` early-outs and the `4c820020` `bclr` tail are
/// literal.
pub unsafe fn check_world_id_in_set_807c1410(_this: usize) -> u32 {
    let world = platform::read_u8(0x8042_A24D) as u32;
    if world == platform::read_u32(crate::platform::rel(0x807D_0B48)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B4C)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B50)) {
        return 1;
    }
    if world == platform::read_u32(crate::platform::rel(0x807D_0B54)) {
        return 1;
    }
    0
}

/// Tests whether `+0x6A0` equals `3`.
///
/// # Original
/// - Ghidra: `FUN_807c1470` at `0x807C1470` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807c1470_FUN_807c1470.c`
///
/// # Arguments
/// * `this` - object with the state word at `+0x6A0`.
///
/// # Returns
/// `1` when the word is `3`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - `addi -3`, `cntlzw` and `rlwinm 27,5,31` compute `value == 3`;
/// the export's `countLeadingZeros >> 5` agrees.
pub unsafe fn check_aim_state_is_three_807c1470(this: usize) -> u32 {
    let camera = DWCamera::at(this);
    if camera.unk_6a0() == 3 {
        1
    } else {
        0
    }
}
