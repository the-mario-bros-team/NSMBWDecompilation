//! `dCourseSelectGuide_c`: the on-screen button guide of the course select
//! screen, 49 functions.
//!
//! Start at [`s_f_state_id_c_d_course_select_guide_cdestructor`] (its first function). The fields are typed by the
//! [`DCourseSelectGuide`] view of guest memory
//! (`layouts/worldmap/dCourseSelectGuide_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::actor::*;
use crate::game::layouts::WmByteCell;
use crate::world_map::engine::*;
use crate::game::layouts::{DCourseSelectGuide, DInfo, RecDCourseSelectGuideCollectionCoinSetGlobal, RecDCourseSelectGuideCollectionCoinSetInner, RecDCourseSelectGuideCollectionCoinSetPane, RecDCourseSelectGuideCollectionCoinSetRoot, RecDCourseSelectGuideCollectionCoinSetSlotCursor, RecDCourseSelectGuideCollectionCoinSetStateCursor, RecDCourseSelectGuideControllerConnectCheckManager, RecDCourseSelectGuideCourseNumberSetGlobal, RecDCourseSelectGuideCourseNumberSetHidden, RecDCourseSelectGuideCourseNumberSetShown, RecDCourseSelectGuideInitializeStateScrollGuideOnStageAnimeEndCheckPane, RecDCourseSelectGuideRestAlphaDispElement, RecDCourseSelectGuideRestNumberDispRoot, RecDCourseSelectGuideScissorMaskSetRecord, RecDCourseSelectGuideWaKuPosSetPane, RecDCourseSelectGuideWaKuPosSetWidget, RecDCourseSelectGuideWaKuPosSetWidgetCursor};


/// Releases `this` after calling the release-if-positive helper.
///
/// Unlike [`force_in_course_list_t_dtor`], the helper call is unconditional once the object
/// exists: only the free itself depends on `release`. The helper is called
/// with a zero flag, so its own guarded free is skipped in this image.
///
/// # Original
/// - Ghidra: `FUN_80014240` at `0x80014240` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014240_FUN_80014240.c`
///
/// # Arguments
/// * `this` - object pointer, returned unchanged.
/// * `release` - signed release flag; freeing happens only when it is `> 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` for every non-null object, then optionally
/// `0x802B9280(this)`.
///
/// # Safety
/// `this` must be valid for `0x8015F800`; when `release > 0` it must also be
/// a heap object that `0x802B9280` can free.
///
/// # Confidence
/// high - the byte stream shows the cleanup call guarded only by `this != 0`.
pub unsafe fn s_f_state_id_c_d_course_select_guide_cdestructor(this: usize, release: i32) -> usize {
    if this != 0 {
        // observed 0x8001425C..0x80014260.
        let _ = call2(S_STATE_ID_DT, this as u32, 0);
        if release > 0 {
            let _ = call1(FN_802B9280, this as u32);
        }
    }
    this
}
}

pub use from_path::*;

/// The functions that came from `src/game/path.rs`.
mod from_path {
    use crate::game::path::*;
    use crate::game::layouts::GlobPlayerBitTable8042b170;
    use crate::game::layouts::RecDCourseSelectGuideControllerConnectCheckSource;
    use crate::game::layouts::RecDCourseSelectGuideCtorBase;
    use crate::game::layouts::WmWordCell;
    use crate::game::layouts::RecDCourseSelectGuideControllerConnectCheckManager;
    use crate::game::layouts::RecDCourseSelectGuideRestAlphaDispElement;
    use crate::game::layouts::RecDCourseSelectGuideScissorMaskSetRecord;
    use crate::game::layouts::DInfo;
use crate::game::layouts::{DCourseSelectGuide};
use crate::world_map::engine::*;


// ===========================================================================
// 5. Course-select cursor object lifecycle
//
// `0x8000FC30` constructs one object with eight embedded 0x24-byte slots at
// +0x1A0..+0x368. The eight small bodies after it are its deleting-destructor
// family: each returns the pointer unchanged and frees it only when the signed
// second argument is positive.
// ===========================================================================

/// Builds the course-select cursor object and registers it as the singleton.
///
/// The object starts with vtable `0x802FEA28` and a shared base at `+8`. Eight
/// slots are then installed at the offsets in [`CURSOR_SLOT_BASES`]; each slot
/// receives four vtable words, a back-pointer to the owner, a zero word and a
/// call to `0x8015FC90`, after which the slot's first word is replaced by
/// `0x802FEA38`. The body ends by clearing `+0x435` and storing the object in
/// `r13-0x5A84`. The original emits the eight blocks unrolled; the loop below
/// preserves their order and every store.
///
/// # Original
/// - Ghidra: `FUN_8000FC30` at `0x8000FC30` (540 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000fc30_FUN_8000fc30.c`
///
/// # Arguments
/// * `this` - object storage supplied by the caller; the body does not
///   allocate it.
///
/// # Returns
/// Nothing. The original leaves `this` in `r3` for the C++ constructor
/// convention, but Ghidra declares a `void` function.
///
/// # Side effects
/// Writes the object header, every slot field, one byte and the singleton
/// pointer; calls `0x800C8950` once and `0x8015FC90` eight times.
///
/// # Safety
/// `this` must be writable for at least `0x436` bytes and the descriptor
/// objects passed to `0x8015FC90` must be acceptable to it.
///
/// # Confidence
/// high - all offsets and data addresses were checked against the raw
/// instruction words; only the slot object type is inferred.
pub unsafe fn d_course_select_guide_ctor(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    // observed 0x8000FC44..0x8000FC58: install the first vtable, then
    // `0x800C8950(this + 8)`.
    platform::write_u32(this, VTABLE_CURSOR);
    call1(LYT_BASE_CT, (this + 8) as u32);

    // observed 0x8000FC84..0x8000FE24: eight identical slot installations.
    for (i, &slot_base) in CURSOR_SLOT_BASES.iter().enumerate() {
        let base = this + slot_base;
        platform::write_u32(base, VTABLE_CURSOR_SLOT_A);
        RecDCourseSelectGuideCtorBase::at(base).set_unk_4(VTABLE_CURSOR_SLOT_B);
        RecDCourseSelectGuideCtorBase::at(base).set_unk_8(VTABLE_CURSOR_SLOT_C);
        RecDCourseSelectGuideCtorBase::at(base).set_unk_c(VTABLE_CURSOR_SLOT_D);
        RecDCourseSelectGuideCtorBase::at(base).set_unk_10(this as u32);
        RecDCourseSelectGuideCtorBase::at(base).set_unk_14(0);
        call4(
            S_STATE_METHOD_USR_FI_CT,
            (base + 0x18) as u32,
            (base + 4) as u32,
            (base + 8) as u32,
            CURSOR_SLOT_DESCRIPTORS[i],
        );
        platform::write_u32(base, VTABLE_CURSOR_ALT);
    }

    // observed 0x8000FE30..0x8000FE34: clear the flag byte and publish the
    // singleton at r13-0x5A84.
    guide.set_unk_435(0);
    platform::write_u32(G_CURSOR_OBJECT, this as u32);
}

/// Deleting destructor: frees the object when the signed flag is positive and
/// returns the pointer unchanged.
///
/// # Original
/// - Ghidra: `FUN_8000FFF0` at `0x8000FFF0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8000fff0_FUN_8000fff0.c`
///
/// # Arguments
/// * `this` - object pointer; may be null.
/// * `release` - signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` on the guarded path.
///
/// # Safety
/// Same contract as [`s_state_id_chk_if_dtor`].
///
/// # Confidence
/// high - byte-identical to [`s_state_id_chk_if_dtor`].
pub unsafe fn s_f_state_c_d_course_select_guide_cdestructor(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        call1(FN_802B9280, this as u32);
    }
    this
}

/// Deleting destructor: frees the object when the signed flag is positive and
/// returns the pointer unchanged.
///
/// # Original
/// - Ghidra: `FUN_80010030` at `0x80010030` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80010030_FUN_80010030.c`
///
/// # Arguments
/// * `this` - object pointer; may be null.
/// * `release` - signed flag; freeing happens only when `release > 0`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` on the guarded path.
///
/// # Safety
/// Same contract as [`s_state_id_chk_if_dtor`].
///
/// # Confidence
/// high - byte-identical to [`s_state_id_chk_if_dtor`].
pub unsafe fn s_f_state_fct_c_d_course_select_guide_cdestructor(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        call1(FN_802B9280, this as u32);
    }
    this
}

// ===========================================================================
// 6. Course-select cursor state writers
//
// Every function below addresses the same object built by [`d_course_select_guide_ctor`]:
// `+0x08` is the shared base, `+0x1A0`/`+0x1DC`/`+0x218` are the slot objects,
// and `+0x434..+0x44E` are per-player state bytes. The slot virtual method at
// `+0x18` receives `(slot, descriptor)`; the descriptor constants at
// `0x803516B8..0x803518F8` are runtime-filled and select the visible or
// alternate state.
// ===========================================================================

