//! `dNext_c`: 5 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;
use crate::game::layouts::{DNext};
use crate::game::layouts::{NextStage};
use crate::game::layouts::{NextCourseEntry};
use crate::game::layouts::{NextPosition};
use crate::game::layouts::{StageSection3Entry};
use crate::game::layouts::{UirNextOut};
use crate::game::layouts::{UirNextHolder};


/// Copies a section-3 entry into a caller record and refreshes its slot id.
///
/// # Original
/// - Ghidra: `FUN_800cfd00` at `0x800CFD00` (220 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cfd00_FUN_800cfd00.c`
/// - observed: selects the stage object by `param_2`; copies five words from
///   `FUN_8008e3d0(stage, id)`; sets byte `+9` to `(old-1) & 0xFF`, replacing
///   `0xFF` with `param_2`; when byte `+10` is `0xFF` it loads the byte at
///   `[stage+0xC]+0x10`.
///
/// # Arguments
/// - `out`: five-word record to fill.
/// - `stage_index`: stage slot `0..=3`.
/// - `id`: section-3 id.
///
/// # Side effects
/// Writes `out..out+0x14` and possibly reads `stage+0xC`.
///
/// # Safety
/// `out` must be writable and the stage object must be populated.
///
/// # Confidence
/// high - every load/store and both remaps are explicit.
pub unsafe fn stage_section3_copy(out: usize, stage_index: u32, id: u32) {
    let out_fields = UirNextOut::at(out);
    let out_view = NextPosition::at(out);
    let stage_offset = stage_index.wrapping_mul(0x3b0);
    let mut stage = read_u32(G_STAGE_OBJECTS).wrapping_add(stage_offset) as usize;
    let stage_view = NextStage::at(stage);
    if stage_view.unk_2c() == 0 {
        stage = 0;
    }
    let entry = crate::platform::call2(0x8008_E3D0, stage as u32, id) as usize;
    let entry_fields = StageSection3Entry::at(entry);
    let entry_view = NextCourseEntry::at(entry);
    let first = entry_fields.unk_0();
    out_view.set_unk_4(entry_view.unk_4());
    out_fields.set_unk_0(first);
    let fourth = entry_view.unk_c();
    out_view.set_unk_8(entry_fields.unk_8());
    let mut slot = out_fields.unk_9().wrapping_sub(1);
    out_view.set_unk_c(fourth);
    out_view.set_unk_10(entry_fields.unk_10());
    if slot == 0xff {
        slot = stage_index as u8;
    }
    out_fields.set_unk_9(slot);
    if out_fields.unk_a() == 0xff {
        let mut stage = read_u32(G_STAGE_OBJECTS).wrapping_add(stage_offset) as usize;
        let stage_view_2 = NextStage::at(stage);
        if stage_view_2.unk_2c() == 0 {
            stage = 0;
        }
        let holder = NextStage::at(stage).unk_c() as usize;
        let holder_fields = UirNextHolder::at(holder);
        out_fields.set_unk_a(holder_fields.unk_10());
    }
}

