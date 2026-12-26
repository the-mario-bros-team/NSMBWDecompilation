//! `EffectManager_c`: 12 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatW31EffectPool};
use crate::game::layouts::{RecEffectManagerDraw, RecEffectManagerDrawDbase};
use crate::game::layouts::{DInfo, GXRenderModeObj};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800931F0
// ---------------------------------------------------------------------------

/// Creates the fourteen-entry stage effect pool and registers its names.
///
/// # Original
/// - Ghidra: `FUN_800931f0` at `0x800931F0` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800931f0_FUN_800931f0.c`
/// - observed: `0x80093320(heap,0x96,0xFA,300,0x5DC,1,0xF)`; fourteen
///   `0x802B9240(0x20, heap, 4)` allocations initialised by `0x802DA310`;
///   four `0x8016DA50` name registrations; `0x800E28A0` supplies the two
///   words passed to `0x80169290`; `r13-0x5787` is cleared.
///
/// # Arguments
/// - `heap`: effect heap passed to the entry-pool helper.
/// - `r10`: caller-supplied word forwarded to `0x80169290` (unknown meaning;
///   the original leaves it untouched).
///
/// # Side effects
/// Allocates the pool, registers four effect names, and clears the global
/// effect flag.
///
/// # Safety
/// The allocator, screen-info pointer and effect manager must be live.
///
/// # Confidence
/// medium - the allocation/count are literal; the two words of `0x800E28A0`
/// and the `r10` argument are unresolved.
pub unsafe fn stage_effect_pool_init(heap: usize, allocator: u32) -> u32 {
    // observed: `li r4,150` .. `li r9,15` before `bl 0x80093320`.
    let created = crate::platform::in_frame(0x8009_3320, || {
        stage_effect_entry_pool(heap, [150, 250, 300, 1500], 1, 15)
    });
    if created != 0 {
        let mut index = 0usize;
        while index < 0x0E {
            let entry = platform::call3(0x802B_9240, 0x20, heap as u32, 4) as usize;
            let mut handle = 0u32;
            if entry != 0 {
                handle = platform::call3(0x802D_A310, entry as u32, 0, 0);
            }
            DatW31EffectPool::at(W31_EFFECT_POOL).set_unk_0_by_4(index, handle);
            index += 1;
        }
        platform::call2(0x8016_DA50, W31_SLOT_COINKIRA as u32, W31_NAME_COINKIRA as u32);
        platform::call2(
            0x8016_DA50,
            W31_SLOT_BLUECOINKIRA as u32,
            W31_NAME_BLUECOINKIRA as u32,
        );
        platform::call2(
            0x8016_DA50,
            W31_SLOT_ICEMISSHIT as u32,
            W31_NAME_ICEMISSHIT as u32,
        );
        platform::call2(0x8016_DA50, W31_SLOT_VSHIT as u32, W31_NAME_VSHIT as u32);
        let screen = read_u32(read_u32(W31_G_SCREEN_INFO) as usize) as usize;
        let packed = platform::call_u64(0x800E_28A0);
        let low = packed as u32;
        let capture_create = platform::guest_fn!(
            0x8016_9290,
            fn(u32, u32, u32, u32, u32, u32, u32) -> u32
        );
        capture_create(
            W31_EFFECT_DRAW_OBJECT as u32,
            allocator,
            GXRenderModeObj::at(screen).fb_width() as u32,
            (f32::from_bits(low) as i32 as u32) & 0xFFFF,
            4,
            0,
            1,
        );
        write_u8(SDA_BASE - 0x5787, 0);
    }
    created
}

// ---------------------------------------------------------------------------
// 0x800933C0
// ---------------------------------------------------------------------------