/// Computes and stores the cursor transform fields at `+0x98..+0xA8`.
///
/// When the bool query `0x801DD1D0` returns zero, the x field is derived from
/// the player count: `0.5 * (count - 330.0)`, while the y/z extents become
/// `640.0`/`330.0`. Otherwise all four floats stay at `0.0`. The last byte is
/// set to `1` on the computed path and `0` otherwise.
///
/// # Original
/// - Ghidra: `FUN_800105C0` at `0x800105C0` (196 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800105c0_FUN_800105c0.c`
///
/// # Arguments
/// * `this` - cursor object; `+0x98..+0xA8` are written.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads the global player record and calls `0x801DD1D0`; writes five fields.
///
/// # Safety
/// `[0x8042A480]` must point at a readable record whose first word points at a
/// structure with a readable `u16` at `+6`.
///
/// # Confidence
/// high for the arithmetic (the constants at `0x8042B154..0x8042B160` were
/// read from the image); medium for the player-record meaning.
pub unsafe fn d_course_select_guide_scissor_mask_set(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    // observed 0x800105C8..0x800105EC: the four floats start at 0.0 and the
    // flag byte starts at 0.
    let zero = read_f32(F32_ZERO_8042B154);
    let mut local_24 = zero;
    let mut local_20 = zero;
    let mut local_1c = zero;

    // observed 0x800105F0: `bl 0x800B54B0`, a tail thunk to 0x801DD1D0.
    let computed = call0_r(FN_801DD1D0) == 0;

    if computed {
        // observed 0x800105FC..0x80010644: `u16` count at `[[r13-0x5200]]+6`,
        // then `0.5 * (count - 330.0)` and the 640.0/330.0 extents.
        let players = platform::read_u32(G_CURSOR_PLAYERS) as usize;
        let record = platform::read_u32(players) as usize;
        let count = RecDCourseSelectGuideScissorMaskSetRecord::at(record).unk_6() as f32;
        local_20 = read_f32(F32_640_8042B160);
        local_1c = read_f32(F32_330_8042B15C);
        local_24 = read_f32(F32_HALF_8042B158) * (count - local_1c);
    }

    // observed 0x8001065C..0x8001066C: store the four floats and the flag.
    guide.set_unk_98(zero);
    guide.set_unk_9c(local_24);
    guide.set_unk_a0(local_20);
    guide.set_unk_a4(local_1c);
    guide.set_unk_a8(computed as u8);
}

/// Advances or backs the cursor position by 20 and mirrors it into eight
/// element bytes.
///
/// If `+0x430` is zero the position moves down by 20 and clamps at 0;
/// otherwise it moves up by 20 and clamps at 255. The resulting byte is then
/// written to `+0xB8` of the eight objects at `+0x384`, `+0x3F0`, `+0x388`,
/// `+0x3F4`, `+0x38C`, `+0x3F8`, `+0x390` and `+0x3FC`.
///
/// # Original
/// - Ghidra: `FUN_800108C0` at `0x800108C0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800108c0_FUN_800108c0.c`
///
/// # Arguments
/// * `this` - cursor object.
///
/// # Returns
/// Nothing; returns early when `+0x42C` already equals `+0x430`.
///
/// # Side effects
/// One word store at `+0x42C`, eight byte stores through the element pointers.
/// The original emits the eight `stb` groups individually; the loop preserves
/// their order.
///
/// # Safety
/// Each element pointer read from `+0x384..+0x3FC` must be valid up to
/// `+0xB8`.
///
/// # Confidence
/// high - the signed clamps and all eight offsets are explicit in the
/// instructions.
pub unsafe fn d_course_select_guide_rest_alpha_disp(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    let current = guide.unk_42c();
    let target = guide.unk_430();
    if current == target {
        return;
    }

    // observed 0x800108D0..0x80010904: two signed clamp directions.
    let new_value = if target == 0 {
        (current - 20).max(0)
    } else {
        (current + 20).min(255)
    };
    guide.set_unk_42c(new_value);

    // observed 0x80010908..0x80010948: eight `stb ...,0xB8(...)`.
    let byte = new_value as u8;
    for &offset in &[0x384usize, 0x3F0, 0x388, 0x3F4, 0x38C, 0x3F8, 0x390, 0x3FC] {
        let element = WmWordCell::at(this + DCourseSelectGuide::OFFSET_UNK_0 + offset).value() as usize;
        RecDCourseSelectGuideRestAlphaDispElement::at(element).set_unk_b8(byte);
    }
}

/// Tests whether player `index` is present in the cursor bit mask at `+0x434`.
///
/// The mask table at `0x8042B170` is `{1, 2, 4, 8}`. The original computes
/// `(-(mask & bit) | (mask & bit)) >> 31`, which is 1 exactly when the AND is
/// non-zero.
///
/// # Original
/// - Ghidra: `FUN_80010F40` at `0x80010F40` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80010f40_FUN_80010f40.c`
///
/// # Arguments
/// * `this` - cursor object with the bit mask at `+0x434`.
/// * `index` - player slot, observed as 0..3. No bounds check exists in the
///   original.
///
/// # Returns
/// `1` when the player bit is set, `0` otherwise.
///
/// # Side effects
/// None beyond reads.
///
/// # Safety
/// `index` must be 0..3 so the table read stays inside the four-byte mask.
///
/// # Confidence
/// high - the table bytes and the neg/or/sign-bit sequence were checked in the
/// image.
pub unsafe fn d_course_select_guide_is_arrow_disp_request(this: usize, index: u32) -> u32 {
    let guide = DCourseSelectGuide::at(this);
    let bit = GlobPlayerBitTable8042b170::at(PLAYER_BIT_TABLE_8042B170).unk_0(index as usize);
    let present = guide.unk_434() & bit;
    (present != 0) as u32
}

/// Shows or hides the first cursor slot according to the `+0x437` flag.
///
/// When the flag is clear the function asks `0x800C9610` whether element 2 is
/// present and, if not, sends descriptor `0x80351738` to the slot's virtual
/// method. When the flag is set it hides element 2 first and then sends
/// descriptor `0x80351778`.
///
/// # Original
/// - Ghidra: `FUN_80011020` at `0x80011020` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011020_FUN_80011020.c`
///
/// # Arguments
/// * `this` - cursor object; the first slot starts at `+0x1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x800C9490`/`0x800C9610` and always calls the slot virtual method
/// at `+0x18` on one path.
///
/// # Safety
/// `+0x1A0` must be a valid slot object whose vtable has a callable `+0x18`
/// entry.
///
/// # Confidence
/// high - the branch order and both descriptor addresses are explicit.
pub unsafe fn d_course_select_guide_execute_state_world_course_on_stage_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_437() == 0 {
        if call2(LYT_BASE_IS_ANIME, (this + 8) as u32, 2) == 0 {
            vslot_call2((this + 0x1A0) as u32, 0x18, CURSOR_DESC_80351738);
        }
    } else {
        call2(LYT_BASE_ANIME_END_SETUP, (this + 8) as u32, 2);
        vslot_call2((this + 0x1A0) as u32, 0x18, CURSOR_DESC_80351778);
    }
}

/// Marks the first cursor slot ready and resets its state.
///
/// # Original
/// - Ghidra: `FUN_80011120` at `0x80011120` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011120_FUN_80011120.c`
///
/// # Arguments
/// * `this` - cursor object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets bytes `+0x449 = 1` and `+0x437 = 0`; calls
/// `0x800C9490(this+8, 5)` and `0x800C92F0(this+8, 8, 0)`.
///
/// # Safety
/// `this` must be valid through `+0x449`.
///
/// # Confidence
/// high - four stores/calls, all operands explicit.
pub unsafe fn d_course_select_guide_initialize_state_world_course_exit_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    guide.set_unk_449(1);
    guide.set_unk_437(0);
    call2(LYT_BASE_ANIME_END_SETUP, (this + 8) as u32, 5);
    call3(LYT_BASE_ANIME_START_SETUP, (this + 8) as u32, 8, 0);
}

/// Shows or hides the first cursor slot according to the `+0x436` flag.
///
/// When the flag is clear the function clears `+0x438` and sends descriptor
/// `0x803516B8` after confirming element 8 is absent; when set it hides
/// element 8 and sends `0x803516F8`.
///
/// # Original
/// - Ghidra: `FUN_80011180` at `0x80011180` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011180_FUN_80011180.c`
///
/// # Arguments
/// * `this` - cursor object; the first slot starts at `+0x1A0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x800C9490`/`0x800C9610`; writes `+0x438`; calls the slot
/// virtual method at `+0x18`.
///
/// # Safety
/// `+0x1A0` must be a valid slot object with a callable `+0x18` entry.
///
/// # Confidence
/// high - the flag, the element index and both descriptors are explicit.
pub unsafe fn d_course_select_guide_execute_state_world_course_exit_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_436() == 0 {
        if call2(LYT_BASE_IS_ANIME, (this + 8) as u32, 8) == 0 {
            guide.set_unk_438(0);
            vslot_call2((this + 0x1A0) as u32, 0x18, CURSOR_DESC_803516B8);
        }
    } else {
        call2(LYT_BASE_ANIME_END_SETUP, (this + 8) as u32, 8);
        vslot_call2((this + 0x1A0) as u32, 0x18, CURSOR_DESC_803516F8);
    }
}