/// Finds the stage object entry whose world cell contains `(x, y)`.
///
/// # Original
/// - Ghidra: `FUN_800cfea0` at `0x800CFEA0` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cfea0_FUN_800cfea0.c`
/// - observed: scans the `stage+0x20` list (`stage+0x90` entries of 0x14
///   bytes); entries with bit `0x80` set in `+0x10` are skipped; the object
///   class byte at `+0xB` selects one of three width/height pairs; the cell is
///   `[u16 at +0, u16 at +2]` plus that extent; on a hit the id byte at `+8` is
///   sign-extended into `out`.
///
/// # Arguments
/// - `x`: world x (f64, truncated to f32 by the original).
/// - `y`: world y; the original tests `-y`.
/// - `stage_index`: stage slot used to select the 0x3B0-byte stage object.
/// - `out`: receives the signed id byte.
///
/// # Returns
/// `1` on a hit, `0` when the list ends.
///
/// # Side effects
/// Writes `out` on a hit.
///
/// # Safety
/// The stage object and its 0x14-byte entry list must be readable; `out` must
/// be writable.
///
/// # Confidence
/// medium - the extents are observed as three constants but their unit is
/// unknown; the chained assignment in Ghidra is reproduced as the same
/// assignment tree. `param_3` is unused by the original body.
pub unsafe fn stage_object_tile_lookup(
    x: f64,
    y: f64,
    _unused: u32,
    stage_index: u32,
    out: usize,) -> u32 {
    let info = read_u32(G_STAGE_INFO) as usize;
    let mut stage = read_u32(G_STAGE_OBJECTS) as usize + stage_index as usize * 0x3b0;
    let stage_view = NextStage::at(stage);
    if stage_view.unk_2c() == 0 {
        stage = 0;
    }
    let count = NextStage::at(stage).unk_90() as i32;
    let mut entry = NextStage::at(stage).unk_20() as usize;
    let extent_a = read_f32(STAGE_EXTENT_A);
    let extent_b = read_f32(STAGE_EXTENT_B);
    let extent_c = read_f32(STAGE_EXTENT_C);
    if count > 0 {
        for _ in 0..count {
            if NextCourseEntry::at(entry).unk_10() & 0x80 == 0 {
                let class = NextCourseEntry::at(entry).unk_b() as u32;
                // observed: the chained assignments
                // `(3 < class-0x10) && (h=A, 1 < class-5) && (h=C, class!=0xE)
                //  && (w=B, class!=0xF && (w=A, h=A, class!=0x16))`
                // followed by `h=C`; the unsigned subtractions wrap.
                let mut width = extent_c;
                let mut height = extent_c;
                if 3 < class.wrapping_sub(0x10) {
                    height = extent_a;
                    if 1 < class.wrapping_sub(5) {
                        height = extent_c;
                        if class != 0x0e {
                            width = extent_b;
                            if class != 0x0f {
                                width = extent_a;
                                height = extent_a;
                                if class != 0x16 {
                                    height = extent_c;
                                }
                            }
                        }
                    }
                }
                let cell_x = NextCourseEntry::at(entry).unk_0() as f32;
                let cell_y = NextCourseEntry::at(entry).unk_2() as f32;
                let px = x as f32;
                let py = -y as f32;
                if cell_x <= px
                    && px < cell_x + width
                    && cell_y <= py
                    && py < cell_y + height
                {
                    write_u32(out, NextCourseEntry::at(entry).unk_8() as i8 as i32 as u32);
                    return 1;
                }
            }
            entry += 0x14;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800CFBF0
// ---------------------------------------------------------------------------

/// Initialises the single message record and publishes it.
///
/// # Original
/// - Ghidra: `FUN_800cfbf0` at `0x800CFBF0` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cfbf0_FUN_800cfbf0.c`
/// - observed: `*(undefined1 *)(param_1 + 0x18) = 0;` (three times),
///   `*(undefined2 *)(param_1 + 0x1c) = 0xb4;` and
///   `*(int *)(unaff_r13 + -0x56c0) = param_1;`.
///
/// # Arguments
/// - `this`: record to initialise.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x18..+0x1D` and the `r13-0x56C0` global.
///
/// # Safety
/// `this` must be writable through `+0x1D`.
///
/// # Confidence
/// high - all five stores are literal.
pub unsafe fn next_ct(this: usize) {
    let next_screen = DNext::at(this);
    next_screen.set_unk_18(0);
    next_screen.set_unk_19(0);
    next_screen.set_unk_1a(0);
    next_screen.set_unk_1c(0xb4);
    write_u32(W93_G_MESSAGE_RECORD, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800CFC10
// ---------------------------------------------------------------------------

/// Allocates and initialises the message record under the display lock.
///
/// # Original
/// - Ghidra: `FUN_800cfc10` at `0x800CFC10` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cfc10_FUN_800cfc10.c`
/// - observed: `uVar1 = thunk_FUN_802b9170();`, `iVar2 = FUN_802b9210(0x24);`,
///   the `if (iVar2 != 0) { FUN_800cfbf0(); }` arm and the closing
///   `thunk_FUN_802b9170(uVar1);`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates `0x24` bytes and publishes the record globally.
///
/// # Safety
/// The display lock must be usable from this context.
///
/// # Confidence
/// medium - the allocation and the guard are literal; `0x802B9170` is a
/// lock/token pair whose exact signature the export does not print, and the
/// constructor's argument is supplied from the allocation.
pub unsafe fn next_create_instance(heap: u32) {
    // observed: `bl 0x8016E4F0` (a `b 0x802B9170` thunk) with `r3` (the heap)
    // passed straight through.
    let token = crate::platform::call1(0x802B_9170, heap);
    let record = platform::call1(0x802B_9210, 0x24) as usize;
    if record != 0 {
        next_ct(record);
    }
    platform::call1(0x802B_9170, token);
}

// ---------------------------------------------------------------------------
// 0x800CFCA0
// ---------------------------------------------------------------------------

/// Arms the message record once.
///
/// # Original
/// - Ghidra: `FUN_800cfca0` at `0x800CFCA0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cfca0_FUN_800cfca0.c`
/// - observed: `if (*(char *)(param_1 + 0x18) == '\0') {
///   FUN_800cfd00(); *(undefined1 *)(param_1 + 0x18) = 1;
///   *(undefined1 *)(param_1 + 0x1a) = 0;
///   *(undefined4 *)(param_1 + 0x20) = param_4; }`.
///
/// # Arguments
/// - `this`: message record.
/// - `_a2`, `_a3`: printed but never read.
/// - `value`: word stored at `+0x20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// On the first call, runs `0x800CFD00` and writes `+0x18/+0x1A/+0x20`.
///
/// # Safety
/// `this` must be writable through `+0x23`.
///
/// # Confidence
/// medium - the guard and three stores are literal; `0x800CFD00` is called
/// with no recoverable argument list, so it is emitted as a no-argument call.
pub unsafe fn next_set_change_scene_next_dat(this: usize, a2: u32, a3: u32, value: u32) {
    let next_screen = DNext::at(this);
    if next_screen.unk_18() == 0 {
        // 0x800CFCC8: r3..r6 reach 0x800CFD00 unchanged (it builds an address from them).
        platform::call4(0x800C_FD00, this as u32, a2, a3, value);
        next_screen.set_unk_18(1);
        next_screen.set_unk_1a(0);
        next_screen.set_unk_20(value);
    }
}