/// Programs the effect grid with the current half-size screen dimensions.
///
/// # Original
/// - Ghidra: `FUN_800933c0` at `0x800933C0` (116 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800933c0_FUN_800933c0.c`
/// - observed: `0x8016C5A0()`, then a 6-byte descriptor
///   `{4, width>>1, height>>1}` is passed to
///   `0x802D9670(*(r13-0x46B0), 0x80357620, descriptor)`.
///
/// # Side effects
/// Calls the effect-grid setup.
///
/// # Safety
/// The effect manager and screen-info pointer must be live.
///
/// # Confidence
/// high - three field writes and one call.
pub unsafe fn stage_effect_grid_reset(first: u32, second: u32) {
    // observed: `r3`/`r4` pass straight through to 0x8016C5A0.
    platform::call2(0x8016_C5A0, first, second);
    let screen = read_u32(read_u32(W31_G_SCREEN_INFO) as usize) as usize;
    let mut descriptor = crate::platform::GuestLocal::new( [0u8;
 8]);
    descriptor[0] = 4;
    write_u16(descriptor.as_mut_ptr() as usize + 2, GXRenderModeObj::at(screen).fb_width() >> 1);
    write_u16(descriptor.as_mut_ptr() as usize + 4, GXRenderModeObj::at(screen).efb_height() >> 1);
    platform::call3(
        0x802D_9670,
        read_u32(W31_G_EFFECT_MANAGER),
        // observed: `DAT_80357620` is the value stored at that address.
        read_u32(W31_EFFECT_GRID),
        descriptor.as_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x80094370
// ---------------------------------------------------------------------------

/// Removes the coin-sparkle effect from its global slot.
///
/// # Original
/// - Ghidra: `FUN_80094370` at `0x80094370` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80094370_FUN_80094370.c`
/// - observed: `FUN_8016D8E0(&DAT_803560DC,0,param_1,0,0);`
///
/// # Arguments
/// - `param_1`: effect argument forwarded unchanged.
///
/// # Safety
/// The slot must be a valid effect handle.
///
/// # Confidence
/// high - one call.
pub unsafe fn stage_effect_coinkira_remove(param_1: u32) {
    platform::call5(0x8016_D8E0, W31_SLOT_COINKIRA as u32, 0, param_1, 0, 0);
}

// ---------------------------------------------------------------------------
// 0x80094390
// ---------------------------------------------------------------------------

/// Removes the blue coin-sparkle effect from its global slot.
///
/// # Original
/// - Ghidra: `FUN_80094390` at `0x80094390` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80094390_FUN_80094390.c`
/// - observed: `FUN_8016D8E0(&DAT_803561FC,0,param_1,0,0);`
///
/// # Arguments
/// - `param_1`: effect argument forwarded unchanged.
///
/// # Safety
/// The slot must be a valid effect handle.
///
/// # Confidence
/// high - one call.
pub unsafe fn stage_effect_bluecoinkira_remove(param_1: u32) {
    platform::call5(0x8016_D8E0, W31_SLOT_BLUECOINKIRA as u32, 0, param_1, 0, 0);
}

// ---------------------------------------------------------------------------
// 0x800943B0
// ---------------------------------------------------------------------------

/// Creates the one-shot effect held in `0x8035631C` (an ice ball breaking) at the
/// given position.
///
/// # Original
/// - Ghidra: `FUN_800943b0` at `0x800943B0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800943b0_FUN_800943b0.c`
/// - observed: `FUN_8016D8E0(&DAT_8035631C,0,param_1,0,0);`
///
/// # Arguments
/// - `param_1`: effect argument forwarded unchanged.
///
/// # Safety
/// The slot must be a valid effect handle.
///
/// # Confidence
/// high - one call.
pub unsafe fn stage_effect_icemisshit_remove(param_1: u32) {
    platform::call5(0x8016_D8E0, W31_SLOT_ICEMISSHIT as u32, 0, param_1, 0, 0);
}

// ---------------------------------------------------------------------------
// 0x800943D0
// ---------------------------------------------------------------------------

/// Removes the v-shit enemy effect from its global slot.
///
/// # Original
/// - Ghidra: `FUN_800943d0` at `0x800943D0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800943d0_FUN_800943d0.c`
/// - observed: `FUN_8016D8E0(&DAT_8035695C,0,param_1,0,0);`
///
/// # Arguments
/// - `param_1`: effect argument forwarded unchanged.
///
/// # Safety
/// The slot must be a valid effect handle.
///
/// # Confidence
/// high - one call.
pub unsafe fn stage_effect_vshit_remove(param_1: u32) {
    platform::call5(0x8016_D8E0, W31_SLOT_VSHIT as u32, 0, param_1, 0, 0);
}

// ---------------------------------------------------------------------------
// 0x800943F0
// ---------------------------------------------------------------------------

/// Removes the quicksand effect from its global slot.
///
/// # Original
/// - Ghidra: `FUN_800943f0` at `0x800943F0` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800943f0_FUN_800943f0.c`
/// - observed: `FUN_8016D640(&DAT_80356440,"Wm_en_quicksand",0,param_1,0,0);`
///
/// # Arguments
/// - `param_1`: effect argument forwarded unchanged.
///
/// # Safety
/// The slot must be a valid effect handle.
///
/// # Confidence
/// high - one call.
pub unsafe fn stage_effect_quicksand_remove(param_1: u32) {
    platform::call6(
        0x8016_D640,
        W31_SLOT_QUICKSAND as u32,
        W31_NAME_QUICKSAND as u32,
        0,
        param_1,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x80094560
// ---------------------------------------------------------------------------

/// Trail of an ice ball: creates or moves the two held effects
/// `Wm_mr_iceball_b` and `Wm_mr_iceball_a`; meant to be called every frame.
///
/// # Original
/// - Ghidra: `FUN_80094560` at `0x80094560` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80094560_FUN_80094560.c`
/// - observed: two `FUN_8016D640` calls with `&DAT_803570E8` +
///   `"Wm_mr_iceball_b"` and `&DAT_80357230` + `"Wm_mr_iceball_a"`.
///
/// # Arguments
/// - `param_1`: effect argument forwarded unchanged.
///
/// # Safety
/// Both slots must be valid effect handles.
///
/// # Confidence
/// high - two calls.
pub unsafe fn stage_effect_iceball_remove(param_1: u32) {
    platform::call6(
        0x8016_D640,
        W31_SLOT_ICEBALL_B as u32,
        W31_NAME_ICEBALL_B as u32,
        0,
        param_1,
        0,
        0,
    );
    platform::call6(
        0x8016_D640,
        W31_SLOT_ICEBALL_A as u32,
        W31_NAME_ICEBALL_A as u32,
        0,
        param_1,
        0,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800945D0
// ---------------------------------------------------------------------------

/// Registers the `Wm_ob_fallsmoke_s` effect name.
///
/// # Original
/// - Ghidra: `FUN_800945d0` at `0x800945D0` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800945d0_FUN_800945d0.c`
/// - observed:
///   `FUN_8016d640(&DAT_80356a80,s_Wm_ob_fallsmoke_s_80311b40,0,param_1,0,0);`
///
/// # Arguments
/// - `value`: the fourth argument of the registration call.
///
/// # Side effects
/// One six-argument call to `0x8016D640`.
///
/// # Safety
/// The descriptor and the name at `0x80311B40` must be readable.
///
/// # Confidence
/// high - the whole body is the single literal call.
pub unsafe fn effect_manager_set_kazan_hahen_fall_smoke_effect(value: u32) {
    platform::call6(0x8016_D640, 0x8035_6A80, 0x8031_1B40, 0, value, 0, 0);
}

// ---------------------------------------------------------------------------
// 0x80093530
// ---------------------------------------------------------------------------

/// Builds the sixteen effect instances of the stage effect table.
///
/// The camera block from `0x80164B30` is sampled once (`0x80253990` for the
/// three-float origin, `0x802540B0` for the eight colour floats and `0x80253E60`
/// for six further words), and the 48-byte transform is rebuilt for every
/// instance from those eight floats. Instances `3`, `2`, `6` and `4` are
/// unconditional; `1`, `0` and `5` need bit 0 of the `r13-0x5986` mode byte
/// clear; and each of the four player slots contributes an id `0xB + slot` and
/// an id `7 + slot` when `0x80061080(slot)` returns zero.
///
/// # Original
/// - Ghidra: `FUN_80093530` at `0x80093530` (1312 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80093530_FUN_80093530.c`
/// - observed: the `FUN_800b3b50(0xffffffff) == 0` gate, the three camera
///   samplers, the sixteen `FUN_802be580` + `FUN_8016c830` pairs with the ids
///   `3,2,6,1,0xB..0xE,0,7..0xA,5,4`, the `(*(byte *)(r13 - 0x5986) & 1)` tests,
///   the `FUN_80061080(iVar1) == 0` tests and the final `+0x5787 = 1` store.
///
/// # Arguments
/// None - the state is the global camera and the mode byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016C7F0`/`0x8016C820` around sixteen `0x8016C830` submissions and
/// sets the `r13-0x5787` ready byte.
///
/// # Safety
/// The camera sampler and the effect submitter must be callable; the ready byte
/// at `0x80429EF9` must be writable.
///
/// # Confidence
/// medium - every id, gate and call is literal; the two doubles taken from the
/// frame (`+0x14`/`+0x18`) are the `(size, angle)` pair `0x8016C830` expects,
/// which the export does not name.
pub unsafe fn effect_manager_calc_group() {
    if platform::call1(0x800B_3B50, 0xFFFF_FFFF) != 0 {
        return;
    }
    let mut frame = crate::platform::GuestLocal::new( [0u32; 7]);
    frame[0] = call0_ret(0x8016_4B30);
    let mut origin = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(
        0x8025_3990,
        frame.as_ptr() as u32,
        origin.as_mut_ptr() as u32,
    );
    // observed: `0x802540B0` fills twelve floats (`r1+0x1E8..0x214`).
    let mut colours = crate::platform::GuestLocal::new( [0f32; 12]);
    platform::call2(
        0x8025_40B0,
        frame.as_ptr() as u32,
        colours.as_mut_ptr() as u32,
    );
    let base = frame.as_mut_ptr() as u32;
    platform::call7(
        0x8025_3E60,
        base,
        base.wrapping_add(4),
        base.wrapping_add(8),
        base.wrapping_add(12),
        base.wrapping_add(16),
        base.wrapping_add(20),
        base.wrapping_add(24),
    );
    platform::call0(0x8016_C7F0);
    let size = f32::from_bits(frame[5]) as f64;
    let angle = f32::from_bits(frame[6]) as f64;
    let mut target = crate::platform::GuestLocal::new( *origin);
    let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
    call2_f64_3u32(
        0x8016_C830,
        size,
        angle,
        target.as_mut_ptr() as u32,
        matrix.as_ptr() as u32,
        3,
    );
    let mut target = crate::platform::GuestLocal::new( *origin);
    let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
    call2_f64_3u32(
        0x8016_C830,
        size,
        angle,
        target.as_mut_ptr() as u32,
        matrix.as_ptr() as u32,
        2,
    );
    let mut target = crate::platform::GuestLocal::new( *origin);
    let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
    call2_f64_3u32(
        0x8016_C830,
        size,
        angle,
        target.as_mut_ptr() as u32,
        matrix.as_ptr() as u32,
        6,
    );
    if read_u8(W105_G_MODE_5986) & 1 == 0 {
        let mut target = crate::platform::GuestLocal::new( *origin);
        let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
        call2_f64_3u32(
            0x8016_C830,
            size,
            angle,
            target.as_mut_ptr() as u32,
            matrix.as_ptr() as u32,
            1,
        );
    }
    let mut slot = 0u32;
    while slot < 4 {
        if platform::call1(0x8006_1080, slot) == 0 {
            let mut target = crate::platform::GuestLocal::new( *origin);
            let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
            call2_f64_3u32(
                0x8016_C830,
                size,
                angle,
                target.as_mut_ptr() as u32,
                matrix.as_ptr() as u32,
                slot + 0xB,
            );
        }
        slot += 1;
    }
    if read_u8(W105_G_MODE_5986) & 1 == 0 {
        let mut target = crate::platform::GuestLocal::new( *origin);
        let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
        call2_f64_3u32(
            0x8016_C830,
            size,
            angle,
            target.as_mut_ptr() as u32,
            matrix.as_ptr() as u32,
            0,
        );
    }
    let mut slot = 0u32;
    while slot < 4 {
        if platform::call1(0x8006_1080, slot) == 0 {
            let mut target = crate::platform::GuestLocal::new( *origin);
            let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
            call2_f64_3u32(
                0x8016_C830,
                size,
                angle,
                target.as_mut_ptr() as u32,
                matrix.as_ptr() as u32,
                slot + 7,
            );
        }
        slot += 1;
    }
    if read_u8(W105_G_MODE_5986) & 1 == 0 {
        let mut target = crate::platform::GuestLocal::new( *origin);
        let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
        call2_f64_3u32(
            0x8016_C830,
            size,
            angle,
            target.as_mut_ptr() as u32,
            matrix.as_ptr() as u32,
            5,
        );
    }
    let mut target = crate::platform::GuestLocal::new( *origin);
    let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
    call2_f64_3u32(
        0x8016_C830,
        size,
        angle,
        target.as_mut_ptr() as u32,
        matrix.as_ptr() as u32,
        4,
    );
    platform::call0(0x8016_C820);
    write_u8(W105_G_TABLE_READY, 1);
}

// ---------------------------------------------------------------------------
// 0x80093A50
// ---------------------------------------------------------------------------

/// Rebuilds the effect table without the four-player filter.
///
/// This is the unconditional sibling of [`effect_manager_calc_group`]: the same camera sample
/// and the same eight-float matrix builder, but the instances are
/// `3, 2, [1], 0xB..0xE, [0], 7..0xA, 4` - no `5`, and the `0xB`/`7` loops do
/// not test `0x80061080`. The `[n]` instances are gated on the `+0x394` byte of
/// the object behind `r13-0x5704` being zero.
///
/// # Original
/// - Ghidra: `FUN_80093a50` at `0x80093A50` (1020 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80093a50_FUN_80093a50.c`
/// - observed: the three camera samplers, the twelve `FUN_802be580` +
///   `FUN_8016c830` pairs with the ids `3,2,1,0xB..0xE,0,7..0xA,4`, the two
///   `*(char *)(*(int *)(r13 + -0x5704) + 0x394) == '\0'` gates and the final
///   `+0x5787 = 1` store.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Twelve effect submissions between `0x8016C7F0` and `0x8016C820`, plus the
/// ready byte.
///
/// # Safety
/// Same contract as [`effect_manager_calc_group`]; the gate object must be live.
///
/// # Confidence
/// medium - every id, gate and call is literal; the `(size, angle)` reading of
/// the two frame doubles is the same inference as in [`effect_manager_calc_group`].
pub unsafe fn effect_manager_calc_group_for_wm() {
    let mut frame = crate::platform::GuestLocal::new( [0u32; 7]);
    frame[0] = call0_ret(0x8016_4B30);
    let mut origin = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call2(
        0x8025_3990,
        frame.as_ptr() as u32,
        origin.as_mut_ptr() as u32,
    );
    // observed: `0x802540B0` fills twelve floats (`r1+0x1E8..0x214`).
    let mut colours = crate::platform::GuestLocal::new( [0f32; 12]);
    platform::call2(
        0x8025_40B0,
        frame.as_ptr() as u32,
        colours.as_mut_ptr() as u32,
    );
    let base = frame.as_mut_ptr() as u32;
    platform::call7(
        0x8025_3E60,
        base,
        base.wrapping_add(4),
        base.wrapping_add(8),
        base.wrapping_add(12),
        base.wrapping_add(16),
        base.wrapping_add(20),
        base.wrapping_add(24),
    );
    platform::call0(0x8016_C7F0);
    let size = f32::from_bits(frame[5]) as f64;
    let angle = f32::from_bits(frame[6]) as f64;
    let mut target = crate::platform::GuestLocal::new( *origin);
    let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
    call2_f64_3u32(
        0x8016_C830,
        size,
        angle,
        target.as_mut_ptr() as u32,
        matrix.as_ptr() as u32,
        3,
    );
    let mut target = crate::platform::GuestLocal::new( *origin);
    let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
    call2_f64_3u32(
        0x8016_C830,
        size,
        angle,
        target.as_mut_ptr() as u32,
        matrix.as_ptr() as u32,
        2,
    );
    if DInfo::at(read_u32(W105_G_5704) as usize).unk_394() == 0 {
        let mut target = crate::platform::GuestLocal::new( *origin);
        let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
        call2_f64_3u32(
            0x8016_C830,
            size,
            angle,
            target.as_mut_ptr() as u32,
            matrix.as_ptr() as u32,
            1,
        );
    }
    let mut slot = 0u32;
    while slot < 4 {
        let mut target = crate::platform::GuestLocal::new( *origin);
        let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
        call2_f64_3u32(
            0x8016_C830,
            size,
            angle,
            target.as_mut_ptr() as u32,
            matrix.as_ptr() as u32,
            slot + 0xB,
        );
        slot += 1;
    }
    if DInfo::at(read_u32(W105_G_5704) as usize).unk_394() == 0 {
        let mut target = crate::platform::GuestLocal::new( *origin);
        let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
        call2_f64_3u32(
            0x8016_C830,
            size,
            angle,
            target.as_mut_ptr() as u32,
            matrix.as_ptr() as u32,
            0,
        );
    }
    let mut slot = 0u32;
    while slot < 4 {
        let mut target = crate::platform::GuestLocal::new( *origin);
        let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
        call2_f64_3u32(
            0x8016_C830,
            size,
            angle,
            target.as_mut_ptr() as u32,
            matrix.as_ptr() as u32,
            slot + 7,
        );
        slot += 1;
    }
    let mut target = crate::platform::GuestLocal::new( *origin);
    let matrix = crate::platform::GuestLocal::new( w105_effect_matrix(&colours));
    call2_f64_3u32(
        0x8016_C830,
        size,
        angle,
        target.as_mut_ptr() as u32,
        matrix.as_ptr() as u32,
        4,
    );
    platform::call0(0x8016_C820);
    write_u8(W105_G_TABLE_READY, 1);
}

// ---------------------------------------------------------------------------
// 0x80093F10
// ---------------------------------------------------------------------------

/// Draws one of the fifteen effect groups, chosen by its number; some of them are
/// 2-D, others are not.
///
/// The effect table behind `0x80286630` is indexed with `mode`; when its `+8`
/// `u16` is non-zero and the effect table is ready (`r13-0x5787`), the body
/// builds a 0xA8-byte record whose first two 0x30-byte quads live at `+0x00`
/// and `+0x30`, fills the colour/flip words at `+0x60..+0x9F`, samples the
/// camera object once, and dispatches on `mode`:
///
/// * `0`, `4`, `5`, `7`, `8`, `9`, `10`: the camera colour block
///   (`0x802540B0`) becomes the first quad and `0x80094660` fills the second;
/// * `1`, `0xB..0xE`: the same, plus one effect id from `0x800E27C0` and two
///   GX state flushes;
/// * `2`, `3`, `6`: both quads are built locally through
///   `0x801C0C10`/`0x801C10D0`, the wide-screen flag of `0x801DD1D0` picks the
///   x extent and the second quad route, and mode `3` also submits the id.
///
/// The record is then handed to `0x8016C850`, which resolves pane `pane`
/// through the global renderer and calls its vtable slot `+0x1C`.
///
/// # Original
/// - Ghidra: `FUN_80093f10` at `0x80093F10` (1120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80093f10_FUN_80093f10.c`
/// - observed: `uVar12 = FUN_802dcd74(); iVar8 = (int)uVar12;` (the save helper
///   hands back `r3` in the high half and `r4` in the low half, so `pane` is
///   `r3` and `mode` is `r4`), `FUN_80286630()`/`FUN_80286b50(uVar5,iVar8)`,
///   the `r13-0x5787` readiness test, the two `FUN_801c04d0` quad resets, every
///   `local_xx` store, `local_218 = FUN_80164b30();`, the three switch arms with
///   their `FUN_80094660`/`FUN_801c0c10`/`FUN_801c10d0`/`FUN_801c1350` calls,
///   the two `thunk_FUN_801dd1d0` tests, the `FUN_802d0cc0`/`FUN_802d0f40`
///   record, the `mode == 3` id submit and `FUN_8016c850(&local_e0,r3,r4)`.
/// - observed: the two `ldexpf`/`unaff_GQR0` blocks only pre-scale the incoming
///   `f30`/`f31` save slots; their two results (`local_8`, `local_18`) are never
///   read, so they are the `psq_st` prologue artefact of the frame and are not
///   reproduced.
/// - inferred: the record offsets. Ghidra names the frame slots `local_e0`
///   (`0xE0`) down to `local_41`, i.e. the block starts at `local_e0` and grows
///   upward; `+0x00`/`+0x30` are therefore the two 0x30-byte quads and
///   `+0x60..+0xA4` the fields listed below.
///
/// # Arguments
/// - `pane`: `r3`, the index `0x8016C850` resolves through the global renderer.
/// - `mode`: `r4`, the effect-record selector (`0..14`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the record, submits up to one effect id, may run three GX state
/// flushes, and calls one pane vtable method.
///
/// # Safety
/// `mode` must index a live effect-table record; the GX/render helpers and the
/// pane's vtable `+0x1C` must be callable.
///
/// # Confidence
/// medium - every guard, offset, extent and call is literal; the record's field
/// roles come only from the stores, and the `r2` slots are read at runtime.
pub unsafe fn effect_manager_draw(pane: u32, mode: u32) {
    let table = call0_ret(W113_CALL_80286630);
    let present = platform::call2(W113_CALL_80286B50, table, mode);
    if present == 0 || read_u8(W105_G_TABLE_READY) == 0 {
        return;
    }

    // observed: `&local_e0` is the record base; the offsets below are the
    // original frame offsets relative to it.
    let mut record = crate::platform::GuestLocal::new( [0u8; 0xA8]);
    let base = record.as_mut_ptr() as usize;
    let base_view = RecEffectManagerDraw::at(base);
    platform::call1(W113_CALL_801C04D0, base as u32);
    platform::call1(W113_CALL_801C04D0, (base + 0x30) as u32);

    let top = read_u32(W113_W_6F18);
    let bottom = read_u32(W113_W_6F14);
    base_view.set_unk_74(top);
    base_view.set_unk_78(bottom);
    base_view.set_unk_60(0);
    base_view.set_unk_64(0);
    base_view.set_unk_68(0);
    base_view.set_unk_6c(1);
    base_view.set_unk_70(0);
    // observed: the eight byte stores spell two RGBA colours, white then black.
    base_view.set_unk_9a(0xFF);
    base_view.set_unk_99(0xFF);
    base_view.set_unk_98(0xFF);
    base_view.set_unk_9b(0xFF);
    base_view.set_unk_9e(0);
    base_view.set_unk_9d(0);
    base_view.set_unk_9c(0);
    base_view.set_unk_9f(0xFF);
    base_view.set_unk_7c(top);
    base_view.set_unk_80(bottom);
    base_view.set_unk_88(top);
    base_view.set_unk_8c(top);
    base_view.set_unk_90(top);
    base_view.set_unk_94(top);

    // observed: `local_218 = FUN_80164b30();` - sampled for every mode, and
    // `0x802540b0` reads the object pointer out of the word it is stored in.
    let camera = call0_ret(W113_CALL_80164B30);
    let mut cam = crate::platform::GuestLocal::new( [camera]);
    // The 0x198 and 0x1C8 scratch quads never coexist: the first is copied into
    // the record before the second is built, so one buffer is enough.
    let mut quad = crate::platform::GuestLocal::new( [0u32; 12]);

    match mode {
        0 | 4 | 5 | 7 | 8 | 9 | 10 => {
            platform::call2(
                W113_CALL_802540B0,
                cam.as_mut_ptr() as u32,
                quad.as_mut_ptr() as u32,
            );
            w113_copy_quad(base, &quad);
            stage_effect_screen_matrix(W113_G_5788 as u32, base);
        }
        1 | 0xB | 0xC | 0xD | 0xE => {
            platform::call2(
                W113_CALL_802540B0,
                cam.as_mut_ptr() as u32,
                quad.as_mut_ptr() as u32,
            );
            w113_copy_quad(base, &quad);
            stage_effect_screen_matrix(W113_G_5788 as u32, base);
            w113_submit_effect_id(base);
        }
        2 | 3 | 6 => {
            platform::call1(W113_CALL_801C04D0, quad.as_mut_ptr() as u32);
            let extent = read_f32(W113_W_6F18) as f64;
            w108_call_3f64_2u(
                W113_CALL_801C0C10,
                extent,
                extent,
                extent,
                quad.as_mut_ptr() as u32,
                quad.as_mut_ptr() as u32,
            );
            w113_copy_quad(base, &quad);

            // observed: `thunk_FUN_801dd1d0()` selects the wide-screen x extent.
            let (x_extent, y_extent) = if call0_ret(W113_CALL_801DD1D0) == 0 {
                (read_f32(W113_F_6F10), read_f32(W113_F_6F0C))
            } else {
                (read_f32(W113_F_6F08), read_f32(W113_F_6F0C))
            };
            let x_extent = x_extent as f64;
            let y_extent = y_extent as f64;
            let depth = read_f32(W113_F_6F04) as f64;
            call8_f64_ptr(
                W113_CALL_801C10D0,
                y_extent,
                -y_extent,
                -x_extent,
                x_extent,
                depth,
                read_f32(W113_F_6F00) as f64,
                depth,
                depth,
                quad.as_mut_ptr() as u32,
            );
            w113_copy_quad(base + 0x30, &quad);

            // observed: the second `thunk_FUN_801dd1d0()` chooses the quad
            // submit or the draw-record path.
            if call0_ret(W113_CALL_801DD1D0) == 0 {
                // `0x801C1350` writes a 4x4 matrix, 0x40 bytes: `quad` is too small for it.
                let mut projection = crate::platform::GuestLocal::new( [0u32; 16]);
                platform::call1(W113_CALL_801C04D0, projection.as_mut_ptr() as u32);
                call6_f64_ptr(
                    W113_CALL_801C1350,
                    y_extent,
                    -y_extent,
                    -x_extent,
                    x_extent,
                    read_f32(W113_W_6EFC) as f64,
                    read_f32(W113_W_6EF8) as f64,
                    projection.as_mut_ptr() as u32,
                );
                platform::call2(W113_CALL_801C9840, projection.as_ptr() as u32, 1);
            } else {
                let mut draw = crate::platform::GuestLocal::new( [0u8; 0x38]);
                let dbase = draw.as_mut_ptr() as usize;
                let dbase_view = RecEffectManagerDrawDbase::at(dbase);
                platform::call1(W113_CALL_802D0CC0, dbase as u32);
                dbase_view.set_unk_0(0);
                if dbase_view.unk_4() != 0 {
                    dbase_view.set_unk_4(0);
                    dbase_view.set_unk_34(dbase_view.unk_34() | 1);
                }
                let scale = read_f32(W113_F_6EF4) as f64;
                dbase_view.set_unk_8((scale * x_extent) as f32);
                dbase_view.set_unk_18(read_u32(W113_W_6EFC));
                dbase_view.set_unk_c((scale * y_extent) as f32);
                dbase_view.set_unk_1c(read_u32(W113_W_6EF8));
                dbase_view.set_unk_34(dbase_view.unk_34() | 1);
                platform::call1(W113_CALL_802D0F40, dbase as u32);
            }
            if mode == 3 {
                w113_submit_effect_id(base);
            }
        }
        _ => {}
    }

    platform::call3(W113_CALL_8016C850, base as u32, pane, mode);
}