/// Clears the group flag and applies the `+0x43D` state to elements 0 and 1.
///
/// # Original
/// - Ghidra: `FUN_800112C0` at `0x800112C0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800112c0_FUN_800112c0.c`
///
/// # Arguments
/// * `this` - cursor object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x43A = 0`; calls `0x800C92F0(this+8, 0, +0x43D)` and the same
/// for element 1.
///
/// # Safety
/// `this` must be valid through `+0x43D`.
///
/// # Confidence
/// high - both calls and the stored value are explicit.
pub unsafe fn d_course_select_guide_initialize_state_guide_on_stage_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    guide.set_unk_43a(0);
    // observed 0x800112E0 and 0x800112EC: the byte is loaded again before the
    // second call, so it is re-read here as well.
    call3(
        LYT_BASE_ANIME_START_SETUP,
        (this + 8) as u32,
        0,
        guide.unk_43d() as u32,
    );
    call3(
        LYT_BASE_ANIME_START_SETUP,
        (this + 8) as u32,
        1,
        guide.unk_43d() as u32,
    );
}

/// Shows or hides the second cursor slot according to the `+0x43B` flag.
///
/// # Original
/// - Ghidra: `FUN_80011310` at `0x80011310` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011310_FUN_80011310.c`
///
/// # Arguments
/// * `this` - cursor object; the second slot starts at `+0x1DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9490`/`0x800C9610` on elements 0 and 1 and sends descriptor
/// `0x80351838` or `0x80351878` to the slot virtual method at `+0x18`.
///
/// # Safety
/// `+0x1DC` must be a valid slot object with a callable `+0x18` entry.
///
/// # Confidence
/// high - the two-element test and both descriptors are explicit.
pub unsafe fn d_course_select_guide_execute_state_guide_on_stage_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_43b() == 0 {
        if call2(LYT_BASE_IS_ANIME, (this + 8) as u32, 0) == 0 {
            if call2(LYT_BASE_IS_ANIME, (this + 8) as u32, 1) == 0 {
                vslot_call2((this + 0x1DC) as u32, 0x18, CURSOR_DESC_80351838);
            }
        }
    } else {
        call2(LYT_BASE_ANIME_END_SETUP, (this + 8) as u32, 0);
        call2(LYT_BASE_ANIME_END_SETUP, (this + 8) as u32, 1);
        vslot_call2((this + 0x1DC) as u32, 0x18, CURSOR_DESC_80351878);
    }
}

/// Shows cursor elements 3 and 4.
///
/// # Original
/// - Ghidra: `FUN_800113E0` at `0x800113E0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800113e0_FUN_800113e0.c`
///
/// # Arguments
/// * `this` - cursor object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9380(this+8, 3)` and `0x800C9380(this+8, 4)`.
///
/// # Safety
/// `this+8` must be the shared cursor base expected by `0x800C9380`.
///
/// # Confidence
/// high - two calls, two literal indices.
pub unsafe fn d_course_select_guide_initialize_state_guide_disp(this: usize) {
    call2(LYT_BASE_LOOP_ANIME_START_SETUP, (this + 8) as u32, 3);
    call2(LYT_BASE_LOOP_ANIME_START_SETUP, (this + 8) as u32, 4);
}

/// Clears the second group flag and resets elements 3, 4, 6 and 7.
///
/// # Original
/// - Ghidra: `FUN_80011470` at `0x80011470` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011470_FUN_80011470.c`
///
/// # Arguments
/// * `this` - cursor object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x43B = 0`; calls `0x800C9490` for 3 and 4, then
/// `0x800C92F0` for 6 and 7 with zero.
///
/// # Safety
/// `this+8` must be the shared cursor base expected by both callees.
///
/// # Confidence
/// high - four calls and the cleared byte are explicit.
pub unsafe fn d_course_select_guide_initialize_state_guide_exit_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    guide.set_unk_43b(0);
    call2(LYT_BASE_ANIME_END_SETUP, (this + 8) as u32, 3);
    call2(LYT_BASE_ANIME_END_SETUP, (this + 8) as u32, 4);
    call3(LYT_BASE_ANIME_START_SETUP, (this + 8) as u32, 6, 0);
    call3(LYT_BASE_ANIME_START_SETUP, (this + 8) as u32, 7, 0);
}

/// Shows or hides the second cursor slot according to the `+0x43A` flag.
///
/// # Original
/// - Ghidra: `FUN_800114E0` at `0x800114E0` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800114e0_FUN_800114e0.c`
///
/// # Arguments
/// * `this` - cursor object; the second slot starts at `+0x1DC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9490`/`0x800C9610` on elements 6 and 7; writes `+0x43C` on
/// the normal path; sends descriptor `0x803517B8` or `0x803517F8` to the slot
/// virtual method at `+0x18`.
///
/// # Safety
/// `+0x1DC` must be a valid slot object with a callable `+0x18` entry.
///
/// # Confidence
/// high - both element tests and both descriptors are explicit.
pub unsafe fn d_course_select_guide_execute_state_guide_exit_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_43a() == 0 {
        if call2(LYT_BASE_IS_ANIME, (this + 8) as u32, 6) == 0 {
            if call2(LYT_BASE_IS_ANIME, (this + 8) as u32, 7) == 0 {
                guide.set_unk_43c(0);
                vslot_call2((this + 0x1DC) as u32, 0x18, CURSOR_DESC_803517B8);
            }
        }
    } else {
        call2(LYT_BASE_ANIME_END_SETUP, (this + 8) as u32, 6);
        call2(LYT_BASE_ANIME_END_SETUP, (this + 8) as u32, 7);
        vslot_call2((this + 0x1DC) as u32, 0x18, CURSOR_DESC_803517F8);
    }
}

/// Shows the third cursor slot when the group is ready and player 0 is absent
/// or another member is present.
///
/// # Original
/// - Ghidra: `FUN_800115C0` at `0x800115C0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800115c0_FUN_800115c0.c`
///
/// # Arguments
/// * `this` - cursor object; the third slot starts at `+0x218`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`d_course_select_guide_is_arrow_disp_request`] only when `+0x43F` is zero; on the accepted path
/// sends descriptor `0x803518F8` to the slot virtual method at `+0x18`.
///
/// # Safety
/// `+0x218` must be a valid slot object with a callable `+0x18` entry.
///
/// # Confidence
/// high - the short-circuit order is visible in the instructions.
pub unsafe fn d_course_select_guide_execute_state_up_on_stage_wait(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_43f() == 0 {
        // observed 0x800115E4..0x800115F8: the `||` short-circuits, so the
        // `+0x43E` byte is read only when player 0 is absent.
        let show = d_course_select_guide_is_arrow_disp_request(this, 0) != 0 || guide.unk_43e() != 0;
        if show {
            vslot_call2((this + 0x218) as u32, 0x18, CURSOR_DESC_803518F8);
        }
    }
}

/// Mirrors the selected course id into `+0x404` and restarts two cursor
/// animations when it changes.
///
/// The new id is read from `[[r13-0x5730]+4]+8`. On a change the body stores
/// it at `+0x404`, reads a frame stamp from `0x800CDC60`, sets the course-state
/// byte `+0x3D9` to `id != 0`, and calls `0x800C9A60` for the two panes at
/// `+0x3CC` and `+0x3D0` with actions `0x0A`/`0x0E` (depending on `+0x445`)
/// and `0x0F`.
///
/// # Original
/// - Ghidra: `FUN_800126A0` at `0x800126A0` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800126a0_FUN_800126a0.c`
///
/// # Arguments
/// * `this` - cursor object.
///
/// # Returns
/// Nothing; returns early when the id is unchanged.
///
/// # Side effects
/// Writes `+0x404`, the global `+0x3D9` byte, and starts two pane animations.
///
/// # Safety
/// `[0x80429F50]` and its `+4` pointer must be readable, and both pane
/// pointers at `+0x3CC`/`+0x3D0` must be valid animation targets.
///
/// # Confidence
/// high - the id comparison, branch order and all five call arguments were
/// checked in the instructions.
pub unsafe fn d_course_select_guide_controller_connect_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    let manager = platform::read_u32(G_COURSE_MANAGER) as usize;
    let source = RecDCourseSelectGuideControllerConnectCheckManager::at(manager).unk_4() as usize;
    let course_id = RecDCourseSelectGuideControllerConnectCheckSource::at(source).unk_8();

    if course_id != guide.unk_404() {
        guide.set_unk_404(course_id);

        // observed 0x800126D4: the stamp helper ignores r3 and returns the
        // global frame counter.
        let stamp = call0_r(D_MESSAGE_GET_MES_RES);
        let state = platform::read_u32(G_COURSE_STATE) as usize;
        let info = DInfo::at(state);
        info.set_unk_3d9((course_id != 0) as u8);

        // observed 0x800126F4..0x80012754: `+0x445 == 0` selects action 10,
        // otherwise action 14; the second pane always uses action 15.
        let action = if guide.unk_445() == 0 {
            0x0A
        } else {
            0x0E
        };
        call5(LYT_TEXT_BOX_SET_MESSAGE, guide.unk_3cc(), stamp, 4, action, 0);
        call5(LYT_TEXT_BOX_SET_MESSAGE, guide.unk_3d0(), stamp, 4, 0x0F, 0);
    }
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::ui::hud::*;
    use crate::game::layouts::GlobTablePanelChannels;
    use crate::game::layouts::GlobTablePanelMessageCodes;
    use crate::game::layouts::GlobTablePanelMessagePanes;
    use crate::game::layouts::GlobTablePanelPanes;
    use crate::game::layouts::GlobTablePanelStates;
    use crate::game::layouts::RecDCourseSelectGuideCollectionCoinSetOuter;
    use crate::game::layouts::WmWordCell;
    use crate::game::layouts::RecDCourseSelectGuideWaKuPosSetRoot;
    use crate::game::layouts::RecDCourseSelectGuideCollectionCoinSetGlobal;
    use crate::game::layouts::RecDCourseSelectGuideCollectionCoinSetInner;
    use crate::game::layouts::RecDCourseSelectGuideCollectionCoinSetPane;
    use crate::game::layouts::RecDCourseSelectGuideCollectionCoinSetRoot;
    use crate::game::layouts::RecDCourseSelectGuideCourseNumberSetGlobal;
    use crate::game::layouts::RecDCourseSelectGuideInitializeStateScrollGuideOnStageAnimeEndCheckPane;
    use crate::game::layouts::RecDCourseSelectGuideRestNumberDispRoot;
    use crate::game::layouts::RecDCourseSelectGuideWaKuPosSetWidget;
    use crate::game::layouts::RecDCourseSelectGuideCollectionCoinSetSlotCursor;
    use crate::game::layouts::RecDCourseSelectGuideCollectionCoinSetStateCursor;
    use crate::game::layouts::RecDCourseSelectGuideCourseNumberSetHidden;
    use crate::game::layouts::RecDCourseSelectGuideCourseNumberSetShown;
    use crate::game::layouts::RecDCourseSelectGuideWaKuPosSetPane;
    use crate::game::layouts::RecDCourseSelectGuideWaKuPosSetWidgetCursor;
use crate::world_map::engine::*;
use crate::game::layouts::{DCourseSelectGuide};


/// Shows or hides the first player's panel and sends the matching descriptor.
///
/// When player 0 is absent, or the suppress flag `+0x43F` is set, animation
/// `0xB` is stopped and the hidden descriptor `0x80351978` is sent. Otherwise,
/// when animations `0xB` and `0` have both finished, the ready descriptor
/// `0x80351938` is sent.
///
/// # Original
/// - Ghidra: `FUN_80011660` at `0x80011660` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011660_FUN_80011660.c`
///
/// # Arguments
/// - `this`: four-player panel scene, layout at `+8`, widget 0 at `+0x218`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May stop one animation, start none, and call virtual slot `+0x18` on
/// `+0x218` at most once.
///
/// # Safety
/// `+0x218` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - the guard, both animation indices and both descriptors are literal.
pub unsafe fn d_course_select_guide_execute_state_up_on_stage_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if !player_slot_present(this, 0) || guide.unk_43f() != 0 {
        platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 0xB);
        notify_widget(this, 0x218, DESC_80351978);
    } else if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0xB) == 0
        && platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0) == 0
    {
        notify_widget(this, 0x218, DESC_80351938);
    }
}

/// Sends the hidden descriptor for the first player's panel.
///
/// The panel is treated as hidden when player 0 is absent or `+0x43F` is set;
/// in that case animation `0xB` is left alone and only the notification is
/// sent.
///
/// # Original
/// - Ghidra: `FUN_80011740` at `0x80011740` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011740_FUN_80011740.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x218` with `0x80351978` when hidden.
///
/// # Safety
/// `+0x218` must be a live widget object.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn d_course_select_guide_execute_state_up_disp(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if !player_slot_present(this, 0) || guide.unk_43f() != 0 {
        notify_widget(this, 0x218, DESC_80351978);
    }
}

/// Marks the first panel's slide-in and starts its animation.
///
/// Stores `1` at `+0x44A`, stops animation `0xF` and starts animation `0x13`
/// with a zero value.
///
/// # Original
/// - Ghidra: `FUN_800117b0` at `0x800117B0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800117b0_FUN_800117b0.c`
///
/// # Arguments
/// - `this`: four-player panel scene, layout at `+8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the marker byte and changes two layout animation states.
///
/// # Safety
/// `+8` must be a live layout object.
///
/// # Confidence
/// high - the marker offset and both animation indices are literal.
pub unsafe fn d_course_select_guide_initialize_state_up_exit_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    guide.set_unk_44a(1);
    platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 0xF);
    platform::call3(LYT_BASE_ANIME_START_SETUP, p32(this + 8), 0x13, 0);
}

/// Sends the first panel's slide-in or waiting descriptor.
///
/// With player 0 absent the widget is told the slide-in is waiting only when
/// animation `0x13` has finished; with player 0 present the other descriptor is
/// sent unconditionally.
///
/// # Original
/// - Ghidra: `FUN_80011800` at `0x80011800` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011800_FUN_80011800.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call virtual slot `+0x18` on `+0x218`.
///
/// # Safety
/// `+0x218` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - both branches, the animation index and both descriptors are literal.
pub unsafe fn d_course_select_guide_execute_state_up_exit_anime_end_check(this: usize) {
    if !player_slot_present(this, 0) {
        if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0x13) == 0 {
            notify_widget(this, 0x218, DESC_803518B8);
        }
    } else {
        notify_widget(this, 0x218, DESC_803518F8);
    }
}

/// Notifies the second widget when the next player becomes active.
///
/// The notification is sent only when the suppress flag `+0x43F` is clear and
/// either player 1 is present or the force flag `+0x43E` is set.
///
/// # Original
/// - Ghidra: `FUN_800118b0` at `0x800118B0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800118b0_FUN_800118b0.c`
///
/// # Arguments
/// - `this`: four-player panel scene, widget 1 at `+0x254`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x254` with `0x803519F8`.
///
/// # Safety
/// `+0x254` must be a live widget object.
///
/// # Confidence
/// high - the compound guard and the descriptor are literal; the flag roles
/// are inferred from the surrounding bodies.
pub unsafe fn d_course_select_guide_execute_state_down_on_stage_wait(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_43f() == 0
        && (player_slot_present(this, 1) || guide.unk_43e() != 0)
    {
        notify_widget(this, 0x254, DESC_803519F8);
    }
}

/// Shows or hides the second player's panel and sends the matching descriptor.
///
/// When player 1 is absent, or `+0x43F` is set, animation `0xC` is stopped and
/// the hidden descriptor is sent. Otherwise, when animation `0xC` has finished,
/// the ready descriptor `0x80351A38` is sent.
///
/// # Original
/// - Ghidra: `FUN_80011950` at `0x80011950` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011950_FUN_80011950.c`
///
/// # Arguments
/// - `this`: four-player panel scene, widget 1 at `+0x254`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May stop one animation and may call virtual slot `+0x18` on `+0x254`.
///
/// # Safety
/// `+0x254` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - the guard, animation index and both descriptors are literal.
pub unsafe fn d_course_select_guide_execute_state_down_on_stage_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if !player_slot_present(this, 1) || guide.unk_43f() != 0 {
        platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 0xC);
        notify_widget(this, 0x254, DESC_80351A78);
    } else if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0xC) == 0 {
        notify_widget(this, 0x254, DESC_80351A38);
    }
}

/// Sends the hidden descriptor for the second player's panel.
///
/// # Original
/// - Ghidra: `FUN_80011a10` at `0x80011A10` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011a10_FUN_80011a10.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x254` when player 1 is absent or `+0x43F`
/// is set.
///
/// # Safety
/// `+0x254` must be a live widget object.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn d_course_select_guide_execute_state_down_disp(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if !player_slot_present(this, 1) || guide.unk_43f() != 0 {
        notify_widget(this, 0x254, DESC_80351A78);
    }
}

/// Marks the second panel's slide-in and starts its animation.
///
/// Stores `1` at `+0x44B`, stops animation `0x10` and starts animation `0x14`.
///
/// # Original
/// - Ghidra: `FUN_80011a80` at `0x80011A80` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011a80_FUN_80011a80.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the marker byte and changes two layout animation states.
///
/// # Safety
/// `+8` must be a live layout object.
///
/// # Confidence
/// high - the marker offset and both indices are literal.
pub unsafe fn d_course_select_guide_initialize_state_down_exit_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    guide.set_unk_44b(1);
    platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 0x10);
    platform::call3(LYT_BASE_ANIME_START_SETUP, p32(this + 8), 0x14, 0);
}

/// Sends the second panel's slide-in or waiting descriptor.
///
/// # Original
/// - Ghidra: `FUN_80011ad0` at `0x80011AD0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011ad0_FUN_80011ad0.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call virtual slot `+0x18` on `+0x254`.
///
/// # Safety
/// `+0x254` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - both branches, the animation index and both descriptors are literal.
pub unsafe fn d_course_select_guide_execute_state_down_exit_anime_end_check(this: usize) {
    if !player_slot_present(this, 1) {
        if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0x14) == 0 {
            notify_widget(this, 0x254, DESC_803519B8);
        }
    } else {
        notify_widget(this, 0x254, DESC_803519F8);
    }
}

/// Notifies the third widget when the next player becomes active.
///
/// # Original
/// - Ghidra: `FUN_80011b80` at `0x80011B80` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011b80_FUN_80011b80.c`
///
/// # Arguments
/// - `this`: four-player panel scene, widget 2 at `+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x290` with `0x80351AF8`.
///
/// # Safety
/// `+0x290` must be a live widget object.
///
/// # Confidence
/// high - the compound guard and the descriptor are literal.
pub unsafe fn d_course_select_guide_execute_state_left_on_stage_wait(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_43f() == 0
        && (player_slot_present(this, 2) || guide.unk_43e() != 0)
    {
        notify_widget(this, 0x290, DESC_80351AF8);
    }
}

/// Shows or hides the third player's panel and sends the matching descriptor.
///
/// # Original
/// - Ghidra: `FUN_80011c20` at `0x80011C20` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011c20_FUN_80011c20.c`
///
/// # Arguments
/// - `this`: four-player panel scene, widget 2 at `+0x290`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May stop animation `0xA` and may call virtual slot `+0x18` on `+0x290`.
///
/// # Safety
/// `+0x290` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - the guard, animation index and both descriptors are literal.
pub unsafe fn d_course_select_guide_execute_state_left_on_stage_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if !player_slot_present(this, 2) || guide.unk_43f() != 0 {
        platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 0xA);
        notify_widget(this, 0x290, DESC_80351B78);
    } else if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0xA) == 0 {
        notify_widget(this, 0x290, DESC_80351B38);
    }
}

/// Sends the hidden descriptor for the third player's panel.
///
/// # Original
/// - Ghidra: `FUN_80011ce0` at `0x80011CE0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011ce0_FUN_80011ce0.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x290` when player 2 is absent or `+0x43F`
/// is set.
///
/// # Safety
/// `+0x290` must be a live widget object.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn d_course_select_guide_execute_state_left_disp(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if !player_slot_present(this, 2) || guide.unk_43f() != 0 {
        notify_widget(this, 0x290, DESC_80351B78);
    }
}

/// Marks the third panel's slide-in and starts its animation.
///
/// Stores `1` at `+0x44C`, stops animation `0xE` and starts animation `0x12`.
///
/// # Original
/// - Ghidra: `FUN_80011d50` at `0x80011D50` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011d50_FUN_80011d50.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the marker byte and changes two layout animation states.
///
/// # Safety
/// `+8` must be a live layout object.
///
/// # Confidence
/// high - the marker offset and both indices are literal.
pub unsafe fn d_course_select_guide_initialize_state_left_exit_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    guide.set_unk_44c(1);
    platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 0xE);
    platform::call3(LYT_BASE_ANIME_START_SETUP, p32(this + 8), 0x12, 0);
}

/// Sends the third panel's slide-in or waiting descriptor.
///
/// # Original
/// - Ghidra: `FUN_80011da0` at `0x80011DA0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011da0_FUN_80011da0.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call virtual slot `+0x18` on `+0x290`.
///
/// # Safety
/// `+0x290` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - both branches, the animation index and both descriptors are literal.
pub unsafe fn d_course_select_guide_execute_state_left_exit_anime_end_check(this: usize) {
    if !player_slot_present(this, 2) {
        if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0x12) == 0 {
            notify_widget(this, 0x290, DESC_80351AB8);
        }
    } else {
        notify_widget(this, 0x290, DESC_80351AF8);
    }
}

/// Notifies the fourth widget when the next player becomes active.
///
/// # Original
/// - Ghidra: `FUN_80011e50` at `0x80011E50` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011e50_FUN_80011e50.c`
///
/// # Arguments
/// - `this`: four-player panel scene, widget 3 at `+0x2CC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x2CC` with `0x80351BF8`.
///
/// # Safety
/// `+0x2CC` must be a live widget object.
///
/// # Confidence
/// high - the compound guard and the descriptor are literal.
pub unsafe fn d_course_select_guide_execute_state_right_on_stage_wait(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_43f() == 0
        && (player_slot_present(this, 3) || guide.unk_43e() != 0)
    {
        notify_widget(this, 0x2CC, DESC_80351BF8);
    }
}

/// Shows or hides the fourth player's panel and sends the matching descriptor.
///
/// # Original
/// - Ghidra: `FUN_80011ef0` at `0x80011EF0` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011ef0_FUN_80011ef0.c`
///
/// # Arguments
/// - `this`: four-player panel scene, widget 3 at `+0x2CC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May stop animation `9` and may call virtual slot `+0x18` on `+0x2CC`.
///
/// # Safety
/// `+0x2CC` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - the guard, animation index and both descriptors are literal.
pub unsafe fn d_course_select_guide_execute_state_right_on_stage_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if !player_slot_present(this, 3) || guide.unk_43f() != 0 {
        platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 9);
        notify_widget(this, 0x2CC, DESC_80351C78);
    } else if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 9) == 0 {
        notify_widget(this, 0x2CC, DESC_80351C38);
    }
}

/// Sends the hidden descriptor for the fourth player's panel.
///
/// # Original
/// - Ghidra: `FUN_80011fb0` at `0x80011FB0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80011fb0_FUN_80011fb0.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x2CC` when player 3 is absent or `+0x43F`
/// is set.
///
/// # Safety
/// `+0x2CC` must be a live widget object.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn d_course_select_guide_execute_state_right_disp(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if !player_slot_present(this, 3) || guide.unk_43f() != 0 {
        notify_widget(this, 0x2CC, DESC_80351C78);
    }
}

/// Marks the fourth panel's slide-in and starts its animation.
///
/// Stores `1` at `+0x44D`, stops animation `0xD` and starts animation `0x11`.
///
/// # Original
/// - Ghidra: `FUN_80012020` at `0x80012020` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80012020_FUN_80012020.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the marker byte and changes two layout animation states.
///
/// # Safety
/// `+8` must be a live layout object.
///
/// # Confidence
/// high - the marker offset and both indices are literal.
pub unsafe fn d_course_select_guide_initialize_state_right_exit_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    guide.set_unk_44d(1);
    platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 0xD);
    platform::call3(LYT_BASE_ANIME_START_SETUP, p32(this + 8), 0x11, 0);
}

/// Sends the fourth panel's slide-in or waiting descriptor.
///
/// # Original
/// - Ghidra: `FUN_80012070` at `0x80012070` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80012070_FUN_80012070.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call virtual slot `+0x18` on `+0x2CC`.
///
/// # Safety
/// `+0x2CC` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - both branches, the animation index and both descriptors are literal.
pub unsafe fn d_course_select_guide_execute_state_right_exit_anime_end_check(this: usize) {
    if !player_slot_present(this, 3) {
        if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0x11) == 0 {
            notify_widget(this, 0x2CC, DESC_80351BB8);
        }
    } else {
        notify_widget(this, 0x2CC, DESC_80351BF8);
    }
}

/// Notifies the shared widget at `+0x308` when the layout is idle.
///
/// # Original
/// - Ghidra: `FUN_80012170` at `0x80012170` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80012170_FUN_80012170.c`
///
/// # Arguments
/// - `this`: four-player panel scene, widget at `+0x308`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x308` with `0x80351D38` when the layout's
/// current animation has finished.
///
/// # Safety
/// `+0x308` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn d_course_select_guide_execute_state_shadow_on_stage_anime_end_check(this: usize) {
    if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0xFFFF_FFFF) == 0 {
        notify_widget(this, 0x308, DESC_80351D38);
    }
}

/// Notifies the shared widget at `+0x308` with its second idle descriptor.
///
/// # Original
/// - Ghidra: `FUN_80012240` at `0x80012240` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80012240_FUN_80012240.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x308` with `0x80351CB8` when the layout is
/// idle.
///
/// # Safety
/// `+0x308` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn d_course_select_guide_execute_state_shadow_exit_anime_end_check(this: usize) {
    if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0xFFFF_FFFF) == 0 {
        notify_widget(this, 0x308, DESC_80351CB8);
    }
}

/// Enters the closing state, hides three panes and stops animation `0`.
///
/// Stores state `3` at `+0x404` and `1` at `+0x445`, clears visibility bit 0 of
/// the panes at `+0x3A4`, `+0x3A8` and `+0x3AC`, starts animation `0` with a
/// zero value, then sets `+0x448`.
///
/// # Original
/// - Ghidra: `FUN_80012330` at `0x80012330` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80012330_FUN_80012330.c`
///
/// # Arguments
/// - `this`: four-player panel scene, layout at `+8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three pane visibility bytes and four scene bytes are written; one animation
/// is started.
///
/// # Safety
/// The pane pointers at `+0x3A4..+0x3AC` must be live panes.
///
/// # Confidence
/// medium - the code is literal, but the meaning of state `3` at `+0x404` is
/// inferred from the surrounding open/close bodies.
pub unsafe fn d_course_select_guide_initialize_state_scroll_guide_on_stage_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    guide.set_unk_404((3) as i32);
    guide.set_unk_445(1);
    for slot in [0x3A4usize, 0x3A8, 0x3AC] {
        let pane = WmWordCell::at(this + DCourseSelectGuide::OFFSET_UNK_0 + slot).value() as usize;
        RecDCourseSelectGuideInitializeStateScrollGuideOnStageAnimeEndCheckPane::at(pane).set_unk_bb(RecDCourseSelectGuideInitializeStateScrollGuideOnStageAnimeEndCheckPane::at(pane).unk_bb() & 0xFE);
    }
    platform::call3(LYT_BASE_ANIME_START_SETUP, p32(this + 8), 0, 0);
    guide.set_unk_448(1);
}

/// Sends the confirm widget's exit or idle descriptor.
///
/// With `+0x447` clear the widget is told the layout is idle (only when the
/// current animation has finished); with `+0x447` set animation `0` is stopped
/// and the exit descriptor is sent.
///
/// # Original
/// - Ghidra: `FUN_800123c0` at `0x800123C0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800123c0_FUN_800123c0.c`
///
/// # Arguments
/// - `this`: four-player panel scene, confirm widget at `+0x344`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May stop animation `0` and call virtual slot `+0x18` on `+0x344`.
///
/// # Safety
/// `+0x344` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// medium - the branch and descriptors are literal; the `+0x447` flag role is
/// inferred from [`d_course_select_guide_initialize_state_scroll_guide_exit_anime_end_check`], which clears it.
pub unsafe fn d_course_select_guide_execute_state_scroll_guide_on_stage_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_447() == 0 {
        if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0xFFFF_FFFF) == 0 {
            notify_widget(this, 0x344, DESC_80351E38);
        }
    } else {
        platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 0);
        notify_widget(this, 0x344, DESC_80351E78);
    }
}

/// Clears the exit flag and restarts animations `3` and `6`.
///
/// # Original
/// - Ghidra: `FUN_800124b0` at `0x800124B0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800124b0_FUN_800124b0.c`
///
/// # Arguments
/// - `this`: four-player panel scene.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x447`, stops animation `3` and starts animation `6`.
///
/// # Safety
/// `+8` must be a live layout object.
///
/// # Confidence
/// high - the byte and both animation indices are literal.
pub unsafe fn d_course_select_guide_initialize_state_scroll_guide_exit_anime_end_check(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    guide.set_unk_447(0);
    platform::call2(LYT_BASE_ANIME_END_SETUP, p32(this + 8), 3);
    platform::call3(LYT_BASE_ANIME_START_SETUP, p32(this + 8), 6, 0);
}

/// Notifies the confirm widget with its idle descriptor.
///
/// # Original
/// - Ghidra: `FUN_80012500` at `0x80012500` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80012500_FUN_80012500.c`
///
/// # Arguments
/// - `this`: four-player panel scene, confirm widget at `+0x344`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x18` on `+0x344` with `0x80351DB8` when the layout is
/// idle.
///
/// # Safety
/// `+0x344` must be a live widget object and `+8` a live layout.
///
/// # Confidence
/// high - the guard and the descriptor are literal.
pub unsafe fn d_course_select_guide_execute_state_scroll_guide_exit_anime_end_check(this: usize) {
    if platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), 0xFFFF_FFFF) == 0 {
        notify_widget(this, 0x344, DESC_80351DB8);
    }
}

/// Hides the four shared panes, refreshes the four player widgets and reveals
/// the last connected one.
///
/// For each of the four channels the body calls the per-channel helper
/// `0x80060110`, tests `0x800B4710`, and for a connected player copies the
/// widget translation `+0x2C..+0x34` into that channel's pane (selected through
/// [`TABLE_PANEL_PANES`]) and shows it. Afterwards the four shared panes are
/// hidden and only the pane of the last connected player is shown again.
///
/// # Original
/// - Ghidra: `FUN_80010690` at `0x80010690` (360 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80010690_FUN_80010690.c`
/// - Removed: the modelled `0x802DCD6C`/`0x802DCDB8` calls. They are the
///   `_savegpr_25`/`_restgpr_25` compiler helpers (register spill/restore
///   only); the manager object is the incoming `r3`.
///
/// # Arguments
/// - `param_1`: manager object (`r3`), the root of the pane arrays.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Pane visibility and translation writes.
///
/// # Safety
/// Every pane pointer read from `+0x3D4..+0x3FC` must be a live NW4R pane.
///
/// # Confidence
/// high - the loop, both tables, the copy and the visibility bits are literal.
pub unsafe fn d_course_select_guide_wa_ku_pos_set(param_1: usize) {
    let root = param_1;

    // observed: the four panes at +0x3F0..+0x3FC are hidden before the loop.
    for offset in [0x3F0usize, 0x3F4, 0x3F8, 0x3FC] {
        let pane = WmWordCell::at(root + RecDCourseSelectGuideWaKuPosSetRoot::OFFSET_UNK_0 + offset).value() as usize;
        RecDCourseSelectGuideWaKuPosSetPane::at(pane).set_unk_bb(RecDCourseSelectGuideWaKuPosSetPane::at(pane).unk_bb() & 0xFE);
    }

    // observed: the widget cursor only advances for a connected player, so the
    // widgets are consumed in connection order, not channel order.
    let mut last_connected: i32 = -1;
    let mut widget_cursor = root;
    for index in 0..4usize {
        let channel = GlobTablePanelChannels::at(TABLE_PANEL_CHANNELS).unk_0(index) as usize;
        // observed: 0x800B4710 reads r3, the player index 0x80060110 returned.
        let player = platform::call1(DA_PY_MNG_GET_PLAYER_INDEX, p32(channel));
        if platform::call1(D_GAME_COM_PLAYER_ENTER_CHECK, player) != 0 {
            let widget = RecDCourseSelectGuideWaKuPosSetWidgetCursor::at(widget_cursor).unk_384() as usize;
            widget_cursor += 4;
            let x = RecDCourseSelectGuideWaKuPosSetWidget::at(widget).unk_2c();
            let y = RecDCourseSelectGuideWaKuPosSetWidget::at(widget).unk_30();
            let z = RecDCourseSelectGuideWaKuPosSetWidget::at(widget).unk_34();
            last_connected += 1;
            let slot = GlobTablePanelPanes::at(TABLE_PANEL_PANES).unk_0(channel) as usize;
            let pane = WmWordCell::at(root + RecDCourseSelectGuideWaKuPosSetRoot::OFFSET_UNK_3D4 + slot * 4).value() as usize;
            RecDCourseSelectGuideWaKuPosSetPane::at(pane).set_unk_2c(x);
            RecDCourseSelectGuideWaKuPosSetPane::at(pane).set_unk_30(y);
            RecDCourseSelectGuideWaKuPosSetPane::at(pane).set_unk_34(z);
            RecDCourseSelectGuideWaKuPosSetPane::at(pane).set_unk_bb(RecDCourseSelectGuideWaKuPosSetPane::at(pane).unk_bb() & 0xFE | 1);
        }
    }

    // observed: the shared panes are always hidden, then the last connected
    // player's pane is shown again. With no connected player the index is `-1`,
    // which reads the word just before `+0x384` exactly as the original does.
    for offset in [0x384usize, 0x388, 0x38C, 0x390] {
        let pane = WmWordCell::at(root + RecDCourseSelectGuideWaKuPosSetRoot::OFFSET_UNK_0 + offset).value() as usize;
        RecDCourseSelectGuideWaKuPosSetPane::at(pane).set_unk_bb(RecDCourseSelectGuideWaKuPosSetPane::at(pane).unk_bb() & 0xFE);
    }
    let last = (root as isize + 0x384 + last_connected as isize * 4) as usize;
    let pane = platform::read_u32(last) as usize;
    RecDCourseSelectGuideWaKuPosSetPane::at(pane).set_unk_bb(RecDCourseSelectGuideWaKuPosSetPane::at(pane).unk_bb() & 0xFE | 1);
}

/// Restarts the message animation of every channel whose state changed.
///
/// Each channel's state comes from [`TABLE_PANEL_STATES`]; it is compared with
/// the cached copy at `+0x414 + index*4`. On a change the cache is updated and
/// `0x800B3B60` starts the animation of the message pane selected through
/// [`TABLE_PANEL_MESSAGE_PANES`]. Finally the dirty flag at `+0x44E` is cleared.
///
/// # Original
/// - Ghidra: `FUN_80010800` at `0x80010800` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80010800_FUN_80010800.c`
/// - Removed: the modelled `0x802DCD6C`/`0x802DCDB8` calls. They are the
///   `_savegpr_25`/`_restgpr_25` compiler helpers (register spill/restore
///   only); the manager object is the incoming `r3`.
///
/// # Arguments
/// - `param_1`: manager object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four cache words, up to four animation starts, one flag byte.
///
/// # Safety
/// `+0x3B0..+0x41C` panes must be live.
///
/// # Confidence
/// medium - the loop, cache compare and call arguments are literal; the roles of
/// the per-channel state table and of `SDA2_BASE - 0x54D0` are inferred.
pub unsafe fn d_course_select_guide_rest_number_disp(param_1: usize) {
    let root = param_1;

    for index in 0..4usize {
        let channel = GlobTablePanelChannels::at(TABLE_PANEL_CHANNELS).unk_0(index) as usize;
        platform::call1(DA_PY_MNG_GET_PLAYER_INDEX, p32(channel));
        let mut state = crate::platform::GuestLocal::new(GlobTablePanelStates::at(TABLE_PANEL_STATES).unk_0(channel));
        let cache = root + 0x414 + index * 4;
        if *state != platform::read_u32(cache) {
            let slot = GlobTablePanelMessagePanes::at(TABLE_PANEL_MESSAGE_PANES).unk_0(index) as usize;
            platform::write_u32(cache, *state);
            platform::call4(
                D_GAME_COM_LAYOUT_DISP_NUMBER,
                p32(state.as_mut_ptr() as usize),
                p32(G_SDA2_54D0),
                WmWordCell::at(root + RecDCourseSelectGuideRestNumberDispRoot::OFFSET_UNK_3B0 + slot * 4).value(),
                1,
            );
        }
    }

    RecDCourseSelectGuideRestNumberDispRoot::at(root).set_unk_44e(0);
}

/// Closes the four-player panel and tears down its layouts.
///
/// Runs only when `+0x435` and `+0x441` are both set. The optional message
/// refresh [`d_course_select_guide_rest_number_disp`] runs first, then the `+0x1A0` and `+0x1DC` members
/// are reset through virtual slot `+0x10`. When `+0x440` is set the four player
/// widgets at `+0x218/+0x254/+0x290/+0x2CC` are reset, the presence mask
/// `+0x434` is cleared, and the four slide-in animations `0x13`, `0x14`, `0x12`,
/// `0x11` are all tested before `+0x43F`/`+0x440` are cleared. The two shared
/// widgets are reset last, followed by the layout, the panel helper and the
/// cursor clamp.
///
/// # Original
/// - Ghidra: `FUN_80010950` at `0x80010950` (424 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80010950_FUN_80010950.c`
///
/// # Arguments
/// - `this`: panel object built by the constructors in this file and in
///   `crate::game::path`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Ten virtual calls, three helper calls and several marker-byte writes.
///
/// # Safety
/// Every member offset used as a vtable holder must point at a live object.
///
/// # Confidence
/// high - the guards, offsets, animation ids and call order are literal.
pub unsafe fn d_course_select_guide_execute(this: usize) {
    let guide = DCourseSelectGuide::at(this);
    if guide.unk_435() == 0 || guide.unk_441() == 0 {
        return;
    }

    if guide.unk_44e() != 0 {
        crate::platform::in_frame(0x8001_0800, || d_course_select_guide_rest_number_disp(this));
    }

    for offset in [0x1A0usize, 0x1DC] {
        let reset = vtable_method(this + offset, 0, 0x10);
        platform::call1(reset, p32(this + offset));
    }

    if guide.unk_440() != 0 {
        for offset in [0x218usize, 0x254, 0x290, 0x2CC] {
            let reset = vtable_method(this + offset, 0, 0x10);
            platform::call1(reset, p32(this + offset));
        }
        guide.set_unk_434(0);
        if guide.unk_43e() != 0 {
            guide.set_unk_43e(0);
        }
        if guide.unk_43f() != 0 {
            // observed: short-circuit chain, so a stopped animation skips the
            // remaining three queries.
            let all_running = [0x13u32, 0x14, 0x12, 0x11]
                .iter()
                .all(|&id| platform::call2(LYT_BASE_IS_ANIME, p32(this + 8), id) != 0);
            if !all_running {
                guide.set_unk_43f(0);
                guide.set_unk_440(0);
            }
        }
    }

    for offset in [0x344usize, 0x308] {
        let reset = vtable_method(this + offset, 0, 0x10);
        platform::call1(reset, p32(this + offset));
    }

    platform::call1(LYT_BASE_ANIME_PLAY, p32(this + 8));
    platform::call1(D_COURSE_SELECT_GUIDE_CONTROLLER_CONNECT_CHECK, p32(this));
    platform::call1(D_COURSE_SELECT_GUIDE_REST_ALPHA_DISP, p32(this));
    let release = vtable_method(this, 0x10, 0x10);
    platform::call1(release, p32(this + 8));
}

/// Selects the message pane and animation code for one incoming message kind.
///
/// Kind `1` only stores `-2` at `+0x40C`. Kinds `3`/`4` advance the message
/// index at `+0x40C`, kind `2` stores code `0xB` at `+0x410`, and every other
/// kind stores code `5`. The body then publishes `+0x408 + 1` and replays
/// animation `0x3D`, resets the alpha word at `+0x430`, and dispatches on the
/// code at `+0x410`: the default arm shows the `+0x3B4` pane with animation
/// `0x32` and returns; every other arm picks an animation id (including the
/// table [`TABLE_PANEL_MESSAGE_CODES`] for code `0xB`) and starts it on the
/// `+0x3B8` pane.
///
/// # Original
/// - Ghidra: `FUN_80010b50` at `0x80010B50` (640 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80010b50_FUN_80010b50.c`
///
/// # Arguments
/// - `this`: panel object; `+0x3B0..+0x3FC` are pane pointers.
/// - `kind`: incoming message kind.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two global index words at `SDA_BASE - 0x5704 + 0x3B4/+0x3B8`, up to two
/// animation starts and four pane visibility writes.
///
/// # Safety
/// The published pane pointers must be live NW4R panes.
///
/// # Confidence
/// medium - every branch, constant and call is literal; the meaning of the code
/// at `+0x410` and of the query functions is inferred from the call sites.
pub unsafe fn d_course_select_guide_course_number_set(this: usize, kind: u32) {
    let guide = DCourseSelectGuide::at(this);
    let global = platform::read_u32(G_SDA_5704) as usize;
    let handle = call0_r(D_MESSAGE_GET_MES_RES);

    if kind == 1 {
        guide.set_unk_40c(-2);
        return;
    }

    let mut kind = kind;
    if kind.wrapping_sub(3) < 2 {
        // observed: kinds 3 and 4 step the message index; the value is not
        // written back to +0x40C.
        kind = (guide.unk_40c() + 1) as u32;
    } else if kind == 2 {
        guide.set_unk_410(0xB);
    } else {
        guide.set_unk_410(5);
    }

    RecDCourseSelectGuideCourseNumberSetGlobal::at(global).set_unk_3b4((guide.unk_408() as u32) + 1);
    platform::call5(LYT_TEXT_BOX_SET_MESSAGE, guide.unk_3b0(), handle, 4, 0x3D, 0);
    guide.set_unk_430((0xFF) as i32);

    let index = guide.unk_408() as usize;
    let code = match guide.unk_410() {
        1 => 0x35,
        2 => 0x33,
        3 => {
            if (guide.unk_408() as u32) == 7 {
                0x2B
            } else {
                0x34
            }
        }
        4 => {
            if platform::call3(
                D_SC_W_MAP_IS_COURSE_TYPE,
                guide.unk_408() as u32,
                guide.unk_40c() as u32,
                0x80,
            ) != 0
            {
                0x29
            } else if platform::call3(
                D_SC_W_MAP_IS_COURSE_TYPE,
                guide.unk_408() as u32,
                guide.unk_40c() as u32,
                0x200,
            ) != 0
            {
                0x2A
            } else {
                0x36
            }
        }
        5 => 0x3A,
        6 => 0x39,
        8 => {
            if call0_r(D_WM_LIB_IS_KOOPA_SHIP_ANCHOR) == 0 {
                0x3B
            } else {
                0x27
            }
        }
        10 => {
            guide.set_unk_430((0) as i32);
            0x28
        }
        11 => {
            if call0_r(D_WM_LIB_GET_START_POINT_KINOKO_HOUSE_KIND_NUM) as u8 == 0
                || platform::call2(D_WM_LIB_IS_COURSE_CLEAR, guide.unk_408() as u32, 0x26) != 0
            {
                GlobTablePanelMessageCodes::at(TABLE_PANEL_MESSAGE_CODES).unk_0(index)
            } else if call0_r(D_WM_LIB_IS_START_POINT_KINOKO_HOUSE_STAR) != 0 {
                0x2A
            } else if call0_r(D_WM_LIB_IS_START_POINT_KINOKO_HOUSE_RED) != 0 {
                0x36
            } else {
                0x29
            }
        }
        // observed: the C `default:` arm catches every other code: publish the
        // kind, start animation 0x32 on the `+0x3B4` pane, show it, hide the
        // `+0x3B8` pane and return before the shared tail.
        _ => {
            RecDCourseSelectGuideCourseNumberSetGlobal::at(global).set_unk_3b8(kind);
            platform::call5(LYT_TEXT_BOX_SET_MESSAGE, guide.unk_3b4(), handle, 4, 0x32, 0);
            let shown = guide.unk_3b4() as usize;
            RecDCourseSelectGuideCourseNumberSetShown::at(shown).set_unk_bb(RecDCourseSelectGuideCourseNumberSetShown::at(shown).unk_bb() & 0xFE | 1);
            let hidden = guide.unk_3b8() as usize;
            RecDCourseSelectGuideCourseNumberSetHidden::at(hidden).set_unk_bb(RecDCourseSelectGuideCourseNumberSetHidden::at(hidden).unk_bb() & 0xFE);
            return;
        }
    };

    platform::call5(LYT_TEXT_BOX_SET_MESSAGE, guide.unk_3b8(), handle, 4, code, 0);
    let hidden = guide.unk_3b4() as usize;
    RecDCourseSelectGuideCourseNumberSetHidden::at(hidden).set_unk_bb(RecDCourseSelectGuideCourseNumberSetHidden::at(hidden).unk_bb() & 0xFE);
    let shown = guide.unk_3b8() as usize;
    RecDCourseSelectGuideCourseNumberSetShown::at(shown).set_unk_bb(RecDCourseSelectGuideCourseNumberSetShown::at(shown).unk_bb() & 0xFE | 1);
}

/// Shows or hides the three per-player message panes.
///
/// For three iterations the `+0x3E0` pane is shown and both panes are set to
/// full alpha (`+0xB8 = 0xFF`). When `+0x40C` is negative, or the prior/state
/// predicate `0x80102750` rejects the pair, the `+0x3E0` pane is hidden. On a
/// valid pair the per-player query `0x800CE210` decides: an available message
/// either highlights this player's `+0x3D4` pane (when the pair matches the
/// global selection at `+0x20`/`+0x21` and the per-player state is not `4`) or
/// simply shows it.
///
/// # Original
/// - Ghidra: `FUN_80010dd0` at `0x80010DD0` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80010dd0_FUN_80010dd0.c`
/// - Removed: the modelled `0x802DCD64`/`0x802DCDB0` calls. They are the
///   `_savegpr_23`/`_restgpr_23` compiler helpers (register spill/restore
///   only); the manager object is the incoming `r3`.
///
/// # Arguments
/// - `param_1`: manager object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Visibility and alpha stores on six panes per iteration.
///
/// # Safety
/// The pane pointers read from `+0x3D4/+0x3E0` must be live.
///
/// # Confidence
/// medium - the loop and stores are literal; the per-player state table at
/// `SDA_BASE - 0x5704 + 0x28` and the query semantics are inferred.
pub unsafe fn d_course_select_guide_collection_coin_set(param_1: usize) {
    let root = param_1;
    let handle = platform::call2(D_SAVE_MNG_GET_SAVE_GAME, platform::read_u32(G_SDA_5640), 0xFFFF_FFFF);
    let global = platform::read_u32(G_SDA_5704) as usize;

    let mut index = 0u32;
    let mut state_cursor = global + 8;
    let mut slot_cursor = root;
    loop {
        let outer = RecDCourseSelectGuideCollectionCoinSetSlotCursor::at(slot_cursor).unk_3e0() as usize;
        RecDCourseSelectGuideCollectionCoinSetOuter::at(outer).set_unk_bb(RecDCourseSelectGuideCollectionCoinSetOuter::at(outer).unk_bb() & 0xFE | 1);
        RecDCourseSelectGuideCollectionCoinSetOuter::at(outer).set_unk_b8(0xFF);
        let inner = RecDCourseSelectGuideCollectionCoinSetSlotCursor::at(slot_cursor).unk_3d4() as usize;
        RecDCourseSelectGuideCollectionCoinSetInner::at(inner).set_unk_b8(0xFF);

        let mut keep_outer = false;
        if RecDCourseSelectGuideCollectionCoinSetRoot::at(root).unk_40c() >= 0 {
            let valid = platform::call3(
                D_SC_W_MAP_IS_COURSE_TYPE,
                RecDCourseSelectGuideCollectionCoinSetRoot::at(root).unk_408(),
                (RecDCourseSelectGuideCollectionCoinSetRoot::at(root).unk_40c() as u32),
                2,
            );
            if valid != 0 {
                keep_outer = true;
                let selected = platform::call4(
                    D_MJ2D_GAME_IS_COLLECT_COIN,
                    handle,
                    RecDCourseSelectGuideCollectionCoinSetRoot::at(root).unk_408(),
                    (RecDCourseSelectGuideCollectionCoinSetRoot::at(root).unk_40c() as u32),
                    index,
                );
                let pane = RecDCourseSelectGuideCollectionCoinSetSlotCursor::at(slot_cursor).unk_3d4() as usize;
                if selected as u8 == 0 {
                    let same_player = RecDCourseSelectGuideCollectionCoinSetRoot::at(root).unk_408()
                        == RecDCourseSelectGuideCollectionCoinSetGlobal::at(global).unk_20() as u32
                        && (RecDCourseSelectGuideCollectionCoinSetRoot::at(root).unk_40c() as u32)
                            == RecDCourseSelectGuideCollectionCoinSetGlobal::at(global).unk_21() as u32;
                    if same_player && RecDCourseSelectGuideCollectionCoinSetStateCursor::at(state_cursor).unk_20() != 4 {
                        RecDCourseSelectGuideCollectionCoinSetOuter::at(outer).set_unk_b8(0);
                        RecDCourseSelectGuideCollectionCoinSetPane::at(pane).set_unk_bb(RecDCourseSelectGuideCollectionCoinSetPane::at(pane).unk_bb() & 0xFE | 1);
                        RecDCourseSelectGuideCollectionCoinSetPane::at(pane).set_unk_b8(0x46);
                    } else {
                        RecDCourseSelectGuideCollectionCoinSetPane::at(pane).set_unk_bb(RecDCourseSelectGuideCollectionCoinSetPane::at(pane).unk_bb() & 0xFE);
                    }
                } else {
                    RecDCourseSelectGuideCollectionCoinSetPane::at(pane).set_unk_bb(RecDCourseSelectGuideCollectionCoinSetPane::at(pane).unk_bb() & 0xFE | 1);
                }
            }
        }

        if !keep_outer {
            RecDCourseSelectGuideCollectionCoinSetOuter::at(outer).set_unk_bb(RecDCourseSelectGuideCollectionCoinSetOuter::at(outer).unk_bb() & 0xFE);
        }

        index += 1;
        state_cursor += 4;
        slot_cursor += 4;
        if index > 2 {
            return;
        }
    }
}

/// Forwards two operands to the unresolved dispatch stub `0x802DCBFC`.
///
/// The call passes the second operand twice and the first operand third:
/// `0x802DCBFC(b, b, a)`. This is the same shape as [`s_f_state_id_execute_state_800182d0`] and the two
/// bodies are byte-identical; the stub's jump table is not recovered.
///
/// # Original
/// - Ghidra: `FUN_80012940` at `0x80012940` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80012940_FUN_80012940.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - the call and the duplicated operand are literal, but the callee has
/// no recovered control flow.
pub unsafe fn s_f_state_id_c_d_course_select_guide_c_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Twin of [`s_f_state_id_c_d_course_select_guide_c_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_80012970` at `0x80012970` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80012970_FUN_80012970.c`
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_c_d_course_select_guide_c_execute_state`].
pub unsafe fn s_f_state_id_c_d_course_select_guide_c_initialize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0xc);
}
}

