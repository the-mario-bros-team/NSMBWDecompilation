//! Main-`DOL` text, entry addresses `0x80100000..0x80140000` (lane 10).
//!
//! **Status: fully promoted.** This lane translated 28 functions in two passes
//! and none of them remain here:
//!
//! * clusters A-C (four-slot global state, bit table/reset, packed identifier)
//!   moved to [`crate::engine::globals`];
//! * clusters D-E (WorldMap effect slots and shared transform math) moved to
//!   [`crate::game::worldmap`].
//!
//! **Phase 1.5 staging.** Since 2026-12-03 this file is also the
//! address-partitioned staging area for untabled `main.dol` bodies in this
//! range: data-referenced starts with no `functions.tsv` row, each carrying a
//! full `# Original (untabled)` block and no ledger row. Lane P10 wrote
//! `0x80102CA0..0x801100E0` (`work/phase15/lane-P10.md`); lane P11 wrote
//! `0x80114A30..0x80124D10` (`work/phase15/lane-P11.md`). Lane P30 appended the
//! `l07` leaf slice (`0x80101BE0..0x8010B250`): 3 four-byte `blr` leaves reached
//! only from pointer tables (`work/phase15/lane-P30.md`). Lane P32 appended the
//! `l09` leaf slice (`0x80113CB0..0x801245B0`): 27 four-byte `blr` leaves
//! (`work/phase15/lane-P32.md`). Lane P106 (slice `x05`, `0x80103EC0..0x80117C00`)
//! added two `stwu` bodies and eleven unreferenced `blr` leaves
//! (`work/phase15/lane-P106.md`). All sets are appended below the promoted
//! history.
//!
//! **Why the file still exists.** `subsystems/mod.rs` still declares the lane,
//! so this module keeps a header for readers who arrive from an address in the
//! range. No promoted code lives here any more; follow the links above. The
//! Phase 1.5 untabled bodies below are staged, not promoted.
//!
//! **Evidence.** `work/ghidra/main-gb/export/functions.tsv` and the
//! per-function C files cited in the `# Original` blocks of the destination
//! modules.
//!
//! **Coverage.** `docs/COVERAGE_r80100_80140.md` tracks the range inventory and
//! `ledger/agents/r80100_80140.csv` records the final module for every row.
//!
//! **Still deferred.** The three paired-single/GQR bodies `0x80101AA0`,
//! `0x80102DB0` and `0x80103B40` were never translated, so they are not
//! promoted; they remain future targets in the coverage doc.

use crate::game::layouts::{Dat8042d648, Dat8042d6a8, Obj80115ec0Table, RecDWarningManagerCreateSource};
use crate::game::layouts::{Obj80100da0, Obj80100da0Table, Obj80103ca0, Obj80105fd0Slot, Obj801062b0Cur, Obj801062b0PCur, Obj801062b0PNext, Obj801062b0Prev, Obj801062b0Pts, Obj80115ec0, Obj80118a20MtxAddr, Obj80118a20Name, Obj80118a20TmpAddr};
use crate::game::layouts::{Obj801045a0, Obj801045a0Leaf, Obj801045a0Node, Obj801045a0Parent, Obj801045a0Secondary};
use crate::game::layouts::{DActor, DCsvData, DHbmManage, DResetManage, DWarningManager, DaFarBG, DaIce, DaIceBall, Nw4rG3dResNode, Nw4rSndDetailBasicSound, Nw4rSndSoundArchiveSoundInfo, Obj80100030, Obj80100390, Obj80100da0Arg, Obj80100da0Object, Obj80100da0Record, Obj801012f0, Obj80101990, Obj80101990Entry, Obj80101990Record, Obj80102ca0, Obj801037c0, Obj801038f0Record, Obj80103ca0Source, Obj80105370, Obj80105fd0, Obj80105fd0Row, Obj80106200, Obj801062b0, Obj801072b0, Obj801072c0, Obj801072d0, Obj80108370, Obj8010b510, Obj8010b560, Obj8010b560Object, Obj8010b6c0, Obj8010b730, Obj8010b750, Obj8010b770, Obj8010d4a0, Obj8010e6e0, Obj8010e700, Obj8010e720, Obj8010fe90, Obj80113ab0, Obj80113c80, Obj80114000, Obj80114020, Obj80115e20, Obj80118a20, Obj80118a20Bg, Obj8011a470, Obj8011b220, Obj8011d720, Obj8011d980, Obj8011e720, Obj8011e720P, Obj8011ed10, Obj8011ed10Arg, Obj8011f6d0, Obj8011fca0, Obj80121060, Obj80123a10, Obj80123a10This, Obj80124c70, Obj80124d70, ObjUpdateSoundHandles, ObjUpdateSoundHandlesState};
use crate::platform::{self, read_u32, read_u8, read_u16, read_f32, write_u8, write_u16, write_u32, write_f32, call0, call1, call2, call3, call4, call5, call6};
use crate::runtime::cpp::{ptmf_scall, Descriptor};

// ---------------------------------------------------------------------------
// 0x80114A30 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80114A30`; reached from the
///   data word at `0x8032380C`.
/// - Address: `0x80114A30`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x80114A5C`; the `+0x18` sibling `0x80114A60` follows immediately.
/// - Table: word at `0x8032380C` (single pointer site in slice s11).
/// - Observed: `stwu r1,-0x10(r1)`; `mfspr r0,lr`; `mr r5,r3`; `mr r3,r4`;
///   `stw r0,0x14(r1)`; `addi r12,r5,12`; `bl 0x802DCBFC`; `ori r0,r0,0`; the
///   epilogue restores `r0`/`r1` and returns the dispatcher's `r3`.
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset, argument swap and tail return are literal;
/// the argument roles follow the `0x8002CAE0`/`0x800408C0` siblings.
pub unsafe fn call_ptmf_scall_80114a30(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80115970 - compare the tails of two ':'-separated paths
// ---------------------------------------------------------------------------

/// Compares the tails of two `:`-separated paths and returns `1` when equal.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115970`; reached from the
///   data word at `0x80323A94`.
/// - Address: `0x80115970`, extent 136 bytes, ending at the `bclr 20,0` at
///   `0x801159F4`; two zero words follow.
/// - Table: word at `0x80323A94` (single pointer site in slice s11).
/// - Observed: `mr r31,r4` keeps the path; `li r4,58` (`:`) + `bl 0x802E1C40`
///   find its first colon and `bc 12,2` skips `addi r31,r3,1` when absent;
///   `lwz r12,0(r30)` / `lwz r12,0x20(r12)` / `bcctr` call virtual slot
///   `+0x20` on `this`; the result is searched for `:` again, then
///   `addi r3,r3,1`, `mr r4,r31` and `bl 0x802E1AB4` compare the two tails.
///   The body returns `1` when the compare is zero and `0` otherwise.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its path string (r3).
/// * `path` - candidate path string (r4).
///
/// # Returns
/// `1` when both tails are equal, `0` otherwise.
///
/// # Confidence
/// high - the same instruction sequence is already translated as
/// `crate::subsystems::r80014_80040::compare_name_after_colon_80037d80`; every branch, call and
/// constant is literal.
pub unsafe fn compare_path_suffix_80115970(this: u32, path: u32) -> u32 {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path, 0x3A);
    if colon != 0 {
        rhs = colon + 1;
    }
    let vtable = platform::read_u32(this as usize) as usize;
    let object_path = platform::call1(platform::read_u32(vtable + crate::game::vslot::SF_STATE_IDC_DA_ENEMY_ICE_C_GET_NAME) as usize, this);
    let object_colon = platform::call2(0x802E_1C40, object_path, 0x3A);
    if platform::call2(0x802E_1AB4, object_colon + 1, rhs) == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80115A00 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115A00`; reached from the
///   data word at `0x80323AA0`.
/// - Address: `0x80115A00`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x80115A2C`; the `+0x18` sibling `0x80115A30` follows immediately.
/// - Table: word at `0x80323AA0` (single pointer site in slice s11).
/// - Observed: `stwu r1,-0x10(r1)`; `mfspr r0,lr`; `mr r5,r3`; `mr r3,r4`;
///   `addi r12,r5,12`; `bl 0x802DCBFC`; `ori r0,r0,0`; epilogue; identical to
///   `0x80114A30` at a different table slot.
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the `0x8002CAE0`/`0x800408C0` siblings.
pub unsafe fn call_ptmf_scall_80115a00(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80115C20 - allocate and construct the 0x720-byte owner object
// ---------------------------------------------------------------------------

/// Allocates 0x720 bytes, runs the base constructor, installs two vtables and
/// initialises the two `0x802DC9A0` sub-object tables.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115C20`; reached from the
///   data word at `0x80323AB0`.
/// - Address: `0x80115C20`, extent 172 bytes, ending at the `bclr 20,0` at
///   `0x80115CC8`; one zero word follows.
/// - Table: word at `0x80323AB0` (single pointer site in slice s11).
/// - Observed: `li r3,0x720` + `bl 0x801628C0` allocate; a null result skips
///   to the epilogue; `bl 0x80064110` runs the base constructor; `0x80323B40`
///   is stored at `+0x60`, `0x80323C18` at `+0x394` and `this` at `+0x398`;
///   `bl 0x80069020` gets `this+0x39C`; then two `bl 0x802DC9A0` calls build
///   `this+0x438` and `this+0x498` from `(0x80015E30, 0x8001FBF0, 12, 6)`;
///   the epilogue returns the allocation pointer.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Confidence
/// medium - allocation size, vtables, offsets and call arguments are literal;
/// that `0x80064110` is the base constructor is inferred from its call shape.
pub unsafe fn create_bg_object_80115c20() -> u32 {
    let this = platform::call1(0x8016_28C0, 0x720);
    if this != 0 {
        platform::call1(0x8006_4110, this);
        let base = this as usize;
        let base_view = DaFarBG::at(base);
        base_view.as_d_actor().as_d_base_actor().as_d_base().set_unk_60(0x8032_3B40);
        base_view.set_unk_394(0x8032_3C18);
        base_view.set_unk_398(this);
        platform::call1(0x8006_9020, this.wrapping_add(0x39C));
        platform::call5(
            0x802D_C9A0,
            this.wrapping_add(0x438),
            0x8001_5E30,
            0x8000_FBF0,
            12,
            6,
        );
        platform::call5(
            0x802D_C9A0,
            this.wrapping_add(0x498),
            0x8001_5E30,
            0x8000_FBF0,
            12,
            6,
        );
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80115CD0 - release the storage only
// ---------------------------------------------------------------------------

/// Frees the object when it is non-null and `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115CD0`; reached from the
///   data word at `0x80323C20`.
/// - Address: `0x80115CD0`, extent 64 bytes, ending at the `bclr 20,0` at
///   `0x80115D0C`.
/// - Table: word at `0x80323C20` (single pointer site in slice s11).
/// - Observed: `cmpi r3,0` + `bc 12,2` skip everything for a null `this`;
///   `cmpi r4,0` + `bc 4,1` skip the release for a non-positive `flag`;
///   `bl 0x802B9280` frees `this`; the epilogue returns `r31 = this`. There is
///   no base-destructor call in this body.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - both guards, the free call and the `r31` return are literal.
pub unsafe fn release_if_deleting_80115cd0(this: u32, flag: i32) -> u32 {
    if this != 0 && flag > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80115DC0 - run six per-frame helpers and report success
// ---------------------------------------------------------------------------

/// Runs six helpers on `this` and returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115DC0`; reached from the
///   data word at `0x80323B60`.
/// - Address: `0x80115DC0`, extent 88 bytes, ending at the `bclr 20,0` at
///   `0x80115E14`; two zero words follow.
/// - Table: word at `0x80323B60` (single pointer site in slice s11).
/// - Observed: `mr r31,r3`; six `bl` calls in order at `0x80118DC0`,
///   `0x801183B0`, `0x80118450`, `0x801194A0`, `0x80119C50`, `0x80119240`,
///   each with `r3 = this`; then `li r3,1` and the epilogue.
///
/// # Arguments
/// * `this` - object passed to every helper (r3).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - the six call targets, their order and the constant return are
/// literal; the helpers' roles are not named here.
pub unsafe fn execute_far_background_80115dc0(this: u32) -> u32 {
    platform::call1(0x8011_8DC0, this);
    platform::call1(0x8011_83B0, this);
    platform::call1(0x8011_8450, this);
    platform::call1(0x8011_94A0, this);
    platform::call1(0x8011_9C50, this);
    platform::call1(0x8011_9240, this);
    1
}

// ---------------------------------------------------------------------------
// 0x8011B150 - deleting destructor over 0x8015F800 / 0x802B9280
// ---------------------------------------------------------------------------

/// Runs the `0x8015F800` destructor and frees the object when `flag` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011B150`; reached from the
///   data word at `0x80323F10`.
/// - Address: `0x8011B150`, extent 88 bytes, ending at the `bclr 20,0` at
///   `0x8011B1A4`; two zero words follow.
/// - Table: word at `0x80323F10` (single pointer site in slice s11).
/// - Observed: `cmpi r3,0` + `bc 12,2` skip the whole body for a null `this`;
///   `mr r31,r4` saves `flag`, `mr r30,r3` saves `this`; `li r4,0` +
///   `bl 0x8015F800` run the destructor; `cmpi r31,0` + `bc 4,1` guard the
///   release; `bl 0x802B9280` frees `this`; the epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, both calls, the positive-flag guard and the `r30`
/// return are literal.
pub unsafe fn clear_then_release_8011b150(this: u32, flag: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if flag > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8011B220 - walk up to five +0x30 links and dispatch slot +0x0C
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` links, calling virtual slot `+0x0C` on each child,
/// then hands the surviving node to `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011B220`; reached from the
///   data word at `0x80323EF8`.
/// - Address: `0x8011B220`, extent 220 bytes, ending at the `bclr 20,0` at
///   `0x8011B2F8`.
/// - Table: word at `0x80323EF8` (single pointer site in slice s11).
/// - Observed: `mr r31,r3`; five repetitions of `lwz r3,0x30(r31)`,
///   `lwz r12,0(r3)`, `lwz r12,0x0C(r12)`, `bcctr` with `r3 = child`; each
///   non-zero result jumps to the `0x8011B2E0` epilogue, each zero result does
///   `lwz r31,0x30(r31)` and continues; after the fifth zero result
///   `lwz r3,0x30(r31)` + `bl 0x8011B300` replaces `r31`, and the epilogue
///   calls `0x8015F930(r31)` and returns its `r3`.
///
/// # Arguments
/// * `this` - first node of the `+0x30` chain (r3).
///
/// # Returns
/// The `0x8015F930` result for the surviving node.
///
/// # Confidence
/// high - the five iterations, the `+0x30` stride, the `+0x0C` virtual slot
/// and both exit calls are literal; the node semantics are not named.
pub unsafe fn get_ancestor_number_8011b220(this: u32) -> u32 {
    let mut node = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj8011b220::at(node as usize).unk_30();
        let vtable = platform::read_u32(child as usize) as usize;
        result = platform::call1(platform::read_u32(vtable + 0x0C) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            node = Obj8011b220::at(node as usize).unk_30();
        }
    }
    let final_node = if result == 0 {
        let child = Obj8011b220::at(node as usize).unk_30();
        platform::call1(0x8011_B300, child)
    } else {
        node
    };
    platform::call1(0x8015_F930, final_node)
}

// ---------------------------------------------------------------------------
// 0x8011B470 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011B470`; reached from the
///   data words at `0x80323EFC` and `0x80323F30`.
/// - Address: `0x8011B470`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x8011B49C`.
/// - Table: words at `0x80323EFC` and `0x80323F30` (two pointer sites in slice
///   s11).
/// - Observed: `stwu r1,-0x10(r1)`; `mfspr r0,lr`; `mr r5,r3`; `mr r3,r4`;
///   `addi r12,r5,12`; `bl 0x802DCBFC`; `ori r0,r0,0`; epilogue; identical to
///   `0x80114A30` at a different table slot.
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the `0x8002CAE0`/`0x800408C0` siblings.
pub unsafe fn call_ptmf_scall_8011b470(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80123220 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80123220`; reached from the
///   data word at `0x803246C8`.
/// - Address: `0x80123220`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x8012324C`.
/// - Table: word at `0x803246C8` (single pointer site in slice s11).
/// - Observed: `stwu r1,-0x10(r1)`; `mfspr r0,lr`; `mr r5,r3`; `mr r3,r4`;
///   `addi r12,r5,12`; `bl 0x802DCBFC`; `ori r0,r0,0`; epilogue; identical to
///   `0x80114A30` at a different table slot.
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the `0x8002CAE0`/`0x800408C0` siblings.
pub unsafe fn call_ptmf_scall_80123220(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80124B70 - forward through the member dispatcher at object + 0x0C
// ---------------------------------------------------------------------------

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80124B70`; reached from the
///   data word at `0x803249D0`.
/// - Address: `0x80124B70`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x80124B9C`.
/// - Table: word at `0x803249D0` (single pointer site in slice s11).
/// - Observed: `stwu r1,-0x10(r1)`; `mfspr r0,lr`; `mr r5,r3`; `mr r3,r4`;
///   `addi r12,r5,12`; `bl 0x802DCBFC`; `ori r0,r0,0`; epilogue; identical to
///   `0x80114A30` at a different table slot.
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the `0x8002CAE0`/`0x800408C0` siblings.
pub unsafe fn call_ptmf_scall_80124b70(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
}

// ---------------------------------------------------------------------------
// 0x80124C70 - per-frame global mode/flag update
// ---------------------------------------------------------------------------

/// Runs the mode-selected helper, advances the shared frame counter and copies
/// two SDA bytes over their delayed copies; always returns `1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80124C70`; reached from the
///   data word at `0x80324A00`.
/// - Address: `0x80124C70`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x80124CF0`; three zero words follow.
/// - Table: word at `0x80324A00` (single pointer site in slice s11).
/// - Observed: when `0x8042AFD0` is non-zero, `lhz` at `0x80428732` selects:
///   `3` calls `0x80093A50`; `8` checks `0x8042A1B8` bytes `+0x19C`/`+0x19D`
///   and calls `0x80093530` unless `+0x19C != 0 && +0x19D == 0`; every other
///   value calls `0x80093530`. Then `bl 0x800B3A30`, the bytes at
///   `0x80429CF8`/`0x80429CF9` are copied to `0x80429CFA`/`0x80429CFB`, and
///   `li r3,1` returns.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - every load, branch and call target is literal; the meaning of the
/// mode word and the delayed byte pair is inferred from their use.
pub unsafe fn calc_effects_and_set_game_stop_80124c70() -> u32 {
    if platform::read_u32(0x8042_AFD0) != 0 {
        let mode = platform::read_u16(0x8042_8732);
        if mode == 3 {
            platform::call0(0x8009_3A50);
        } else if mode == 8 {
            let camera = platform::read_u32(0x8042_A1B8) as usize;
            let camera_view = Obj80124c70::at(camera);
            let first = camera_view.unk_19c();
            let second = camera_view.unk_19d();
            if first == 0 || second != 0 {
                platform::call0(0x8009_3530);
            }
        } else {
            platform::call0(0x8009_3530);
        }
    }
    platform::call0(0x800B_3A30);
    let first = platform::read_u8(0x8042_9CF8);
    let second = platform::read_u8(0x8042_9CF9);
    platform::write_u8(0x8042_9CFA, first);
    platform::write_u8(0x8042_9CFB, second);
    1
}

// ---------------------------------------------------------------------------
// 0x80124D10 - deleting destructor over 0x8006C490 / 0x80162920
// ---------------------------------------------------------------------------

/// Runs the `0x8006C490` destructor and frees through `0x80162920` when `flag`
/// is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80124D10`; reached from the
///   data word at `0x80324A28`.
/// - Address: `0x80124D10`, extent 88 bytes, ending at the `bclr 20,0` at
///   `0x80124D64`; two zero words follow.
/// - Table: word at `0x80324A28` (single pointer site in slice s11).
/// - Observed: `cmpi r3,0` + `bc 12,2` skip the body for a null `this`;
///   `mr r31,r4` saves `flag`, `mr r30,r3` saves `this`; `li r4,0` +
///   `bl 0x8006C490` run the destructor; `cmpi r31,0` + `bc 4,1` guard the
///   release; `bl 0x80162920` frees `this`; the epilogue returns `r30`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `flag` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, both calls, the positive-flag guard and the `r30`
/// return are literal.
pub unsafe fn clear_then_release_80124d10(this: u32, flag: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8006_C490, this, 0);
        if flag > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P10 - untabled starts 0x80102CA0..0x801100E0
// ---------------------------------------------------------------------------

/// Advances the table-driven timer at `+0x04`/`+0x08` and interpolates `+0x10`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80102CA0`; reached from the
///   data word at `0x803214BC`.
/// - Address: `0x80102CA0`, extent 268 bytes, ending at the `bclr 20,0` at
///   `0x80102DA8`; the word at `0x80102DAC` is zero.
/// - Table: slot `1` of the 2-word run at `0x803214B8` (word at `0x803214BC`).
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; save `r31`; `r31 = this`;
///   return `0` when `[this+0x18] == 0`; load byte `+0x0E`, clear byte
///   `+0x0C`, and a non-zero `+0x0E` returns `1`; `bl 0x8006A1C0` gates the
///   `+0x08` countdown, which is decremented while positive and resets `+0x04`
///   to `+0x04+1` at zero; compare `+0x04` with the sign-extended halfword at
///   `[[this+0x18]]`; equal clears `+0x04`, stores `0.0` at `+0x10` and the
///   `0x80102E00` result at `+0x14`; unequal adds `1.0` to `+0x10` and stores
///   `result - [this+0x10]` at `+0x14`; `bl 0x8006A1F0` sets byte `+0x0D`;
///   always returns `1`.
///
/// # Arguments
/// * `this` - object with the halfword table at `+0x18` and the timer words.
///
/// # Returns
/// `0` when the table pointer is null, otherwise `1`.
///
/// # Confidence
/// medium - every branch, store and call is literal, and the SDA constants
/// `0x8042D160` (`0.0`) / `0x8042D164` (`1.0`) are read from the image; the
/// timer/progress meaning of the fields is inferred from their use.
pub unsafe fn advance_indexed_timer_80102ca0(this: u32) -> u32 {
    let obj80102ca0 = Obj80102ca0::at(this as usize);
    if obj80102ca0.table() == 0 {
        return 0;
    }
    let finished = obj80102ca0.unk_e();
    obj80102ca0.set_unk_c(0);
    if finished != 0 {
        return 1;
    }
    if platform::call1(0x8006_A1C0, this) & 0xFF != 0 {
        let delay = obj80102ca0.delay();
        if delay as i32 > 0 {
            obj80102ca0.set_delay(delay - 1);
        }
        if obj80102ca0.delay() == 0 {
            let index = obj80102ca0.index();
            obj80102ca0.set_index(index.wrapping_add(1));
        }
    }
    let table = obj80102ca0.table() as usize;
    let index = obj80102ca0.index();
    let limit = (platform::read_u16(table) as i16 as i32) as u32;
    if index == limit {
        obj80102ca0.set_unk_c(1);
        obj80102ca0.set_index(0);
        obj80102ca0.set_unk_10(0.0);
        let value = p10_call_f32_1(0x8010_2E00, this);
        obj80102ca0.set_unk_14(value);
    } else {
        let current = obj80102ca0.unk_10();
        let next = platform::fadds(current as f64, 1.0);
        obj80102ca0.set_unk_10(next);
        let value = p10_call_f32_1(0x8010_2E00, this);
        let span = obj80102ca0.unk_10();
        obj80102ca0.set_unk_14(platform::fsubs(value as f64, span as f64));
    }
    let running = platform::call1(0x8006_A1F0, 0) & 0xFF;
    obj80102ca0.set_unk_d((running != 0) as u8);
    1
}

/// Destroys the `+0x74` element array, runs the cleanup helper and frees.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80104050`; reached from the
///   data word at `0x80321B78`.
/// - Address: `0x80104050`, extent 128 bytes, ending at the `bclr 20,0` at
///   `0x801040CC`; the next body starts at `0x801040D0`.
/// - Table: slot `0` of the 14-word run at `0x80321B78`.
/// - Observed: null `this` returns immediately; `r30 = this`, `r31 = deleting`;
///   the three later `beq` tests repeat the first null test and are dead on the
///   non-null path; `lis r4,0x8004` / `addi r4,r4,0x6490` / `li r5,8` /
///   `li r6,6` / `addi r3,r3,0x74` / `bl 0x802DCA98` walk the eight 6-word
///   elements at `+0x74`; `bl 0x80197380(this,0)`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// * `this` - object with the element array at `+0x74` (r3); may be null.
/// * `deleting` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// medium - the array geometry (8 elements, 6 words, element routine
/// `0x80046490`), both calls and the free guard are literal; the role of
/// `0x80197380` is inferred as cleanup from its `(this,0)` call shape.
pub unsafe fn teardown_then_release_80104050(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call4(0x802D_CA98, this.wrapping_add(0x74), 0x8004_6490, 8, 6);
        platform::call2(0x8019_7380, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Re-arms the `+0x3E` trigger from the `+0x1B` or `+0x1A` flags, else calls
/// the `+0x10` helper with the current value.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80108A10`; reached from the
///   data word at `0x802F4AAC`.
/// - Address: `0x80108A10`, extent 136 bytes, ending at the `bclr 20,0` at
///   `0x80108A94`; two zero words follow at `0x80108A98..0x80108AA0`.
/// - Table: word at `0x802F4AAC` (single pointer site; the first word of a
///   `{code,0,-1}` record in the `0x802F4A**` family).
/// - Observed: `bl 0x80108EF0`; a non-zero result tests byte `+0x1B`, then
///   byte `+0x1A`: each set flag calls `0x80108670(this,4)` or
///   `0x80108670(this,2)` and stores byte `1` at `+0x3E`; a zero result calls
///   `0x80108660(this,[this+0x10])`; the epilogue returns nothing.
///
/// # Arguments
/// * `this` - state-controller object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the helper, both flag tests, both argument constants and the
/// `+0x3E` stores are literal.
pub unsafe fn handle_power_reset_request_80108a10(this: u32) {
    let d_reset_manage = DResetManage::at(this as usize);
    if platform::call1(0x8010_8EF0, this) != 0 {
        if d_reset_manage.power_callback_flag() != 0 {
            platform::call2(0x8010_8670, this, 4);
            d_reset_manage.set_unk_3e(1);
        } else if d_reset_manage.reset_callback_flag() != 0 {
            platform::call2(0x8010_8670, this, 2);
            d_reset_manage.set_unk_3e(1);
        }
    } else {
        let arg = d_reset_manage.mode_prev();
        platform::call2(0x8010_8660, this, arg);
    }
}

/// Runs the three-stage controller pass: the `+0x3E` release, the
/// `0x80108330` gate and the shared-global check.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80108B30`; reached from the
///   data word at `0x802F4AC4`.
/// - Address: `0x80108B30`, extent 176 bytes, ending at the `bclr 20,0` at
///   `0x80108BDC`; the next body starts at `0x80108BE0`.
/// - Table: word at `0x802F4AC4` (single pointer site; the first word of a
///   `{code,0,-1}` record in the `0x802F4A**` family).
/// - Observed: when byte `+0x3E` is set and `0x80108EF0` returns `0`, calls
///   `0x80108E80(this)` then `0x80108D70(this)`; then `0x80108330(this)` must
///   be non-zero or the body ends; `[0x8042A040]` is passed to `0x800E0430`,
///   and its zero result with `+0x3D == 0` or a non-zero `0x80108EF0` result
///   enables `0x801083D0(this)` and `0x80108420(this)`; the epilogue returns
///   nothing.
///
/// # Arguments
/// * `this` - state-controller object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the three gates, the `r13-0x5640` global (`0x8042A040`) and all five
/// call targets are literal; the branch polarity is read from `4182`/`4082`.
pub unsafe fn execute_reset_fade_process_80108b30(this: u32) {
    let d_reset_manage = DResetManage::at(this as usize);
    if d_reset_manage.unk_3e() != 0 && platform::call1(0x8010_8EF0, this) == 0 {
        platform::call1(0x8010_8E80, this);
        platform::call1(0x8010_8D70, this);
    }
    if platform::call1(0x8010_8330, this) != 0 {
        let global = platform::read_u32(0x8042_A040);
        let gate = platform::call1(0x800E_0430, global) == 0
            && (d_reset_manage.active_save_window() == 0
                || platform::call1(0x8010_8EF0, this) != 0);
        if gate {
            platform::call1(0x8010_83D0, this);
            platform::call1(0x8010_8420, this);
        }
    }
}

/// Deleting destructor over the `+0x8C` sub-object, `0x8006C490` and the base
/// delete.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B160`; reached from the
///   data word at `0x80322338`.
/// - Address: `0x8010B160`, extent 128 bytes, ending at the `bclr 20,0` at
///   `0x8010B1DC`; the next body starts at `0x8010B1E0`.
/// - Table: slot `16` of the 18-word run at `0x803222F8` (word at `0x80322338`).
/// - Observed: null `this` returns immediately; `addic. r3,r3,0x74` stores
///   zero at `0x8042A2C4` (`r13-0x53BC`) and tests an address, so the following
///   `addic. r3,r3,0x18` (making `this+0x8C`) is also non-zero and
///   `0x8015F9F0(this+0x8C,0)` runs unconditionally; `0x8006C490(this,0)`;
///   `deleting > 0` guards `0x80162920(this)`; the epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `deleting` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, both addic tests, both stores and all three calls are
/// literal; the two repeated `beq` tests on the same address are dead.
pub unsafe fn d_goal_manager_dt(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::write_u32(0x8042_A2C4, 0);
        let member = this.wrapping_add(0x74);
        let child = member.wrapping_add(0x18);
        if member != 0 && child != 0 {
            platform::call2(0x8015_F9F0, child, 0);
        }
        platform::call2(0x8006_C490, this, 0);
        if deleting > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Stores `child` at `+0x0C` and returns `this + 4` when the child's virtual
/// slot `+0x0C` answers non-zero.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B6C0`; reached from the
///   data word at `0x803223AC`.
/// - Address: `0x8010B6C0`, extent 96 bytes, ending at the `bclr 20,0` at
///   `0x8010B71C`; the next body starts at `0x8010B720`.
/// - Table: slot `1` of the 3-word run at `0x803223A8` (word at `0x803223AC`).
/// - Observed: `r30 = this`, `r31 = child`; `r3 = child`, `lwz r12,0(child)`,
///   `lwz r12,0x0C(r12)`, `bcctr`; a non-zero result stores `child` at
///   `[this+0x0C]` and returns `this+4`; a zero result returns `0`.
///
/// # Arguments
/// * `this` - owner object whose `+0x0C` slot receives the child (r3).
/// * `child` - candidate child whose virtual slot `+0x0C` is queried (r4).
///
/// # Returns
/// `this + 4` on acceptance, otherwise `0`.
///
/// # Confidence
/// high - the virtual slot, the store and both return values are literal.
pub unsafe fn attach_child_8010b6c0(this: u32, child: u32) -> u32 {
    let obj8010b6c0 = Obj8010b6c0::at(this as usize);
    let vtable = platform::read_u32(child as usize) as usize;
    if platform::call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_ID_IS_NULL) as usize, child) == 0 {
        obj8010b6c0.set_unk_c(child);
        this.wrapping_add(4)
    } else {
        0
    }
}

/// Deleting destructor that only releases the storage.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010D290`; reached from the
///   data word at `0x80322988`.
/// - Address: `0x8010D290`, extent 64 bytes, ending at the `bclr 20,0` at
///   `0x8010D2CC`; the next body starts at `0x8010D2D0`.
/// - Table: slot `0` of the 4-word run at `0x80322988`.
/// - Observed: null `this` skips everything; `deleting > 0` guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`. There is no
///   base-destructor call in this body.
///
/// # Arguments
/// * `this` - object to release (r3); may be null.
/// * `deleting` - positive values release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - both guards, the free call and the `r31` return are literal.
pub unsafe fn release_if_deleting_8010d290(this: u32, deleting: i32) -> u32 {
    if this != 0 && deleting > 0 {
        platform::call1(0x802B_9280, this);
    }
    this
}

/// Destroys the `+0xB24` chain, five fixed sub-objects and the base object.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010D3E0`; reached from the
///   data word at `0x80322900`.
/// - Address: `0x8010D3E0`, extent 188 bytes, ending at the `bclr 20,0` at
///   `0x8010D498`; the word at `0x8010D49C` is zero.
/// - Table: slot `16` of the 18-word run at `0x803228C0` (word at `0x80322900`).
/// - Observed: null `this` returns immediately; zero is stored at
///   `0x8042A2D8` (`r13-0x53A8`); `addic. r3,r3,0xB0C` then
///   `addic. r3,r3,0x18` test only addresses, so `0x8015F9F0(this+0xB24,0)`
///   runs; then `0x80017170(this+0x8DC,-1)`, `0x80015F90(this+0x638,-1)`,
///   `0x8001A8B0(this+0x44C,-1)`, `0x80018EA0(this+0x260,-1)` and
///   `0x80019B90(this+0x74,-1)`; `0x8006C490(this,0)`; `deleting > 0` guards
///   `0x80162920(this)`; returns `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `deleting` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the offsets, the `-1` second argument and the call order are literal;
/// the five helpers are named as sub-object destructors from their `(ptr,-1)`
/// shape.
pub unsafe fn d_warning_manager_dt(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::write_u32(0x8042_A2D8, 0);
        // observed 0x8010D404, 0x8010D418: both member addresses are tested
        // (`addic.`) before the call.
        if this.wrapping_add(0xB0C) != 0 && this.wrapping_add(0xB24) != 0 {
            platform::call2(0x8015_F9F0, this.wrapping_add(0xB24), 0);
        }
        platform::call2(0x8001_7170, this.wrapping_add(0x8DC), 0xFFFF_FFFF);
        platform::call2(0x8001_5F90, this.wrapping_add(0x638), 0xFFFF_FFFF);
        platform::call2(0x8001_A8B0, this.wrapping_add(0x44C), 0xFFFF_FFFF);
        platform::call2(0x8001_8EA0, this.wrapping_add(0x260), 0xFFFF_FFFF);
        platform::call2(0x8001_9B90, this.wrapping_add(0x74), 0xFFFF_FFFF);
        platform::call2(0x8006_C490, this, 0);
        if deleting > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Validates five sub-objects and primes the `0xB50..0xB90` state block.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010D4A0`; reached from the
///   data word at `0x803228C0`.
/// - Address: `0x8010D4A0`, extent 308 bytes, ending at the `bclr 20,0` at
///   `0x8010D5D0`; the word at `0x8010D5D4` is zero.
/// - Table: slot `0` of the 18-word run at `0x803228C0`.
/// - Observed: `0x80019C10(this+0x74)`, `0x80018F20(this+0x260)`,
///   `0x8001A930(this+0x44C)`, `0x80016020(this+0x638)` and
///   `0x800171F0(this+0x8DC)` must all be non-zero, else it returns `0`;
///   stores `0/5/5/5` at `+0xB64..+0xB70`, clears bytes `+0xB8C`, `+0xB8D`,
///   `+0xB8F`, `+0xB90`, sets byte `1` at `0x8042A2DD` (`r13-0x53A3`), clears
///   `+0xB50`; when `[0x8042A028]` is non-zero copies `[entry+0x10]` from its
///   four `+0x04..+0x10` objects to `+0xB54..+0xB60`; stores `4` at
///   `+0xB7C..+0xB88`, clears `+0xB74`/`+0xB78` and returns `1`.
///
/// # Arguments
/// * `this` - object whose five sub-objects and state block are initialised.
///
/// # Returns
/// `1` when all five sub-objects validate, otherwise `0`.
///
/// # Confidence
/// medium - every check, offset and store is literal; the state block's
/// meaning is inferred from its role as initial values.
pub unsafe fn d_warning_manager_create(this: u32) -> u32 {
    let d_warning_manager = DWarningManager::at(this as usize);
    if platform::call1(0x8001_9C10, this.wrapping_add(0x74)) == 0 {
        return 0;
    }
    if platform::call1(0x8001_8F20, this.wrapping_add(0x260)) == 0 {
        return 0;
    }
    if platform::call1(0x8001_A930, this.wrapping_add(0x44C)) == 0 {
        return 0;
    }
    if platform::call1(0x8001_6020, this.wrapping_add(0x638)) == 0 {
        return 0;
    }
    if platform::call1(0x8001_71F0, this.wrapping_add(0x8DC)) == 0 {
        return 0;
    }
    d_warning_manager.set_unk_b64(0);
    d_warning_manager.set_unk_b68(5);
    d_warning_manager.set_unk_b6c(5);
    d_warning_manager.set_unk_b70(5);
    d_warning_manager.set_unk_b8c(0);
    platform::write_u8(0x8042_A2DD, 1);
    d_warning_manager.set_unk_b8d(0);
    d_warning_manager.set_unk_b8f(0);
    d_warning_manager.set_unk_b50(0);
    d_warning_manager.set_unk_b90(0);
    let source = platform::read_u32(0x8042_A028) as usize;
    if source != 0 {
        for i in 0..4 {
            let object = RecDWarningManagerCreateSource::at(source).unk_4_by_4(i) as usize;
            let object_view = Obj8010d4a0::at(object);
            DWarningManager::at(this as usize).set_unk_b54_by_4(i, object_view.unk_10());
        }
    }
    d_warning_manager.set_unk_b7c(4);
    d_warning_manager.set_unk_b80(4);
    d_warning_manager.set_unk_b84(4);
    d_warning_manager.set_unk_b88(4);
    d_warning_manager.set_unk_b74(0);
    d_warning_manager.set_unk_b78(0);
    1
}

/// Dispatches one of the `+0xB8D..+0xB8F` modes and then ticks the object at
/// `+0xB0C` through virtual slot `+0x10`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010D5E0`; reached from the
///   data word at `0x803228D8`.
/// - Address: `0x8010D5E0`, extent 120 bytes, ending at the `bclr 20,0` at
///   `0x8010D654`; the word at `0x8010D658` is zero.
/// - Table: slot `6` of the 18-word run at `0x803228C0` (word at `0x803228D8`).
/// - Observed: byte `+0xB8F` selects `0x8010DB90(this)`, else byte `+0xB8E`
///   selects `0x8010DC80(this)`, else byte `+0xB8D` selects `0x8010D760(this)`;
///   then `lwz r12,0xB0C(this)`, `lwz r12,0x10(r12)`, `bcctr` with
///   `r3 = this+0xB0C`; `li r3,1` returns.
///
/// # Arguments
/// * `this` - state-controller object (`r3`).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - the three byte selectors, their call targets and the virtual slot are
/// literal.
pub unsafe fn d_warning_manager_execute(this: u32) -> u32 {
    let d_warning_manager = DWarningManager::at(this as usize);
    if d_warning_manager.unk_b8f() != 0 {
        platform::call1(0x8010_DB90, this);
    } else if d_warning_manager.unk_b8e() != 0 {
        platform::call1(0x8010_DC80, this);
    } else if d_warning_manager.unk_b8d() != 0 {
        platform::call1(0x8010_D760, this);
    }
    let vtable = d_warning_manager.unk_b0c() as usize;
    platform::call1(
        platform::read_u32(vtable + crate::game::vslot::S_FSTATE_MGR_EXECUTE_STATE) as usize,
        this.wrapping_add(0xB0C),
    );
    1
}

/// Compares the tails of two `:`-separated paths and returns `1` when equal.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010EEE0`; reached from the
///   data word at `0x80322CB0`.
/// - Address: `0x8010EEE0`, extent 136 bytes, ending at the `bclr 20,0` at
///   `0x8010EF64`; the word at `0x8010EF68` is zero.
/// - Table: slot `5` of the 11-word run at `0x80322C9C` (word at `0x80322CB0`).
/// - Observed: `r31 = r4` keeps the path; `li r4,0x3A` + `bl 0x802E1C40`
///   find its last `:` and `bc 12,2` skips `addi r31,r3,1` when absent;
///   `lwz r12,0(this)` / `lwz r12,0x20(r12)` / `bcctr` call virtual slot
///   `+0x20`; the result is searched for `:` again, then `addi r3,r3,1`,
///   `mr r4,r31` and `bl 0x802E1AB4` compare the two tails; equal returns `1`,
///   unequal returns `0`.
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its path (r3).
/// * `path` - candidate path string (r4).
///
/// # Returns
/// `1` when both tails are equal, `0` otherwise.
///
/// # Confidence
/// high - the same instruction sequence is translated as
/// [`crate::subsystems::r80014_80040::compare_name_after_colon_80037d80`] and
/// [`compare_path_suffix_80115970`]; every branch, call and constant is literal.
pub unsafe fn compare_path_suffix_8010eee0(this: u32, path: u32) -> u32 {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path, 0x3A);
    if colon != 0 {
        rhs = colon + 1;
    }
    let vtable = platform::read_u32(this as usize) as usize;
    let object_path = platform::call1(platform::read_u32(vtable + crate::game::vslot::SF_STATE_IDC_D_WARNING_MANAGER_C_GET_NAME) as usize, this);
    let object_colon = platform::call2(0x802E_1C40, object_path, 0x3A);
    if platform::call2(0x802E_1AB4, object_colon + 1, rhs) == 0 {
        1
    } else {
        0
    }
}

/// Runs the `0x8015F800` destructor and frees when `deleting` is positive.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010FDC0`; reached from the
///   data word at `0x803232A8`.
/// - Address: `0x8010FDC0`, extent 88 bytes, ending at the `bclr 20,0` at
///   `0x8010FE14`; the word at `0x8010FE18` is zero.
/// - Table: slot `0` of the 11-word run at `0x803232A8`.
/// - Observed: null `this` skips the body; `r30 = this`, `r31 = deleting`;
///   `li r4,0` + `bl 0x8015F800`; `deleting > 0` guards
///   `bl 0x802B9280(this)`; the epilogue returns `this`.
///
/// # Arguments
/// * `this` - object to destroy (r3); may be null.
/// * `deleting` - positive values also release the storage (r4).
///
/// # Returns
/// `this`, unchanged.
///
/// # Confidence
/// high - the null guard, both calls and the positive-flag guard are literal.
pub unsafe fn clear_then_release_8010fdc0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call2(0x8015_F800, this, 0);
        if deleting > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

/// Walks up to five `+0x30` links, asking each child's virtual slot `+0x0C`,
/// then hands the survivor to `0x8010FF70` or `0x8015F930`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010FE90`; reached from the
///   data word at `0x80323290`.
/// - Address: `0x8010FE90`, extent 220 bytes, ending at the `bclr 20,0` at
///   `0x8010FF64`; the word at `0x8010FF68` is zero.
/// - Table: slot `7` of the 11-word run at `0x80323274` (word at `0x80323290`).
/// - Observed: five unrolled `lwz r3,0x30(r31)` / `lwz r12,0(r3)` /
///   `lwz r12,0x0C(r12)` / `bcctr` calls; each non-zero result jumps to the
///   `0x8010FF50` epilogue with `r31` still the parent, each zero result does
///   `lwz r31,0x30(r31)`; after the fifth zero result the child at
///   `[r31+0x30]` is passed to `0x8010FF70`, its result becomes `r31`, and the
///   epilogue returns `0x8015F930(r31)` (the word at `r31+8`).
///
/// # Arguments
/// * `this` - first node of the `+0x30` chain (r3).
///
/// # Returns
/// The word at `+0x08` of the surviving node.
///
/// # Confidence
/// high - the five iterations, the `+0x30` stride, the `+0x0C` slot and both
/// exit calls are literal; the node semantics are not named. The same shape is
/// staged as [`get_ancestor_number_8011b220`] from slice s11.
pub unsafe fn get_inherited_state_number_8010fe90(this: u32) -> u32 {
    let mut node = this;
    let mut result = 0u32;
    for probe in 0..5 {
        let child = Obj8010fe90::at(node as usize).unk_30();
        let vtable = platform::read_u32(child as usize) as usize;
        result = platform::call1(platform::read_u32(vtable + 0x0C) as usize, child);
        if result != 0 {
            break;
        }
        // observed: the node is not advanced after the fifth probe, so the
        // helper gets the fifth probed child; the link is loaded again.
        if probe != 4 {
            node = Obj8010fe90::at(node as usize).unk_30();
        }
    }
    let final_node = if result == 0 {
        let child = Obj8010fe90::at(node as usize).unk_30();
        platform::call1(0x8010_FF70, child)
    } else {
        node
    };
    platform::call1(0x8015_F930, final_node)
}

/// Forwards to the pointer-to-member at `object + 0x0C`, passing `receiver`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801100E0`; reached from the
///   data words at `0x80323294` and `0x803232C8`.
/// - Address: `0x801100E0`, extent 48 bytes, ending at the `bclr 20,0` at
///   `0x8011010C`; the next body starts at `0x80110110`.
/// - Table: slot `8` of the 11-word run at `0x80323274` (word at `0x80323294`)
///   and slot `8` of the 11-word run at `0x803232A8` (word at `0x803232C8`).
/// - Observed: `mr r5,r3` keeps the object; `mr r3,r4` makes the second
///   argument the receiver; `addi r12,r5,12` loads the descriptor;
///   `bl 0x802DCBFC` dispatches it; `ori r0,r0,0` is a nop; the epilogue
///   restores `r0`/`r1` and returns the dispatcher's `r3`.
///
/// # Arguments
/// * `object` - object whose `+0x0C` descriptor selects the member (r3).
/// * `receiver` - object forwarded as the call's `this` (r4).
///
/// # Returns
/// Whatever the member dispatcher returns in `r3`.
///
/// # Confidence
/// medium - the descriptor offset and argument swap are literal; the argument
/// roles follow the `0x8002CAE0`/`0x800408C0` siblings.
pub unsafe fn call_ptmf_scall_801100e0(object: usize, receiver: usize) -> u32 {
    ptmf_scall(receiver, Descriptor::new(object + 0x0C))
}

/// Calls a guest target with one `u32` argument and returns its `f1`.
///
/// # Safety
/// `addr` must point to a function with this ABI.
#[inline]
unsafe fn p10_call_f32_1(addr: usize, a: u32) -> f32 {
    let function = crate::platform::guest_fn!(addr, fn(u32) -> f32);
    function(a)
}

// ===========================================================================
// Lane P30 (leaf slice `l07`) - 3 four-byte leaves in
// `0x80101BE0..0x8010B250`
// ===========================================================================
//
// Three pointer-table targets whose whole body is one `blr` (`0x4E800020`).
// Every start was re-read from `work/dol/main.elf`: the preceding and
// following words are zero and the extent is exactly four bytes. No argument
// was invented.

// ---------------------------------------------------------------------------
// 0x80101BE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80101BE0`.
/// - Address: `0x80101BE0`, extent `4` bytes, the single word `blr` at
///   `0x80101BE0`; the preceding word is zero and the following word is zero.
/// - Table: the adjacent words at `0x802F4A18` and `0x802F4A1C` (slots `6` and `7` of the word run at `0x802F4A00`, after six selector constants `7,7,10,10,10,10`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn noop_80101be0() {}

// ---------------------------------------------------------------------------
// 0x80108AE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80108AE0`.
/// - Address: `0x80108AE0`, extent `4` bytes, the single word `blr` at
///   `0x80108AE0`; the preceding word is zero and the following word is zero.
/// - Table: slot `0` of the 12-byte record table at `0x802F4AB4` (word at `0x802F4AB8`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn noop_80108ae0() {}

// ---------------------------------------------------------------------------
// 0x8010B250 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B250`.
/// - Address: `0x8010B250`, extent `4` bytes, the single word `blr` at
///   `0x8010B250`; the preceding word is zero and the following word is zero.
/// - Table: slot `1` of the 12-byte record table at `0x80322460` (word at `0x80322470`; each record is `-1`, a handler word, `0`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_initialize_state_start_wait() {}

// ===========================================================================
// Lane P32 (leaf slice `l09`) - 27 four-byte leaves in
// `0x80113CB0..0x801245B0`
// ===========================================================================
//
// 27 pointer-table targets whose whole body is one `blr`
// (`0x4E800020`). Every start was re-read from `work/dol/main.elf`: the word
// after it is zero, so the extent is exactly four bytes, and the preceding
// word is `blr` or zero. No argument was invented.

// ---------------------------------------------------------------------------
// 0x80113CB0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80113CB0`.
/// - Address: `0x80113CB0`, extent `4` bytes, the single word `blr` at
///   `0x80113CB0`; the preceding and following words are zero.
/// - Table: slot `7` of the 18-record table at `0x80323614` (word at `0x80323668`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_en_hatena_balloon_finalize_state_fly() {}

// ---------------------------------------------------------------------------
// 0x80113E30 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80113E30`.
/// - Address: `0x80113E30`, extent `4` bytes, the single word `blr` at
///   `0x80113E30`; the preceding and following words are zero.
/// - Table: slot `10` of the 18-record table at `0x80323614` (word at `0x8032368C`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_en_hatena_balloon_finalize_state_escape() {}

// ---------------------------------------------------------------------------
// 0x80113F80 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80113F80`.
/// - Address: `0x80113F80`, extent `4` bytes, the single word `blr` at
///   `0x80113F80`; the preceding and following words are zero.
/// - Table: slot `15` of the 18-record table at `0x80323614` (word at `0x803236C8`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_en_hatena_balloon_initialize_state_hip_attack() {}

// ---------------------------------------------------------------------------
// 0x80113F90 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80113F90`.
/// - Address: `0x80113F90`, extent `4` bytes, the single word `blr` at
///   `0x80113F90`; the preceding and following words are zero.
/// - Table: slot `13` of the 18-record table at `0x80323614` (word at `0x803236B0`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_en_hatena_balloon_finalize_state_hip_attack() {}

// ---------------------------------------------------------------------------
// 0x80115240 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115240`.
/// - Address: `0x80115240`, extent `4` bytes, the single word `blr` at
///   `0x80115240`; the preceding and following words are zero.
/// - Table: slot `1` of the 12-record table at `0x8032396C` (word at `0x80323978`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_enemy_ice_finalize_state_freeze() {}

// ---------------------------------------------------------------------------
// 0x801152E0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801152E0`.
/// - Address: `0x801152E0`, extent `4` bytes, the single word `blr` at
///   `0x801152E0`; the preceding and following words are zero.
/// - Table: slot `4` of the 12-record table at `0x8032396C` (word at `0x8032399C`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_enemy_ice_finalize_state_revival() {}

// ---------------------------------------------------------------------------
// 0x80115350 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115350`.
/// - Address: `0x80115350`, extent `4` bytes, the single word `blr` at
///   `0x80115350`; the preceding and following words are zero.
/// - Table: slot `7` of the 12-record table at `0x8032396C` (word at `0x803239C0`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_enemy_ice_finalize_state_melt() {}

// ---------------------------------------------------------------------------
// 0x80115420 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115420`.
/// - Address: `0x80115420`, extent `4` bytes, the single word `blr` at
///   `0x80115420`; the preceding and following words are zero.
/// - Table: slot `10` of the 12-record table at `0x8032396C` (word at `0x803239E4`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_enemy_ice_finalize_state_break() {}

// ---------------------------------------------------------------------------
// 0x8011FBE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011FBE0`.
/// - Address: `0x8011FBE0`, extent `4` bytes, the single word `blr` at
///   `0x8011FBE0`; the preceding and following words are zero.
/// - Table: slot `6` of the 57-record table at `0x80324204` (word at `0x8032424C`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_initialize_state_cover() {}

// ---------------------------------------------------------------------------
// 0x8011FBF0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011FBF0`.
/// - Address: `0x8011FBF0`, extent `4` bytes, the single word `blr` at
///   `0x8011FBF0`; the preceding and following words are zero.
/// - Table: slot `4` of the 57-record table at `0x80324204` (word at `0x80324234`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_finalize_state_cover() {}

// ---------------------------------------------------------------------------
// 0x8011FCE0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011FCE0`.
/// - Address: `0x8011FCE0`, extent `4` bytes, the single word `blr` at
///   `0x8011FCE0`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `10` of the 57-record table at `0x80324204` (word at `0x8032427C`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_finalize_state_sink() {}

// ---------------------------------------------------------------------------
// 0x8011FEC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011FEC0`.
/// - Address: `0x8011FEC0`, extent `4` bytes, the single word `blr` at
///   `0x8011FEC0`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `16` of the 57-record table at `0x80324204` (word at `0x803242C4`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_finalize_state_float() {}

// ---------------------------------------------------------------------------
// 0x801200B0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801200B0`.
/// - Address: `0x801200B0`, extent `4` bytes, the single word `blr` at
///   `0x801200B0`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `19` of the 57-record table at `0x80324204` (word at `0x803242E8`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_finalize_state_small_float() {}

// ---------------------------------------------------------------------------
// 0x80120510 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80120510`.
/// - Address: `0x80120510`, extent `4` bytes, the single word `blr` at
///   `0x80120510`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `13` of the 57-record table at `0x80324204` (word at `0x803242A0`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_finalize_state_push_sink() {}

// ---------------------------------------------------------------------------
// 0x80120770 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80120770`.
/// - Address: `0x80120770`, extent `4` bytes, the single word `blr` at
///   `0x80120770`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `25` of the 57-record table at `0x80324204` (word at `0x80324330`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_finalize_state_toge_float() {}

// ---------------------------------------------------------------------------
// 0x80120940 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80120940`.
/// - Address: `0x80120940`, extent `4` bytes, the single word `blr` at
///   `0x80120940`; the preceding and following words are zero.
/// - Table: slot `28` of the 57-record table at `0x80324204` (word at `0x80324354`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_finalize_state_shake_float() {}

// ---------------------------------------------------------------------------
// 0x80121270 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80121270`.
/// - Address: `0x80121270`, extent `4` bytes, the single word `blr` at
///   `0x80121270`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `43` of the 57-record table at `0x80324204` (word at `0x80324408`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_finalize_state_yogan_dive() {}

// ---------------------------------------------------------------------------
// 0x80121D90 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80121D90`.
/// - Address: `0x80121D90`, extent `4` bytes, the single word `blr` at
///   `0x80121D90`; the preceding and following words are zero.
/// - Table: slot `55` of the 57-record table at `0x80324204` (word at `0x80324498`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_finalize_state_melt_normal() {}

// ---------------------------------------------------------------------------
// 0x801240F0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801240F0`.
/// - Address: `0x801240F0`, extent `4` bytes, the single word `blr` at
///   `0x801240F0`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `1` of the 15-record table at `0x80324860` (word at `0x8032486C`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_ball_finalize_state_fire_move() {}

// ---------------------------------------------------------------------------
// 0x80124330 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80124330`.
/// - Address: `0x80124330`, extent `4` bytes, the single word `blr` at
///   `0x80124330`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `4` of the 15-record table at `0x80324860` (word at `0x80324890`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_ball_finalize_state_move() {}

// ---------------------------------------------------------------------------
// 0x801244B0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801244B0`.
/// - Address: `0x801244B0`, extent `4` bytes, the single word `blr` at
///   `0x801244B0`; the preceding and following words are zero.
/// - Table: slot `9` of the 15-record table at `0x80324860` (word at `0x803248CC`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_ball_initialize_state_eat_in() {}

// ---------------------------------------------------------------------------
// 0x801244C0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801244C0`.
/// - Address: `0x801244C0`, extent `4` bytes, the single word `blr` at
///   `0x801244C0`; the preceding and following words are zero.
/// - Table: slot `7` of the 15-record table at `0x80324860` (word at `0x803248B4`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_ball_finalize_state_eat_in() {}

// ---------------------------------------------------------------------------
// 0x80124530 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80124530`.
/// - Address: `0x80124530`, extent `4` bytes, the single word `blr` at
///   `0x80124530`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `12` of the 15-record table at `0x80324860` (word at `0x803248F0`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_ball_initialize_state_eat_now() {}

// ---------------------------------------------------------------------------
// 0x80124540 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80124540`.
/// - Address: `0x80124540`, extent `4` bytes, the single word `blr` at
///   `0x80124540`; the preceding and following words are zero.
/// - Table: slot `10` of the 15-record table at `0x80324860` (word at `0x803248D8`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_ball_finalize_state_eat_now() {}

// ---------------------------------------------------------------------------
// 0x80124550 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80124550`.
/// - Address: `0x80124550`, extent `4` bytes, the single word `blr` at
///   `0x80124550`; the preceding and following words are zero.
/// - Table: slot `11` of the 15-record table at `0x80324860` (word at `0x803248E4`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_ball_execute_state_eat_now() {}

// ---------------------------------------------------------------------------
// 0x801245A0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801245A0`.
/// - Address: `0x801245A0`, extent `4` bytes, the single word `blr` at
///   `0x801245A0`; the preceding word is `blr` (the neighbour's epilogue) and the following word is zero.
/// - Table: slot `13` of the 15-record table at `0x80324860` (word at `0x803248FC`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_ball_finalize_state_kill() {}

// ---------------------------------------------------------------------------
// 0x801245B0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801245B0`.
/// - Address: `0x801245B0`, extent `4` bytes, the single word `blr` at
///   `0x801245B0`; the preceding and following words are zero.
/// - Table: slot `14` of the 15-record table at `0x80324860` (word at `0x80324908`; each 12-byte record is a handler word, `0`, `-1`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring word is a terminator or zero.
pub unsafe fn da_ice_ball_execute_state_kill() {}

// ===========================================================================
// Lane P31 (leaf slice `l08`) - 28 four-byte leaves in
// `0x8010B350..0x80113AD0`
// ===========================================================================
//
// 28 pointer-table targets whose whole body is one `blr` (`0x4E800020`).
// Every start was re-read from `work/dol/main.elf`: the preceding word is
// another `blr` (six starts, the neighbouring body's terminator) or zero,
// the following word is zero, and the extent is exactly four bytes. No
// argument was invented.

// ---------------------------------------------------------------------------
// 0x8010B350 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B350`.
/// - Address: `0x8010B350`, extent `4` bytes, the single word `blr` at
///   `0x8010B350`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: the data word at `0x803224A0` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_finalize_state_ki_me_pose_start_wait() {}

// ---------------------------------------------------------------------------
// 0x8010B360 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B360`.
/// - Address: `0x8010B360`, extent `4` bytes, the single word `blr` at
///   `0x8010B360`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322494` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_initialize_state_ki_me_pose() {}

// ---------------------------------------------------------------------------
// 0x8010B400 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B400`.
/// - Address: `0x8010B400`, extent `4` bytes, the single word `blr` at
///   `0x8010B400`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x8032247C` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_finalize_state_ki_me_pose() {}

// ---------------------------------------------------------------------------
// 0x8010B410 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B410`.
/// - Address: `0x8010B410`, extent `4` bytes, the single word `blr` at
///   `0x8010B410`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x803224DC` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_initialize_state_message_on_stage() {}

// ---------------------------------------------------------------------------
// 0x8010B4C0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B4C0`.
/// - Address: `0x8010B4C0`, extent `4` bytes, the single word `blr` at
///   `0x8010B4C0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x803224C4` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_finalize_state_message_on_stage() {}

// ---------------------------------------------------------------------------
// 0x8010B4D0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B4D0`.
/// - Address: `0x8010B4D0`, extent `4` bytes, the single word `blr` at
///   `0x8010B4D0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322500` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_initialize_state_score_calc() {}

// ---------------------------------------------------------------------------
// 0x8010B550 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B550`.
/// - Address: `0x8010B550`, extent `4` bytes, the single word `blr` at
///   `0x8010B550`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: the data word at `0x8032250C` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_finalize_state_message_disp() {}

// ---------------------------------------------------------------------------
// 0x8010B5E0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B5E0`.
/// - Address: `0x8010B5E0`, extent `4` bytes, the single word `blr` at
///   `0x8010B5E0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322530` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_finalize_state_message_exit() {}

// ---------------------------------------------------------------------------
// 0x8010B6A0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B6A0`.
/// - Address: `0x8010B6A0`, extent `4` bytes, the single word `blr` at
///   `0x8010B6A0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322560` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_execute_state_clear_wait() {}

// ---------------------------------------------------------------------------
// 0x8010B6B0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010B6B0`.
/// - Address: `0x8010B6B0`, extent `4` bytes, the single word `blr` at
///   `0x8010B6B0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322554` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn goal_manager_finalize_state_clear_wait() {}

// ---------------------------------------------------------------------------
// 0x8010DE20 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010DE20`.
/// - Address: `0x8010DE20`, extent `4` bytes, the single word `blr` at
///   `0x8010DE20`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322A38` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_initialize_state_warning_check() {}

// ---------------------------------------------------------------------------
// 0x8010DFC0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010DFC0`.
/// - Address: `0x8010DFC0`, extent `4` bytes, the single word `blr` at
///   `0x8010DFC0`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: the data word at `0x80322A20` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_finalize_state_warning_check() {}

// ---------------------------------------------------------------------------
// 0x8010DFD0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010DFD0`.
/// - Address: `0x8010DFD0`, extent `4` bytes, the single word `blr` at
///   `0x8010DFD0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322A5C` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_initialize_state_warning_caution() {}

// ---------------------------------------------------------------------------
// 0x8010E080 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E080`.
/// - Address: `0x8010E080`, extent `4` bytes, the single word `blr` at
///   `0x8010E080`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322A44` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_finalize_state_warning_caution() {}

// ---------------------------------------------------------------------------
// 0x8010E090 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E090`.
/// - Address: `0x8010E090`, extent `4` bytes, the single word `blr` at
///   `0x8010E090`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322A80` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_initialize_state_warning_nunchuk() {}

// ---------------------------------------------------------------------------
// 0x8010E110 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E110`.
/// - Address: `0x8010E110`, extent `4` bytes, the single word `blr` at
///   `0x8010E110`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: the data word at `0x80322A68` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_finalize_state_warning_nunchuk() {}

// ---------------------------------------------------------------------------
// 0x8010E120 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E120`.
/// - Address: `0x8010E120`, extent `4` bytes, the single word `blr` at
///   `0x8010E120`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322AA4` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_initialize_state_warning_yo_ko() {}

// ---------------------------------------------------------------------------
// 0x8010E1A0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E1A0`.
/// - Address: `0x8010E1A0`, extent `4` bytes, the single word `blr` at
///   `0x8010E1A0`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: the data word at `0x80322A8C` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_finalize_state_warning_yo_ko() {}

// ---------------------------------------------------------------------------
// 0x8010E1B0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E1B0`.
/// - Address: `0x8010E1B0`, extent `4` bytes, the single word `blr` at
///   `0x8010E1B0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322AC8` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_initialize_state_warning_exit_anime_end_wait() {}

// ---------------------------------------------------------------------------
// 0x8010E260 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E260`.
/// - Address: `0x8010E260`, extent `4` bytes, the single word `blr` at
///   `0x8010E260`; the preceding word is another `blr` (the neighbouring body's
///   terminator) and the following word is zero.
/// - Table: the data word at `0x80322AB0` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_finalize_state_warning_exit_anime_end_wait() {}

// ---------------------------------------------------------------------------
// 0x8010E270 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E270`.
/// - Address: `0x8010E270`, extent `4` bytes, the single word `blr` at
///   `0x8010E270`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322AEC` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_initialize_state_warning_battery() {}

// ---------------------------------------------------------------------------
// 0x8010E2F0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E2F0`.
/// - Address: `0x8010E2F0`, extent `4` bytes, the single word `blr` at
///   `0x8010E2F0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322AD4` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_finalize_state_warning_battery() {}

// ---------------------------------------------------------------------------
// 0x8010E300 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E300`.
/// - Address: `0x8010E300`, extent `4` bytes, the single word `blr` at
///   `0x8010E300`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322B10` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_initialize_state_warning_error() {}

// ---------------------------------------------------------------------------
// 0x8010E3E0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E3E0`.
/// - Address: `0x8010E3E0`, extent `4` bytes, the single word `blr` at
///   `0x8010E3E0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322AF8` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_finalize_state_warning_error() {}

// ---------------------------------------------------------------------------
// 0x8010E3F0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E3F0`.
/// - Address: `0x8010E3F0`, extent `4` bytes, the single word `blr` at
///   `0x8010E3F0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322B34` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_initialize_state_warning_save_error() {}

// ---------------------------------------------------------------------------
// 0x8010E480 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E480`.
/// - Address: `0x8010E480`, extent `4` bytes, the single word `blr` at
///   `0x8010E480`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80322B1C` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn warning_manager_finalize_state_warning_save_error() {}

// ---------------------------------------------------------------------------
// 0x80113940 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80113940`.
/// - Address: `0x80113940`, extent `4` bytes, the single word `blr` at
///   `0x80113940`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80323620` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn da_en_hatena_balloon_finalize_state_disp_fly_wait() {}

// ---------------------------------------------------------------------------
// 0x80113AD0 - empty leaf (pointer table)
// ---------------------------------------------------------------------------

/// Empty pointer-table leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80113AD0`.
/// - Address: `0x80113AD0`, extent `4` bytes, the single word `blr` at
///   `0x80113AD0`; the preceding word is zero and the following word is zero.
/// - Table: the data word at `0x80323644` (single pointer site in slice
///   `l08`), role unknown.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the pointer word names it,
/// and the neighbouring words are a terminator or zero.
pub unsafe fn da_en_hatena_balloon_finalize_state_disp_fly_move() {}

// ===========================================================================
// Lane P64 - remaining data-referenced standard-prologue starts
// ===========================================================================
//
// Slice `work/phase15/u2/u05.tsv`: seven more candidates fall in this band.
// Every start was re-read from `work/dol/main.elf` (word 0 is `stwu r1` and
// the preceding word is `blr`, a branch, `nop` or zero); skipped starts and
// their reasons are in `work/phase15/lane-P64.md`.

/// Resets five embedded sub-objects unless the state word is `5`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010D670`; reached from the
///   data word at `0x803228E4`.
/// - Address: `0x8010D670`, extent 92 bytes, ending at the `bclr 20,0` at
///   `0x8010D6CC`; the next prologue starts at `0x8010D6D0`.
/// - Table: slot `9` of the run at `0x803228C0` (word at `0x803228E4`), role
///   unknown.
/// - Observed: `stwu r1,-0x10`; `mflr`; `r31 = r3`; if
///   `lwz 0xB68(r3) != 5` then five calls with `r3 = this + 0x74`,
///   `+0x260`, `+0x44C`, `+0x638`, `+0x8DC`; always returns `1`.
///
/// # Arguments
/// * `this` - object whose five sub-objects are reset (`r3`).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - the state compare, all five offsets and both calls are literal;
/// the callees are unnamed reset routines chosen by their member offsets.
pub unsafe fn d_warning_manager_draw(this: u32) -> u32 {
    let d_warning_manager = DWarningManager::at(this as usize);
    if d_warning_manager.unk_b68() != 5 {
        platform::call1(0x8001_9DE0, this + 0x74);
        platform::call1(0x8001_90F0, this + 0x260);
        platform::call1(0x8001_AB00, this + 0x44C);
        platform::call1(0x8001_62C0, this + 0x638);
        platform::call1(0x8001_7440, this + 0x8DC);
    }
    1
}

/// Forwards both register arguments to the member descriptor at `interface + 0x24`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010E7A0`; reached from the
///   data word at `0x80322CC4`.
/// - Address: `0x8010E7A0`, extent 44 bytes, ending at the `bclr 20,0` at
///   `0x8010E7CC`; the `+0x18` sibling starts at `0x8010E7D0`.
/// - Table: slot `10` of the run at `0x80322C9C` (word at `0x80322CC4`), role
///   unknown.
/// - Observed: `mr r5,r3` keeps the descriptor object, `mr r3,r4` makes the
///   second argument the receiver, `addi r12,r5,0x24` loads the descriptor and
///   `bl 0x802DCBFC` dispatches it; `ori r0,r0,0` is a nop.
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read (`r3`).
/// * `object` - receiver forwarded in `r3`/`r4` (`r4`).
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Confidence
/// high - the register moves and descriptor offset are the whole body.
pub unsafe fn call_interface_slot_24_8010e7a0(interface: u32, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface as usize, object, 0x24)
}

/// Compares the tails of two `:`-separated strings and returns `1` on a match.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801149A0`; reached from the
///   data word at `0x80323800`.
/// - Address: `0x801149A0`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x80114A24`; the following words are zero.
/// - Table: slot `5` of the run at `0x803237EC` (word at `0x80323800`), role
///   unknown.
/// - Observed: `bl 0x802E1C40(text, 0x3A)`, virtual `+0x20` on `this`, a
///   second `0x802E1C40`, then `bl 0x802E1AB4(result + 1, key)`; returns `1`
///   when that byte compare is zero, otherwise `0`.
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` slot is called (`r3`).
/// * `text` - first key string (`r4`).
///
/// # Returns
/// `1` when the two tails match, otherwise `0`.
///
/// # Confidence
/// medium - the listing is the same `0x3A`-key shape as its neighbours.
pub unsafe fn compare_key_suffix_801149a0(this: u32, text: u32) -> u32 {
    let mut key = text;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let second = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, second, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

/// Draws the far background: its frustum first, then its `3 x 9` models and one
/// extra model.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115E20`; reached from the
///   data word at `0x80323B6C`.
/// - Address: `0x80115E20`, extent 144 bytes, ending at the `bclr 20,0` at
///   `0x80115EB0`; the following words are zero.
/// - Table: slot `9` of the run at `0x80323B48` (word at `0x80323B6C`), role
///   unknown.
/// - Observed: `stwu r1,-0x20`; `bl 0x80118760`; a three-iteration outer loop
///   over a `0x24`-byte stride and a nine-iteration inner loop over a 4-byte
///   stride loads `r4 = this + j*0x24 + i*4 + 0x3C4` and calls
///   `0x80116050(this, r4)`; afterwards `r4 = this + 0x430` is visited when
///   non-zero and `*(r4 + 0x14) != 0`; returns `1`.
///
/// # Arguments
/// * `this` - owner of the field array (`r3`).
///
/// # Returns
/// `1`.
///
/// # Confidence
/// medium - all strides, bounds and the extra visit are literal; what the
/// array elements are is inferred from the per-element call.
pub unsafe fn apply_to_slot_grid_80115e20(this: u32) -> u32 {
    let da_far_bg = DaFarBG::at(this as usize);
    platform::call1(0x8011_8760, this);
    for outer in 0..3u32 {
        for inner in 0..9u32 {
            let slot = platform::read_u32(
                (this + 0x3C4 + outer.wrapping_mul(0x24) + inner.wrapping_mul(4)) as usize,
            );
            platform::call2(0x8011_6050, this, slot);
        }
    }
    let extra = da_far_bg.unk_430();
    let extra_view = Obj80115e20::at(extra as usize);
    if extra != 0 && extra_view.unk_14() != 0 {
        platform::call2(0x8011_6050, this, extra);
    }
    1
}

/// Tears down the embedded `0x498`/`0x438` members and optionally frees `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011A2E0`; reached from the
///   data word at `0x80323B88`.
/// - Address: `0x8011A2E0`, extent 152 bytes, ending at the `bclr 20,0` at
///   `0x8011A378`; the following words are zero.
/// - Table: slot `16` of the run at `0x80323B48` (word at `0x80323B88`), role
///   unknown.
/// - Observed: `stwu r1,-0x20`; null gate on `r3`; two
///   `bl 0x802DCA98(ptr, 0x8000FBF0, 0xC, 6)` calls on `this + 0x498` and
///   `this + 0x438`; `bl 0x80069060(this + 0x39C, -1)`;
///   `bl 0x800642B0(this, 0)`; a positive `r4` runs
///   `bl 0x80162920(this)`; returns `this`.
///
/// # Arguments
/// * `this` - object to tear down, or zero to return immediately (`r3`).
/// * `deleting` - positive to free the allocation (`r4`).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - all offsets, constants and guards are literal; the first two
/// calls are inferred to destroy the embedded members from their pointer
/// arguments.
pub unsafe fn teardown_sub_objects_and_release_8011a2e0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::call4(0x802D_CA98, this + 0x498, 0x8000_FBF0, 0x0C, 6);
        platform::call4(0x802D_CA98, this + 0x438, 0x8000_FBF0, 0x0C, 6);
        platform::call2(0x8006_9060, this + 0x39C, 0xFFFF_FFFF);
        platform::call2(0x8006_42B0, this, 0);
        if deleting > 0 {
            platform::call1(0x8016_2920, this);
        }
    }
    this
}

/// Advances two clamped float accumulators and publishes them to a child.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011D720`; reached from the
///   data word at `0x802F4CE0`.
/// - Address: `0x8011D720`, extent 184 bytes, ending at the `bclr 20,0` at
///   `0x8011D7D8`; the following words are zero.
/// - Table: slot `0` of the run at `0x802F4CE0` (word at `0x802F4CE0`), role
///   unknown.
/// - Observed: `stwu r1,-0x10`; `r31 = r3`; for each of the two axes, the
///   field at `+0x544`/`+0x548` is advanced by the delta at `+0x54C`/`+0x550`,
///   clamped to `1.0` when it is `>= 0.5 * field(+0x5B4/+0x5B8) - 1.0`, then
///   four `bl` calls on `this + 0x460` with `-x`, `0.5*max_y + y`, `x` and
///   `0.5*max_y - y` in `f1`.
///
/// # Arguments
/// * `this` - object holding the two accumulators and their bounds (`r3`).
///
/// # Returns
/// Nothing; `r3` after the last call is not the body's result.
///
/// # Confidence
/// medium - every load, single-precision op and call is literal; the four
/// callees are unnamed setters on the child at `+0x460`.
pub unsafe fn update_scroll_offsets_8011d720(this: u32) {
    let obj8011d720 = Obj8011d720::at(this as usize);
    let max_x = obj8011d720.max_x();
    let mut x = obj8011d720.scroll_x();
    x += obj8011d720.unk_54c();
    let limit_x = 0.5f32 * max_x - 1.0;
    obj8011d720.set_scroll_x(x);
    if x >= limit_x {
        x = limit_x;
        obj8011d720.set_scroll_x(x);
    }

    let max_y = obj8011d720.max_y();
    let mut y = obj8011d720.scroll_y();
    y += obj8011d720.unk_550();
    // Unlike x, the y limit is not halved.
    let limit_y = max_y - 1.0;
    obj8011d720.set_scroll_y(y);
    if y >= limit_y {
        y = limit_y;
        obj8011d720.set_scroll_y(y);
    }

    let child = this + 0x460;
    /// Calls the guest function at `addr` with an object and one float.
    unsafe fn set_f32(addr: usize, child: u32, value: f32) {
        let call = crate::platform::guest_fn!(addr, fn(u32, f32));
        call(child, value);
    }
    set_f32(0x8007_FCE0, child, -x);
    set_f32(0x8007_FD10, child, y);
    set_f32(0x8007_FD40, child, x);
    set_f32(0x8007_FD60, child, 0.0);
}

/// Compares the tails of two `:`-separated strings and returns `1` on a match.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80123190`; reached from the
///   data word at `0x803246BC`.
/// - Address: `0x80123190`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x80123214`; the following words are zero.
/// - Table: slot `5` of the run at `0x803246A8` (word at `0x803246BC`), role
///   unknown.
/// - Observed: `bl 0x802E1C40(text, 0x3A)`, virtual `+0x20` on `this`, a
///   second `0x802E1C40`, then `bl 0x802E1AB4(result + 1, key)`; returns `1`
///   when that byte compare is zero, otherwise `0`.
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` slot is called (`r3`).
/// * `text` - first key string (`r4`).
///
/// # Returns
/// `1` when the two tails match, otherwise `0`.
///
/// # Confidence
/// medium - the listing is the same `0x3A`-key shape as its neighbours.
pub unsafe fn compare_key_suffix_80123190(this: u32, text: u32) -> u32 {
    let mut key = text;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let second = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, second, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80124AE0 - compare the tails of two ':'-separated paths
// ---------------------------------------------------------------------------

/// Compares the tails of two `:`-separated paths and returns `1` on a match.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80124AE0`; reached from the
///   data word at `0x803249C4`.
/// - Address: `0x80124AE0`, extent 136 bytes, ending at the `bclr 20,0` at
///   `0x80124B64`; the following two words are zero.
/// - Table: slot `5` of the run at `0x803249B0` (word at `0x803249C4`), role
///   unknown.
/// - Observed: `mr r31,r4` keeps the candidate path; `li r4,58` +
///   `bl 0x802E1C40` find its last `:` and a non-zero result moves `r31` past
///   it; `lwz r12,0(r30)` / `lwz r12,0x20(r12)` / `bcctr` call virtual slot
///   `+0x20` on `this`; that result is searched for `:` again, then
///   `addi r3,r3,1`, `mr r4,r31` and `bl 0x802E1AB4` compare the tails; the
///   body returns `1` when the compare is zero and `0` otherwise.
///
/// # Arguments
/// * `this` - object whose virtual `+0x20` slot returns its path (r3).
/// * `path` - candidate path string (r4).
///
/// # Returns
/// `1` when both tails are equal, otherwise `0`.
///
/// # Confidence
/// high - the same instruction sequence is already transcribed as
/// `compare_path_suffix_80115970` and `compare_key_suffix_80123190`; every branch and call is literal.
pub unsafe fn compare_key_suffix_80124ae0(this: u32, path: u32) -> u32 {
    let mut key = path;
    let colon = platform::call2(0x802E_1C40, key, 0x3A);
    if colon != 0 {
        key = colon.wrapping_add(1);
    }
    let second = crate::game::bases::vmethod0(this as usize, 0x20);
    let colon = platform::call2(0x802E_1C40, second, 0x3A);
    let found = platform::call2(0x802E_1AB4, colon.wrapping_add(1), key);
    if found == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P80: unreferenced `.text` starts (no data word names them).
//
// Source slice: `work/phase15/v2/v10.tsv`.  Of its 28 prologue-shaped starts,
// 4 are the trailing `bclr 20,0` of the function before them (the scan sees a
// `blr` after a conditional branch); 9 more are real starts left for a later
// pass because their bodies are large.  The 4 starts in this range are below
// and the 11 starts above `0x80140000` are in `r80140_80180.rs`.  Every body
// carries `# Original (untabled)`, is placed by address and never gets a
// ledger row.
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// 0x8011ED10 - copy a virtual slot's byte and forward through an embedded object
// ---------------------------------------------------------------------------

/// Dispatches a virtual slot, mirrors the returned byte into two fields, and
/// forwards the result through two helpers and an embedded object's vtable.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011ED10`.
/// - Address: `0x8011ED10`, extent `140` bytes, ending at the `bclr 20,0` at
///   `0x8011ED9C`; the two words before the start are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `r31 = arg`; slot `+0x6C` of the vtable at `arg+0x60` is called
///   with `(arg, arg)` (the incoming `r4` is still `arg`); the returned byte
///   is stored at `this+0x38D` and sign-extended into `this+0x5C4`; `arg` is
///   stored at `this+0x498`; `0x80065480(this, 17, extbyte)` and
///   `0x800B3780(this+0x5C4, 17)` follow; finally slot `+0x18` of the vtable
///   at `this+0x394` is called with `(this+0x394, 0x803759B8)`.
///
/// # Arguments
/// * `this` - object receiving the copied fields (r3).
/// * `arg` - object whose `+0x60` vtable slot `+0x6C` is invoked (r4).
///
/// # Returns
/// The value returned by the last virtual call in `r3`.
///
/// # Confidence
/// medium - every offset, slot and call target is literal; the roles of the
/// copied byte and of the `0x803759B8` descriptor are inferred from their use.
pub unsafe fn enter_ice_carried_state_8011ed10(this: u32, arg: u32) -> u32 {
    let arg_view = Obj8011ed10Arg::at(arg as usize);
    let obj8011ed10 = Obj8011ed10::at(this as usize);
    let vtable = arg_view.unk_60();
    let method = platform::read_u32(vtable as usize + 0x6C);
    let object = platform::call2(method as usize, arg, arg);
    let byte = platform::read_u8(object as usize);
    obj8011ed10.set_unk_38d(byte);
    let signed = (byte as i8) as i32 as u32;
    obj8011ed10.set_unk_5c4(signed);
    obj8011ed10.set_unk_498(arg);
    platform::call3(0x8006_5480, this, 17, signed);
    let value = obj8011ed10.unk_5c4();
    platform::call2(0x800B_3780, value, 17);
    let embedded = this.wrapping_add(0x394);
    let vtable = platform::read_u32(embedded as usize);
    let method = platform::read_u32(vtable as usize + 0x18);
    platform::call2(method as usize, embedded, 0x8037_59B8)
}

// ---------------------------------------------------------------------------
// 0x801299F4 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801299F4`.
/// - Address: `0x801299F4`, extent `4` bytes, the single word `blr` at
///   `0x801299F4`; the preceding word is the unconditional tail branch
///   `b 0x80056C70` at `0x801299F0` and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following word is zero.
pub unsafe fn noop_801299f4() {}

// ---------------------------------------------------------------------------
// 0x8012AB38 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8012AB38`.
/// - Address: `0x8012AB38`, extent `4` bytes, the single word `blr` at
///   `0x8012AB38`; the preceding word is the unconditional tail branch
///   `b 0x8004CA60` at `0x8012AB34` and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following word is zero.
pub unsafe fn noop_8012ab38() {}

// ---------------------------------------------------------------------------
// 0x8012CF70 - empty leaf after a tail branch
// ---------------------------------------------------------------------------

/// Empty leaf; returns immediately without touching a register.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8012CF70`.
/// - Address: `0x8012CF70`, extent `4` bytes, the single word `blr` at
///   `0x8012CF70`; the preceding word is the unconditional tail branch
///   `b 0x8008FBA0` at `0x8012CF6C` and the following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads
///   an argument register.
///
/// # Arguments
/// None; the body reads no argument register.
///
/// # Returns
/// Nothing (empty leaf).
///
/// # Confidence
/// high - the 4-byte body is exactly one `blr`, the preceding word is a tail
/// branch and the following words are zero.
pub unsafe fn noop_8012cf70() {}

// ---------------------------------------------------------------------------
// Phase 1.5 lane P78: unreferenced `.text` starts in `0x8010xxxx`, from
// `work/phase15/v2/v08.tsv` (see `work/phase15/lane-P78.md`).
// ---------------------------------------------------------------------------

/// Finds the first slot that accepts `value` under a per-slot mask and copies
/// its five-byte entry to `out`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80100030`.
/// - Address: `0x80100030`, extent 448 bytes, ending at the `bclr 20,0` at
///   `0x801001F0`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a `blr` after an epilogue.
/// - Observed: `stwu r1,-0x30`; builds the current record base from
///   `*(manager+0x338C) * 0x16518 + 0x3394` and tries masks `4`, `8`, `0x10`,
///   `0x20`, `0x40` with `0x800F57A0(base, value, mask)`, remembering the
///   first hit index or `-1`; then masks the same `0x3394` records (stride
///   `0x16518`, count at `+0x3390`) with `*(0x802F3460 + bit*4)`, skipping the
///   current index, and scans 192 slots with `0x800F57A0`; the first hit is
///   fetched with `0x800F56B0` and five bytes are copied to `out`.
///
/// # Arguments
/// * `manager` - record owner (`r3`) with `+0x338C`/`+0x3390`.
/// * `value` - searched value (`r4`).
/// * `out` - five-byte destination (`r5`).
///
/// # Returns
/// The hit record index, or `0` when no record accepts it.
///
/// # Safety
/// `manager` must own the `0x3394` record array; `out` must be writable.
///
/// # Confidence
/// medium - the masks, strides, counts, both call shapes and the five-byte
/// copy are literal; the meaning of the records is unknown.
pub unsafe fn find_unflagged_slot_other_record_80100030(manager: u32, value: u32, out: u32) -> u32 {
    let manager_view = Obj80100030::at(manager as usize);
    let current = manager_view.unk_338c();
    let base = manager
        .wrapping_add(current.wrapping_mul(0x16518))
        .wrapping_add(0x3394);

    let mut bit_index: i32 = -1;
    for (i, mask) in [4u32, 8, 0x10, 0x20, 0x40].iter().enumerate() {
        if platform::call3(0x800F_57A0, base, value, *mask) != 0 {
            bit_index = i as i32;
            break;
        }
    }

    let mask = read_u32((0x802F_3460u32.wrapping_add((bit_index as u32) << 2)) as usize);
    let records = manager_view.unk_3390();
    let mut record = 0u32;
    while (record as i32) < records as i32 {
        if record != manager_view.unk_338c() {
            let record_base = manager
                .wrapping_add(record.wrapping_mul(0x16518))
                .wrapping_add(0x3394);
            let mut slot = 0u32;
            while slot < 192 {
                if platform::call3(0x800F_57A0, record_base, slot, mask) != 0 {
                    let entry = platform::call2(0x800F_56B0, record_base, slot);
                    platform::call3(0x802E_19F8, out, entry, 5);
                    return record;
                }
                slot += 1;
            }
        }
        record += 1;
    }
    0
}

/// Returns the first slot of the current record that accepts `value`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80100390`.
/// - Address: `0x80100390`, extent 148 bytes, ending at the `bclr 20,0` at
///   `0x80100424`; three zero words follow.
/// - Table: none - `unreferenced` in `work/phase15/v2/v08.tsv`; the preceding
///   word is a `blr`.
/// - Observed: `stwu r1,-0x20`; `stride = 0x16518`; builds
///   `manager + *(manager+0x338C)*stride + 0x3394`, reads the count at
///   `+0x33A0` (base `+0x0C`), and returns the first `i` for which
///   `0x800F57A0(base, i, value)` is non-zero; returns `-1` when none.
///
/// # Arguments
/// * `manager` - record owner (`r3`) with `+0x338C`.
/// * `value` - searched value (`r4`).
///
/// # Returns
/// The accepting slot index, or `0xFFFFFFFF`.
///
/// # Safety
/// `manager` must own the `0x3394` record array.
///
/// # Confidence
/// medium - the stride, count offset, call shape and `-1` fallback are
/// literal; the slot meaning is unknown.
pub unsafe fn find_slot_with_value_80100390(manager: u32, value: u32) -> u32 {
    let manager_view = Obj80100390::at(manager as usize);
    let mut slot = 0u32;
    loop {
        // observed 0x801003EC..0x801003F8: index and count are loaded on every pass.
        let index = manager_view.unk_338c();
        let base = manager
            .wrapping_add(index.wrapping_mul(0x16518))
            .wrapping_add(0x3394);
        if (slot as i32) >= DCsvData::at(base as usize).unk_c() as i32 {
            break;
        }
        if platform::call3(0x800F_57A0, base, slot, value) != 0 {
            return slot;
        }
        slot += 1;
    }
    0xFFFF_FFFF
}

// ---------------------------------------------------------------------------
// 0x80100AA0 - probe two world-record masks and return 47 or a boolean
// ---------------------------------------------------------------------------

/// Probes one world record with two flag masks: `0x01000000` short-circuits to `47`,
/// `0x00800000` yields `0`/`1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80100AA0`.
/// - Address: `0x80100AA0`, extent 152 bytes, ending at the `bclr 20,0` at
///   `0x80100B38`; the preceding words are zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `stwu r1,-0x20`; the scene word `*(r13-0x54F4)` supplies
///   `+0x338C` (world index); `index * 0x16518 + scene + 0x3394` is passed as
///   the table to `0x800F57A0(table, arg, 0x01000000)`; a non-zero result returns
///   `47`; otherwise the index is reloaded, the same table is probed with
///   `0x00800000`, and `(result | -result) >> 31` selects `1`/`0`.
///
/// # Arguments
/// * `index` - record index passed in `r4` (`r3` is forwarded unchanged).
///
/// # Returns
/// `47` when the `0x01000000` probe hits, else `1` when the `0x00800000` probe hits and
/// `0` otherwise.
///
/// # Confidence
/// medium - the stride, masks, early `47` and final bit test are literal; the
/// meaning of the two masks follows the `0x800F57A0` mask semantics.
pub unsafe fn test_record_flag_bits_80100aa0(index: u32) -> u32 {
    let scene = platform::read_u32(0x8042_A18C);
    let scene_view = Obj80100390::at(scene as usize);
    let world = scene_view.unk_338c();
    let record = scene
        .wrapping_add(world.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    if platform::call3(0x800F_57A0, record, index, 0x0100_0000) != 0 {
        return 47;
    }
    let world = scene_view.unk_338c();
    let record = scene
        .wrapping_add(world.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    if platform::call3(0x800F_57A0, record, index, 0x0080_0000) != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80100B40 - map a world-record entry to a four/five/six action code
// ---------------------------------------------------------------------------

/// Maps a world-record entry to action code `4`, `5` or `6`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80100B40`.
/// - Address: `0x80100B40`, extent 132 bytes, ending at the `bclr 20,0` at
///   `0x80100BC4`; the preceding word is zero and the following words are zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `bl 0x80100940` (the `r13-0x54E0` list counter); a positive
///   count returns `5`; otherwise the `0x16518`-stride world record is passed
///   to `0x800F56B0(table, arg)`, its result to `0x800F9530`, and that result
///   to `0x800F9840`; `v-1 <= 2` or `v == 8` returns `6`, everything else `4`.
///
/// # Arguments
/// * `object` - value forwarded to `0x800F56B0` as the record index (`r4`).
///
/// # Returns
/// `5` when the list counter is positive, else `6` or `4`.
///
/// # Confidence
/// medium - the count gate, stride and `4`/`5`/`6` branches are literal; the
/// accessor roles come from the `dsys` names for the same three callees.
pub unsafe fn select_action_code_by_course_type_80100b40(object: u32) -> u32 {
    if (platform::call1(0x8010_0940, 0) as i32) > 0 {
        return 5;
    }
    let scene = platform::read_u32(0x8042_A18C);
    let scene_view = Obj80100390::at(scene as usize);
    let world = scene_view.unk_338c();
    let table = scene
        .wrapping_add(world.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    let entry = platform::call2(0x800F_56B0, table, object);
    let id = platform::call1(0x800F_9530, entry);
    let state = platform::call1(0x800F_9840, id) as i32;
    let delta = state.wrapping_sub(1) as u32;
    if delta <= 2 || state == 8 {
        6
    } else {
        4
    }
}

// ---------------------------------------------------------------------------
// 0x80100CA0 - threshold ladder for two single-precision values
// ---------------------------------------------------------------------------

/// Selects a `0`/`1` flag from two values against a mode-dependent threshold.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80100CA0`.
/// - Address: `0x80100CA0`, extent 236 bytes, ending at the `bclr 20,0` at
///   `0x80100D8C`; the preceding word is zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: modes `24`, `25`, `3`, `21` and `22` compare against `16.0`
///   and `36.0`; mode `6` resets the flag and compares against `10.0` and
///   `30.0`; each block sets the flag for `a < low && b >= low` or
///   `a < high && b >= high` (the `cror 2,1,2` makes the test inclusive);
///   `bl 0x80100F70(mode)` and `flag == 2` gate the result.
///
/// # Arguments
/// * `mode` - selector in `r3`.
/// * `flag` - value compared with `2` in `r4`.
/// * `a` - first single-precision value (`f1`).
/// * `b` - second single-precision value (`f2`).
///
/// # Returns
/// The threshold flag when `0x80100F70(mode)` is zero or `flag == 2`, else `0`.
///
/// # Confidence
/// medium - every threshold, mode and branch is literal; NaN/unordered
/// comparisons are not modelled and the meaning of `0x80100F70` is unknown.
pub unsafe fn test_threshold_crossing_80100ca0(mode: u32, flag: u32, a: f32, b: f32) -> u32 {
    let mut enabled = 0u32;
    if mode == 24 || mode == 25 || mode == 3 || mode == 21 || mode == 22 {
        if (a < 16.0 && b >= 16.0) || (a < 36.0 && b >= 36.0) {
            enabled = 1;
        }
    }
    if mode == 6 {
        enabled = 0;
        if (a < 10.0 && b >= 10.0) || (a < 30.0 && b >= 30.0) {
            enabled = 1;
        }
    }
    if platform::call1(0x8010_0F70, mode) == 0 || flag == 2 {
        enabled
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x801012F0 - compare two world-record keys against a generated prefix
// ---------------------------------------------------------------------------

/// Builds a two-letter prefix and compares it against two world records.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801012F0`.
/// - Address: `0x801012F0`, extent 308 bytes, ending at the `bclr 20,0` at
///   `0x80101424`; the preceding word is zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: the `r13-0x54E0` state must have `+0x18C` non-zero; `0x800FC810`
///   selects the bytes `"Fk00\0"` and `0x800FC830` (called with `r3 = 0`) the
///   bytes `"Ka00\0"`, written to `r1+8`; the `0x16518`-stride world record is
///   built twice and `0x800F56B0` indexes it with the state's `+0x22C` and
///   `+0x230` words; `0x802E1BD0(record, r1+8, 3)` is compared twice and the
///   body returns `1` when the first compare is zero or the second is zero.
///
/// # Arguments
/// None; all inputs come from the two `r13` globals.
///
/// # Returns
/// `1` unless both three-byte comparisons are non-zero, then `0`.
///
/// # Confidence
/// medium - the gate, byte literals, stride and compare lengths are literal;
/// the `r1+8` buffer is left uninitialised when both selectors fail, which is
/// preserved with `at_frame_unwritten`.
pub unsafe fn match_region_key_801012f0() -> u32 {
    let state = platform::read_u32(0x8042_A1A0);
    let state_view = Obj801012f0::at(state as usize);
    if state_view.unk_18c() == 0 {
        return 0;
    }
    let mut key = platform::GuestLocal::at_frame_unwritten(0x08, [0u8; 5]);
    if platform::call1(0x800F_C810, state) != 0 {
        let out = key.as_mut_ptr() as usize;
        platform::write_u8(out, 0x46);
        platform::write_u8(out + 1, 0x6B);
        platform::write_u8(out + 2, 0x30);
        platform::write_u8(out + 3, 0x30);
        platform::write_u8(out + 4, 0);
    } else if platform::call1(0x800F_C830, 0) != 0 {
        let out = key.as_mut_ptr() as usize;
        platform::write_u8(out, 0x4B);
        platform::write_u8(out + 1, 0x61);
        platform::write_u8(out + 2, 0x30);
        platform::write_u8(out + 3, 0x30);
        platform::write_u8(out + 4, 0);
    }
    let scene = platform::read_u32(0x8042_A18C);
    let scene_view = Obj80100390::at(scene as usize);
    let world = scene_view.unk_338c();
    let table = scene
        .wrapping_add(world.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    let first = platform::call2(
        0x800F_56B0,
        table,
        state_view.unk_22c(),
    );
    let world = scene_view.unk_338c();
    let table = scene
        .wrapping_add(world.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    let second = platform::call2(
        0x800F_56B0,
        table,
        state_view.unk_230(),
    );
    if platform::call3(0x802E_1BD0, first, key.as_mut_ptr() as u32, 3) == 0 {
        return 1;
    }
    if platform::call3(0x802E_1BD0, second, key.as_mut_ptr() as u32, 3) != 0 {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x80101990 - classify the selected table entry's low halfword
// ---------------------------------------------------------------------------

/// Classifies the current table entry into the `r13-0x5478` result word.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80101990`.
/// - Address: `0x80101990`, extent 256 bytes, ending at the `bclr 20,0` at
///   `0x80101A90`; the preceding words are zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `*(r13-0x54B8)` selects a `0x3B0`-stride entry from the
///   `*(r13-0x57E8)` array; a zero `+0x2C` word clears `r3`; the result word at
///   `r13-0x5478` is cleared; bit 0 of `[entry->+0xC + 8]` gates the rest;
///   `0x8008E740(entry, byte)` is masked to 16 bits and converted through the
///   `0x43300000`/`xoris 0x8000` double bias; the result is compared with
///   `26`, `32`, `35`, `37` and stored as `1`, else `2`. Four global probes at
///   `0x80354E50..0x80354E5C` load dead words before the call.
///
/// # Arguments
/// None; the selector and array come from `r13` globals.
///
/// # Returns
/// Nothing; the classification is written to `0x8042A208`.
///
/// # Confidence
/// medium - the selection, bit test and comparison set are literal; the
/// 16-bit signed conversion is reproduced verbatim with the original's
/// `2^52 + 2^31` bias even though it yields a large negative value.
pub unsafe fn classify_entry_kind_80101990() {
    let manager = platform::read_u32(0x8042_A1C8);
    let manager_view = Obj80101990::at(manager as usize);
    let base = platform::read_u32(0x8042_9E98);
    let index = manager_view.unk_120e() as u32;
    let entry = base.wrapping_add(index.wrapping_mul(0x3B0));
    let entry_view = Obj80101990Entry::at(entry as usize);
    let object = if entry_view.unk_2c() != 0 {
        entry
    } else {
        0
    };
    let object_view = Obj80101990Entry::at(object as usize);
    platform::write_u32(0x8042_A208, 0);
    let record = object_view.unk_c();
    let record_view = Obj80101990Record::at(record as usize);
    if (record_view.unk_8() & 1) == 0 {
        return;
    }
    let selector = manager_view.unk_120f() as u32;
    let value = platform::call2(0x8008_E740, object, selector) & 0xFFFF;
    let raw = f64::from_bits((0x4330u64 << 32) | ((value ^ 0x8000_0000) as u64));
    let diff = platform::fsubs(raw, 4_503_601_774_854_144.0);
    let scaled = platform::fmuls(diff as f64, 0.0625);
    let sum = platform::fadds(f32::from_bits(0x3F7F_F972) as f64, scaled as f64);
    let kind = sum as i32;
    let result = if kind == 26 || kind == 32 || kind == 35 || kind == 37 {
        1
    } else {
        2
    };
    platform::write_u32(0x8042_A208, result);
}

// ---------------------------------------------------------------------------
// 0x801037C0 - tick a countdown and refresh the dependent record
// ---------------------------------------------------------------------------

/// Advances a frame countdown and calls `0x80103840` when it was running.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801037C0`.
/// - Address: `0x801037C0`, extent 124 bytes, ending at the `bclr 20,0` at
///   `0x8010383C`; the preceding word is zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: a non-positive `+0x18` word together with a zero `+0x28` byte
///   returns `1`; otherwise a non-positive `+0x20` countdown returns `0`;
///   `addic.` decrements `+0x20`, and at zero it optionally decrements `+0x18`
///   and reloads `+0x20` from `+0x24`; then `0x80103840(this)` runs and the
///   body returns `0`.
///
/// # Arguments
/// * `this` - object with the `+0x18`/`+0x20`/`+0x24`/`+0x28` fields (`r3`).
///
/// # Returns
/// `1` when the object is idle, otherwise `0`.
///
/// # Confidence
/// high - the signed tests, decrement, conditional reload and call are literal;
/// the role of `0x80103840` is inferred from the fields it reads.
pub unsafe fn tick_repeat_timer_801037c0(this: u32) -> u32 {
    let obj801037c0 = Obj801037c0::at(this as usize);
    if (obj801037c0.repeat_count() as i32) <= 0
        && obj801037c0.unk_28() == 0
    {
        return 1;
    }
    let timer = obj801037c0.timer() as i32;
    if timer <= 0 {
        return 0;
    }
    let next = timer.wrapping_sub(1);
    obj801037c0.set_timer(next as u32);
    if next == 0 {
        if obj801037c0.unk_28() == 0 {
            let count = obj801037c0.repeat_count();
            obj801037c0.set_repeat_count(count.wrapping_sub(1));
        }
        let reset = obj801037c0.timer_reset();
        obj801037c0.set_timer(reset);
    }
    platform::call1(0x8010_3840, this);
    0
}

// ---------------------------------------------------------------------------
// 0x801038F0 - initialise the countdown fields from a mode and a position
// ---------------------------------------------------------------------------

/// Initialises the `+0x18..+0x3C` timing fields from a mode and a position.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801038F0`.
/// - Address: `0x801038F0`, extent 272 bytes, ending at the `bclr 20,0` at
///   `0x80103A00`; the preceding word is zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: mode `0` sets the `+0x28` byte to `1`; mode `1` sign-extends
///   `+0x3C->+0x6` into `+0x18`; mode `2` stores `r5` into `+0x18`; the
///   `+0x30` scale is `f1`, or a sign-extended `+0x3C->+0x4` halfword when
///   `f1 == 0.0`; `fctiwz(scale)` becomes `+0x20`/`+0x24`, `0xFFFF / scale`
///   becomes the `+0x1C` halfword, `360.0 / scale` becomes `+0x34`, and
///   `+0x4`/`+0x38`/`+0xC`/`+0x2C` are cleared before `+0x3C->0` is copied
///   to `+0x8`.
///
/// # Arguments
/// * `this` - object with the timing fields (`r3`).
/// * `mode` - initialisation mode in `r4` (`0`, `1` or `2`).
/// * `value` - value stored into `+0x18` for mode `2` (`r5`).
/// * `position` - scale or track position (`f1`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - the mode fields, record offsets and stores are literal; `divw`
/// by zero is guarded because the guest result is undefined there and the
/// `fctiwz` truncation is modelled with an `as i32` cast.
pub unsafe fn init_repeat_timer_801038f0(this: u32, mode: u32, value: u32, position: f32) {
    let obj801037c0 = Obj801037c0::at(this as usize);
    obj801037c0.set_unk_28(0);
    match mode {
        0 => obj801037c0.set_unk_28(1),
        1 => {
            let record = obj801037c0.unk_3c();
            let raw = Obj801038f0Record::at(record as usize).unk_6() as i16;
            obj801037c0.set_repeat_count(raw as i32 as u32);
        }
        2 => obj801037c0.set_repeat_count(value),
        _ => {}
    }
    let record = obj801037c0.unk_3c();
    let scale = if position != 0.0 {
        position
    } else {
        Obj801038f0Record::at(record as usize).unk_4() as i16 as f32
    };
    obj801037c0.set_unk_30(scale);
    let period = scale as i32;
    let step = if period == 0 { 0 } else { 65535 / period };
    obj801037c0.set_timer(period as u32);
    obj801037c0.set_timer_reset(period as u32);
    obj801037c0.set_unk_1c(step as u16);
    obj801037c0.set_unk_34(360.0 / scale);
    obj801037c0.set_unk_4(0);
    obj801037c0.set_unk_38(0.0);
    obj801037c0.set_unk_c(0.0);
    obj801037c0.set_unk_2c(0.0);
    let record = obj801037c0.unk_3c();
    obj801037c0.set_unk_8(Obj801038f0Record::at(record as usize).unk_0());
}

// ---------------------------------------------------------------------------
// 0x80103CA0 - subtract two sampled track positions into this
// ---------------------------------------------------------------------------

/// Samples one track twice and stores `first - second` into `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80103CA0`.
/// - Address: `0x80103CA0`, extent 128 bytes, ending at the `bclr 20,0` at
///   `0x80103D20`; the preceding word is zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `0x80106B40(f1, r1+0x14, *(r4+4))` with `f1 = 0.1` fills three
///   floats, then the same sampler fills `r1+8` with `f1 = 0.0`; the six loads
///   subtract the second triple from the first and store `x` at `+0x0`, `y` at
///   `+0x4` and `z` at `+0x8`.
///
/// # Arguments
/// * `this` - destination object (`r3`).
/// * `source` - object whose `+0x4` word selects the track (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both call shapes, the stack offsets, the `0.1`/`0.0` arguments and
/// the subtraction order are literal.
pub unsafe fn compute_track_delta_80103ca0(this: u32, source: u32) {
    let obj80103ca0 = Obj80103ca0::at(this as usize);
    let source_view = Obj80103ca0Source::at(source as usize);
    let mut first = platform::GuestLocal::at_frame(0x14, [0f32; 3]);
    let mut second = platform::GuestLocal::at_frame(0x08, [0f32; 3]);
    let track = source_view.unk_4();
    crate::game::bosses::call_f64_2(
        0x8010_6B40,
        f32::from_bits(0x3DCC_CCCD) as f64,
        first.as_mut_ptr() as u32,
        track,
    );
    let track = source_view.unk_4();
    crate::game::bosses::call_f64_2(
        0x8010_6B40,
        0.0,
        second.as_mut_ptr() as u32,
        track,
    );
    let x = platform::fsubs(first[0] as f64, second[0] as f64);
    let y = platform::fsubs(first[1] as f64, second[1] as f64);
    let z = platform::fsubs(first[2] as f64, second[2] as f64);
    obj80103ca0.set_unk_0(x);
    obj80103ca0.set_unk_4(y);
    obj80103ca0.set_unk_8(z);
}

// ---------------------------------------------------------------------------
// 0x80105370 - dispatch a looked-up node through one of three stores
// ---------------------------------------------------------------------------

/// Looks up a node and hands it to one of three per-field dispatchers.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80105370`.
/// - Address: `0x80105370`, extent 156 bytes, ending at the `bclr 20,0` at
///   `0x8010540C`; the preceding word is zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `0x801056C0(this)` returns the node and a zero result returns
///   immediately; `0x80105A20(this, arg)` switches on `2`, `3` and `4`, which
///   call `0x80199810(this+0xC, node)`, `0x80197E30(this+0x4, node)` or
///   `0x80198AE0(this+0x8, node)` respectively.
///
/// # Arguments
/// * `this` - object holding the three dispatcher fields (`r3`).
/// * `arg` - second argument forwarded to `0x80105A20` (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the lookup, the three result codes, the field offsets and every
/// call target are literal.
pub unsafe fn stop_world_map_sound_80105370(this: u32, arg: u32) {
    let obj80105370 = Obj80105370::at(this as usize);
    let node = platform::call2(0x8010_56C0, this, arg);
    if node == 0 {
        return;
    }
    match platform::call2(0x8010_5A20, this, arg) {
        2 => {
            platform::call2(
                0x8019_9810,
                obj80105370.unk_c(),
                node,
            );
        }
        3 => {
            platform::call2(
                0x8019_7E30,
                obj80105370.unk_4(),
                node,
            );
        }
        4 => {
            platform::call2(
                0x8019_8AE0,
                obj80105370.unk_8(),
                node,
            );
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x80106200 - destroy the two embedded arrays and optionally free this
// ---------------------------------------------------------------------------

/// Destroys the two embedded arrays and optionally releases `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80106200`.
/// - Address: `0x80106200`, extent 124 bytes, ending at the `bclr 20,0` at
///   `0x8010627C`; the preceding word is zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: when `this` is non-zero, `0x802DCB10(*(this+4), 0x8000FBF0)`
///   and `0x802DCB10(*(this), 0x80106190)` destroy the two arrays; a positive
///   `r4` then calls `0x802B9280(this)`; the body always returns `this`.
///
/// # Arguments
/// * `this` - object holding the two array pointers (`r3`).
/// * `free_it` - positive to release `this` through `0x802B9280` (`r4`).
///
/// # Returns
/// `this`, including when it is zero.
///
/// # Confidence
/// high - both destructor targets, the `> 0` gate and the `this` return are
/// literal; the two element destructors match the arrays built by
/// `init_row_and_slot_tables_80105fd0` (`0x14`/`0x0C` strides).
pub unsafe fn teardown_then_release_80106200(this: u32, free_it: i32) -> u32 {
    let obj80106200 = Obj80106200::at(this as usize);
    if this != 0 {
        let first = obj80106200.unk_4();
        if first != 0 {
            platform::call2(0x802D_CB10, first, 0x8000_FBF0);
        }
        let second = obj80106200.unk_0();
        if second != 0 {
            platform::call2(0x802D_CB10, second, 0x8010_6190);
        }
        if free_it > 0 {
            platform::call1(0x802B_9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80108870 - advance the four-byte state ladder of a menu/controller
// ---------------------------------------------------------------------------

/// Advances the `+0x18..+0x1B` flags and `+0x20`/`+0x24` latches, then asks
/// the `[this+4]` object to refresh through vtable slot `+0x08`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80108870`.
/// - Address: `0x80108870`, extent 396 bytes, ending at the `bclr 20,0` at
///   `0x801089F8`; the preceding and following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d04.tsv`; no data word
///   names it.
/// - Observed: with `+0x24 == 0` and `+0x20 == 0`, `+0x19` calls
///   `0x80108670(this,2)`; `+0x18` calls `0x80108470(this)` (sets the result);
///   otherwise `0x80109340()` yields the manager and `[manager+0x1D0] == 2`
///   selects `+0x1B` -> `0x8010A090(manager,2)` (latching `+0x24=1`) or
///   `+0x1A` -> `0x8010A090(manager,1)` (latching `+0x20=1`); the non-2
///   branch calls `0x80108670(this,4)`, `0x80108470(this)` or
///   `0x80108660(this,0)`. A nonzero `+0x24` handles the `2` case and the
///   `+0x20 == 2` case by clearing that word and calling `0x80108670(this,4)`
///   or `0x80108470(this)`. A nonzero result runs vtable `+0x08` on
///   `[this+4]` with `(0)`.
///
/// # Arguments
/// * `this` - controller object with the flag bytes/words (r3).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this` and `[this+4]` must be live; `0x8010A090` must accept the manager.
///
/// # Confidence
/// high - every branch, byte, word and call target is literal; the display
/// manager comes from `0x80109340`.
pub unsafe fn update_reset_manage_requests_80108870(this: u32) {
    let base = this as usize;
    let base_view = DResetManage::at(base);
    let mut changed = 0u32;

    if base_view.unk_24() != 0 || base_view.unk_20() != 0 {
        if base_view.unk_24() as i32 == 2 {
            base_view.set_unk_24(0);
            platform::call2(0x8010_8670, this, 4);
            changed = 1;
        } else if base_view.unk_20() == 2 {
            base_view.set_unk_20(0);
            platform::call1(0x8010_8470, this);
            changed = 1;
        }
    } else {
        if base_view.ev_hbm_return_menu() != 0 {
            platform::call2(0x8010_8670, this, 2);
        } else if base_view.ev_hbm_reset() != 0 {
            platform::call1(0x8010_8470, this);
            changed = 1;
        } else {
            let manager = platform::guest_fn!(0x8010_9340usize, fn() -> u32)();
            if (DHbmManage::at(manager as usize).state() as u32) == 2 {
                if base_view.power_callback_flag() != 0 {
                    let manager = platform::guest_fn!(0x8010_9340usize, fn() -> u32)();
                    if platform::call2(0x8010_A090, manager, 2) != 0 {
                        base_view.set_unk_24(1);
                    }
                } else if base_view.reset_callback_flag() != 0 {
                    let manager = platform::guest_fn!(0x8010_9340usize, fn() -> u32)();
                    if platform::call2(0x8010_A090, manager, 1) != 0 {
                        base_view.set_unk_20(1);
                    }
                }
            } else if base_view.power_callback_flag() != 0 {
                platform::call2(0x8010_8670, this, 4);
            } else if base_view.reset_callback_flag() != 0 {
                platform::call1(0x8010_8470, this);
            } else {
                platform::call2(0x8010_8660, this, 0);
            }
        }
    }

    if changed != 0 {
        let object = base_view.child();
        let vtable = platform::read_u32(object as usize) as usize;
        platform::call2(platform::read_u32(vtable + 0x08) as usize, object, 0);
    }
}

// ---------------------------------------------------------------------------
// 0x80115EC0 - destroy the 3x9 sub-object cells and the extra table
// ---------------------------------------------------------------------------

/// Releases every non-null object in the `3 x 9` `+0x3C4` pointer grid and the
/// four entries at `+0x430`, then resets the `+0x39C` owner.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80115EC0`.
/// - Address: `0x80115EC0`, extent 388 bytes, ending at the `bclr 20,0` at
///   `0x80116040`; the preceding and following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d04.tsv`; no data word
///   names it.
/// - Observed: `0x8016A5D0()` is compared with `[this+0x3B0]` and an equal
///   stamp returns `1`. Otherwise three rows of nine cells are walked at a
///   four-byte stride (`+0x3C4`, row stride `0x24`); each cell points at a
///   four-word table, and when its first word is non-null every non-null word
///   runs vtable slot `+0x10`. The same four-word walk runs on `[+0x430]`,
///   stopping at the first null. Finally `0x8016A880(this+0x39C)` runs and the
///   body returns `1`.
///
/// # Arguments
/// * `this` - owner of the pointer grid (r3).
///
/// # Returns
/// Always `1`.
///
/// # Safety
/// Every cell pointer must reach a readable four-word table; every non-null
/// object must carry a vtable whose `+0x10` slot accepts `(object)`.
///
/// # Confidence
/// high - the strides, null checks, slot and two callees are literal; the
/// `0x430` group breaks at its first null just like the grid's first cell.
pub unsafe fn refresh_grid_cell_objects_80115ec0(this: u32) -> u32 {
    let base = this as usize;
    let base_view = DaFarBG::at(base);
    let stamp = platform::guest_fn!(0x8016_A5D0usize, fn() -> u32)();
    if stamp != base_view.unk_3b0() {
        let mut row = base;
        for _ in 0..3 {
            let mut cell = row;
            for _ in 0..9 {
                let table = Obj80115ec0::at(cell).unk_3c4() as usize;
                if platform::read_u32(table) != 0 {
                    for index in 0..4 {
                        let table = Obj80115ec0::at(cell).unk_3c4() as usize;
                        let object = Obj80115ec0Table::at(table).unk_0_by_4(index);
                        if object != 0 {
                            let vtable = platform::read_u32(object as usize) as usize;
                            platform::call1(
                                platform::read_u32(vtable + 0x10) as usize,
                                object,
                            );
                        }
                    }
                }
                cell += 4;
            }
            row += 0x24;
        }

        if base_view.unk_430() != 0 {
            for index in 0..4 {
                let table = base_view.unk_430() as usize;
                let object = Obj80115ec0Table::at(table).unk_0_by_4(index);
                if object == 0 {
                    if index == 0 {
                        break;
                    }
                    continue;
                }
                let vtable = platform::read_u32(object as usize) as usize;
                platform::call1(platform::read_u32(vtable + 0x10) as usize, object);
            }
        }

        platform::call1(0x8016_A880, this.wrapping_add(0x39C));
    }
    1
}

// ---------------------------------------------------------------------------
// 0x8011A470 - allocate and construct the 0x560-byte actor
// ---------------------------------------------------------------------------

/// Allocates 0x560 bytes, runs the base constructor, builds the `+0x3D0`
/// sub-object and the `+0x42C` table, then installs the final vtables.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011A470`.
/// - Address: `0x8011A470`, extent 212 bytes, ending at the `bclr 20,0` at
///   `0x8011A540`; the preceding and following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d04.tsv`; no data word
///   names it.
/// - Observed: `li r3,0x560` + `0x801628C0` allocate; a null result skips to
///   the epilogue. `0x80066FC0(this)` is the base constructor, `0x80306A20`
///   goes to `+0x60`, and `0x80069020(this+0x3D0, 0x80306A20)` builds the
///   sub-object. `0x80317860` goes to `+0x3EC`; `2.0f` from `r2-0x60E8` to
///   `+0x3FC`; zeros to `+0x400..+0x410` and `+0x428`, `1` to `+0x414`;
///   `0x802D7AA0(this+0x42C)` initialises the table, `0x80329958` goes to
///   `+0x42C`, zeros to `+0x540..+0x550` (bytes at `+0x548`/`+0x549`), and
///   `0x80323D38` finishes at `+0x60`. The allocation is returned.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Safety
/// The allocator and both constructors must be callable; the original frame
/// is not otherwise used.
///
/// # Confidence
/// medium - the allocation size, vtables, offsets, `2.0f` and stores are
/// literal; that `0x80066FC0` is the base constructor is inferred from the
/// constructor shape.
pub unsafe fn create_actor_560_8011a470() -> u32 {
    let this = platform::call1(0x8016_28C0, 0x560);
    if this != 0 {
        let base = this as usize;
        let base_view = Obj8011a470::at(base);
        platform::call1(0x8006_6FC0, this);
        base_view.set_unk_60(0x8030_6A20);
        platform::call2(0x8006_9020, this.wrapping_add(0x3D0), 0x8030_6A20);
        base_view.set_unk_3ec(0x8031_7860);
        let default = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5BA0);
        base_view.set_unk_3fc(default);
        base_view.set_unk_400(0);
        base_view.set_unk_404(0);
        base_view.set_unk_408(0);
        base_view.set_unk_410(0);
        base_view.set_unk_414(1);
        base_view.set_unk_428(0);

        let table = this.wrapping_add(0x42C);
        platform::call1(0x802D_7AA0, table);
        platform::write_u32(table as usize, 0x8032_9958);
        base_view.set_unk_540(0);
        base_view.set_unk_544(0);
        base_view.set_unk_548(0);
        base_view.set_unk_549(0);
        base_view.set_unk_54c(0);
        base_view.set_unk_550(0);
        base_view.set_unk_60(0x8032_3D38);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8011D980 - advance the signed halfword rate and update the angle
// ---------------------------------------------------------------------------

/// Adds `0x180` to the signed `+0x5E0` rate (capped at `0x5000`), integrates
/// it into `+0x5E2`, and writes the scaled halfword result to `+0x104`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011D980`.
/// - Address: `0x8011D980`, extent 176 bytes, ending at the `bclr 20,0` at
///   `0x8011DA2C`; the preceding word is zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d04.tsv`; no data word
///   names it.
/// - Observed: `lha +0x5E0`, `addi 0x180`, `sth`, `extsh` and a signed
///   `cmpi 0x5000` cap; the new rate is added to `lha +0x5E2` and stored back.
///   The halfword is converted by the `psq_l ...,1,3` GQR3 unsigned halfword
///   load, multiplied by `1/256` (`r2-0x5AF8`), passed to `0x80237BD0`, and
///   added to the `+0x59C` float. The `lha +0x5E4` value goes through the
///   `0x4330`/`xoris r0,0x8000` signed-to-float pair with the `2^52+2^31`
///   bias at `r2-0x5AF0`, is multiplied by the call result, truncated with
///   `fctiwz`, and its low halfword is stored at `+0x104`.
///
/// # Arguments
/// * `this` - object holding the three halfwords and the two float fields (r3).
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `this+0x104`, `+0x59C` and the three halfwords must be writable/readable.
///
/// # Confidence
/// medium - every arithmetic step and the call are literal; the GQR3 signed
/// halfword conversion and the `0x80237BD0` sine role are read from the
/// encoding, not a symbol.
pub unsafe fn advance_sine_wobble_8011d980(this: u32) {
    let base = this as usize;
    let base_view = Obj8011d980::at(base);
    let mut rate = (base_view.rate() as i16).wrapping_add(0x180);
    base_view.set_rate(rate as u16);
    if rate as i32 > 0x5000 {
        rate = 0x5000;
        base_view.set_rate(0x5000);
    }

    let angle = (base_view.angle() as i16).wrapping_add(rate);
    base_view.set_angle(angle as u16);

    let scale = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5AF8);
    let sine = platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f32)(angle as u16 as f32 * scale);
    let current = base_view.unk_59c();
    base_view.set_unk_59c(current + sine);

    let value = (base_view.amplitude() as i16 as f32) * sine;
    base_view.set_unk_104((value as i32) as u16);
}

// ---------------------------------------------------------------------------
// 0x80124D70 - allocate and construct the 0x510-byte actor
// ---------------------------------------------------------------------------

/// Allocates 0x510 bytes, runs the base constructor, builds the `+0x3D4`
/// interface and `+0x47C`/`+0x4B4` sub-objects, and seeds the float triplet
/// from `0x80377DC8`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80124D70`.
/// - Address: `0x80124D70`, extent 260 bytes, ending at the `bclr 20,0` at
///   `0x80124E70`; the preceding and following words are zero.
/// - Table: none - `deferred` in `work/phase15/deferred/d04.tsv`; no data word
///   names it.
/// - Observed: `li r3,0x510` + `0x801628C0` allocate; a null result skips to
///   the epilogue. `0x80064110(this)` is the base constructor, `0x80324A3C`
///   goes to `+0x60`, and `0x802DC9A0(this+0x3D4, 0x80069020, 0x80069060, 28,
///   5)` builds the interface. `0x80317878` goes to `+0x460`, `0.0f` from
///   `r2-0x59A0` to `+0x470`, zeros to `+0x474`/`+0x478`, and
///   `0x800CCD90(this+0x47C)` starts the next sub-object. `0x80317860` goes to
///   `+0x4B4` and `+0x4D0`, `0x80317848` to `+0x4EC`, the float fields to
///   `+0x4C4`/`+0x4E0`/`+0x4FC`/`+0x500`, and the three floats at
///   `0x80377DC8+0/+4/+8` to `+0x4F0/+0x4F4/+0x4F8`. The allocation is
///   returned.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or `0` when the allocation failed.
///
/// # Safety
/// The allocator, `0x80064110`, `0x802DC9A0` and `0x800CCD90` must be
/// callable; `0x80377DC8..+0x0C` must be readable at runtime.
///
/// # Confidence
/// medium - the allocation size, vtables, offsets and the 28/5 interface
/// arguments are literal; that `0x80064110` is the base constructor is
/// inferred from the constructor shape.
pub unsafe fn create_object_510_80124d70() -> u32 {
    let this = platform::call1(0x8016_28C0, 0x510);
    if this != 0 {
        let base = this as usize;
        let base_view = Obj80124d70::at(base);
        platform::call1(0x8006_4110, this);
        base_view.set_unk_60(0x8032_4A3C);
        platform::call5(
            0x802D_C9A0,
            this.wrapping_add(0x3D4),
            0x8006_9020,
            0x8006_9060,
            28,
            5,
        );
        base_view.set_unk_460(0x8031_7878);
        let zero = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x59A0);
        base_view.set_unk_470(zero);
        base_view.set_unk_474(0);
        base_view.set_unk_478(0);
        platform::call1(0x800C_CD90, this.wrapping_add(0x47C));

        base_view.set_unk_4b4(0x8031_7860);
        base_view.set_unk_4c4(zero);
        base_view.set_unk_4c8(0);
        base_view.set_unk_4cc(0);
        base_view.set_unk_4d0(0x8031_7860);
        base_view.set_unk_4e0(zero);
        base_view.set_unk_4e4(0);
        base_view.set_unk_4e8(0);
        base_view.set_unk_4ec(0x8031_7848);
        base_view.set_unk_4f0(platform::read_f32(0x8037_7DC8));
        base_view.set_unk_4f4(platform::read_f32(0x8037_7DCC));
        base_view.set_unk_4f8(platform::read_f32(0x8037_7DD0));
        base_view.set_unk_4fc(zero);
        base_view.set_unk_500(zero);
        base_view.set_unk_504(0);
        base_view.set_unk_508(0);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8011D7E0 - advance and clamp the two-axis attachment offsets
// ---------------------------------------------------------------------------

/// Advances the two `+0x544`/`+0x548` accumulators by their `+0x54C`/`+0x550`
/// deltas, clamps each to `1.0`, and publishes the four edge offsets to the
/// child at `+0x460`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011D7E0`; reached from the
///   data word at `0x802F4CEC`.
/// - Address: `0x8011D7E0`, extent 220 bytes, ending at the `bclr 20,0` at
///   `0x8011D8B8`; the preceding word is zero.
/// - Table: word at `0x802F4CEC` (single pointer site in slice w02).
/// - Observed: `lfs` `0.5` from `r2-0x5B5C` times `+0x5B4`, then `fsubs` of
///   `1.0` from `r2-0x5B68`; each of `+0x544` and `+0x548` is advanced by its
///   `+0x54C`/`+0x550` delta, written back, and replaced by `1.0` when it
///   reaches the bound. The pair is then published through
///   `0x8007FCE0(-x)`, `0x8007FD10(0.5*max_y+y)`, `0x8007FD40(x)` and
///   `0x8007FD60(0.5*max_y-y)` on `this+0x460`.
///
/// # Arguments
/// * `this` - object holding the two accumulators and their `+0x5B4`/`+0x5B8`
///   upper bounds (r3).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every load, single-precision step and call is literal; the four
/// callees are unnamed setters on the child at `+0x460`.
pub unsafe fn update_scroll_offsets_8011d7e0(this: u32) {
    let obj8011d720 = Obj8011d720::at(this as usize);
    let half = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5B5C);
    let one = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5B68);

    let max_x = obj8011d720.max_x();
    let mut x = obj8011d720.scroll_x();
    x += obj8011d720.unk_54c();
    let limit_x = half * max_x - one;
    obj8011d720.set_scroll_x(x);
    if x >= limit_x {
        x = limit_x;
        obj8011d720.set_scroll_x(x);
    }

    let max_y = obj8011d720.max_y();
    let mut y = obj8011d720.scroll_y();
    y += obj8011d720.unk_550();
    let limit_y = half * max_y - one;
    obj8011d720.set_scroll_y(y);
    if y >= limit_y {
        y = limit_y;
        obj8011d720.set_scroll_y(y);
    }

    let child = this + 0x460;
    let half_y = half * max_y;
    set_f32(0x8007_FCE0, child, -x);
    set_f32(0x8007_FD10, child, half_y + y);
    set_f32(0x8007_FD40, child, x);
    set_f32(0x8007_FD60, child, half_y - y);
}

/// Calls the guest function at `addr` with an object and one float.
unsafe fn set_f32(addr: usize, child: u32, value: f32) {
    let call = crate::platform::guest_fn!(addr, fn(u32, f32));
    call(child, value);
}

// ---------------------------------------------------------------------------
// 0x80123A10 - react to a hit record through the two `+0x394` interfaces
// ---------------------------------------------------------------------------

/// Handles one hit record: it sets bit 1 of `this+0xA1`, branches on the
/// attacked actor's state (`+0x38C`) and, in the matching cases, asks the
/// `+0x394` interface whether the hit lands or reports the impact through
/// `0x80198C30`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80123A10`; reached from the
///   data word at `0x802F4D54`.
/// - Address: `0x80123A10`, extent 348 bytes, ending at the `bclr 20,0` at
///   `0x80123B68`; the preceding word is zero.
/// - Table: word at `0x802F4D54` (single pointer site in slice w02).
/// - Observed: the record's `+0x34` word must have bit 2 set; `this+0xA1` is
///   ORed with `2`. For state `3`, item id `0x1F5` and a `+0xEC` value below
///   `r2-0x5A10`, virtual `+0x28` on `+0x394` returns an object that is asked
///   through slots `+0x14`/`+0x18` with the tags `0x80375AD8`/`0x80375B18`;
///   otherwise `+0x3D4` is set to `1`. For record kind `6` and item id `0x105`
///   with `(actor+4)&0xF == 1`, `0x8006A4B0` builds a 12-byte position from
///   `sub+0xAC` and `0x80198C30` reports it to the manager at
///   `r13-0x5920` (id `0x269`). Kinds `6` and `3` then call `0x80123A00`
///   and set `+0x3D4`.
///
/// # Arguments
/// * `this` - attacked object whose `+4` sub-object owns the `+0x394`
///   interface and the `+0x3D4` reaction word (r3).
/// * `record` - hit record: `+0x34` flags, `+0x2C`/`+0x2D` kind, `+4` actor
///   (r4).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch, id and store is literal; the meaning of the two
/// tags and of the `+0xA1` bit is inferred from the hit handling.
pub unsafe fn handle_ice_ball_hit_80123a10(this: u32, record: u32) {
    let record_view = Obj80123a10::at(record as usize);
    let obj80123a10_this = Obj80123a10This::at(this as usize);
    if record_view.unk_34() & 4 == 0 {
        return;
    }
    let flags = obj80123a10_this.unk_a1();
    obj80123a10_this.set_unk_a1(flags | 0x02);
    let sub = obj80123a10_this.unk_4();
    let sub_view = DaIceBall::at(sub as usize);
    let actor = record_view.actor();
    let actor_view = DActor::at(actor as usize);
    if actor_view.kind() == 3 {
        if actor_view.as_d_base_actor().as_d_base().as_f_base().profile_name() == 0x1F5 {
            let limit = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5A10);
            if sub_view.as_d_actor().as_d_base_actor().speed().y() >= limit {
                return;
            }
            let interface = sub.wrapping_add(0x394);
            let vtable = platform::read_u32(interface as usize);
            let object = platform::call1(
                platform::read_u32((vtable + 0x28) as usize) as usize,
                interface,
            );
            if object != 0 {
                let object_vtable = platform::read_u32(object as usize);
                let accepted = platform::call2(
                    platform::read_u32((object_vtable + 0x14) as usize) as usize,
                    object,
                    0x8037_5AD8,
                );
                if accepted != 0 {
                    let vtable = platform::read_u32(interface as usize);
                    platform::call2(
                        platform::read_u32((vtable + 0x18) as usize) as usize,
                        interface,
                        0x8037_5B18,
                    );
                    return;
                }
            }
            sub_view.set_unk_3d4(1);
            return;
        }
        sub_view.set_unk_3d4(1);
        return;
    }
    if record_view.unk_2d() == 6 {
        if actor_view.as_d_base_actor().as_d_base().as_f_base().profile_name() == 0x105
            && actor_view.as_d_base_actor().as_d_base().as_f_base().params() & 0xF == 1
        {
            let manager = platform::read_u32(
                (crate::engine::globals::SDA_BASE - 0x5920) as usize,
            );
            let scratch = platform::GuestLocal::at_frame_unwritten(8, [0u32; 3]);
            platform::call2(
                0x8006_A4B0,
                scratch.as_mut_ptr() as u32,
                sub.wrapping_add(0xAC),
            );
            platform::call4(
                0x8019_8C30,
                manager,
                0x269,
                scratch.as_ptr() as u32,
                0,
            );
        }
        platform::call1(0x8012_3A00, sub);
        sub_view.set_unk_3d4(1);
        return;
    }
    if record_view.unk_2c() == 3 {
        platform::call1(0x8012_3A00, sub);
        sub_view.set_unk_3d4(1);
    }
}

// ===========================================================================
// Phase 1.5 lane P106 - `work/phase15/x2/x05.tsv` unreferenced starts
// ===========================================================================
//
// These addresses have no `functions.tsv` row and no data word in `main.dol`
// points at them; `work/phase15/scan-text.mjs` found the prologue-shaped words
// in executable `.text`. Two are real `stwu` bodies, eleven are four-byte
// `blr` leaves. Each was re-read from `work/dol/main.elf`; the "Table" line
// therefore says "unreferenced by data".

/// Converts the unsigned 16-bit word at `value`, halved, to a single with the
/// PowerPC `0x4330`/`xoris 0x8000` idiom and the `2^52 + 2^31` bias.
fn lane_p106_u16_scaled(value: u16) -> f32 {
    let halved = (value as u32) >> 1;
    let raw = f64::from_bits((0x4330_0000u64 << 32) | (halved ^ 0x8000_0000) as u64);
    platform::fsubs(raw, 4_503_601_774_854_144.0)
}

// ---------------------------------------------------------------------------
// 0x80100DA0 - clamp the +0/+4 pair, scale it by two global 16-bit rates and
// add the record's per-index offset pair
// ---------------------------------------------------------------------------

/// Clamps `+0`/`+4` to the open `(-1, 1)` range in two modes, scales them by
/// the halved words at `[object+4]`/`[object+6]`, then adds the `+0x78`/`+0x7C`
/// pair selected by the byte at `[arg+0x1D0][+0x152]`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80100DA0`.
/// - Address: `0x80100DA0`, extent `456` bytes, ending at the `bclr 20,0` at
///   `0x80100F68`; the preceding word is zero and the following word is zero.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: two 8-byte frames `[-1.0, 1.0]`/`[1.0, -1.0]` at `r1+0x20`/
///   `r1+0x18` go to `0x800F9EA0(this, r5, ...)`; `*(0x8042A18C)+0x338C`
///   gates the clamp; the byte at `0x8042A24D` picks mode `2` (clamp `+4` to
///   `-1.0`, then zero both when `+0` leaves `(-1,1)`) from the other mode
///   (zero both when `+0`/`+4` leave `(-1,1)`); `*(0x8042A480)` dereferences
///   to an object whose `+4`/`+6` halfwords are halved and converted; the
///   `0x8032D39C` table is indexed by `8 * byte` and `+0x78`/`+0x7C` are
///   added with `fadds`.
///
/// # Arguments
/// * `this` - object holding the two `f32` fields (r3).
/// * `arg` - object whose `+0x1D0` record selects the offset pair (r4).
/// * `arg5` - forwarded to `0x800F9EA0` (r5).
///
/// # Returns
/// Nothing; the last computed table pointer stays in `r3`.
///
/// # Confidence
/// medium - every branch, float operation and call target is literal; the
/// meaning of the two clamp modes and of the selected offset pair is inferred.
pub unsafe fn project_world_map_screen_pos_80100da0(this: u32, arg: u32, arg5: u32) {
    let arg_view = Obj80100da0Arg::at(arg as usize);
    let base = this as usize;
    let base_view = Obj80100da0::at(base);
    let upper = platform::GuestLocal::at_frame(0x20, [-1.0f32, 1.0]);
    let lower = platform::GuestLocal::at_frame(0x18, [1.0f32, -1.0]);
    platform::call4(
        0x800F_9EA0,
        this,
        arg5,
        upper.as_ptr() as u32,
        lower.as_ptr() as u32,
    );
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let scene_view = Obj80100390::at(scene);
    if scene_view.unk_338c() == 0 {
        if platform::read_u8(0x8042_A24D) == 2 {
            let rate = base_view.unk_4();
            if !(rate <= -1.0) {
                base_view.set_unk_4(-1.0);
            } else if rate >= 1.0 {
                base_view.set_unk_4(1.0);
            } else {
                let x = base_view.unk_0();
                if x <= -1.0 || x >= 1.0 {
                    base_view.set_unk_0(0.0);
                    base_view.set_unk_4(0.0);
                }
            }
        } else {
            let x = base_view.unk_0();
            let y = base_view.unk_4();
            if x <= -1.0 || y <= -1.0 || x >= 1.0 || y >= 1.0 {
                base_view.set_unk_0(0.0);
                base_view.set_unk_4(0.0);
            }
        }
    }
    let holder = platform::read_u32(0x8042_A480) as usize;
    let object = platform::read_u32(holder) as usize;
    let object_view = Obj80100da0Object::at(object);
    let scaled_x = lane_p106_u16_scaled(object_view.unk_4());
    let x = platform::fmuls(base_view.unk_0() as f64, scaled_x as f64);
    base_view.set_unk_0(x);
    let scaled_y = lane_p106_u16_scaled(object_view.unk_6());
    let y = platform::fmuls(base_view.unk_4() as f64, scaled_y as f64);
    base_view.set_unk_4(y);
    let record = arg_view.unk_1d0() as usize;
    let record_view = Obj80100da0Record::at(record);
    let index = record_view.unk_152() as usize;
    let table = 0x8031_D39C + index * 8;
    let table_view = Obj80100da0Table::at(table);
    base_view.set_unk_0(platform::fadds(x as f64, table_view.unk_78() as f64));
    base_view.set_unk_4(platform::fadds(y as f64, table_view.unk_7c() as f64));
}

// ---------------------------------------------------------------------------
// 0x80105FD0 - build a two-level table with one row object per entry
// ---------------------------------------------------------------------------

/// Builds the `+0x00`/`+0x04` two-level table from `count` and `extra`, stores
/// `value` at `+0x10`, and returns `this`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80105FD0`.
/// - Address: `0x80105FD0`, extent `440` bytes, ending at the `bclr 20,0` at
///   `0x80106188`; the preceding word is zero and the following word is zero.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: `this[0]=this[1]=0`, `this[2]=count`, `this[3]=extra`,
///   `[this+0x10]=f1`; when `count != 0`, `(count+1)*20+16` is allocated and
///   passed with `(0, 0x80106190, 20, count+1)` to `0x802DC7E0`;
///   `(count+2)*12+16` is allocated and passed with `(0x80015E30, 0x8000FBF0,
///   12, count+2)`; that many 12-byte slots are filled from the `0x80377DC8`
///   triple; then `count+1` rows of 20 bytes get `+4=i+1`, `+8=new(extra*4)`,
///   `+0xC=0.0`, `+0x10=new(extra*12+16)` registered through `0x802DC7E0`,
///   and `+0x00=0`.
///
/// # Arguments
/// * `this` - object receiving the four words and the `+0x10` float (r3).
/// * `count` - row count; zero skips all allocation (r4).
/// * `extra` - per-row inner element count (r5).
/// * `value` - stored at `this+0x10` (f1).
///
/// # Returns
/// `this`.
///
/// # Confidence
/// medium - every allocation size, offset, call and loop bound is literal;
/// the roles of `count`/`extra` and of the `0x80106190` element hook are
/// inferred from the array shape.
pub unsafe fn init_row_and_slot_tables_80105fd0(this: u32, count: i32, extra: i32, value: f32) -> u32 {
    let base = this as usize;
    let base_view = Obj80105fd0::at(base);
    base_view.set_unk_0(0);
    base_view.set_unk_4(0);
    base_view.set_count(count as u32);
    base_view.set_extra_count(extra as u32);
    base_view.set_unk_10(value);
    if count != 0 {
        let rows = count.wrapping_add(1) as u32;
        let raw_rows = platform::call1(0x802B_9250, rows.wrapping_mul(20).wrapping_add(16));
        base_view.set_unk_0(platform::call5(0x802D_C7E0, raw_rows, 0, 0x8010_6190, 20, rows));
        let slots = base_view.count().wrapping_add(2);
        let raw_slots = platform::call1(0x802B_9250, slots.wrapping_mul(12).wrapping_add(16));
        base_view.set_unk_4(platform::call5(0x802D_C7E0, raw_slots, 0x8001_5E30, 0x8000_FBF0, 12, slots));
        let mut index = 0i32;
        while index < base_view.count().wrapping_add(2) as i32 {
            let slot = base_view.unk_4().wrapping_add((index as u32).wrapping_mul(12)) as usize;
            index += 1;
            let slot_view = Obj80105fd0Slot::at(slot);
            slot_view.set_unk_0(platform::read_f32(0x8037_7DC8));
            slot_view.set_unk_4(platform::read_f32(0x8037_7DCC));
            slot_view.set_unk_8(platform::read_f32(0x8037_7DD0));
        }
        let mut index = 0i32;
        while index < base_view.count().wrapping_add(1) as i32 {
            let offset = (index as u32).wrapping_mul(20);
            let row = || Obj80105fd0Row::at(base_view.unk_0().wrapping_add(offset) as usize);
            row().set_unk_4((index + 1) as u32);
            let values = platform::call1(0x802B_9250, (extra as u32).wrapping_mul(4));
            row().set_unk_8(values);
            row().set_unk_c(0.0);
            let inner = platform::call1(0x802B_9250, (extra as u32).wrapping_mul(12).wrapping_add(16));
            let inner = platform::call5(
                0x802D_C7E0,
                inner,
                0x8001_5E30,
                0x8000_FBF0,
                12,
                extra as u32,
            );
            row().set_unk_10(inner);
            row().set_unk_0(0);
            index += 1;
        }
    }
    this
}

// ---------------------------------------------------------------------------
// Empty `blr` leaves
// ---------------------------------------------------------------------------

/// Empty `blr` leaf after the preceding tail branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80103EC0`.
/// - Address: `0x80103EC0`, extent `4` bytes, the single `bclr 20,0` at
///   `0x80103EC0`; the preceding words are zero and the following words are
///   zero before the `0x80103ED0` prologue.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_80103ec0() {}

/// Empty `blr` leaf after the preceding tail branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80108258`.
/// - Address: `0x80108258`, extent `4` bytes, the single `bclr 20,0` at
///   `0x80108258`; the preceding word is the tail branch `b 0x80194DA0` at
///   `0x80108254` and the next prologue opens at `0x80108260`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_80108258() {}

/// Empty `blr` leaf after the preceding tail branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80108464`.
/// - Address: `0x80108464`, extent `4` bytes, the single `bclr 20,0` at
///   `0x80108464`; the preceding word is the tail branch `b 0x801B3670` at
///   `0x80108460` and the next prologue opens at `0x80108470`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_80108464() {}

/// Empty `blr` leaf after the preceding tail branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80108768`.
/// - Address: `0x80108768`, extent `4` bytes, the single `bclr 20,0` at
///   `0x80108768`; the preceding word is the tail branch `b 0x80108470` at
///   `0x80108764` and the next prologue opens at `0x80108770`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_80108768() {}

/// Empty `blr` leaf after the preceding tail branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8010D0EC`.
/// - Address: `0x8010D0EC`, extent `4` bytes, the single `bclr 20,0` at
///   `0x8010D0EC`; the preceding word is the tail branch `b 0x80015D40` at
///   `0x8010D0E8` and the next leaf code opens at `0x8010D0F0`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_8010d0ec() {}

/// Empty `blr` leaf after the preceding tail branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80110B58`.
/// - Address: `0x80110B58`, extent `4` bytes, the single `bclr 20,0` at
///   `0x80110B58`; the preceding word is the tail branch `b 0x800767F0` at
///   `0x80110B54` and the next prologue opens at `0x80110B60`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_80110b58() {}

/// Empty `blr` leaf after the preceding tail branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80111FC0`.
/// - Address: `0x80111FC0`, extent `4` bytes, the single `bclr 20,0` at
///   `0x80111FC0`; the preceding word is the tail branch `b 0x80111D80` at
///   `0x80111FBC` and the next prologue opens at `0x80111FD0`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_80111fc0() {}

/// Empty `blr` leaf after the preceding tail branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80113484`.
/// - Address: `0x80113484`, extent `4` bytes, the single `bclr 20,0` at
///   `0x80113484`; the preceding word is the tail branch `b 0x8008C330` at
///   `0x80113480` and the next prologue opens at `0x80113490`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_80113484() {}

/// Empty `blr` leaf after the preceding tail branch.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80113AC8`.
/// - Address: `0x80113AC8`, extent `4` bytes, the single `bclr 20,0` at
///   `0x80113AC8`; the preceding word is the tail branch `b 0x800B3600` at
///   `0x80113AC4`, a zero word follows, then the `0x80113AD0` `blr` leaf.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_80113ac8() {}

/// Empty `blr` leaf after the preceding return stub.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801151E0`.
/// - Address: `0x801151E0`, extent `4` bytes, the single `bclr 20,0` at
///   `0x801151E0`; the preceding word is zero (after the `blr` at
///   `0x801151D8`) and the following words are zero before the `0x801151F0`
///   `blr`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`.
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr` and its neighbours are literal.
pub unsafe fn noop_801151e0() {}

/// Empty `blr` leaf between zero padding.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80117C00`.
/// - Address: `0x80117C00`, extent `4` bytes, the single `bclr 20,0` at
///   `0x80117C00`; the preceding words are zero and the following words are
///   zero before the `0x80117C10` prologue.
/// - Table: none - unreferenced by data (no word in `main.dol` names it);
///   found by `work/phase15/scan-text.mjs`, slice `x05`. The `0x802DC7E0`
///   array record in `0x80117AC0` also passes this address as its element
///   hook (`src/game/worldmap.rs`, `W94_CODE_80117C00`).
/// - Observed: the whole body is `blr` (`0x4E800020`); no instruction reads an
///   argument register.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; `r3` is unchanged.
///
/// # Confidence
/// high - the body is a single `blr`, its neighbours are literal, and the
/// address is used as an array element callback.
pub unsafe fn noop_80117c00() {}

// ---------------------------------------------------------------------------
// 0x801045A0 - update 3D sound-emitter handles, listener position, and slots
// ---------------------------------------------------------------------------

/// Updates 3D sound-emitter handles for the primary target, secondary target,
/// linked actor list, listener position, and active slot callbacks.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801045A0`.
/// - Address: `0x801045A0`, extent `1820` bytes, ending at `bclr 20,0` at
///   `0x80104CB8`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it).
/// - Observed: `stwu r1,-0xD0(r1)` saves `r26..r31` via `0x802DCD70`. Resolves
///   the primary emitter `*(this+0x10)` from `*(0x8042A1A0)+0xAC` via
///   `0x8006A5E0`, then runs a 4-pass probe (`0x80275560`) and sound-handle
///   update (`0x8019ECE0`, `0x80196660`, `0x80267420`, `0x80275780`,
///   `0x80267390`, `0x802674C0`). Repeats for `*(this+0x20)` using zeroed
///   coordinates when `*(i16*)0x8042A19E == 1` or `*(0x8042A1A0)+0xAC`
///   otherwise, then walks the `*(0x8042A1A0)->+0x184` linked list for entries
///   with `*(u8*)(node+0x124) != 0` selecting `this + 0x10 + (slot << 2)`.
///   Finally queries `0x800FD180(*(u8*)0x8042A24D)` / `0x80162D50` to update
///   `*(this+0x04)` via vtable slot `+0x20`, and calls `0x80104CC0(this, i)`
///   for each of 30 entries (`stride 0x34`) where `*(u8*)(this+0x50+i*0x34) != 0`.
///
/// # Arguments
/// * `this` - sound manager object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every load, branch, float argument, stack slot offset, and call
/// target is literal; field names are inferred from offsets and callees.
pub unsafe fn update_sound_handles_801045a0(this: u32) {
    /// Updates the sound handles the object holds, using the info block at `info_offset`.
    unsafe fn update_sound_handles(obj: u32, info_offset: u32) {
        let obj_view = ObjUpdateSoundHandles::at(obj as usize);
        let mut idx: i32 = 0;
        while idx < 4 {
            let ok = platform::call2(0x8027_5560, obj, idx as u32) as i32;
            if ok > 0 {
                platform::call4(
                    0x8019_ECE0,
                    obj_view.unk_5c(),
                    obj.wrapping_add(0x64),
                    obj.wrapping_add(0xA4),
                    0,
                );
                let mut cur = obj;
                let mut i: u32 = 0;
                while i < obj_view.handle_count() {
                    let handle = ObjUpdateSoundHandles::at(cur as usize).sound_handle();
                    let handle_view = Nw4rSndDetailBasicSound::at(handle as usize);
                    if handle != 0 {
                        let mgr = platform::read_u32(0x8042_A488);
                        let sound_id = handle_view.unk_9c();
                        let flags = !platform::call2(0x8019_6660, mgr, sound_id);

                        if (flags & 1) != 0 {
                            let h = ObjUpdateSoundHandles::at(cur as usize).sound_handle();
                            let vol = obj_view.volume();
                            if h != 0 {
                                platform::guest_fn!(0x8026_7420usize, fn(u32, u32, f32))(h, 0, vol);
                            }
                        } else {
                            let state = platform::read_u32(0x8042_A4A8);
                            let state_view = ObjUpdateSoundHandlesState::at(state as usize);
                            let v14 = state_view.unk_14();
                            if v14 == 3
                                || (v14 == 2 && state_view.unk_10() == 3)
                            {
                                let h = ObjUpdateSoundHandles::at(cur as usize).sound_handle();
                                let vol = obj_view.volume();
                                if h != 0 {
                                    platform::guest_fn!(0x8026_7420usize, fn(u32, u32, f32))(
                                        h, 0, vol,
                                    );
                                }
                            }
                        }

                        if (flags & 8) != 0 {
                            let h = ObjUpdateSoundHandles::at(cur as usize).sound_handle();
                            let mgr_sub = platform::read_u32(
                                platform::read_u32(0x8042_A488) as usize + 0x100,
                            );
                            let id = if h != 0 {
                                Nw4rSndDetailBasicSound::at(h as usize).unk_9c()
                            } else {
                                0xFFFF_FFFF
                            };
                            let info = platform::GuestLocal::at_frame_unwritten(
                                info_offset,
                                [0u32; 8],
                            );
                            let info_addr = info.as_mut_ptr() as u32;
                            let info_addr_view = Nw4rSndSoundArchiveSoundInfo::at(info_addr as usize);
                            platform::call3(0x8027_5780, mgr_sub, id, info_addr);
                            let prio_delta = obj_view.priority_delta() as i32;
                            if prio_delta < 0 {
                                let h2 = ObjUpdateSoundHandles::at(cur as usize).sound_handle();
                                let base_prio = info_addr_view.base_priority();
                                if h2 != 0 {
                                    platform::call2(
                                        0x8026_7390,
                                        h2,
                                        base_prio.wrapping_add(prio_delta as u32),
                                    );
                                }
                            } else {
                                let h2 = ObjUpdateSoundHandles::at(cur as usize).sound_handle();
                                let base_prio = info_addr_view.base_priority();
                                if h2 != 0 {
                                    platform::call2(0x8026_7390, h2, base_prio);
                                }
                            }
                        }

                        if (flags & 2) != 0 {
                            let h = ObjUpdateSoundHandles::at(cur as usize).sound_handle();
                            let pan = obj_view.pan();
                            if h != 0 {
                                platform::guest_fn!(0x8026_74C0usize, fn(u32, f32))(h, pan);
                            }
                        }
                    }
                    cur = cur.wrapping_add(8);
                    i = i.wrapping_add(1);
                }
                break;
            }
            idx += 1;
        }
    }

    let primary_src = platform::read_u32(0x8042_A1A0);
    let primary_obj = Obj801045a0::at(this as usize).unk_10();
    let pos1 = platform::GuestLocal::at_frame_unwritten(0x18, [0.0f32; 2]);
    let pos1_addr = pos1.as_mut_ptr() as u32;
    platform::call2(0x8006_A5E0, pos1_addr, primary_src.wrapping_add(0xAC));
    platform::write_f32(
        primary_obj as usize + 0xA4,
        platform::read_f32(pos1_addr as usize),
    );
    platform::write_f32(
        primary_obj as usize + 0xA8,
        platform::read_f32(pos1_addr as usize + 4),
    );
    update_sound_handles(primary_obj, 0x90);

    if (platform::read_u16(0x8042_A19E) as i16) == 1 {
        let secondary_obj = Obj801045a0::at(this as usize).unk_20();
        let zero = platform::read_f32(0x8042_D1F4);
        Obj801045a0Secondary::at(secondary_obj as usize).set_unk_a4(zero);
        Obj801045a0Secondary::at(secondary_obj as usize).set_unk_a8(zero);
        update_sound_handles(secondary_obj, 0x70);
    } else {
        let secondary_src = platform::read_u32(0x8042_A1A0);
        let secondary_obj = Obj801045a0::at(this as usize).unk_20();
        let pos2 = platform::GuestLocal::at_frame_unwritten(0x10, [0.0f32; 2]);
        let pos2_addr = pos2.as_mut_ptr() as u32;
        platform::call2(0x8006_A5E0, pos2_addr, secondary_src.wrapping_add(0xAC));
        Obj801045a0Secondary::at(secondary_obj as usize).set_unk_a4(platform::read_f32(pos2_addr as usize),
        );
        Obj801045a0Secondary::at(secondary_obj as usize).set_unk_a8(platform::read_f32(pos2_addr as usize + 4),
        );
        update_sound_handles(secondary_obj, 0x50);
    }

    let mut node = platform::read_u32(platform::read_u32(0x8042_A1A0) as usize + 0x184);
    while node != 0 {
        if Obj801045a0Node::at(node as usize).unk_124() != 0 {
            let p1 = Obj801045a0Node::at(node as usize).unk_1cc();
            let p2 = Obj801045a0Parent::at(p1 as usize).unk_4();
            let slot = Obj801045a0Leaf::at(p2 as usize).unk_151() as u32;
            let obj = platform::read_u32(
                this.wrapping_add(slot << 2).wrapping_add(0x10) as usize,
            );
            let pos3 = platform::GuestLocal::at_frame_unwritten(0x08, [0.0f32; 2]);
            let pos3_addr = pos3.as_mut_ptr() as u32;
            platform::call2(0x8006_A5E0, pos3_addr, node.wrapping_add(0xAC));
            platform::write_f32(
                obj as usize + 0xA4,
                platform::read_f32(pos3_addr as usize),
            );
            platform::write_f32(
                obj as usize + 0xA8,
                platform::read_f32(pos3_addr as usize + 4),
            );
            update_sound_handles(obj, 0x30);
        }
        node = Obj801045a0Node::at(node as usize).unk_184();
    }

    let key = platform::read_u8(0x8042_A24D) as u32;
    let id = platform::call1(0x800F_D180, key) & 0xFFFF;
    let actor = platform::call2(0x8016_2D50, id, 0);
    if actor != 0 {
        let pos4 = platform::GuestLocal::at_frame_unwritten(0x20, [0.0f32; 2]);
        let pos4_addr = pos4.as_mut_ptr() as u32;
        platform::call2(0x8006_A5E0, pos4_addr, actor.wrapping_add(0xAC));
        let listener = Obj801045a0::at(this as usize).unk_4();
        let vtbl = platform::read_u32(listener as usize);
        let vfn = platform::read_u32(vtbl as usize + 0x20);
        platform::call2(vfn as usize, listener, pos4_addr);
    }

    for i in 0..30u32 {
        if platform::read_u8(this.wrapping_add(i.wrapping_mul(0x34)).wrapping_add(0x50) as usize)
            != 0
        {
            platform::call2(0x8010_4CC0, this, i);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x801062B0 - sample spline segments and accumulate arc lengths
// ---------------------------------------------------------------------------

/// Samples each control-point segment of a spline table and accumulates
/// per-segment and total arc lengths.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x801062B0`.
/// - Address: `0x801062B0`, extent `880` bytes, ending at `bclr 20,0` at
///   `0x8010661C`.
/// - Table: none - unreferenced by data (no word in `main.dol` names it).
/// - Observed: `stwu r1,-0xB0(r1)` saves `f29..f31` and `r20..r31`. Compares
///   `(*(this+0x04))[0..3]` against `0x80377DC8` and calls `0x801068B0(this)`
///   when equal; computes `max_len` over consecutive control points `1..*(this+8)`
///   via `0x801C14C0`; zeroes `*(f32*)(this+0x14)`; then for each segment
///   `1..*(this+8)` computes `steps = (i32)((*(this+0xC)-1) * (len / max_len))`,
///   evaluates `0x80106620(out, this, row, k / steps)` into the row's point
///   array (`row+0x10`), records chord lengths into `row+0x08` via `0x801C14C0`,
///   and accumulates `row+0x0C` and `this+0x14`.
///
/// # Arguments
/// * `this` - spline object (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every loop bound, stack slot offset, float operation, and row
/// offset is literal; field names follow the `0x801061C0` sibling layout.
pub unsafe fn build_path_samples_801062b0(this: u32) {
    let obj801062b0 = Obj801062b0::at(this as usize);
    let pts = obj801062b0.unk_4();
    let pts_view = Obj801062b0Pts::at(pts as usize);
    let eq = pts_view.unk_0() == platform::read_f32(0x8037_7DC8)
        && pts_view.unk_4() == platform::read_f32(0x8037_7DCC)
        && pts_view.unk_8() == platform::read_f32(0x8037_7DD0);
    if eq {
        platform::call1(0x8010_68B0, this);
    }

    let mut max_len = platform::read_f32(0x8042_D20C);
    if (obj801062b0.unk_8() as i32) > 1 {
        let mut i: i32 = 1;
        while i < (obj801062b0.unk_8() as i32) {
            let base = obj801062b0.unk_4();
            let p_cur = base.wrapping_add((i as u32).wrapping_mul(12));
            let p_next = base.wrapping_add(((i + 1) as u32).wrapping_mul(12));
            let dx = platform::fsubs(
                Obj801062b0PNext::at(p_next as usize).unk_0() as f64,
                Obj801062b0PCur::at(p_cur as usize).unk_0() as f64,
            );
            let dy = platform::fsubs(
                Obj801062b0PNext::at(p_next as usize).unk_4() as f64,
                Obj801062b0PCur::at(p_cur as usize).unk_4() as f64,
            );
            let dz = platform::fsubs(
                Obj801062b0PNext::at(p_next as usize).unk_8() as f64,
                Obj801062b0PCur::at(p_cur as usize).unk_8() as f64,
            );
            let diff = platform::GuestLocal::at_frame(0x2C, [dx, dy, dz]);
            let len =
                platform::guest_fn!(0x801C_14C0usize, fn(u32) -> f32)(diff.as_mut_ptr() as u32);
            if len > max_len {
                max_len = len;
            }
            i += 1;
        }
    }

    let zero = platform::read_f32(0x8042_D208);
    obj801062b0.set_unk_14(zero);
    if (obj801062b0.unk_8() as i32) > 1 {
        let mut seg: i32 = 1;
        while seg < (obj801062b0.unk_8() as i32) {
            let base = obj801062b0.unk_4();
            let max_steps = (obj801062b0.unk_c() as i32).wrapping_sub(1);
            let p_cur = base.wrapping_add((seg as u32).wrapping_mul(12));
            let p_next = base.wrapping_add(((seg + 1) as u32).wrapping_mul(12));
            let dx = platform::fsubs(
                Obj801062b0PNext::at(p_next as usize).unk_0() as f64,
                Obj801062b0PCur::at(p_cur as usize).unk_0() as f64,
            );
            let dy = platform::fsubs(
                Obj801062b0PNext::at(p_next as usize).unk_4() as f64,
                Obj801062b0PCur::at(p_cur as usize).unk_4() as f64,
            );
            let dz = platform::fsubs(
                Obj801062b0PNext::at(p_next as usize).unk_8() as f64,
                Obj801062b0PCur::at(p_cur as usize).unk_8() as f64,
            );
            let diff = platform::GuestLocal::at_frame(0x20, [dx, dy, dz]);
            let len =
                platform::guest_fn!(0x801C_14C0usize, fn(u32) -> f32)(diff.as_mut_ptr() as u32);
            let ratio = ((len as f64) / (max_len as f64)) as f32;
            let row_off = ((seg - 1) as u32).wrapping_mul(20);
            let row_base0 = obj801062b0.unk_0().wrapping_add(row_off);
            platform::write_f32(row_base0.wrapping_add(0x0C) as usize, zero);
            let max_steps_f = (max_steps as f64) as f32;
            let row_base1 = obj801062b0.unk_0().wrapping_add(row_off);
            platform::write_u32(row_base1 as usize, 0);
            let scaled = platform::fmuls(max_steps_f as f64, ratio as f64);
            // fctiwz gives NaN the integer-indefinite value, skipping the sample loop.
            let steps = if scaled.is_nan() {
                i32::MIN
            } else {
                scaled as i32
            };
            if steps >= 0 {
                let mut k: i32 = 0;
                while k <= steps {
                    let t = (((k as f64) as f32) as f64 / ((steps as f64) as f32) as f64) as f32;
                    let out_pt = platform::GuestLocal::at_frame_unwritten(0x14, [0.0f32; 3]);
                    let out_addr = out_pt.as_mut_ptr() as u32;
                    let row_ptr = obj801062b0.unk_0().wrapping_add(row_off);
                    platform::guest_fn!(0x8010_6620usize, fn(u32, u32, u32, f32))(
                        out_addr, this, row_ptr, t,
                    );
                    let pts_arr = platform::read_u32(
                        obj801062b0.unk_0().wrapping_add(row_off).wrapping_add(0x10) as usize,
                    );
                    let dst = pts_arr.wrapping_add((k as u32).wrapping_mul(12));
                    platform::write_f32(dst as usize, platform::read_f32(out_addr as usize));
                    platform::write_f32(
                        dst as usize + 4,
                        platform::read_f32(out_addr as usize + 4),
                    );
                    platform::write_f32(
                        dst as usize + 8,
                        platform::read_f32(out_addr as usize + 8),
                    );

                    if k > 0 {
                        let pts_arr2 = platform::read_u32(
                            obj801062b0.unk_0().wrapping_add(row_off).wrapping_add(0x10) as usize,
                        );
                        let prev = pts_arr2.wrapping_add(((k - 1) as u32).wrapping_mul(12));
                        let prev_view = Obj801062b0Prev::at(prev as usize);
                        let cur = pts_arr2.wrapping_add((k as u32).wrapping_mul(12));
                        let cur_view = Obj801062b0Cur::at(cur as usize);
                        let sdx =
                            platform::fsubs(cur_view.unk_0() as f64, prev_view.unk_0() as f64);
                        let sdy =
                            platform::fsubs(cur_view.unk_4() as f64, prev_view.unk_4() as f64);
                        let sdz =
                            platform::fsubs(cur_view.unk_8() as f64, prev_view.unk_8() as f64);
                        let seg_diff = platform::GuestLocal::at_frame(0x08, [sdx, sdy, sdz]);
                        let seg_len = platform::guest_fn!(0x801C_14C0usize, fn(u32) -> f32)(
                            seg_diff.as_mut_ptr() as u32,
                        );
                        let row_base = obj801062b0.unk_0().wrapping_add(row_off);
                        let dist_arr = platform::read_u32(row_base.wrapping_add(0x08) as usize);
                        let dist_slot = dist_arr.wrapping_add(((k - 1) as u32).wrapping_mul(4));
                        platform::write_f32(dist_slot as usize, seg_len);
                        let row_base2 = obj801062b0.unk_0().wrapping_add(row_off);
                        let acc = platform::read_f32(row_base2.wrapping_add(0x0C) as usize);
                        let dist_arr2 = platform::read_u32(row_base2.wrapping_add(0x08) as usize);
                        let d = platform::read_f32(
                            dist_arr2.wrapping_add(((k - 1) as u32).wrapping_mul(4)) as usize,
                        );
                        platform::write_f32(
                            row_base2.wrapping_add(0x0C) as usize,
                            platform::fadds(acc as f64, d as f64),
                        );
                    }

                    let row_base3 = obj801062b0.unk_0().wrapping_add(row_off);
                    let cnt = platform::read_u32(row_base3 as usize);
                    platform::write_u32(row_base3 as usize, cnt.wrapping_add(1));
                    k = k.wrapping_add(1);
                }
            }

            let total = obj801062b0.unk_14();
            let row_len = platform::read_f32(
                obj801062b0.unk_0().wrapping_add(row_off).wrapping_add(0x0C) as usize,
            );
            obj801062b0.set_unk_14(platform::fadds(total as f64, row_len as f64));
            seg += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80118A20 - node matrix callback for "Rotate*" and "Scroll*" nodes
// ---------------------------------------------------------------------------

/// Applies parallax rotation or texture-like scroll translation to a model
/// node matrix when its name starts with `"Rotate"` or `"Scroll"`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80118A20`; reached from the
///   data word at `0x80323C28`.
/// - Address: `0x80118A20`, extent `856` bytes, ending at `bclr 20,0` at
///   `0x80118D74`.
/// - Table: word at `0x80323C28`.
/// - Observed: `stwu r1,-0x100(r1)` saves `r26..r31`. Calls `0x8023B300(r6)`
///   to obtain the node, resolves its name via `node + *(node+8)`, and checks
///   `0x802DF098` (`strncmp`) against `"Rotate"` (`0x8042931C`) and `"Scroll"`
///   (`0x80429314`). For `"Rotate"`, copies `*(mtx_holder)` via `0x801C0500`,
///   computes normalized screen X offset from `*(0x80429E00)` when `kind < 100`,
///   selects a scale (`2000..11000`, default `5000`) via the jump table at
///   `0x80323B08` on `name[6] - '0'`, rotates via `0x8016EDD0`, and writes back.
///   For `"Scroll"`, dispatches `name[6]` in `'A'..='F'` to `0x801189E0`,
///   builds a translation matrix via `0x801C0BD0`, concatenates via `0x801C0540`,
///   and copies back via `0x801C0500`.
///
/// # Arguments
/// * `this` - callback owner (`r3`).
/// * `kind` - pass/type selector (`r4`).
/// * `mtx_holder` - pointer to the node's matrix pointer (`r5`).
/// * `node_arg` - node identifier passed to `0x8023B300` (`r6`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - jump table (`0x80323B08`), `.sdata2` float constants, strings, and
/// stack offsets are all verified directly from `main.elf`.
pub unsafe fn rotate_named_node_80118a20(this: u32, kind: u32, mtx_holder: u32, node_arg: u32) {
    let obj80118a20 = Obj80118a20::at(this as usize);
    let node = platform::call2(0x8023_B300, node_arg, kind);
    let node_view = Nw4rG3dResNode::at(node as usize);
    let name_off = (node_view.relative_offset() as u32);
    let name = if name_off != 0 {
        node.wrapping_add(name_off)
    } else {
        0
    };
    let name_view = Obj80118a20Name::at(name as usize);

    if platform::call3(0x802D_F098, name, 0x8042_931C, 6) == 0 {
        let mtx = platform::GuestLocal::at_frame_unwritten(0xA8, [0.0f32; 12]);
        let mtx_addr = mtx.as_mut_ptr() as u32;
        platform::call2(0x801C_0500, platform::read_u32(mtx_holder as usize), mtx_addr);

        let bg_mgr = platform::read_u32(0x8042_9E00);
        let bg_mgr_view = Obj80118a20Bg::at(bg_mgr as usize);
        let tx = Obj80118a20MtxAddr::at(mtx_addr as usize).unk_c();
        let half_w = platform::fmuls(
            platform::read_f32(0x8042_D470) as f64,
            bg_mgr_view.unk_40() as f64,
        );
        let center_x = platform::fadds(
            bg_mgr_view.unk_38() as f64,
            half_w as f64,
        );
        let mut scale = platform::read_f32(0x8042_D4A4);
        let mut factor = platform::read_f32(0x8042_D464);

        if kind < 0x64 {
            if tx < center_x {
                let diff = platform::fsubs(center_x as f64, tx as f64);
                factor = -(((diff as f64) / (half_w as f64)) as f32);
            } else {
                let diff = platform::fsubs(tx as f64, center_x as f64);
                factor = ((diff as f64) / (half_w as f64)) as f32;
            }
        }

        let ch = name_view.unk_6() as i8;
        let digit = (ch as i32).wrapping_sub(48) as u32;
        match digit {
            0 => scale = platform::read_f32(0x8042_D4A8),
            1 => scale = platform::read_f32(0x8042_D4AC),
            2 => scale = platform::read_f32(0x8042_D4B0),
            3 => {}
            4 => scale = platform::read_f32(0x8042_D4B4),
            5 => scale = platform::read_f32(0x8042_D4B8),
            6 => scale = platform::read_f32(0x8042_D4BC),
            7 => scale = platform::read_f32(0x8042_D4C0),
            8 => scale = platform::read_f32(0x8042_D4C4),
            9 => scale = platform::read_f32(0x8042_D4C8),
            _ => {}
        }

        let angle = (platform::fmuls(factor as f64, scale as f64) as i32) as u16;
        let rot = platform::GuestLocal::at_frame(0x08, angle);
        platform::call2(0x8016_EDD0, mtx_addr, rot.as_mut_ptr() as u32);
        platform::call2(0x801C_0500, mtx_addr, platform::read_u32(mtx_holder as usize));
        return;
    }

    let name2 = if name_off != 0 {
        node.wrapping_add(name_off)
    } else {
        0
    };
    if platform::call3(0x802D_F098, name2, 0x8042_9314, 6) == 0 {
        let mtx = platform::GuestLocal::at_frame_unwritten(0xA8, [0.0f32; 12]);
        let mtx_addr = mtx.as_mut_ptr() as u32;
        platform::call2(0x801C_0500, platform::read_u32(mtx_holder as usize), mtx_addr);

        let ch = name_view.unk_6() as i8;
        let zero = platform::read_f32(0x8042_D464);
        let mut vec = [zero, zero, zero];
        let slot: Option<(u32, u32)> = match ch {
            65 => Some((0x48, 0)),
            66 => Some((0x3C, 1)),
            67 => Some((0x30, 2)),
            68 => Some((0x24, 3)),
            69 => Some((0x18, 4)),
            70 => Some((0x0C, 5)),
            _ => None,
        };
        if let Some((frame_off, idx)) = slot {
            let tmp = platform::GuestLocal::at_frame_unwritten(frame_off, [0.0f32; 3]);
            let tmp_addr = tmp.as_mut_ptr() as u32;
            let tmp_addr_view = Obj80118a20TmpAddr::at(tmp_addr as usize);
            platform::call3(
                0x8011_89E0,
                tmp_addr,
                obj80118a20.unk_4(),
                idx,
            );
            vec[0] = tmp_addr_view.unk_0();
            vec[1] = tmp_addr_view.unk_4();
            vec[2] = tmp_addr_view.unk_8();
        }

        platform::guest_fn!(0x801C_0BD0usize, fn(u32, f32, f32, f32))(
            mtx_addr,
            vec[0],
            vec[1],
            platform::read_f32(0x8042_D464),
        );
        let cur_mtx = platform::GuestLocal::at_frame_unwritten(0x78, [0.0f32; 12]);
        let cur_addr = cur_mtx.as_mut_ptr() as u32;
        platform::call2(0x801C_0500, platform::read_u32(mtx_holder as usize), cur_addr);
        platform::call3(0x801C_0540, mtx_addr, cur_addr, mtx_addr);
        platform::call2(0x801C_0500, mtx_addr, platform::read_u32(mtx_holder as usize));
    }
}

// ---------------------------------------------------------------------------
// 0x8011E720 - ActivePhysics collision callback
// ---------------------------------------------------------------------------

/// Handles actor-vs-actor `ActivePhysics` collisions, dispatching push/damage
/// responses to `0x8011EB00` or `0x8011D100` and flagging `ap_this+0xA1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x8011E720`; reached from the
///   data word at `0x802F4CD0`.
/// - Address: `0x8011E720`, extent `724` bytes, ending at `bclr 20,0` at
///   `0x8011E9F0`.
/// - Table: word at `0x802F4CD0`.
/// - Observed: `stwu r1,-0x30(r1)` saves `r25..r31`. Loads `self_actor = *(r3+4)`
///   and `other_actor = *(r4+4)`, computes `dir = (x_self <= x_other) as u32`,
///   filters `other_id == 0x19B` (same `0x8011DCE0` group), `other_id` in
///   `0x59..=0x5A`, and busy flags at `self+0x60C`/`self+0x61C`. Dispatches
///   by `*(u8*)(ap_other+0x2D)`, `*(u16*)(ap_other+0x38)` bits 8/9,
///   `*(u8*)(ap_this+0x2D) == 9`, `*(u32*)(self+0x608) & 1`, `0x80065FC0`,
///   and virtual state check (`self+0x394` vtable `+0x28` -> vtable `+0x14`
///   against `0x803759B8`), calling `0x8011EB00` or `0x8011D100` and setting
///   bit 1 of `*(u8*)(ap_this+0xA1)`.
///
/// # Arguments
/// * `ap_this` - receiver's `ActivePhysics` record (`r3`).
/// * `ap_other` - colliding partner's `ActivePhysics` record (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// medium - every branch, bitmask (`0x0200`/`0x0100`), sign extension
/// (`extsb`), and vtable dispatch is literal; field roles are inferred.
pub unsafe fn handle_ice_block_collision_8011e720(ap_this: u32, ap_other: u32) {
    let ap_this_view = Obj80123a10::at(ap_this as usize);
    let ap_other_view = Obj80123a10::at(ap_other as usize);
    let self_actor = ap_this_view.actor();
    let self_actor_view = DaIce::at(self_actor as usize);
    let other_actor = ap_other_view.actor();
    let other_actor_view = Obj8011e720::at(other_actor as usize);
    let x_self = self_actor_view.as_d_actor_state().as_d_actor().as_d_base_actor().pos().x();
    let x_other = other_actor_view.unk_ac();
    let dir: u32 = if x_self <= x_other { 1 } else { 0 };
    let other_id = other_actor_view.unk_8() as u32;

    if other_id == 0x19B {
        let g_other = platform::call1(0x8011_DCE0, other_actor);
        let g_self = platform::call1(0x8011_DCE0, self_actor);
        if g_self == g_other {
            return;
        }
    }

    if (other_id.wrapping_sub(0x59) & 0xFFFF) <= 1 {
        return;
    }

    let busy = if self_actor_view.unk_60c() != 0 {
        true
    } else {
        let p = self_actor_view.unk_61c();
        let p_view = Obj8011e720P::at(p as usize);
        p != 0 && p_view.unk_18() != 0
    };
    if busy {
        return;
    }

    let other_cat = ap_other_view.unk_2d() as u32;
    let other_flags = if other_cat == 4 {
        platform::call3(0x8011_EB00, self_actor, dir, 0xFFFF_FFFF);
        ap_this_view.set_unk_a1(ap_this_view.unk_a1() | 0x02);
        return;
    } else {
        let flags = ap_other_view.unk_38();
        if (flags & 0x0200) != 0 {
            platform::call3(0x8011_EB00, self_actor, dir, 0xFFFF_FFFF);
            ap_this_view.set_unk_a1(ap_this_view.unk_a1() | 0x02);
            return;
        }
        flags
    };

    if ap_this_view.unk_2d() == 9
        && ((other_flags & 0x0100) != 0 || ap_other_view.unk_2c() == 4)
    {
        let vtbl = self_actor_view.as_d_actor_state().as_d_actor().as_d_base_actor().as_d_base().unk_60();
        let res_ptr = platform::call1(platform::read_u32(vtbl as usize + 0x6C) as usize, self_actor);
        let val = (platform::read_u8(res_ptr as usize) as i8) as i32 as u32;
        platform::call3(0x8011_EB00, self_actor, dir, val);
        ap_this_view.set_unk_a1(ap_this_view.unk_a1() | 0x02);
        return;
    }

    if (self_actor_view.unk_608() & 1) == 0 {
        return;
    }

    if (other_cat.wrapping_add(237) & 0xFF) <= 1 {
        platform::call3(0x8011_D100, self_actor, dir, other_actor);
        ap_this_view.set_unk_a1(ap_this_view.unk_a1() | 0x02);
        return;
    }

    if other_cat == 9 {
        if platform::call2(0x8006_5FC0, other_actor, 0) != 0 {
            return;
        }
        if other_actor_view.unk_38c() == 3
            && (other_actor_view.unk_4fc() & 1) != 0
        {
            return;
        }
        platform::call3(0x8011_D100, self_actor, dir, other_actor);
        ap_this_view.set_unk_a1(ap_this_view.unk_a1() | 0x02);
        return;
    }

    let st = other_actor_view.unk_38c();
    if st != 3 && st != 0 {
        return;
    }

    if ap_other_view.unk_2c() == 7 {
        platform::call3(0x8011_EB00, self_actor, dir, 0xFFFF_FFFF);
        ap_this_view.set_unk_a1(ap_this_view.unk_a1() | 0x02);
        return;
    }

    let sub = self_actor.wrapping_add(0x394);
    let vtbl1 = platform::read_u32(sub as usize);
    let state_obj = platform::call1(platform::read_u32(vtbl1 as usize + 0x28) as usize, sub);
    let vtbl2 = platform::read_u32(state_obj as usize);
    let is_state = platform::call2(
        platform::read_u32(vtbl2 as usize + 0x14) as usize,
        state_obj,
        0x8037_59B8,
    );
    if is_state == 0 {
        return;
    }
    if (ap_other_view.unk_34() & 0x0200) == 0 {
        return;
    }
    if other_actor_view.unk_8() == 0x11F {
        return;
    }

    let vtbl3 = self_actor_view.as_d_actor_state().as_d_actor().as_d_base_actor().as_d_base().unk_60();
    let res_ptr = platform::call1(platform::read_u32(vtbl3 as usize + 0x6C) as usize, self_actor);
    let val = (platform::read_u8(res_ptr as usize) as i8) as i32 as u32;
    platform::call3(0x8011_EB00, self_actor, dir, val);
    ap_this_view.set_unk_a1(ap_this_view.unk_a1() | 0x02);
}

/// Tail stub: sign-extends the low halfword of `r5` and branches into the
/// cue publisher `0x8019A1F0`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80105F30`. The ledger's
///   nearest `main.dol` row is `game::worldmap::wm_effect_resource_missing` at
///   `0x80105EE0`, whose body ends at the `bclr 20,0` at `0x80105F20`; per
///   `docs/UNTABLED_MAIN_DOL.md` the tsv set and the in-range ledger rows are
///   identical, so an absent ledger row means an absent tsv row too.
/// - Extent: `0x80105F30..0x80105F38` (8 bytes, two words), ending at the tail
///   branch `b 0x8019A1F0` at `0x80105F34`; two zero words follow at
///   `0x80105F38`/`0x80105F3C` and the next body starts at `0x80105F40`
///   ([`crate::boot::init_tables::init_param_block_80105f40`]). No frame is built, so the
///   branch keeps the caller's LR and every register it does not write.
/// - Table: the data word at `0x80321BA0` is the only reference - a full-image
///   scan finds no `b`/`bl`/`bc` to `0x80105F30` in `main.dol`, and the word pair
///   `7CA50734 480942BC` occurs once in the image. The word is slot 10 of the
///   14-word world-map cue-object method run whose slot 0 is the deleting
///   destructor `0x80104050` (its doc names it "slot 0 of the 14-word run at
///   `0x80321B78`"), i.e. `+0x28` from `0x80321B78` and `+0x40` from the
///   `0x80321B60` word that
///   [`crate::game::worldmap::allocate_effect_pool_80103e40`] installs at `+0x00` of the effect
///   pool. Slots 1..5 of the same run are the shared forwarders
///   `0x802755D0`/`0x80275610`/`0x80275590`/`0x802755B0`/`0x80197570`
///   documented in `audio::seq`/`audio::ax`; slot 12 is
///   [`crate::audio::ax::snd_objct_ply_start_sound`] and slot 13 is its sibling
///   [`crate::audio::ax::publish_cue_reuse_row_and_post_8019a580`].
/// - Observed: `7CA50734 extsh r5,r5`; `480942BC b 0x8019A1F0`
///   (`0x80105F34 + 0x942BC`). The decoder note: the first word is opcode-31
///   `XO=922` (`extsh`), not `extsb` (`XO=954`), so only the low halfword is
///   copied and bit 15 is replicated into bits 16..31; `r3`, `r4`, `r6` and
///   `r7..r10` reach `0x8019A1F0` unchanged.
/// - Evidence: `work/p13b/set6.txt` (queue) and `tools/disasm-ppc.js` over
///   `work/main.elf`.
///
/// # Role
/// `// inferred:` the world-map cue object's "publish cue with a 16-bit value"
/// method: it narrows the incoming value word and forwards the four arguments
/// unchanged to the first-free-row cue publisher, which runs the kind-`1` tail
/// `0x80272A10(object, 0, value)`. The sibling slots use the same four-argument
/// shape (`0x8019A1F0`, `0x8019A580`), so the narrowing is the only thing this
/// override adds.
///
/// # Arguments
/// * `this` - cue group (`r3`), forwarded to the publisher.
/// * `id` - cue id (`r4`), forwarded unchanged.
/// * `param_3` - value word (`r5`); only its low halfword survives, sign
///   extended to 32 bits.
/// * `param_4` - value word (`r6`), forwarded unchanged.
///
/// # Returns
/// Whatever `0x8019A1F0` returns in `r3`: the published row address, or `0`
/// when the group is full or the attach stored nothing.
///
/// # Safety
/// The `0x8019A1F0` contract applies: `this` must be a live cue group whose
/// row array and `+0x04` sub-object are readable, the publisher's helpers must
/// be callable, and `param_4` must be acceptable to `0x80197400`.
///
/// # Confidence
/// high - both instructions, the branch target and the slot word are literal;
/// only the method name and the 16-bit narrowing's purpose are inferred.
pub unsafe fn forward_to_publish_cue_first_free_row_kind1_80105f30(this: usize, id: u32, param_3: u32, param_4: u32) -> u32 {
    let narrowed = (param_3 as u16 as i16 as i32) as u32;
    platform::call4(0x8019_A1F0, this as u32, id, narrowed, param_4)
}

/// `li r3,0; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x80105a0c`, extent 8 bytes, ending at `0x80105a10`; no `functions.tsv` row.
/// - Observed: `li r3,0` / `blr`.
///
/// # Returns
/// `0` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_0_80105a0c() -> u32 { 0 }

/// `li r3,47; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x801009f0`, extent 8 bytes, ending at `0x801009f4`; no `functions.tsv` row.
/// - Observed: `li r3,47` / `blr`.
///
/// # Returns
/// `47` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_47_801009f0() -> u32 { 47 }

/// Tail branch to `0x80105c10` with the incoming registers unchanged.
///
/// # Original (untabled)
/// - Address: `0x80105918`, extent 4 bytes, ending at `0x80105918`; no `functions.tsv` row.
/// - Observed: `b 0x80105c10`.
///
/// # Arguments
/// - `this`: forwarded in `r3` as received.
///
/// # Returns
/// Whatever the target returns.
///
/// # Safety
/// The target must accept the caller's argument registers.
///
/// # Confidence
/// high - single literal branch.
pub unsafe fn forward_to_80105c10_80105918(this: usize) -> u32 {
    crate::platform::call1(0x8010_5c10, this as u32)
}

/// `li r3,26; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x80100c6c`, extent 8 bytes, ending at `0x80100c70`; no `functions.tsv` row.
/// - Observed: `li r3,26` / `blr`.
///
/// # Returns
/// `26` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_26_80100c6c() -> u32 { 26 }

/// `li r3,16; blr` constant-return leaf.
///
/// # Original (untabled)
/// - Address: `0x80100bf8`, extent 8 bytes, ending at `0x80100bfc`; no `functions.tsv` row.
/// - Observed: `li r3,16` / `blr`.
///
/// # Returns
/// `16` in `r3`.
///
/// # Confidence
/// high - both instructions literal.
pub unsafe fn return_16_80100bf8() -> u32 { 16 }

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010b220`, extent 16 bytes, ending at `0x8010b22c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x10`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot10_8010b220(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010b290`, extent 16 bytes, ending at `0x8010b29c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x18(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x18`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot18_8010b290(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010b790`, extent 16 bytes, ending at `0x8010b79c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0xc(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0xc`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot0c_8010b790(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x10` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010d660`, extent 16 bytes, ending at `0x8010d66c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x10(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x10`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot10_8010d660(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_EXECUTE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010d8a0`, extent 16 bytes, ending at `0x8010d8ac`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0x28`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot28_8010d8a0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0xc` of the member at `this+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010e740`, extent 16 bytes, ending at `0x8010e74c`; no `functions.tsv` row.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0xc(r12)` /
///   `mtspr ctr,r12` / `bcctr`; receiver becomes `this+0x18`.
///
/// # Arguments
/// - `this`: outer object.
///
/// # Returns
/// The callee's `r3`.
///
/// # Safety
/// `this+0x18` must hold a readable vtable with `+0xc`.
///
/// # Confidence
/// high - the four instructions are literal.
pub unsafe fn dispatch_member18_vslot0c_8010e740(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_INITIALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Returns the constant `4`.
///
/// # Original (untabled)
/// - Address: `0x80100998`, extent `0x80100998..0x801009A0` (8 bytes), ending at
///   the `bclr 20,0` at `0x8010099C`; the preceding word is the `blr` at
///   `0x80100994`.
/// - Observed: `li r3,4`; `blr`.
///
/// # Returns
/// `4`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_4_80100998() -> u32 {
    4
}

/// Returns the constant `8`.
///
/// # Original (untabled)
/// - Address: `0x801009A0`, extent `0x801009A0..0x801009A8` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009A4`; the preceding word is the `blr` at
///   `0x8010099C`.
/// - Observed: `li r3,8`; `blr`.
///
/// # Returns
/// `8`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_8_801009a0() -> u32 {
    8
}

/// Returns the constant `9`.
///
/// # Original (untabled)
/// - Address: `0x801009A8`, extent `0x801009A8..0x801009B0` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009AC`; the preceding word is the `blr` at
///   `0x801009A4`.
/// - Observed: `li r3,9`; `blr`.
///
/// # Returns
/// `9`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_9_801009a8() -> u32 {
    9
}

/// Returns the constant `6`.
///
/// # Original (untabled)
/// - Address: `0x801009B0`, extent `0x801009B0..0x801009B8` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009B4`; the preceding word is the `blr` at
///   `0x801009AC`.
/// - Observed: `li r3,6`; `blr`.
///
/// # Returns
/// `6`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_6_801009b0() -> u32 {
    6
}

/// Returns the constant `7`.
///
/// # Original (untabled)
/// - Address: `0x801009B8`, extent `0x801009B8..0x801009C0` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009BC`; the preceding word is the `blr` at
///   `0x801009B4`.
/// - Observed: `li r3,7`; `blr`.
///
/// # Returns
/// `7`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_7_801009b8() -> u32 {
    7
}

/// Returns the constant `2`.
///
/// # Original (untabled)
/// - Address: `0x801009C0`, extent `0x801009C0..0x801009C8` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009C4`; the preceding word is the `blr` at
///   `0x801009BC`.
/// - Observed: `li r3,2`; `blr`.
///
/// # Returns
/// `2`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_2_801009c0() -> u32 {
    2
}

/// Returns the constant `2`.
///
/// # Original (untabled)
/// - Address: `0x801009C8`, extent `0x801009C8..0x801009D0` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009CC`; the preceding word is the `blr` at
///   `0x801009C4`.
/// - Observed: `li r3,2`; `blr`.
///
/// # Returns
/// `2`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_2_801009c8() -> u32 {
    2
}

/// Returns the constant `5`.
///
/// # Original (untabled)
/// - Address: `0x801009D0`, extent `0x801009D0..0x801009D8` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009D4`; the preceding word is the `blr` at
///   `0x801009CC`.
/// - Observed: `li r3,5`; `blr`.
///
/// # Returns
/// `5`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_5_801009d0() -> u32 {
    5
}

/// Returns the constant `10`.
///
/// # Original (untabled)
/// - Address: `0x801009D8`, extent `0x801009D8..0x801009E0` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009DC`; the preceding word is the `blr` at
///   `0x801009D4`.
/// - Observed: `li r3,10`; `blr`.
///
/// # Returns
/// `10`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_10_801009d8() -> u32 {
    10
}

/// Returns the constant `2`.
///
/// # Original (untabled)
/// - Address: `0x801009E0`, extent `0x801009E0..0x801009E8` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009E4`; the preceding word is the `blr` at
///   `0x801009DC`.
/// - Observed: `li r3,2`; `blr`.
///
/// # Returns
/// `2`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_2_801009e0() -> u32 {
    2
}

/// Returns the constant `8`.
///
/// # Original (untabled)
/// - Address: `0x801009E8`, extent `0x801009E8..0x801009F0` (8 bytes), ending at
///   the `bclr 20,0` at `0x801009EC`; the preceding word is the `blr` at
///   `0x801009E4`.
/// - Observed: `li r3,8`; `blr`.
///
/// # Returns
/// `8`.
///
/// # Confidence
/// high - one immediate load.
pub unsafe fn return_8_801009e8() -> u32 {
    8
}

/// # Original (untabled)
/// - `0x80100C00..0x80100C14` (20 bytes), previous word `blr`.
/// - observed: `cmpwi r4,2; li r3,121; bnelr; li r3,18; blr`.
/// - note: first leaf of the getter run.
/// # Returns
/// `18` when `r4 == 2`, else `121`.
/// # Confidence
/// high - literal compare and immediates.
pub unsafe fn select_code_by_selector_80100c00(_this: u32, selector: u32) -> u32 {
    if selector == 2 { 18 } else { 121 }
}

/// # Original (untabled)
/// - `0x80100C14..0x80100C1C` (8 bytes), previous word `blr`.
/// - observed: `li r3,19; blr`.
/// # Returns
/// `19` (`0x13`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_19_80100c14() -> u32 {
    19
}

/// # Original (untabled)
/// - `0x80100C1C..0x80100C24` (8 bytes), previous word `blr`.
/// - observed: `li r3,20; blr`.
/// # Returns
/// `20` (`0x14`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_20_80100c1c() -> u32 {
    20
}

/// # Original (untabled)
/// - `0x80100C24..0x80100C2C` (8 bytes), previous word `blr`.
/// - observed: `li r3,21; blr`.
/// # Returns
/// `21` (`0x15`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_21_80100c24() -> u32 {
    21
}

/// # Original (untabled)
/// - `0x80100C2C..0x80100C40` (20 bytes), previous word `blr`.
/// - observed: `cmpwi r4,2; li r3,121; bnelr; li r3,18; blr`.
/// # Returns
/// `18` when `r4 == 2`, else `121`.
/// # Confidence
/// high - literal compare and immediates.
pub unsafe fn select_code_by_selector_80100c2c(_this: u32, selector: u32) -> u32 {
    if selector == 2 { 18 } else { 121 }
}

/// # Original (untabled)
/// - `0x80100C40..0x80100C54` (20 bytes), previous word `blr`.
/// - observed: `cmpwi r4,2; li r3,121; beqlr; li r3,21; blr`.
/// # Returns
/// `121` when `r4 == 2`, else `21`.
/// # Confidence
/// high - literal compare and immediates.
pub unsafe fn select_code_by_selector_80100c40(_this: u32, selector: u32) -> u32 {
    if selector == 2 { 21 } else { 121 }
}

/// # Original (untabled)
/// - `0x80100C54..0x80100C5C` (8 bytes), previous word `blr`.
/// - observed: `li r3,18; blr`.
/// # Returns
/// `18` (`0x12`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_18_80100c54() -> u32 {
    18
}

/// # Original (untabled)
/// - `0x80100C5C..0x80100C64` (8 bytes), previous word `blr`.
/// - observed: `li r3,23; blr`.
/// # Returns
/// `23` (`0x17`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_23_80100c5c() -> u32 {
    23
}

/// # Original (untabled)
/// - `0x80100C64..0x80100C6C` (8 bytes), previous word `blr`.
/// - observed: `li r3,22; blr`.
/// # Returns
/// `22` (`0x16`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_22_80100c64() -> u32 {
    22
}

/// # Original (untabled)
/// - `0x80100C74..0x80100C7C` (8 bytes), previous word `blr`.
/// - observed: `li r3,27; blr`.
/// # Returns
/// `27` (`0x1B`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_27_80100c74() -> u32 {
    27
}

/// # Original (untabled)
/// - `0x80100C7C..0x80100C84` (8 bytes), previous word `blr`.
/// - observed: `li r3,25; blr`.
/// # Returns
/// `25` (`0x19`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_25_80100c7c() -> u32 {
    25
}

/// # Original (untabled)
/// - `0x80100C84..0x80100C8C` (8 bytes), previous word `blr`.
/// - observed: `li r3,9; blr`.
/// # Returns
/// `9` (`0x9`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_9_80100c84() -> u32 {
    9
}

/// # Original (untabled)
/// - `0x80100C8C..0x80100C94` (8 bytes), previous word `blr`.
/// - observed: `li r3,17; blr`.
/// # Returns
/// `17` (`0x11`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_17_80100c8c() -> u32 {
    17
}

/// # Original (untabled)
/// - `0x80100C94..0x80100C9C` (8 bytes), previous word `blr`.
/// - observed: `li r3,121; blr`.
/// - note: followed by a zero word at `0x80100C9C`.
/// # Returns
/// `121` (`0x79`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_121_80100c94() -> u32 {
    121
}

/// # Original (untabled)
/// - `0x801035B0..0x801035B8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,56; blr`.
/// # Returns
/// `r5 + 0x38`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_38_801035b0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x38)
}

/// # Original (untabled)
/// - `0x801035B8..0x801035C0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,80; blr`.
/// # Returns
/// `r5 + 0x50`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_50_801035b8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x50)
}

/// # Original (untabled)
/// - `0x801035C0..0x801035C8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,96; blr`.
/// # Returns
/// `r5 + 0x60`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_60_801035c0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x60)
}

/// # Original (untabled)
/// - `0x801035C8..0x801035D0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,116; blr`.
/// # Returns
/// `r5 + 0x74`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_74_801035c8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x74)
}

/// # Original (untabled)
/// - `0x801035D0..0x801035D8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,80; blr`.
/// # Returns
/// `r5 + 0x50`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_50_801035d0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x50)
}

/// # Original (untabled)
/// - `0x801035D8..0x801035E0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,80; blr`.
/// # Returns
/// `r5 + 0x50`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_50_801035d8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x50)
}

/// # Original (untabled)
/// - `0x801035E0..0x801035E8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,80; blr`.
/// # Returns
/// `r5 + 0x50`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_50_801035e0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x50)
}

/// # Original (untabled)
/// - `0x801035E8..0x801035F0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,136; blr`.
/// # Returns
/// `r5 + 0x88`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_88_801035e8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x88)
}

/// # Original (untabled)
/// - `0x801035F0..0x801035F8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,152; blr`.
/// # Returns
/// `r5 + 0x98`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_98_801035f0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x98)
}

/// # Original (untabled)
/// - `0x801035F8..0x80103600` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,168; blr`.
/// # Returns
/// `r5 + 0xA8`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_a8_801035f8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0xa8)
}

/// # Original (untabled)
/// - `0x80103600..0x80103608` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,180; blr`.
/// # Returns
/// `r5 + 0xB4`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_b4_80103600(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0xb4)
}

/// # Original (untabled)
/// - `0x80103608..0x80103610` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,36; blr`.
/// # Returns
/// `r5 + 0x24`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_24_80103608(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x24)
}

/// # Original (untabled)
/// - `0x80103610..0x80103618` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,200; blr`.
/// # Returns
/// `r5 + 0xC8`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_c8_80103610(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0xc8)
}

/// # Original (untabled)
/// - `0x80103618..0x80103620` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,216; blr`.
/// # Returns
/// `r5 + 0xD8`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_d8_80103618(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0xd8)
}

/// # Original (untabled)
/// - `0x80103620..0x80103628` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,240; blr`.
/// # Returns
/// `r5 + 0xF0`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_f0_80103620(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0xf0)
}

/// # Original (untabled)
/// - `0x80103628..0x80103630` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,256; blr`.
/// # Returns
/// `r5 + 0x100`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_100_80103628(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x100)
}

/// # Original (untabled)
/// - `0x80103630..0x80103638` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,272; blr`.
/// # Returns
/// `r5 + 0x110`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_110_80103630(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x110)
}

/// # Original (untabled)
/// - `0x80103638..0x80103640` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,296; blr`.
/// # Returns
/// `r5 + 0x128`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_128_80103638(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x128)
}

/// # Original (untabled)
/// - `0x80103640..0x80103648` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,312; blr`.
/// # Returns
/// `r5 + 0x138`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_138_80103640(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x138)
}

/// # Original (untabled)
/// - `0x80103648..0x80103650` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,332; blr`.
/// # Returns
/// `r5 + 0x14C`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_14c_80103648(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x14c)
}

/// # Original (untabled)
/// - `0x80103650..0x80103658` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,352; blr`.
/// # Returns
/// `r5 + 0x160`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_160_80103650(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x160)
}

/// # Original (untabled)
/// - `0x80103658..0x80103660` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,368; blr`.
/// # Returns
/// `r5 + 0x170`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_170_80103658(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x170)
}

/// # Original (untabled)
/// - `0x80103660..0x80103668` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,36; blr`.
/// # Returns
/// `r5 + 0x24`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_24_80103660(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x24)
}

/// # Original (untabled)
/// - `0x80103668..0x80103670` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,36; blr`.
/// # Returns
/// `r5 + 0x24`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_24_80103668(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x24)
}

/// # Original (untabled)
/// - `0x80103670..0x80103678` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,396; blr`.
/// # Returns
/// `r5 + 0x18C`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_18c_80103670(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x18c)
}

/// # Original (untabled)
/// - `0x80103678..0x80103680` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,416; blr`.
/// # Returns
/// `r5 + 0x1A0`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_1a0_80103678(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x1a0)
}

/// # Original (untabled)
/// - `0x80103680..0x80103688` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,432; blr`.
/// # Returns
/// `r5 + 0x1B0`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_1b0_80103680(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x1b0)
}

/// # Original (untabled)
/// - `0x80103688..0x80103690` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,448; blr`.
/// # Returns
/// `r5 + 0x1C0`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_1c0_80103688(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x1c0)
}

/// # Original (untabled)
/// - `0x80103690..0x80103698` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,464; blr`.
/// # Returns
/// `r5 + 0x1D0`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_1d0_80103690(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x1d0)
}

/// # Original (untabled)
/// - `0x80103698..0x801036A0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,480; blr`.
/// # Returns
/// `r5 + 0x1E0`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_1e0_80103698(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x1e0)
}

/// # Original (untabled)
/// - `0x801036A0..0x801036A8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,500; blr`.
/// # Returns
/// `r5 + 0x1F4`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_1f4_801036a0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x1f4)
}

/// # Original (untabled)
/// - `0x801036A8..0x801036B0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,520; blr`.
/// # Returns
/// `r5 + 0x208`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_208_801036a8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x208)
}

/// # Original (untabled)
/// - `0x801036B0..0x801036B8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,540; blr`.
/// # Returns
/// `r5 + 0x21C`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_21c_801036b0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x21c)
}

/// # Original (untabled)
/// - `0x801036B8..0x801036C0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,560; blr`.
/// # Returns
/// `r5 + 0x230`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_230_801036b8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x230)
}

/// # Original (untabled)
/// - `0x801036C0..0x801036C8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,580; blr`.
/// # Returns
/// `r5 + 0x244`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_244_801036c0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x244)
}

/// # Original (untabled)
/// - `0x801036C8..0x801036D0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,600; blr`.
/// # Returns
/// `r5 + 0x258`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_258_801036c8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x258)
}

/// # Original (untabled)
/// - `0x801036D0..0x801036D8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,616; blr`.
/// # Returns
/// `r5 + 0x268`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_268_801036d0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x268)
}

/// # Original (untabled)
/// - `0x801036D8..0x801036E0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,636; blr`.
/// # Returns
/// `r5 + 0x27C`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_27c_801036d8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x27c)
}

/// # Original (untabled)
/// - `0x801036E0..0x801036E8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,656; blr`.
/// # Returns
/// `r5 + 0x290`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_290_801036e0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x290)
}

/// # Original (untabled)
/// - `0x801036E8..0x801036F0` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,676; blr`.
/// # Returns
/// `r5 + 0x2A4`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_2a4_801036e8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x2a4)
}

/// # Original (untabled)
/// - `0x801036F0..0x801036F8` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,696; blr`.
/// # Returns
/// `r5 + 0x2B8`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_2b8_801036f0(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x2b8)
}

/// # Original (untabled)
/// - `0x801036F8..0x80103700` (8 bytes), previous word `blr`.
/// - observed: `addi r3,r5,716; blr`.
/// # Returns
/// `r5 + 0x2CC`.
/// # Confidence
/// high - the addend is the whole body.
pub unsafe fn get_addr_2cc_801036f8(_this: u32, _param: u32, base: usize) -> usize {
    base.wrapping_add(0x2cc)
}

/// # Original (untabled)
/// - `0x80104FB0..0x80104FB8` (8 bytes), previous word `0x00000000`.
/// - observed: `extsh r5,r5; b 0x8019A310`.
/// # Returns
/// whatever 0x8019A310 returns.
/// # Confidence
/// high - one extend and one branch; only `r3`..`r5` are forwarded because
/// the callee is not reconstructed.
pub unsafe fn forward_to_sndobjctply_holdsound_unsigned_long_short_unsigne_80104fb0(a: u32, b: u32, c: u32) -> u32 {
    crate::platform::call3(0x8019_A310, a, b, c as i16 as u32)
}

/// # Original (untabled)
/// - `0x80104FC0..0x80104FC4` (4 bytes), previous word `0x00000000`.
/// - observed: `b 0x8019A0A0`.
/// # Returns
/// whatever 0x8019A0A0 returns.
/// # Confidence
/// high - branch only; only `r3`..`r5` are forwarded because the callee
/// is not reconstructed.
pub unsafe fn forward_to_publish_cue_reuse_row_80104fc0(a: u32, b: u32, c: u32) -> u32 {
    crate::platform::call3(0x8019_A0A0, a, b, c)
}

/// # Original (untabled)
/// - `0x801051B0..0x801051B4` (4 bytes), previous word `blr`.
/// - observed: `b 0x80199FB0`.
/// # Returns
/// whatever 0x80199FB0 returns.
/// # Confidence
/// high - branch only; only `r3`..`r5` are forwarded because the callee
/// is not reconstructed.
pub unsafe fn forward_to_publish_cue_first_free_row_801051b0(a: u32, b: u32, c: u32) -> u32 {
    crate::platform::call3(0x8019_9FB0, a, b, c)
}

/// # Original (untabled)
/// - `0x801056E8..0x801056F0` (8 bytes), previous word `blr`.
/// - observed: `li r3,1567; blr`.
/// # Returns
/// `1567` (`0x61F`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1567_801056e8() -> u32 {
    1567
}

/// # Original (untabled)
/// - `0x801056F0..0x801056F8` (8 bytes), previous word `blr`.
/// - observed: `li r3,1568; blr`.
/// # Returns
/// `1568` (`0x620`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1568_801056f0() -> u32 {
    1568
}

/// # Original (untabled)
/// - `0x801056F8..0x80105700` (8 bytes), previous word `blr`.
/// - observed: `li r3,1590; blr`.
/// # Returns
/// `1590` (`0x636`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1590_801056f8() -> u32 {
    1590
}

/// # Original (untabled)
/// - `0x80105700..0x80105708` (8 bytes), previous word `blr`.
/// - observed: `li r3,1593; blr`.
/// # Returns
/// `1593` (`0x639`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1593_80105700() -> u32 {
    1593
}

/// # Original (untabled)
/// - `0x80105708..0x80105710` (8 bytes), previous word `blr`.
/// - observed: `li r3,1602; blr`.
/// # Returns
/// `1602` (`0x642`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1602_80105708() -> u32 {
    1602
}

/// # Original (untabled)
/// - `0x80105710..0x80105718` (8 bytes), previous word `blr`.
/// - observed: `li r3,1604; blr`.
/// # Returns
/// `1604` (`0x644`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1604_80105710() -> u32 {
    1604
}

/// # Original (untabled)
/// - `0x80105718..0x80105720` (8 bytes), previous word `blr`.
/// - observed: `li r3,1569; blr`.
/// # Returns
/// `1569` (`0x621`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1569_80105718() -> u32 {
    1569
}

/// # Original (untabled)
/// - `0x80105720..0x80105728` (8 bytes), previous word `blr`.
/// - observed: `li r3,1572; blr`.
/// # Returns
/// `1572` (`0x624`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1572_80105720() -> u32 {
    1572
}

/// # Original (untabled)
/// - `0x80105728..0x80105730` (8 bytes), previous word `blr`.
/// - observed: `li r3,1570; blr`.
/// # Returns
/// `1570` (`0x622`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1570_80105728() -> u32 {
    1570
}

/// # Original (untabled)
/// - `0x80105730..0x80105738` (8 bytes), previous word `blr`.
/// - observed: `li r3,1571; blr`.
/// # Returns
/// `1571` (`0x623`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1571_80105730() -> u32 {
    1571
}

/// # Original (untabled)
/// - `0x80105738..0x80105740` (8 bytes), previous word `blr`.
/// - observed: `li r3,1647; blr`.
/// # Returns
/// `1647` (`0x66F`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1647_80105738() -> u32 {
    1647
}

/// # Original (untabled)
/// - `0x80105740..0x80105748` (8 bytes), previous word `blr`.
/// - observed: `li r3,1591; blr`.
/// # Returns
/// `1591` (`0x637`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1591_80105740() -> u32 {
    1591
}

/// # Original (untabled)
/// - `0x80105748..0x80105750` (8 bytes), previous word `blr`.
/// - observed: `li r3,1540; blr`.
/// # Returns
/// `1540` (`0x604`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1540_80105748() -> u32 {
    1540
}

/// # Original (untabled)
/// - `0x80105750..0x80105758` (8 bytes), previous word `blr`.
/// - observed: `li r3,1542; blr`.
/// # Returns
/// `1542` (`0x606`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1542_80105750() -> u32 {
    1542
}

/// # Original (untabled)
/// - `0x80105758..0x80105760` (8 bytes), previous word `blr`.
/// - observed: `li r3,1546; blr`.
/// # Returns
/// `1546` (`0x60A`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1546_80105758() -> u32 {
    1546
}

/// # Original (untabled)
/// - `0x80105760..0x80105768` (8 bytes), previous word `blr`.
/// - observed: `li r3,1546; blr`.
/// - note: same value as the leaf before it.
/// # Returns
/// `1546` (`0x60A`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1546_80105760() -> u32 {
    1546
}

/// # Original (untabled)
/// - `0x80105768..0x80105770` (8 bytes), previous word `blr`.
/// - observed: `li r3,1548; blr`.
/// # Returns
/// `1548` (`0x60C`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1548_80105768() -> u32 {
    1548
}

/// # Original (untabled)
/// - `0x80105770..0x80105778` (8 bytes), previous word `blr`.
/// - observed: `li r3,1550; blr`.
/// # Returns
/// `1550` (`0x60E`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1550_80105770() -> u32 {
    1550
}

/// # Original (untabled)
/// - `0x80105778..0x80105780` (8 bytes), previous word `blr`.
/// - observed: `li r3,1552; blr`.
/// # Returns
/// `1552` (`0x610`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1552_80105778() -> u32 {
    1552
}

/// # Original (untabled)
/// - `0x80105780..0x80105788` (8 bytes), previous word `blr`.
/// - observed: `li r3,1558; blr`.
/// # Returns
/// `1558` (`0x616`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1558_80105780() -> u32 {
    1558
}

/// # Original (untabled)
/// - `0x80105788..0x80105790` (8 bytes), previous word `blr`.
/// - observed: `li r3,1562; blr`.
/// # Returns
/// `1562` (`0x61A`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1562_80105788() -> u32 {
    1562
}

/// # Original (untabled)
/// - `0x80105790..0x80105798` (8 bytes), previous word `blr`.
/// - observed: `li r3,1564; blr`.
/// # Returns
/// `1564` (`0x61C`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1564_80105790() -> u32 {
    1564
}

/// # Original (untabled)
/// - `0x80105798..0x801057A0` (8 bytes), previous word `blr`.
/// - observed: `li r3,1544; blr`.
/// # Returns
/// `1544` (`0x608`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1544_80105798() -> u32 {
    1544
}

/// # Original (untabled)
/// - `0x801057A0..0x801057A8` (8 bytes), previous word `blr`.
/// - observed: `li r3,1556; blr`.
/// # Returns
/// `1556` (`0x614`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1556_801057a0() -> u32 {
    1556
}

/// # Original (untabled)
/// - `0x801057A8..0x801057B0` (8 bytes), previous word `blr`.
/// - observed: `li r3,1536; blr`.
/// # Returns
/// `1536` (`0x600`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1536_801057a8() -> u32 {
    1536
}

/// # Original (untabled)
/// - `0x801057B0..0x801057B8` (8 bytes), previous word `blr`.
/// - observed: `li r3,1539; blr`.
/// # Returns
/// `1539` (`0x603`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1539_801057b0() -> u32 {
    1539
}

/// # Original (untabled)
/// - `0x801057B8..0x801057C0` (8 bytes), previous word `blr`.
/// - observed: `li r3,1574; blr`.
/// # Returns
/// `1574` (`0x626`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1574_801057b8() -> u32 {
    1574
}

/// # Original (untabled)
/// - `0x801057C0..0x801057C8` (8 bytes), previous word `blr`.
/// - observed: `li r3,1575; blr`.
/// # Returns
/// `1575` (`0x627`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1575_801057c0() -> u32 {
    1575
}

/// # Original (untabled)
/// - `0x801057C8..0x801057D0` (8 bytes), previous word `blr`.
/// - observed: `li r3,1576; blr`.
/// # Returns
/// `1576` (`0x628`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1576_801057c8() -> u32 {
    1576
}

/// # Original (untabled)
/// - `0x801057D0..0x801057D8` (8 bytes), previous word `blr`.
/// - observed: `li r3,1592; blr`.
/// # Returns
/// `1592` (`0x638`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1592_801057d0() -> u32 {
    1592
}

/// # Original (untabled)
/// - `0x801057D8..0x801057E0` (8 bytes), previous word `blr`.
/// - observed: `li r3,1573; blr`.
/// # Returns
/// `1573` (`0x625`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1573_801057d8() -> u32 {
    1573
}

/// # Original (untabled)
/// - `0x801057E0..0x801057E8` (8 bytes), previous word `blr`.
/// - observed: `li r3,1594; blr`.
/// - note: the leaf after it (`0x801057E8`, returns 1595) is outside this set.
/// # Returns
/// `1594` (`0x63A`).
/// # Confidence
/// high - the immediate is the whole body.
pub unsafe fn return_1594_801057e0() -> u32 {
    1594
}

/// Leaf constant answer: returns `1595`.
///
/// # Original (untabled)
/// - Address: `0x801057E8`, extent 8 bytes (`li r3,1595` + `blr`); no frame, no padding.
/// - Observed: `3860063b li r3,1595`; `4e800020 bclr 20,0`.
/// # Returns
/// `1595`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1595_801057e8() -> i32 {
    1595
}

/// Leaf constant answer: returns `1577`.
///
/// # Original (untabled)
/// - Address: `0x801057F0`, extent 8 bytes (`li r3,1577` + `blr`); no frame, no padding.
/// - Observed: `38600629 li r3,1577`; `4e800020 bclr 20,0`.
/// # Returns
/// `1577`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1577_801057f0() -> i32 {
    1577
}

/// Leaf constant answer: returns `1578`.
///
/// # Original (untabled)
/// - Address: `0x801057F8`, extent 8 bytes (`li r3,1578` + `blr`); no frame, no padding.
/// - Observed: `3860062a li r3,1578`; `4e800020 bclr 20,0`.
/// # Returns
/// `1578`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1578_801057f8() -> i32 {
    1578
}

/// Leaf constant answer: returns `1579`.
///
/// # Original (untabled)
/// - Address: `0x80105800`, extent 8 bytes (`li r3,1579` + `blr`); no frame, no padding.
/// - Observed: `3860062b li r3,1579`; `4e800020 bclr 20,0`.
/// # Returns
/// `1579`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1579_80105800() -> i32 {
    1579
}

/// Leaf constant answer: returns `1618`.
///
/// # Original (untabled)
/// - Address: `0x80105808`, extent 8 bytes (`li r3,1618` + `blr`); no frame, no padding.
/// - Observed: `38600652 li r3,1618`; `4e800020 bclr 20,0`.
/// # Returns
/// `1618`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1618_80105808() -> i32 {
    1618
}

/// Leaf constant answer: returns `1619`.
///
/// # Original (untabled)
/// - Address: `0x80105810`, extent 8 bytes (`li r3,1619` + `blr`); no frame, no padding.
/// - Observed: `38600653 li r3,1619`; `4e800020 bclr 20,0`.
/// # Returns
/// `1619`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1619_80105810() -> i32 {
    1619
}

/// Leaf constant answer: returns `1620`.
///
/// # Original (untabled)
/// - Address: `0x80105818`, extent 8 bytes (`li r3,1620` + `blr`); no frame, no padding.
/// - Observed: `38600654 li r3,1620`; `4e800020 bclr 20,0`.
/// # Returns
/// `1620`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1620_80105818() -> i32 {
    1620
}

/// Leaf constant answer: returns `1623`.
///
/// # Original (untabled)
/// - Address: `0x80105820`, extent 8 bytes (`li r3,1623` + `blr`); no frame, no padding.
/// - Observed: `38600657 li r3,1623`; `4e800020 bclr 20,0`.
/// # Returns
/// `1623`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1623_80105820() -> i32 {
    1623
}

/// Leaf constant answer: returns `1580`.
///
/// # Original (untabled)
/// - Address: `0x80105828`, extent 8 bytes (`li r3,1580` + `blr`); no frame, no padding.
/// - Observed: `3860062c li r3,1580`; `4e800020 bclr 20,0`.
/// # Returns
/// `1580`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1580_80105828() -> i32 {
    1580
}

/// Leaf constant answer: returns `1581`.
///
/// # Original (untabled)
/// - Address: `0x80105830`, extent 8 bytes (`li r3,1581` + `blr`); no frame, no padding.
/// - Observed: `3860062d li r3,1581`; `4e800020 bclr 20,0`.
/// # Returns
/// `1581`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1581_80105830() -> i32 {
    1581
}

/// Leaf constant answer: returns `1582`.
///
/// # Original (untabled)
/// - Address: `0x80105838`, extent 8 bytes (`li r3,1582` + `blr`); no frame, no padding.
/// - Observed: `3860062e li r3,1582`; `4e800020 bclr 20,0`.
/// # Returns
/// `1582`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1582_80105838() -> i32 {
    1582
}

/// Leaf constant answer: returns `1583`.
///
/// # Original (untabled)
/// - Address: `0x80105840`, extent 8 bytes (`li r3,1583` + `blr`); no frame, no padding.
/// - Observed: `3860062f li r3,1583`; `4e800020 bclr 20,0`.
/// # Returns
/// `1583`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1583_80105840() -> i32 {
    1583
}

/// Leaf constant answer: returns `1584`.
///
/// # Original (untabled)
/// - Address: `0x80105848`, extent 8 bytes (`li r3,1584` + `blr`); no frame, no padding.
/// - Observed: `38600630 li r3,1584`; `4e800020 bclr 20,0`.
/// # Returns
/// `1584`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1584_80105848() -> i32 {
    1584
}

/// Leaf constant answer: returns `1585`.
///
/// # Original (untabled)
/// - Address: `0x80105850`, extent 8 bytes (`li r3,1585` + `blr`); no frame, no padding.
/// - Observed: `38600631 li r3,1585`; `4e800020 bclr 20,0`.
/// # Returns
/// `1585`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1585_80105850() -> i32 {
    1585
}

/// Leaf constant answer: returns `1586`.
///
/// # Original (untabled)
/// - Address: `0x80105858`, extent 8 bytes (`li r3,1586` + `blr`); no frame, no padding.
/// - Observed: `38600632 li r3,1586`; `4e800020 bclr 20,0`.
/// # Returns
/// `1586`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1586_80105858() -> i32 {
    1586
}

/// Leaf constant answer: returns `1086`.
///
/// # Original (untabled)
/// - Address: `0x80105860`, extent 8 bytes (`li r3,1086` + `blr`); no frame, no padding.
/// - Observed: `3860043e li r3,1086`; `4e800020 bclr 20,0`.
/// # Returns
/// `1086`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1086_80105860() -> i32 {
    1086
}

/// Leaf constant answer: returns `1633`.
///
/// # Original (untabled)
/// - Address: `0x80105868`, extent 8 bytes (`li r3,1633` + `blr`); no frame, no padding.
/// - Observed: `38600661 li r3,1633`; `4e800020 bclr 20,0`.
/// # Returns
/// `1633`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1633_80105868() -> i32 {
    1633
}

/// Leaf constant answer: returns `1088`.
///
/// # Original (untabled)
/// - Address: `0x80105870`, extent 8 bytes (`li r3,1088` + `blr`); no frame, no padding.
/// - Observed: `38600440 li r3,1088`; `4e800020 bclr 20,0`.
/// # Returns
/// `1088`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1088_80105870() -> i32 {
    1088
}

/// Leaf constant answer: returns `1265`.
///
/// # Original (untabled)
/// - Address: `0x80105878`, extent 8 bytes (`li r3,1265` + `blr`); no frame, no padding.
/// - Observed: `386004f1 li r3,1265`; `4e800020 bclr 20,0`.
/// # Returns
/// `1265`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1265_80105878() -> i32 {
    1265
}

/// Leaf constant answer: returns `1637`.
///
/// # Original (untabled)
/// - Address: `0x80105880`, extent 8 bytes (`li r3,1637` + `blr`); no frame, no padding.
/// - Observed: `38600665 li r3,1637`; `4e800020 bclr 20,0`.
/// # Returns
/// `1637`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1637_80105880() -> i32 {
    1637
}

/// Leaf constant answer: returns `1638`.
///
/// # Original (untabled)
/// - Address: `0x80105888`, extent 8 bytes (`li r3,1638` + `blr`); no frame, no padding.
/// - Observed: `38600666 li r3,1638`; `4e800020 bclr 20,0`.
/// # Returns
/// `1638`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1638_80105888() -> i32 {
    1638
}

/// Leaf constant answer: returns `1635`.
///
/// # Original (untabled)
/// - Address: `0x80105890`, extent 8 bytes (`li r3,1635` + `blr`); no frame, no padding.
/// - Observed: `38600663 li r3,1635`; `4e800020 bclr 20,0`.
/// # Returns
/// `1635`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1635_80105890() -> i32 {
    1635
}

/// Leaf constant answer: returns `1266`.
///
/// # Original (untabled)
/// - Address: `0x80105898`, extent 8 bytes (`li r3,1266` + `blr`); no frame, no padding.
/// - Observed: `386004f2 li r3,1266`; `4e800020 bclr 20,0`.
/// # Returns
/// `1266`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1266_80105898() -> i32 {
    1266
}

/// Leaf constant answer: returns `1636`.
///
/// # Original (untabled)
/// - Address: `0x801058A0`, extent 8 bytes (`li r3,1636` + `blr`); no frame, no padding.
/// - Observed: `38600664 li r3,1636`; `4e800020 bclr 20,0`.
/// # Returns
/// `1636`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1636_801058a0() -> i32 {
    1636
}

/// Leaf constant answer: returns `1267`.
///
/// # Original (untabled)
/// - Address: `0x801058A8`, extent 8 bytes (`li r3,1267` + `blr`); no frame, no padding.
/// - Observed: `386004f3 li r3,1267`; `4e800020 bclr 20,0`.
/// # Returns
/// `1267`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1267_801058a8() -> i32 {
    1267
}

/// Leaf constant answer: returns `1629`.
///
/// # Original (untabled)
/// - Address: `0x801058B0`, extent 8 bytes (`li r3,1629` + `blr`); no frame, no padding.
/// - Observed: `3860065d li r3,1629`; `4e800020 bclr 20,0`.
/// # Returns
/// `1629`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1629_801058b0() -> i32 {
    1629
}

/// Leaf constant answer: returns `1630`.
///
/// # Original (untabled)
/// - Address: `0x801058B8`, extent 8 bytes (`li r3,1630` + `blr`); no frame, no padding.
/// - Observed: `3860065e li r3,1630`; `4e800020 bclr 20,0`.
/// # Returns
/// `1630`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1630_801058b8() -> i32 {
    1630
}

/// Leaf constant answer: returns `1627`.
///
/// # Original (untabled)
/// - Address: `0x801058C0`, extent 8 bytes (`li r3,1627` + `blr`); no frame, no padding.
/// - Observed: `3860065b li r3,1627`; `4e800020 bclr 20,0`.
/// # Returns
/// `1627`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1627_801058c0() -> i32 {
    1627
}

/// Leaf constant answer: returns `1628`.
///
/// # Original (untabled)
/// - Address: `0x801058C8`, extent 8 bytes (`li r3,1628` + `blr`); no frame, no padding.
/// - Observed: `3860065c li r3,1628`; `4e800020 bclr 20,0`.
/// # Returns
/// `1628`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1628_801058c8() -> i32 {
    1628
}

/// Leaf constant answer: returns `1588`.
///
/// # Original (untabled)
/// - Address: `0x801058D0`, extent 8 bytes (`li r3,1588` + `blr`); no frame, no padding.
/// - Observed: `38600634 li r3,1588`; `4e800020 bclr 20,0`.
/// # Returns
/// `1588`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1588_801058d0() -> i32 {
    1588
}

/// Leaf constant answer: returns `1537`.
///
/// # Original (untabled)
/// - Address: `0x801058D8`, extent 8 bytes (`li r3,1537` + `blr`); no frame, no padding.
/// - Observed: `38600601 li r3,1537`; `4e800020 bclr 20,0`.
/// # Returns
/// `1537`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1537_801058d8() -> i32 {
    1537
}

/// Leaf constant answer: returns `1538`.
///
/// # Original (untabled)
/// - Address: `0x801058E0`, extent 8 bytes (`li r3,1538` + `blr`); no frame, no padding.
/// - Observed: `38600602 li r3,1538`; `4e800020 bclr 20,0`.
/// # Returns
/// `1538`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1538_801058e0() -> i32 {
    1538
}

/// Leaf constant answer: returns `1587`.
///
/// # Original (untabled)
/// - Address: `0x801058E8`, extent 8 bytes (`li r3,1587` + `blr`); no frame, no padding.
/// - Observed: `38600633 li r3,1587`; `4e800020 bclr 20,0`.
/// # Returns
/// `1587`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1587_801058e8() -> i32 {
    1587
}

/// Leaf constant answer: returns `1588`.
///
/// # Original (untabled)
/// - Address: `0x801058F0`, extent 8 bytes (`li r3,1588` + `blr`); no frame, no padding.
/// - Observed: `38600634 li r3,1588`; `4e800020 bclr 20,0`.
/// # Returns
/// `1588`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1588_801058f0() -> i32 {
    1588
}

/// Leaf constant answer: returns `1589`.
///
/// # Original (untabled)
/// - Address: `0x801058F8`, extent 8 bytes (`li r3,1589` + `blr`); no frame, no padding.
/// - Observed: `38600635 li r3,1589`; `4e800020 bclr 20,0`.
/// # Returns
/// `1589`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1589_801058f8() -> i32 {
    1589
}

/// Leaf constant answer: returns `1624`.
///
/// # Original (untabled)
/// - Address: `0x80105900`, extent 8 bytes (`li r3,1624` + `blr`); no frame, no padding.
/// - Observed: `38600658 li r3,1624`; `4e800020 bclr 20,0`.
/// # Returns
/// `1624`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1624_80105900() -> i32 {
    1624
}

/// Leaf constant answer: returns `1625`.
///
/// # Original (untabled)
/// - Address: `0x80105908`, extent 8 bytes (`li r3,1625` + `blr`); no frame, no padding.
/// - Observed: `38600659 li r3,1625`; `4e800020 bclr 20,0`.
/// # Returns
/// `1625`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1625_80105908() -> i32 {
    1625
}

/// Leaf constant answer: returns `1626`.
///
/// # Original (untabled)
/// - Address: `0x80105910`, extent 8 bytes (`li r3,1626` + `blr`); no frame, no padding.
/// - Observed: `3860065a li r3,1626`; `4e800020 bclr 20,0`.
/// # Returns
/// `1626`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1626_80105910() -> i32 {
    1626
}

/// Leaf constant answer: returns `1606`.
///
/// # Original (untabled)
/// - Address: `0x80105924`, extent 8 bytes (`li r3,1606` + `blr`); no frame, no padding.
/// - Observed: `38600646 li r3,1606`; `4e800020 bclr 20,0`.
/// # Returns
/// `1606`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1606_80105924() -> i32 {
    1606
}

/// Leaf constant answer: returns `1607`.
///
/// # Original (untabled)
/// - Address: `0x8010592C`, extent 8 bytes (`li r3,1607` + `blr`); no frame, no padding.
/// - Observed: `38600647 li r3,1607`; `4e800020 bclr 20,0`.
/// # Returns
/// `1607`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1607_8010592c() -> i32 {
    1607
}

/// Leaf constant answer: returns `1608`.
///
/// # Original (untabled)
/// - Address: `0x80105934`, extent 8 bytes (`li r3,1608` + `blr`); no frame, no padding.
/// - Observed: `38600648 li r3,1608`; `4e800020 bclr 20,0`.
/// # Returns
/// `1608`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1608_80105934() -> i32 {
    1608
}

/// Leaf constant answer: returns `1609`.
///
/// # Original (untabled)
/// - Address: `0x8010593C`, extent 8 bytes (`li r3,1609` + `blr`); no frame, no padding.
/// - Observed: `38600649 li r3,1609`; `4e800020 bclr 20,0`.
/// # Returns
/// `1609`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1609_8010593c() -> i32 {
    1609
}

/// Leaf constant answer: returns `1610`.
///
/// # Original (untabled)
/// - Address: `0x80105944`, extent 8 bytes (`li r3,1610` + `blr`); no frame, no padding.
/// - Observed: `3860064a li r3,1610`; `4e800020 bclr 20,0`.
/// # Returns
/// `1610`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1610_80105944() -> i32 {
    1610
}

/// Leaf constant answer: returns `1611`.
///
/// # Original (untabled)
/// - Address: `0x8010594C`, extent 8 bytes (`li r3,1611` + `blr`); no frame, no padding.
/// - Observed: `3860064b li r3,1611`; `4e800020 bclr 20,0`.
/// # Returns
/// `1611`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1611_8010594c() -> i32 {
    1611
}

/// Leaf constant answer: returns `1612`.
///
/// # Original (untabled)
/// - Address: `0x80105954`, extent 8 bytes (`li r3,1612` + `blr`); no frame, no padding.
/// - Observed: `3860064c li r3,1612`; `4e800020 bclr 20,0`.
/// # Returns
/// `1612`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1612_80105954() -> i32 {
    1612
}

/// Leaf constant answer: returns `1613`.
///
/// # Original (untabled)
/// - Address: `0x8010595C`, extent 8 bytes (`li r3,1613` + `blr`); no frame, no padding.
/// - Observed: `3860064d li r3,1613`; `4e800020 bclr 20,0`.
/// # Returns
/// `1613`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1613_8010595c() -> i32 {
    1613
}

/// Leaf constant answer: returns `1614`.
///
/// # Original (untabled)
/// - Address: `0x80105964`, extent 8 bytes (`li r3,1614` + `blr`); no frame, no padding.
/// - Observed: `3860064e li r3,1614`; `4e800020 bclr 20,0`.
/// # Returns
/// `1614`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1614_80105964() -> i32 {
    1614
}

/// Leaf constant answer: returns `1622`.
///
/// # Original (untabled)
/// - Address: `0x8010596C`, extent 8 bytes (`li r3,1622` + `blr`); no frame, no padding.
/// - Observed: `38600656 li r3,1622`; `4e800020 bclr 20,0`.
/// # Returns
/// `1622`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1622_8010596c() -> i32 {
    1622
}

/// Leaf constant answer: returns `1639`.
///
/// # Original (untabled)
/// - Address: `0x80105974`, extent 8 bytes (`li r3,1639` + `blr`); no frame, no padding.
/// - Observed: `38600667 li r3,1639`; `4e800020 bclr 20,0`.
/// # Returns
/// `1639`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1639_80105974() -> i32 {
    1639
}

/// Leaf constant answer: returns `1640`.
///
/// # Original (untabled)
/// - Address: `0x8010597C`, extent 8 bytes (`li r3,1640` + `blr`); no frame, no padding.
/// - Observed: `38600668 li r3,1640`; `4e800020 bclr 20,0`.
/// # Returns
/// `1640`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1640_8010597c() -> i32 {
    1640
}

/// Leaf constant answer: returns `1275`.
///
/// # Original (untabled)
/// - Address: `0x80105984`, extent 8 bytes (`li r3,1275` + `blr`); no frame, no padding.
/// - Observed: `386004fb li r3,1275`; `4e800020 bclr 20,0`.
/// # Returns
/// `1275`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1275_80105984() -> i32 {
    1275
}

/// Leaf constant answer: returns `1603`.
///
/// # Original (untabled)
/// - Address: `0x8010598C`, extent 8 bytes (`li r3,1603` + `blr`); no frame, no padding.
/// - Observed: `38600643 li r3,1603`; `4e800020 bclr 20,0`.
/// # Returns
/// `1603`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1603_8010598c() -> i32 {
    1603
}

/// Leaf constant answer: returns `1598`.
///
/// # Original (untabled)
/// - Address: `0x80105994`, extent 8 bytes (`li r3,1598` + `blr`); no frame, no padding.
/// - Observed: `3860063e li r3,1598`; `4e800020 bclr 20,0`.
/// # Returns
/// `1598`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1598_80105994() -> i32 {
    1598
}

/// Leaf constant answer: returns `1599`.
///
/// # Original (untabled)
/// - Address: `0x8010599C`, extent 8 bytes (`li r3,1599` + `blr`); no frame, no padding.
/// - Observed: `3860063f li r3,1599`; `4e800020 bclr 20,0`.
/// # Returns
/// `1599`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1599_8010599c() -> i32 {
    1599
}

/// Leaf constant answer: returns `1600`.
///
/// # Original (untabled)
/// - Address: `0x801059A4`, extent 8 bytes (`li r3,1600` + `blr`); no frame, no padding.
/// - Observed: `38600640 li r3,1600`; `4e800020 bclr 20,0`.
/// # Returns
/// `1600`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1600_801059a4() -> i32 {
    1600
}

/// Leaf constant answer: returns `1601`.
///
/// # Original (untabled)
/// - Address: `0x801059AC`, extent 8 bytes (`li r3,1601` + `blr`); no frame, no padding.
/// - Observed: `38600641 li r3,1601`; `4e800020 bclr 20,0`.
/// # Returns
/// `1601`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1601_801059ac() -> i32 {
    1601
}

/// Leaf constant answer: returns `1615`.
///
/// # Original (untabled)
/// - Address: `0x801059B4`, extent 8 bytes (`li r3,1615` + `blr`); no frame, no padding.
/// - Observed: `3860064f li r3,1615`; `4e800020 bclr 20,0`.
/// # Returns
/// `1615`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1615_801059b4() -> i32 {
    1615
}

/// Leaf constant answer: returns `1616`.
///
/// # Original (untabled)
/// - Address: `0x801059BC`, extent 8 bytes (`li r3,1616` + `blr`); no frame, no padding.
/// - Observed: `38600650 li r3,1616`; `4e800020 bclr 20,0`.
/// # Returns
/// `1616`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1616_801059bc() -> i32 {
    1616
}

/// Leaf constant answer: returns `1617`.
///
/// # Original (untabled)
/// - Address: `0x801059C4`, extent 8 bytes (`li r3,1617` + `blr`); no frame, no padding.
/// - Observed: `38600651 li r3,1617`; `4e800020 bclr 20,0`.
/// # Returns
/// `1617`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1617_801059c4() -> i32 {
    1617
}

/// Leaf constant answer: returns `1621`.
///
/// # Original (untabled)
/// - Address: `0x801059CC`, extent 8 bytes (`li r3,1621` + `blr`); no frame, no padding.
/// - Observed: `38600655 li r3,1621`; `4e800020 bclr 20,0`.
/// # Returns
/// `1621`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1621_801059cc() -> i32 {
    1621
}

/// Leaf constant answer: returns `1596`.
///
/// # Original (untabled)
/// - Address: `0x801059D4`, extent 8 bytes (`li r3,1596` + `blr`); no frame, no padding.
/// - Observed: `3860063c li r3,1596`; `4e800020 bclr 20,0`.
/// # Returns
/// `1596`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1596_801059d4() -> i32 {
    1596
}

/// Leaf constant answer: returns `1597`.
///
/// # Original (untabled)
/// - Address: `0x801059DC`, extent 8 bytes (`li r3,1597` + `blr`); no frame, no padding.
/// - Observed: `3860063d li r3,1597`; `4e800020 bclr 20,0`.
/// # Returns
/// `1597`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1597_801059dc() -> i32 {
    1597
}

/// Leaf constant answer: returns `1087`.
///
/// # Original (untabled)
/// - Address: `0x801059E4`, extent 8 bytes (`li r3,1087` + `blr`); no frame, no padding.
/// - Observed: `3860043f li r3,1087`; `4e800020 bclr 20,0`.
/// # Returns
/// `1087`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1087_801059e4() -> i32 {
    1087
}

/// Leaf constant answer: returns `1899`.
///
/// # Original (untabled)
/// - Address: `0x801059EC`, extent 8 bytes (`li r3,1899` + `blr`); no frame, no padding.
/// - Observed: `3860076b li r3,1899`; `4e800020 bclr 20,0`.
/// # Returns
/// `1899`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1899_801059ec() -> i32 {
    1899
}

/// Leaf constant answer: returns `1921`.
///
/// # Original (untabled)
/// - Address: `0x801059F4`, extent 8 bytes (`li r3,1921` + `blr`); no frame, no padding.
/// - Observed: `38600781 li r3,1921`; `4e800020 bclr 20,0`.
/// # Returns
/// `1921`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1921_801059f4() -> i32 {
    1921
}

/// Leaf constant answer: returns `1920`.
///
/// # Original (untabled)
/// - Address: `0x801059FC`, extent 8 bytes (`li r3,1920` + `blr`); no frame, no padding.
/// - Observed: `38600780 li r3,1920`; `4e800020 bclr 20,0`.
/// # Returns
/// `1920`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1920_801059fc() -> i32 {
    1920
}

/// Leaf constant answer: returns `1922`.
///
/// # Original (untabled)
/// - Address: `0x80105A04`, extent 8 bytes (`li r3,1922` + `blr`); no frame, no padding.
/// - Observed: `38600782 li r3,1922`; `4e800020 bclr 20,0`.
/// # Returns
/// `1922`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1922_80105a04() -> i32 {
    1922
}

/// Leaf constant answer: returns `11`.
///
/// # Original (untabled)
/// - Address: `0x80105AD8`, extent 8 bytes (`li r3,11` + `blr`); no frame, no padding.
/// - Observed: `3860000b li r3,11`; `4e800020 bclr 20,0`.
/// # Returns
/// `11`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_11_80105ad8() -> i32 {
    11
}

/// Leaf constant answer: returns `12`.
///
/// # Original (untabled)
/// - Address: `0x80105AE0`, extent 8 bytes (`li r3,12` + `blr`); no frame, no padding.
/// - Observed: `3860000c li r3,12`; `4e800020 bclr 20,0`.
/// # Returns
/// `12`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_12_80105ae0() -> i32 {
    12
}

/// Leaf constant answer: returns `13`.
///
/// # Original (untabled)
/// - Address: `0x80105AE8`, extent 8 bytes (`li r3,13` + `blr`); no frame, no padding.
/// - Observed: `3860000d li r3,13`; `4e800020 bclr 20,0`.
/// # Returns
/// `13`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_13_80105ae8() -> i32 {
    13
}

/// Leaf constant answer: returns `5`.
///
/// # Original (untabled)
/// - Address: `0x80105AF0`, extent 8 bytes (`li r3,5` + `blr`); no frame, no padding.
/// - Observed: `38600005 li r3,5`; `4e800020 bclr 20,0`.
/// # Returns
/// `5`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_5_80105af0() -> i32 {
    5
}

/// Leaf constant answer: returns `6`.
///
/// # Original (untabled)
/// - Address: `0x80105AF8`, extent 8 bytes (`li r3,6` + `blr`); no frame, no padding.
/// - Observed: `38600006 li r3,6`; `4e800020 bclr 20,0`.
/// # Returns
/// `6`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_6_80105af8() -> i32 {
    6
}

/// Leaf constant answer: returns `7`.
///
/// # Original (untabled)
/// - Address: `0x80105B00`, extent 8 bytes (`li r3,7` + `blr`); no frame, no padding.
/// - Observed: `38600007 li r3,7`; `4e800020 bclr 20,0`.
/// # Returns
/// `7`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_7_80105b00() -> i32 {
    7
}

/// Leaf constant answer: returns `25`.
///
/// # Original (untabled)
/// - Address: `0x80105B08`, extent 8 bytes (`li r3,25` + `blr`); no frame, no padding.
/// - Observed: `38600019 li r3,25`; `4e800020 bclr 20,0`.
/// # Returns
/// `25`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_25_80105b08() -> i32 {
    25
}

/// Leaf constant answer: returns `4`.
///
/// # Original (untabled)
/// - Address: `0x80105B10`, extent 8 bytes (`li r3,4` + `blr`); no frame, no padding.
/// - Observed: `38600004 li r3,4`; `4e800020 bclr 20,0`.
/// # Returns
/// `4`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_4_80105b10() -> i32 {
    4
}

/// Leaf constant answer: returns `10`.
///
/// # Original (untabled)
/// - Address: `0x80105B18`, extent 8 bytes (`li r3,10` + `blr`); no frame, no padding.
/// - Observed: `3860000a li r3,10`; `4e800020 bclr 20,0`.
/// # Returns
/// `10`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_10_80105b18() -> i32 {
    10
}

/// Leaf constant answer: returns `8`.
///
/// # Original (untabled)
/// - Address: `0x80105B20`, extent 8 bytes (`li r3,8` + `blr`); no frame, no padding.
/// - Observed: `38600008 li r3,8`; `4e800020 bclr 20,0`.
/// # Returns
/// `8`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_8_80105b20() -> i32 {
    8
}

/// Leaf constant answer: returns `14`.
///
/// # Original (untabled)
/// - Address: `0x80105B28`, extent 8 bytes (`li r3,14` + `blr`); no frame, no padding.
/// - Observed: `3860000e li r3,14`; `4e800020 bclr 20,0`.
/// # Returns
/// `14`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_14_80105b28() -> i32 {
    14
}

/// Leaf constant answer: returns `64`.
///
/// # Original (untabled)
/// - Address: `0x80105B30`, extent 8 bytes (`li r3,64` + `blr`); no frame, no padding.
/// - Observed: `38600040 li r3,64`; `4e800020 bclr 20,0`.
/// # Returns
/// `64`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_64_80105b30() -> i32 {
    64
}

/// Leaf constant answer: returns `1130`.
///
/// # Original (untabled)
/// - Address: `0x80105C70`, extent 8 bytes (`li r3,1130` + `blr`); no frame, no padding.
/// - Observed: `3860046a li r3,1130`; `4e800020 bclr 20,0`.
/// # Returns
/// `1130`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1130_80105c70() -> i32 {
    1130
}

/// Leaf constant answer: returns `1150`.
///
/// # Original (untabled)
/// - Address: `0x80105C78`, extent 8 bytes (`li r3,1150` + `blr`); no frame, no padding.
/// - Observed: `3860047e li r3,1150`; `4e800020 bclr 20,0`.
/// # Returns
/// `1150`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1150_80105c78() -> i32 {
    1150
}

/// Leaf constant answer: returns `1168`.
///
/// # Original (untabled)
/// - Address: `0x80105C80`, extent 8 bytes (`li r3,1168` + `blr`); no frame, no padding.
/// - Observed: `38600490 li r3,1168`; `4e800020 bclr 20,0`.
/// # Returns
/// `1168`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1168_80105c80() -> i32 {
    1168
}

/// Leaf constant answer: returns `1196`.
///
/// # Original (untabled)
/// - Address: `0x80105C88`, extent 8 bytes (`li r3,1196` + `blr`); no frame, no padding.
/// - Observed: `386004ac li r3,1196`; `4e800020 bclr 20,0`.
/// # Returns
/// `1196`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1196_80105c88() -> i32 {
    1196
}

/// Leaf constant answer: returns `1215`.
///
/// # Original (untabled)
/// - Address: `0x80105C90`, extent 8 bytes (`li r3,1215` + `blr`); no frame, no padding.
/// - Observed: `386004bf li r3,1215`; `4e800020 bclr 20,0`.
/// # Returns
/// `1215`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1215_80105c90() -> i32 {
    1215
}

/// Leaf constant answer: returns `1236`.
///
/// # Original (untabled)
/// - Address: `0x80105C98`, extent 8 bytes (`li r3,1236` + `blr`); no frame, no padding.
/// - Observed: `386004d4 li r3,1236`; `4e800020 bclr 20,0`.
/// # Returns
/// `1236`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1236_80105c98() -> i32 {
    1236
}

/// Leaf constant answer: returns `1248`.
///
/// # Original (untabled)
/// - Address: `0x80105CA0`, extent 8 bytes (`li r3,1248` + `blr`); no frame, no padding.
/// - Observed: `386004e0 li r3,1248`; `4e800020 bclr 20,0`.
/// # Returns
/// `1248`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1248_80105ca0() -> i32 {
    1248
}

/// Leaf constant answer: returns `1131`.
///
/// # Original (untabled)
/// - Address: `0x80105CD4`, extent 8 bytes (`li r3,1131` + `blr`); no frame, no padding.
/// - Observed: `3860046b li r3,1131`; `4e800020 bclr 20,0`.
/// # Returns
/// `1131`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1131_80105cd4() -> i32 {
    1131
}

/// Leaf constant answer: returns `1151`.
///
/// # Original (untabled)
/// - Address: `0x80105CDC`, extent 8 bytes (`li r3,1151` + `blr`); no frame, no padding.
/// - Observed: `3860047f li r3,1151`; `4e800020 bclr 20,0`.
/// # Returns
/// `1151`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1151_80105cdc() -> i32 {
    1151
}

/// Leaf constant answer: returns `1169`.
///
/// # Original (untabled)
/// - Address: `0x80105CE4`, extent 8 bytes (`li r3,1169` + `blr`); no frame, no padding.
/// - Observed: `38600491 li r3,1169`; `4e800020 bclr 20,0`.
/// # Returns
/// `1169`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1169_80105ce4() -> i32 {
    1169
}

/// Leaf constant answer: returns `1197`.
///
/// # Original (untabled)
/// - Address: `0x80105CEC`, extent 8 bytes (`li r3,1197` + `blr`); no frame, no padding.
/// - Observed: `386004ad li r3,1197`; `4e800020 bclr 20,0`.
/// # Returns
/// `1197`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1197_80105cec() -> i32 {
    1197
}

/// Leaf constant answer: returns `1216`.
///
/// # Original (untabled)
/// - Address: `0x80105CF4`, extent 8 bytes (`li r3,1216` + `blr`); no frame, no padding.
/// - Observed: `386004c0 li r3,1216`; `4e800020 bclr 20,0`.
/// # Returns
/// `1216`.
/// # Confidence
/// high - immediate and return are literal.
pub unsafe fn return_1216_80105cf4() -> i32 {
    1216
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x80105CFC..0x80105D04` (8 bytes): `li r3,1237`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1237`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1237_80105cfc() -> u32 {
    1237
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x80105D04..0x80105D0C` (8 bytes): `li r3,1249`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1249`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1249_80105d04() -> u32 {
    1249
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x80105D38..0x80105D40` (8 bytes): `li r3,1132`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1132`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1132_80105d38() -> u32 {
    1132
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x80105D40..0x80105D48` (8 bytes): `li r3,1152`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1152`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1152_80105d40() -> u32 {
    1152
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x80105D48..0x80105D50` (8 bytes): `li r3,1170`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1170`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1170_80105d48() -> u32 {
    1170
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x80105D50..0x80105D58` (8 bytes): `li r3,1198`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1198`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1198_80105d50() -> u32 {
    1198
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x80105D58..0x80105D60` (8 bytes): `li r3,1217`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1217`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1217_80105d58() -> u32 {
    1217
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x80105D60..0x80105D68` (8 bytes): `li r3,1238`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1238`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1238_80105d60() -> u32 {
    1238
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x80105D68..0x80105D70` (8 bytes): `li r3,1250`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1250`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1250_80105d68() -> u32 {
    1250
}

/// Field getter.
///
/// # Original (untabled)
/// - `0x801072B0..0x801072B8` (8 bytes): `lfs f1,0x8(r3)`; `blr`.
/// - Observed: one single-precision load, returned in `f1`.
///
/// # Returns
/// `*(f32*)(this + 0x8)`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn get_unk_8_801072b0(this: usize) -> f32 {
    let obj801072b0 = Obj801072b0::at(this);
    obj801072b0.unk_8()
}

/// Field getter.
///
/// # Original (untabled)
/// - `0x801072C0..0x801072C8` (8 bytes): `lfs f1,0x4(r3)`; `blr`.
/// - Observed: one single-precision load, returned in `f1`.
///
/// # Returns
/// `*(f32*)(this + 0x4)`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn get_unk_4_801072c0(this: usize) -> f32 {
    let obj801072c0 = Obj801072c0::at(this);
    obj801072c0.unk_4()
}

/// Field getter.
///
/// # Original (untabled)
/// - `0x80108370..0x80108378` (8 bytes): `lwz r3,0x4(r3)`; `blr`.
/// - Observed: one word load, returned in `r3`.
///
/// # Returns
/// `*(u32*)(this + 0x4)`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn get_unk_4_80108370(this: usize) -> u32 {
    let obj80108370 = Obj80108370::at(this);
    obj80108370.unk_4()
}

/// Pick a mode from three flag bytes and tail-branch to the mode setter.
///
/// # Original (untabled)
/// - `0x80108730..0x80108768` (0x38 bytes): checks `+0x1B`, `+0x1C`, `+0x1A`
///   in that order; forwards `mode` 4 or 3 to `0x80108670`, or re-enters
///   `0x80108470`, or `beqlr`s when all three are clear.
/// - Observed: `lbz/cmpi/bc` x3, `li r4,4` / `li r4,3`, two tail `b`s and a
///   final tail `b 0x80108470`; no frame.
///
/// # Returns
/// Nothing (all callees are void).
///
/// # Confidence
/// high - branch ladder and both targets literal.
pub unsafe fn dispatch_reset_callback_80108730(this: usize) {
    let d_reset_manage = DResetManage::at(this);
    if d_reset_manage.power_callback_flag() != 0 {
        call2(0x8010_8670, this as u32, 4);
    } else if d_reset_manage.ev_interior_return() != 0 {
        call2(0x8010_8670, this as u32, 3);
    } else if d_reset_manage.reset_callback_flag() != 0 {
        call1(0x8010_8470, this as u32);
    }
}

/// Reset trampoline: loads the `0x8032220C` descriptor into `r4` and tail-calls
/// the empty hook `0x801084D0`.
///
/// # Original (untabled)
/// - `0x80108A00..0x80108A0C` (0xC bytes): `lis r4,0x8032`; `addi r4,r4,0x220C`;
///   `b 0x801084D0`.
/// - Observed: the target is a 4-byte `blr`, so the descriptor is not consumed
///   in this image; `r3` is forwarded untouched.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all three words literal.
pub unsafe fn forward_to_manage_debug_print_mode_80108a00(this: u32) {
    call2(0x8010_84D0, this, 0x8032_220C);
}

/// Constant-return thunk.
///
/// # Original (untabled)
/// - `0x8010B240..0x8010B248` (8 bytes): `li r3,1`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn d_goal_manager_do_delete() -> u32 {
    1
}

/// Conditional virtual publish.
///
/// # Original (untabled)
/// - `0x8010B260..0x8010B288` (0x28 bytes): loads `*(r13-0x59EC)`, tests bit 3
///   of `+0x10`, `beqlr`s when clear; otherwise `lwzu r12,0x74(r3)` and
///   tail-calls slot `+0x18` with `(this+0x74, 0x80374D10)`.
/// - Observed: `rlwinm. r0,r0,0,28,28` + `bclr 12,2` is `beqlr`; the following
///   `bcctr` is the tail call and ends the extent.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - gate mask, both constants and both terminators literal.
pub unsafe fn goal_manager_execute_state_start_wait(this: usize) {
    let flags = read_u32(read_u32(crate::engine::globals::SDA_BASE - 0x59EC) as usize + 0x10);
    if flags & 0x8 == 0 {
        return;
    }
    let object = this + 0x74;
    let slot = read_u32(read_u32(object) as usize + 0x18) as usize;
    call2(slot, object as u32, 0x8037_4D10);
}

/// Empty leaf.
///
/// # Original (untabled)
/// - `0x8010B2A0..0x8010B2A4` (4 bytes): a single `bclr 20,0` (`blr`).
/// - Observed: the preceding word is a tail `bcctr` (end of the `0x8010B290`
///   thunk), not an interior; three zero words follow.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - the body is one word and the neighbours are a terminator and zeros.
pub unsafe fn goal_manager_finalize_state_start_wait() {}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x8010B4E0..0x8010B4F8` (0x18 bytes): `lwzu r12,0x74(r3)`; `r4 =
///   0x80374E10`; `lwz r12,0x18(r12)`; `mtspr ctr`; `bcctr`.
/// - Observed: `r3` is advanced to `this+0x74` before the call.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both constants and the slot offset literal.
pub unsafe fn goal_manager_execute_state_score_calc(this: usize) {
    let object = this + 0x74;
    let slot = read_u32(read_u32(object) as usize + 0x18) as usize;
    call2(slot, object as u32, 0x8037_4E10);
}

/// Global-handle forwarder.
///
/// # Original (untabled)
/// - `0x8010B500..0x8010B508` (8 bytes): `lwz r3,(r13-0x56D0)`;
///   `b 0x800CEB80`.
/// - Observed: one global load then a tail branch; `r4`+ are forwarded from the
///   caller.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn goal_manager_finalize_state_score_calc() {
    call1(0x800C_EB80, read_u32(crate::engine::globals::SDA_BASE - 0x56D0));
}

/// Field clear.
///
/// # Original (untabled)
/// - `0x8010B510..0x8010B51C` (0xC bytes): `li r0,0`; `stw r0,0xB4(r3)`; `blr`.
/// - Observed: one word store.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all three words literal.
pub unsafe fn goal_manager_initialize_state_message_disp(this: usize) {
    let obj8010b510 = Obj8010b510::at(this);
    obj8010b510.set_unk_b4(0);
}

/// Timer tick.
///
/// # Original (untabled)
/// - `0x8010B520..0x8010B54C` (0x2C bytes): increments `+0xB4`; `cmpi 30` +
///   `bclr 12,0` (`bltlr`) returns below 30; otherwise tail-calls slot `+0x18`
///   on `this+0x74` with `0x80374E10`.
/// - Observed: `lwzu r12,0x74(r3)` advances `r3` before the `bcctr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - counter, limit and tail target literal.
pub unsafe fn goal_manager_execute_state_message_disp(this: usize) {
    let obj8010b510 = Obj8010b510::at(this);
    let count = obj8010b510.unk_b4().wrapping_add(1);
    obj8010b510.set_unk_b4(count);
    if (count as i32) < 30 {
        return;
    }
    let object = this + 0x74;
    let slot = read_u32(read_u32(object) as usize + 0x18) as usize;
    call2(slot, object as u32, 0x8037_4E10);
}

/// Sub-object flag set.
///
/// # Original (untabled)
/// - `0x8010B560..0x8010B570` (0x10 bytes): `lwz r3,0xB0(r3)`; `li r0,1`;
///   `stb r0,0x376(r3)`; `blr`.
/// - Observed: no frame, one load and one byte store.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all four words literal.
pub unsafe fn goal_manager_initialize_state_message_exit(this: usize) {
    let obj8010b560 = Obj8010b560::at(this);
    let object = obj8010b560.unk_b0() as usize;
    let object_view = Obj8010b560Object::at(object);
    object_view.set_unk_376(1);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x8010B730..0x8010B74C` (0x1C bytes): `mr r4,r3`; `lwz r3,0x8(r3)`;
///   `lwz r4,0x4(r4)`; load slot `+0x28` from `*r3`; `bcctr`.
/// - Observed: forwards the two child words as the call arguments.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot28_with_arg_8010b730(this: usize) {
    let obj8010b730 = Obj8010b730::at(this);
    let object = obj8010b730.unk_8() as usize;
    let arg = obj8010b730.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x28) as usize, object as u32, arg);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x8010B750..0x8010B76C` (0x1C bytes): same shape as `0x8010B730` but slot
///   `+0x2C`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot2c_with_arg_8010b750(this: usize) {
    let obj8010b750 = Obj8010b750::at(this);
    let object = obj8010b750.unk_8() as usize;
    let arg = obj8010b750.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x2C) as usize, object as u32, arg);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x8010B770..0x8010B78C` (0x1C bytes): same shape as `0x8010B730` but slot
///   `+0x30`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot30_with_arg_8010b770(this: usize) {
    let obj8010b770 = Obj8010b770::at(this);
    let object = obj8010b770.unk_8() as usize;
    let arg = obj8010b770.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x30) as usize, object as u32, arg);
}

/// Out-parameter clear.
///
/// # Original (untabled)
/// - `0x8010E6D0..0x8010E6DC` (0xC bytes): `li r0,0`; `stw r0,0(r4)`; `blr`.
/// - Observed: `r3` is unread.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn clear_word_8010e6d0(_this: usize, target: usize) {
    write_u32(target, 0);
}

/// Virtual tail call (duplicate of `0x8010B730`).
///
/// # Original (untabled)
/// - `0x8010E6E0..0x8010E6FC` (0x1C bytes): `mr r4,r3`; `lwz r3,0x8(r3)`;
///   `lwz r4,0x4(r4)`; slot `+0x28`; `bcctr`.
/// - Observed: forwards `(this[8], this[4])`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot28_with_arg_8010e6e0(this: usize) {
    let obj8010e6e0 = Obj8010e6e0::at(this);
    let object = obj8010e6e0.unk_8() as usize;
    let arg = obj8010e6e0.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x28) as usize, object as u32, arg);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x8010E700..0x8010E71C` (0x1C bytes): slot `+0x2C` of `*(this[8])`,
///   arguments `(this[8], this[4])`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot2c_with_arg_8010e700(this: usize) {
    let obj8010e700 = Obj8010e700::at(this);
    let object = obj8010e700.unk_8() as usize;
    let arg = obj8010e700.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x2C) as usize, object as u32, arg);
}

/// Virtual tail call.
///
/// # Original (untabled)
/// - `0x8010E720..0x8010E73C` (0x1C bytes): slot `+0x30` of `*(this[8])`,
///   arguments `(this[8], this[4])`.
/// - Observed: `bcctr` last word.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all loads and the slot literal.
pub unsafe fn dispatch_obj8_vslot30_with_arg_8010e720(this: usize) {
    let obj8010e720 = Obj8010e720::at(this);
    let object = obj8010e720.unk_8() as usize;
    let arg = obj8010e720.unk_4();
    call2(read_u32(read_u32(object) as usize + 0x30) as usize, object as u32, arg);
}

/// Gated field tick.
///
/// # Original (untabled)
/// - `0x80113AB0..0x80113AC8` (0x18 bytes): `lwz r0,0x7EC(r3)`; `cmpi 0`;
///   `bclr 4,2` (`bnelr`) returns when non-zero; else `lwz r3,0x810(r3)`;
///   `li r4,20`; `b 0x800B3600`.
/// - Observed: `bcctr`-free leaf; `r3` is replaced by the `+0x810` object.
///
/// # Returns
/// Nothing (tail call result dropped).
///
/// # Confidence
/// high - gate, constant and tail target literal.
pub unsafe fn da_en_hatena_balloon_initialize_state_disp_fly_move(this: usize) {
    let obj80113ab0 = Obj80113ab0::at(this);
    if obj80113ab0.unk_7ec() != 0 {
        return;
    }
    call2(0x800B_3600, obj80113ab0.unk_810(), 20);
}

/// State reset.
///
/// # Original (untabled)
/// - `0x80113C80..0x80113CAC` (0x2C bytes): zeroes `+0x500`, sets `+0x502=50`,
///   negates `*(r13-0x6400)` into `+0x7CC`, zeroes `+0x820`, sets `+0x81E=1`.
/// - Observed: 11 words, one `fneg`, one `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - constants and offsets literal; the negated word is `-0.0`-style state.
pub unsafe fn da_en_hatena_balloon_initialize_state_fly(this: usize) {
    let obj80113c80 = Obj80113c80::at(this);
    obj80113c80.set_unk_500(0);
    obj80113c80.set_unk_502(50);
    let value = -read_f32(0x8042_9280);
    obj80113c80.set_unk_820(0);
    obj80113c80.set_unk_7cc(value);
    obj80113c80.set_unk_81e(1);
}

/// Field init.
///
/// # Original (untabled)
/// - `0x80114000..0x80114014` (0x14 bytes): `+0x7E0=30`, `+0x804=0`, `blr`.
/// - Observed: two word stores.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all five words literal.
pub unsafe fn da_en_hatena_balloon_initialize_state_search_space(this: usize) {
    let obj80114000 = Obj80114000::at(this);
    obj80114000.set_unk_7e0(30);
    obj80114000.set_unk_804(0);
}

/// Position init.
///
/// # Original (untabled)
/// - `0x80114020..0x80114044` (0x24 bytes): loads `+0x890`, `+0x894` and
///   `*(r2-0x5D10)`, zeroes `+0x881`, stores the three floats at
///   `+0xE8..+0xF0`.
/// - Observed: three `lfs`, one `stb`, three `stfs`, `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - offsets and the r2 constant literal.
pub unsafe fn da_en_hatena_balloon_finalize_state_search_space(this: usize) {
    let obj80114020 = Obj80114020::at(this);
    let x = obj80114020.unk_890();
    let y = obj80114020.unk_894();
    let z = read_f32(0x8042_D370);
    obj80114020.set_unk_881(0);
    obj80114020.set_unk_e8(x);
    obj80114020.set_unk_ec(y);
    obj80114020.set_unk_f0(z);
}

/// Forwarder.
///
/// # Original (untabled)
/// - `0x80115230..0x80115234` (4 bytes): `b 0x801151E0`.
/// - Observed: single unconditional tail branch; the target reads no argument.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one word literal.
pub unsafe fn da_enemy_ice_initialize_state_freeze() {
    call0(0x8011_51E0);
}

/// Destructor forwarder.
///
/// # Original (untabled)
/// - `0x801152F0..0x801152F4` (4 bytes): `b 0x80162510`.
/// - Observed: `r3` is forwarded untouched.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one word literal.
pub unsafe fn da_enemy_ice_execute_state_revival(this: u32) {
    call1(0x8016_2510, this);
}

/// Destructor forwarder (sibling of `0x801152F0`).
///
/// # Original (untabled)
/// - `0x80115430..0x80115434` (4 bytes): `b 0x80162510`.
/// - Observed: `r3` is forwarded untouched.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one word literal.
pub unsafe fn da_enemy_ice_execute_state_break(this: u32) {
    call1(0x8016_2510, this);
}

/// Sub-object forwarder.
///
/// # Original (untabled)
/// - `0x8011F5A0..0x8011F5A8` (8 bytes): `addi r3,r3,0x148`; `b 0x8008C330`.
/// - Observed: adjusts the receiver, then tail-calls.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn da_ice_initialize_state_freeze(this: usize) {
    call1(0x8008_C330, (this + 0x148) as u32);
}

/// Snapshot the `+0x590` triple into `+0x59C` and re-enter `0x8011D8C0`.
///
/// # Original (untabled)
/// - `0x8011F5B0..0x8011F5CC` (0x1C bytes): three `lfs` / three `stfs`, then
///   `b 0x8011D8C0`.
/// - Observed: same receiver forwarded.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - all offsets and the target literal.
pub unsafe fn da_ice_finalize_state_freeze(this: usize) {
    let da_ice = DaIce::at(this);
    da_ice.set_unk_59c(f32::from_bits(da_ice.unk_590() as u32));
    da_ice.set_unk_5a0(f32::from_bits(da_ice.unk_594() as u32));
    da_ice.set_unk_5a4(f32::from_bits(da_ice.unk_598() as u32));
    call1(0x8011_D8C0, this as u32);
}

/// Flag clear.
///
/// # Original (untabled)
/// - `0x8011F6D0..0x8011F6FC` (0x2C bytes): `li r6,-69` (0xFFFFFFBB); three
///   `lwz`/`and`/`stw` triples on `+0x554`, `+0x564`, `+0x574`.
/// - Observed: clears bits 2 and 6 only.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - mask and offsets literal.
pub unsafe fn da_ice_finalize_state_hop(this: usize) {
    let obj8011f6d0 = Obj8011f6d0::at(this);
    let mask = 0xFFFF_FFBB;
    obj8011f6d0.set_unk_554(obj8011f6d0.unk_554() & mask);
    obj8011f6d0.set_unk_564(obj8011f6d0.unk_564() & mask);
    obj8011f6d0.set_unk_574(obj8011f6d0.unk_574() & mask);
}

/// Flag raise + position seed.
///
/// # Original (untabled)
/// - `0x8011F870..0x8011F8A8` (0x38 bytes): ORs `0x40000000` into `+0x574`,
///   `0x80000000` into `+0x564`, `0x800` into `+0x530`; stores
///   `*(r2-0x5B54)` into `+0xE8`, `+0xEC`, `+0xF0`.
/// - Observed: three `oris`/`ori`, three `stfs`, `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - masks, offsets and the r2 constant literal.
pub unsafe fn da_ice_initialize_state_land(this: usize) {
    let obj80114020 = Obj80114020::at(this);
    let value = read_f32(0x8042_D52C);
    let flags574 = obj80114020.unk_574() | 0x4000_0000;
    let flags564 = obj80114020.unk_564() | 0x8000_0000;
    let flags530 = obj80114020.unk_530() | 0x800;
    obj80114020.set_unk_e8(value);
    obj80114020.set_unk_ec(value);
    obj80114020.set_unk_f0(value);
    obj80114020.set_unk_574(flags574);
    obj80114020.set_unk_564(flags564);
    obj80114020.set_unk_530(flags530);
}

/// Flag clear.
///
/// # Original (untabled)
/// - `0x8011F8B0..0x8011F8CC` (0x1C bytes): `rlwinm r4,r4,0,2,0` clears
///   `0x40000000` in `+0x574`; `rlwinm r0,r0,0,1,31` clears `0x80000000` in
///   `+0x564`.
/// - Observed: two read/clear/write pairs, `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - masks and offsets literal.
pub unsafe fn da_ice_finalize_state_land(this: usize) {
    let obj8011f6d0 = Obj8011f6d0::at(this);
    obj8011f6d0.set_unk_574(obj8011f6d0.unk_574() & 0xBFFF_FFFF);
    obj8011f6d0.set_unk_564(obj8011f6d0.unk_564() & 0x7FFF_FFFF);
}

/// Position/velocity init.
///
/// # Original (untabled)
/// - `0x8011FCA0..0x8011FCD8` (0x38 bytes): `f3=*(r2-0x5B50)`, `fabs f4,f3`,
///   `frsp`, `f3/f0` where `f0=*(r2-0x5AAC)`; stores `f3` at `+0x10C`, `f2`
///   (`*(r2-0x5AB0)`) at `+0x11C`, `f1` (`*(r2-0x5B54)`) at `+0x5C8`, the
///   quotient at `+0x5CC`, zero halfword at `+0x104`.
/// - Observed: 14 words, `blr` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every source address and offset literal.
pub unsafe fn da_ice_initialize_state_sink(this: usize) {
    let obj8011fca0 = Obj8011fca0::at(this);
    let f3 = read_f32(0x8042_D530);
    let f2 = read_f32(0x8042_D5D0);
    let abs = f3.abs();
    obj8011fca0.set_unk_10c(f3);
    let f1 = read_f32(0x8042_D52C);
    let f0 = read_f32(0x8042_D5D4);
    obj8011fca0.set_unk_11c(f2);
    obj8011fca0.set_unk_104(0);
    obj8011fca0.set_unk_5c8(f1);
    obj8011fca0.set_unk_5cc(abs / f0);
}

/// State reset.
///
/// # Original (untabled)
/// - `0x8011FE90..0x8011FEB8` (0x28 bytes): `+0x5C8=*(r2-0x5AD8)`,
///   `+0x5CC=+0x10C=*(r2-0x5B54)`, `+0x5D0=0`, `+0x360=1`.
/// - Observed: 10 words, `blr` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - sources and offsets literal.
pub unsafe fn da_ice_initialize_state_float(this: usize) {
    let obj8011fca0 = Obj8011fca0::at(this);
    let zero = read_f32(0x8042_D52C);
    let rate = read_f32(0x8042_D5A8);
    obj8011fca0.set_unk_5c8(rate);
    obj8011fca0.set_unk_5cc(zero);
    obj8011fca0.set_unk_10c(zero);
    obj8011fca0.set_unk_5d0(0);
    obj8011fca0.set_unk_360(1);
}

/// State reset (sibling of `0x8011FE90`).
///
/// # Original (untabled)
/// - `0x80120080..0x801200A8` (0x28 bytes): identical shape, but `+0x5C8` gets
///   `*(r2-0x5B5C)` instead of `*(r2-0x5AD8)`.
/// - Observed: 10 words, `blr` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - sources and offsets literal.
pub unsafe fn da_ice_initialize_state_small_float(this: usize) {
    let obj8011fca0 = Obj8011fca0::at(this);
    let zero = read_f32(0x8042_D52C);
    let rate = read_f32(0x8042_D524);
    obj8011fca0.set_unk_5c8(rate);
    obj8011fca0.set_unk_5cc(zero);
    obj8011fca0.set_unk_10c(zero);
    obj8011fca0.set_unk_5d0(0);
    obj8011fca0.set_unk_360(1);
}

/// Flag clear.
///
/// # Original (untabled)
/// - `0x80120300..0x80120310` (0x10 bytes): `rlwinm r0,r0,0,25,23` clears
///   bit 24 (`0x80`) of `+0x564`.
/// - Observed: load/mask/store, `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - mask and offset literal.
pub unsafe fn da_ice_finalize_state_float_wait(this: usize) {
    let obj8011f6d0 = Obj8011f6d0::at(this);
    obj8011f6d0.set_unk_564(obj8011f6d0.unk_564() & 0xFFFF_FF7F);
}

/// Table-driven position init.
///
/// # Original (untabled)
/// - `0x801204E0..0x80120510` (0x30 bytes): index `*(this+0x5C0)<<2` into
///   `0x802F4CF0`; stores the entry at `+0xEC`, `*(r2-0x5B54)` at `+0xE8` and
///   `+0xF0`, zeroes `+0x104`.
/// - Observed: 12 words, `blr` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - table base, index shift and offsets literal.
pub unsafe fn da_ice_initialize_state_push_sink(this: usize) {
    let obj80114020 = Obj80114020::at(this);
    let index = obj80114020.unk_5c0().wrapping_shl(2) as usize;
    let zero = read_f32(0x8042_D52C);
    let entry = read_f32(0x802F_4CF0 + index);
    obj80114020.set_unk_e8(zero);
    obj80114020.set_unk_ec(entry);
    obj80114020.set_unk_f0(zero);
    obj80114020.set_unk_104(0);
}

/// Field init.
///
/// # Original (untabled)
/// - `0x80120910..0x80120934` (0x24 bytes): `+0x5E4=768`, `+0x5E0=1536`,
///   `+0x5E2=0`, `+0x360=1`.
/// - Observed: three `sth`, one `stw`, `blr`.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - constants and offsets literal.
pub unsafe fn da_ice_initialize_state_shake_float(this: usize) {
    let obj8011d980 = Obj8011d980::at(this);
    obj8011d980.set_amplitude(768);
    obj8011d980.set_rate(1536);
    obj8011d980.set_angle(0);
    obj8011d980.set_unk_360(1);
}

/// Flag clear.
///
/// # Original (untabled)
/// - `0x80120B20..0x80120B38` (0x18 bytes): `+0x5DC=0`; `rlwinm r0,r4,0,1,31`
///   clears `0x80000000` in `+0x554`.
/// - Observed: six words, `blr` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - mask and offsets literal.
pub unsafe fn da_ice_finalize_state_air(this: usize) {
    let obj8011f6d0 = Obj8011f6d0::at(this);
    let flags = obj8011f6d0.unk_554();
    obj8011f6d0.set_unk_5dc(0);
    obj8011f6d0.set_unk_554(flags & 0x7FFF_FFFF);
}

/// Flag clear.
///
/// # Original (untabled)
/// - `0x80121060..0x80121084` (0x24 bytes): `li r4,-177` (0xFFFFFF4F); ANDs it
///   into `+0x178`, zeroes `+0x175`, sets byte `+0x38D=0xFF`.
/// - Observed: nine words, `blr` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - mask, constants and offsets literal.
pub unsafe fn da_ice_finalize_state_dive(this: usize) {
    let obj80121060 = Obj80121060::at(this);
    let flags = obj80121060.unk_178() & 0xFFFF_FF4F;
    obj80121060.set_unk_175(0);
    obj80121060.set_unk_178(flags);
    obj80121060.set_unk_38d(0xFF);
}

/// Mode-driven position seed.
///
/// # Original (untabled)
/// - `0x80121700..0x80121754` (0x54 bytes): indexes `0x8042D648` by byte
///   `+0x348`; sets `+0xE8/+0xEC/+0xF0`, ORs `0x1000` into `+0x530`, zeroes
///   `+0x498`; if the old `+0xB4` value is greater than `*(r2-0x5A30)` it is
///   replaced by that constant; finally `+0x114=*(r2-0x5AC0)`.
/// - Observed: `fcmpo cr0,f1,f0` + `bc 4,1` skips the clamp store; `blr` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - table base, constants, offsets and the branch predicate literal.
pub unsafe fn da_ice_initialize_state_drop(this: usize) {
    let obj80114020 = Obj80114020::at(this);
    let mode = obj80114020.unk_348() as usize;
    let speed = obj80114020.unk_b4();
    let limit = read_f32(0x8042_D650);
    let fall = read_f32(0x8042_D52C);
    obj80114020.set_unk_498(0);
    obj80114020.set_unk_530(obj80114020.unk_530() | 0x1000);
    obj80114020.set_unk_e8(Dat8042d648::at(0x8042_D648).unk_0_by_4(mode));
    obj80114020.set_unk_ec(fall);
    obj80114020.set_unk_f0(fall);
    if speed > limit {
        obj80114020.set_unk_b4(limit);
    }
    obj80114020.set_unk_114(read_f32(0x8042_D5C0));
}

/// Bulk flag reset.
///
/// # Original (untabled)
/// - `0x80121AC0..0x80121B00` (0x40 bytes): `r5=0xFF63FFFF`; ANDs it into
///   `+0x564` and `+0x574`, `rlwinm r6,r4,0,14,11` clears `0x000C0000` in
///   `+0x554`; sets byte `+0x284=0xFF` and word `+0x498=0`.
/// - Observed: 16 words, `blr` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - masks, constants and offsets literal.
pub unsafe fn da_ice_finalize_state_throw(this: usize) {
    let obj8011f6d0 = Obj8011f6d0::at(this);
    let mask = 0xFF63_FFFF;
    let flags554 = obj8011f6d0.unk_554() & 0xFFF3_FFFF;
    let flags564 = obj8011f6d0.unk_564() & mask;
    let flags574 = obj8011f6d0.unk_574() & mask;
    obj8011f6d0.set_unk_564(flags564);
    obj8011f6d0.set_unk_554(flags554);
    obj8011f6d0.set_unk_574(flags574);
    obj8011f6d0.set_unk_284(0xFF);
    obj8011f6d0.set_unk_498(0);
}

/// Destructor forwarder.
///
/// # Original (untabled)
/// - `0x80121DA0..0x80121DA4` (4 bytes): `b 0x80162510`.
/// - Observed: `r3` forwarded untouched.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - one word literal.
pub unsafe fn da_ice_execute_state_melt_normal(this: u32) {
    call1(0x8016_2510, this);
}

/// Virtual tail call (`slot +0xA0`).
///
/// # Original (untabled)
/// - `0x80121FB0..0x80121FDC` (0x2C bytes): loads `*(this+0x10)` and its
///   `+0xA0` slot; sets `r4=0x803246E8`, `r5=0`, `r6=incoming r4`, `r7=0`,
///   `r8=this+4`, `r3=this+0x10`, then `bcctr`.
/// - Observed: six live argument registers.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and constants literal.
pub unsafe fn send_value_vslot_a0_80121fb0(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xA0) as usize;
    call6(slot, object as u32, 0x8032_46E8, 0, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xB0`).
///
/// # Original (untabled)
/// - `0x80121FE0..0x80121FFC` (0x1C bytes): loads `*(this+0x10)` and its
///   `+0xB0` slot; sets `r5=0`, `r6=this+4`, `r3=this+0x10`; `r4` is forwarded
///   from the caller; then `bcctr`.
/// - Observed: four live argument registers.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and slot literal.
pub unsafe fn send_value_vslot_b0_80121fe0(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xB0) as usize;
    call4(slot, object as u32, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xA0`).
///
/// # Original (untabled)
/// - `0x80122000..0x8012202C` (0x2C bytes): as `0x80121FB0` with
///   `r4=0x803246F8`.
/// - Observed: six argument registers, `bcctr` last.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and constants literal.
pub unsafe fn send_value_vslot_a0_80122000(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xA0) as usize;
    call6(slot, object as u32, 0x8032_46F8, 0, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xB0`).
///
/// # Original (untabled)
/// - `0x80122030..0x8012204C` (0x1C bytes): same shape as `0x80121FE0`.
/// - Observed: four argument registers, `bcctr` last.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and slot literal.
pub unsafe fn send_value_vslot_b0_80122030(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xB0) as usize;
    call4(slot, object as u32, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xA0`).
///
/// # Original (untabled)
/// - `0x80122050..0x8012207C` (0x2C bytes): as `0x80121FB0` with
///   `r4=0x8032470C`.
/// - Observed: six argument registers, `bcctr` last.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and constants literal.
pub unsafe fn send_value_vslot_a0_80122050(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xA0) as usize;
    call6(slot, object as u32, 0x8032_470C, 0, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xB0`).
///
/// # Original (untabled)
/// - `0x80122080..0x8012209C` (0x1C bytes): same shape as `0x80121FE0`.
/// - Observed: four argument registers, `bcctr` last.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and slot literal.
pub unsafe fn send_value_vslot_b0_80122080(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xB0) as usize;
    call4(slot, object as u32, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xA0`).
///
/// # Original (untabled)
/// - `0x801220A0..0x801220CC` (0x2C bytes): as `0x80121FB0` with
///   `r4=0x8032471C`.
/// - Observed: six argument registers, `bcctr` last.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and constants literal.
pub unsafe fn send_value_vslot_a0_801220a0(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xA0) as usize;
    call6(slot, object as u32, 0x8032_471C, 0, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xB0`).
///
/// # Original (untabled)
/// - `0x801220D0..0x801220EC` (0x1C bytes): same shape as `0x80121FE0`.
/// - Observed: four argument registers, `bcctr` last.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and slot literal.
pub unsafe fn send_value_vslot_b0_801220d0(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xB0) as usize;
    call4(slot, object as u32, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xA0`).
///
/// # Original (untabled)
/// - `0x801220F0..0x8012211C` (0x2C bytes): as `0x80121FB0` with
///   `r4=0x8032472C`.
/// - Observed: six argument registers, `bcctr` last.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and constants literal.
pub unsafe fn send_value_vslot_a0_801220f0(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xA0) as usize;
    call6(slot, object as u32, 0x8032_472C, 0, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xB0`).
///
/// # Original (untabled)
/// - `0x80122120..0x8012213C` (0x1C bytes): same shape as `0x80121FE0`.
/// - Observed: four argument registers, `bcctr` last.
///
/// # Returns
/// The tail callee's `r3`.
///
/// # Confidence
/// high - registers and slot literal.
pub unsafe fn send_value_vslot_b0_80122120(this: usize, value: u32) -> u32 {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xB0) as usize;
    call4(slot, object as u32, value, 0, (this + 4) as u32)
}

/// Virtual tail call (`slot +0xA0`).
///
/// # Original (untabled)
/// - `0x801221A0..0x801221CC` (0x2C bytes): as `0x80121FB0` with
///   `r4=0x80324750`.
/// - Observed: six argument registers, `bcctr` last.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and constants literal.
pub unsafe fn send_value_vslot_a0_801221a0(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xA0) as usize;
    call6(slot, object as u32, 0x8032_4750, 0, value, 0, (this + 4) as u32);
}

/// Virtual tail call (`slot +0xB0`).
///
/// # Original (untabled)
/// - `0x801221D0..0x801221EC` (0x1C bytes): same shape as `0x80121FE0`.
/// - Observed: four argument registers, `bcctr` last.
///
/// # Returns
/// Nothing (tail call).
///
/// # Confidence
/// high - registers and slot literal.
pub unsafe fn send_value_vslot_b0_801221d0(this: usize, value: u32) {
    let object = this + 0x10;
    let slot = read_u32(read_u32(object) as usize + 0xB0) as usize;
    call4(slot, object as u32, value, 0, (this + 4) as u32);
}

/// Position/velocity init.
///
/// # Original (untabled)
/// - `0x801240B0..0x801240E8` (0x38 bytes): index `0x8042D6A8` by byte `+0x348`;
///   stores `+0x114` and `+0x118` from `*(r2-0x59D0)`/`*(r2-0x59CC)` and
///   `+0xE8..+0xF0` from the indexed entry, `*(r2-0x59C8)`, `*(r2-0x5A10)`.
/// - Observed: 14 words, `blr` last.
///
/// # Returns
/// Nothing.
///
/// # Confidence
/// high - every source address and offset literal.
pub unsafe fn da_ice_ball_initialize_state_fire_move(this: usize) {
    let obj80114020 = Obj80114020::at(this);
    let mode = obj80114020.unk_348() as usize;
    let a = read_f32(0x8042_D6B0);
    let b = read_f32(0x8042_D6B4);
    let c = Dat8042d6a8::at(0x8042_D6A8).unk_0_by_4(mode);
    let d = read_f32(0x8042_D6B8);
    let e = read_f32(0x8042_D670);
    obj80114020.set_unk_114(a);
    obj80114020.set_unk_118(b);
    obj80114020.set_unk_e8(c);
    obj80114020.set_unk_ec(d);
    obj80114020.set_unk_f0(e);
}

/// Constant-return predicate.
///
/// # Original (untabled)
/// - `0x80124C50..0x80124C58` (8 bytes): `li r3,1`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1_80124c50() -> u32 {
    1
}

/// Constant-return predicate.
///
/// # Original (untabled)
/// - `0x80124C60..0x80124C68` (8 bytes): `li r3,1`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1_80124c60() -> u32 {
    1
}

/// Constant-return predicate.
///
/// # Original (untabled)
/// - `0x80124D00..0x80124D08` (8 bytes): `li r3,1`; `blr`.
/// - Observed: frameless; no argument register is read.
///
/// # Returns
/// `1`.
///
/// # Confidence
/// high - both words literal.
pub unsafe fn return_1_80124d00() -> u32 {
    1
}

/// Returns the constant `0`.
///
/// # Original (untabled)
/// - Address: `0x80121FA0`, extent `8` bytes, ending at the `bclr 20,0` at `0x80121FA4`;
///   the following two words are zero padding and the data word at `0x803240CC` points here.
/// - Observed: `li r3,0`; `bclr 20,0`.
/// - Ghidra: none - no `functions.tsv` row.
///
/// # Returns
/// `0`.
///
/// # Confidence
/// high - both instructions are literal.
pub unsafe fn return_0_80121fa0() -> u32 {
    0
}


/// Returns the constant `3`.
///
/// One of a run of eight-byte `li r3,N; blr` accessors indexed by case value;
/// the neighbours answer `4, 8, 9, 6, 7, 2, 2, 5, 10`.
///
/// # Original (untabled)
/// - Address: `0x80100990`
/// - Extent: `0x80100990..0x80100998` (8 bytes: `li r3,3`; `blr`).
/// - Terminator: `blr` at `0x80100994`.
/// - Data-word site: `0x8031D7CC`; the case table runs from at least
///   `0x8031D7A0`, whose every slot up to `0x8031D7C8` shares `0x801009F0`,
///   and `0x80100990` is the first distinct entry.
/// - Observed: `38600003` / `4e800020`; preceded by `bcctr` at `0x8010098C`.
///
/// # Returns
/// `3` in `r3`.
///
/// # Confidence
/// high - the whole body is the two words above.
pub unsafe fn return_3_80100990() -> u32 {
    3
}

/// Returns the constant `121` (`0x79`): the "other / unknown" answer of the
/// `kinopio_all_root` accessor table.
///
/// Eight of that table's slots point here and only one (`0x80100BF8`, `16`)
/// differs, so this is the default arm. The variant at `0x80100C00` shows the
/// same value used as an early-out: `if (r4 == 2) return 121;`.
///
/// # Original (untabled)
/// - Address: `0x80100BF0`
/// - Extent: `0x80100BF0..0x80100BF8` (8 bytes: `li r3,121`; `blr`).
/// - Terminator: `blr` at `0x80100BF4`.
/// - Data-word site: `0x8031D828` (plus `0x8031D834`, `38`, `48`, `4C`, `50`,
///   `54`, `58`), immediately after the ASCII `"kinopio_all_root"`.
/// - Observed: `38600079` / `4e800020`; `cmpi cr0,4,r4,2` + `li r3,121` +
///   `bclr 4,2` at `0x80100C00`, `0x80100C2C`.
///
/// # Returns
/// `121` in `r3`.
///
/// # Confidence
/// high - body is literal; the "default case" role is read off the table.
pub unsafe fn return_121_80100bf0() -> u32 {
    121
}

/// Returns `base + 36` (`0x24`), the first of a 44-slot run of `addi r3,r5,N`
/// member accessors.
///
/// # Original (untabled)
/// - Address: `0x801035A8`
/// - Extent: `0x801035A8..0x801035B0` (8 bytes: `addi r3,r5,36`; `blr`).
/// - Terminator: `blr` at `0x801035AC`.
/// - Data-word site: `0x803217C4`, head of the accessor table that runs to
///   `0x8032187C` (44 entries, `0x801035A8..0x80103718`).
/// - Observed: `38650024` / `4e800020`; preceded by `bcctr` at `0x801035A4`.
///
/// # Arguments
/// - `param_3`: the object; the base is read from `r5`, and `r3`/`r4` are
///   never touched by the original.
///
/// # Returns
/// `param_3 + 0x24` in `r3`.
///
/// # Confidence
/// high - single `addi` from `r5`; `r5` is the only register read.
pub unsafe fn get_addr_24_801035a8(_param_1: usize, _param_2: usize, param_3: usize) -> usize {
    param_3 + 0x24
}

/// Returns `base + 728` (`0x2D8`).
///
/// # Original (untabled)
/// - Address: `0x80103700`
/// - Extent: `0x80103700..0x80103708` (8 bytes: `addi r3,r5,728`; `blr`).
/// - Terminator: `blr` at `0x80103704`.
/// - Data-word site: `0x80321870`, first of four consecutive slots
///   (`70, 74, 78, 7C`) covering the four accessors below.
/// - Observed: `386502d8` / `4e800020`; preceded by `blr` at `0x801036FC`.
///
/// # Arguments
/// - `param_3`: the object; read from `r5`, `r3`/`r4` unused.
///
/// # Returns
/// `param_3 + 0x2D8` in `r3`.
///
/// # Confidence
/// high - single `addi` from `r5`.
pub unsafe fn get_addr_2d8_80103700(_param_1: usize, _param_2: usize, param_3: usize) -> usize {
    param_3 + 0x2D8
}

/// Returns `base + 744` (`0x2E8`).
///
/// # Original (untabled)
/// - Address: `0x80103708`
/// - Extent: `0x80103708..0x80103710` (8 bytes: `addi r3,r5,744`; `blr`).
/// - Terminator: `blr` at `0x8010370C`.
/// - Data-word site: `0x80321874`, second of the four slots.
/// - Observed: `386502e8` / `4e800020`.
///
/// # Arguments
/// - `param_3`: the object; read from `r5`, `r3`/`r4` unused.
///
/// # Returns
/// `param_3 + 0x2E8` in `r3`.
///
/// # Confidence
/// high - single `addi` from `r5`.
pub unsafe fn get_addr_2e8_80103708(_param_1: usize, _param_2: usize, param_3: usize) -> usize {
    param_3 + 0x2E8
}

/// Returns `base + 760` (`0x2F8`).
///
/// # Original (untabled)
/// - Address: `0x80103710`
/// - Extent: `0x80103710..0x80103718` (8 bytes: `addi r3,r5,760`; `blr`).
/// - Terminator: `blr` at `0x80103714`.
/// - Data-word site: `0x80321878`, third of the four slots.
/// - Observed: `386502f8` / `4e800020`.
///
/// # Arguments
/// - `param_3`: the object; read from `r5`, `r3`/`r4` unused.
///
/// # Returns
/// `param_3 + 0x2F8` in `r3`.
///
/// # Confidence
/// high - single `addi` from `r5`.
pub unsafe fn get_addr_2f8_80103710(_param_1: usize, _param_2: usize, param_3: usize) -> usize {
    param_3 + 0x2F8
}

/// Returns `base + 168` (`0xA8`), the last slot of the accessor table.
///
/// # Original (untabled)
/// - Address: `0x80103718`
/// - Extent: `0x80103718..0x80103720` (8 bytes: `addi r3,r5,168`; `blr`).
/// - Terminator: `blr` at `0x8010371C`.
/// - Data-word site: `0x8032187C`, fourth slot; the table is terminated by two
///   zero words at `0x80321880`.
/// - Observed: `386500a8` / `4e800020`; the next body starts at `0x80103720`
///   (`addi r3,r13,-26128`).
///
/// # Arguments
/// - `param_3`: the object; read from `r5`, `r3`/`r4` unused.
///
/// # Returns
/// `param_3 + 0xA8` in `r3`.
///
/// # Confidence
/// high - single `addi` from `r5`.
pub unsafe fn get_addr_a8_80103718(_param_1: usize, _param_2: usize, param_3: usize) -> usize {
    param_3 + 0xA8
}

/// Returns the constant `1566` (`0x61E`), head of an eight-entry accessor run.
///
/// # Original (untabled)
/// - Address: `0x801056E0`
/// - Extent: `0x801056E0..0x801056E8` (8 bytes: `li r3,1566`; `blr`).
/// - Terminator: `blr` at `0x801056E4`.
/// - Data-word site: `0x803218F0`, head of the table running through
///   `0x80105718` (`1566, 1567, 1568, 1593, 1602, 1604, 1569, 1590`).
/// - Observed: `3860061e` / `4e800020`; preceded by `bcctr` at `0x801056DC`.
///
/// # Returns
/// `1566` in `r3`.
///
/// # Confidence
/// high - the whole body is the two words above.
pub unsafe fn return_1566_801056e0() -> u32 {
    1566
}

/// Returns the constant `1605` (`0x645`), head of an eight-entry accessor run
/// holding `1605..1614`.
///
/// # Original (untabled)
/// - Address: `0x8010591C`
/// - Extent: `0x8010591C..0x80105924` (8 bytes: `li r3,1605`; `blr`).
/// - Terminator: `blr` at `0x80105920`.
/// - Data-word site: `0x80321A44`, in the case table at `0x80321A20`; the two
///   slots before it (`0x80321A3C`, `0x80321A40`) share `0x80105A0C`.
/// - Observed: `38600645` / `4e800020`; the preceding word `0x80105918` is
///   `b 0x80105C10`, a shared case tail, so this body starts its own case.
///
/// # Returns
/// `1605` in `r3`.
///
/// # Confidence
/// high - the whole body is the two words above.
pub unsafe fn return_1605_8010591c() -> u32 {
    1605
}

/// Returns the constant `9`.
///
/// # Original (untabled)
/// - Address: `0x80105AD0`
/// - Extent: `0x80105AD0..0x80105AD8` (8 bytes: `li r3,9`; `blr`).
/// - Terminator: `blr` at `0x80105AD4`.
/// - Data-word site: `0x80321ACC` in the case table that starts at
///   `0x80321A20`; the five slots `0x80321ACC..0x80321ADC` select
///   `0x80105AD0, 0x80105AD8, 0x80105AE0, 0x80105AE8, 0x80105AF0`, and their
///   bodies answer `9, 11, 12, 13, 5`.
/// - Observed: `38600009` / `4e800020`; preceded by `bcctr` at `0x80105ACC`.
///
/// # Returns
/// `9` in `r3`.
///
/// # Confidence
/// high - the whole body is the two words above.
pub unsafe fn return_9_80105ad0() -> u32 {
    9
}

/// Returns the constant `1108` (`0x454`), head of an eight-entry run that
/// steps by uneven amounts (`1108, 1130, 1150, 1168, 1196, 1215, 1236, 1248`).
///
/// # Original (untabled)
/// - Address: `0x80105C68`
/// - Extent: `0x80105C68..0x80105C70` (8 bytes: `li r3,1108`; `blr`).
/// - Terminator: `blr` at `0x80105C6C`.
/// - Data-word site: `0x80321B40`, head of the eight-slot table that follows
///   `0x80105D68`; `0x80105CCC`'s table sits at `0x80321B20` and
///   `0x80105D30`'s at `0x80321B00`.
/// - Observed: `38600454` / `4e800020`; preceded by `bcctr` at `0x80105C64`.
///
/// # Returns
/// `1108` in `r3`.
///
/// # Confidence
/// high - the whole body is the two words above.
pub unsafe fn return_1108_80105c68() -> u32 {
    1108
}

/// Returns the constant `1109` (`0x455`), the `+1` companion of
/// [`return_1108_80105c68`].
///
/// # Original (untabled)
/// - Address: `0x80105CCC`
/// - Extent: `0x80105CCC..0x80105CD4` (8 bytes: `li r3,1109`; `blr`).
/// - Terminator: `blr` at `0x80105CD0`.
/// - Data-word site: `0x80321B20`, head of an eight-slot table
///   (`1109, 1131, 1151, 1169, 1197, 1216, 1237, 1249`).
/// - Observed: `38600455` / `4e800020`; each entry is exactly one more than the
///   parallel slot of `0x80321B40`.
///
/// # Returns
/// `1109` in `r3`.
///
/// # Confidence
/// high - the whole body is the two words above.
pub unsafe fn return_1109_80105ccc() -> u32 {
    1109
}

/// Returns the constant `1110` (`0x456`), the `+2` companion of
/// [`return_1108_80105c68`].
///
/// # Original (untabled)
/// - Address: `0x80105D30`
/// - Extent: `0x80105D30..0x80105D38` (8 bytes: `li r3,1110`; `blr`).
/// - Terminator: `blr` at `0x80105D34`.
/// - Data-word site: `0x80321B00`, head of an eight-slot table
///   (`1110, 1132, 1152, 1170, 1198, 1217, 1238, 1250`).
/// - Observed: `38600456` / `4e800020`; the eight-byte stride of every entry
///   matches the eight `li r3,N; blr` pairs that follow this one.
///
/// # Returns
/// `1110` in `r3`.
///
/// # Confidence
/// high - the whole body is the two words above.
pub unsafe fn return_1110_80105d30() -> u32 {
    1110
}

/// Stores `f1` at `+4`, `f2` at `+8` and `f1` again at `+0xC`.
///
/// The `+0xC` store repeats `f1`, not `f2`; the sibling readers at
/// `0x801072C0` (`lfs f1,4(r3)`) and `0x801072B0` (`lfs f1,8(r3)`) only read
/// the first two fields back, so `+0xC` is a separate field that is given a
/// copy of the first component.
///
/// # Original (untabled)
/// - Address: `0x801072D0`
/// - Extent: `0x801072D0..0x801072E0` (16 bytes: three `stfs` and `blr`).
/// - Terminator: `blr` at `0x801072DC`.
/// - Data-word site: `0x80321BF0`, head of `{ 801072D0, 801072C0, 801072B0,
///   80107170 }`; the ASCII `"New SUPER MARIO"` starts at `0x80321C00`.
/// - Observed: `d0230004` / `d0430008` / `d023000c` / `4e800020`, i.e.
///   `stfs f1,4(r3)`, `stfs f2,8(r3)`, `stfs f1,12(r3)`. The two preceding
///   words (`0x801072C8`, `0x801072CC`) are zero padding after the
///   `lfs f1,4(r3); blr` body at `0x801072C0`, so this is a fresh entry, not
///   an interior target.
///
/// # Arguments
/// - `this`: object receiving the three floats; the original only reads `r3`.
/// - `f1`: value for `+4` and `+0xC`.
/// - `f2`: value for `+8`.
///
/// # Returns
/// Nothing (`r3` is not reloaded, so the caller sees `r3` unchanged).
///
/// # Side effects
/// Writes 12 bytes at `this + 4`.
///
/// # Confidence
/// high - the three store offsets and their float registers are literal.
pub unsafe fn store_float_pair_801072d0(this: usize, f1: f32, f2: f32) {
    let obj801072d0 = Obj801072d0::at(this);
    obj801072d0.set_unk_4(f1);
    obj801072d0.set_unk_8(f2);
    obj801072d0.set_unk_c(f1);
}

/// Clears the word at `this + 0xB4` and returns `1`.
///
/// # Original (untabled)
/// - Address: `0x8010B1E0`
/// - Extent: `0x8010B1E0..0x8010B1F0` (16 bytes: `li r0,0`; `stw r0,0xB4(r3)`;
///   `li r3,1`; `blr`).
/// - Terminator: `blr` at `0x8010B1EC`.
/// - Data-word site: `0x803222F8`, first word of the row `{ 8010B1E0,
///   8006C540, 8006C570 }` in the table at `0x803222F0`.
/// - Observed: `38000000` / `900300b4` / `38600001` / `4e800020`.
///
/// # Arguments
/// - `this`: object whose `+0xB4` word is zeroed; the only register read.
///
/// # Returns
/// `1` in `r3`; the sibling entries `0x8010B1F0` and `0x8010B240` also end with
/// `li r3,1`.
///
/// # Side effects
/// One word store at `this + 0xB4`.
///
/// # Confidence
/// high - the store offset and the return constant are literal.
pub unsafe fn d_goal_manager_create(this: usize) -> u32 {
    let obj8010b510 = Obj8010b510::at(this);
    obj8010b510.set_unk_b4(0);
    1
}

/// Returns the constant `1` and touches nothing else.
///
/// # Original (untabled)
/// - Address: `0x8010B230`
/// - Extent: `0x8010B230..0x8010B238` (8 bytes: `li r3,1`; `blr`).
/// - Terminator: `blr` at `0x8010B234`.
/// - Data-word site: `0x8032231C`, in the table at `0x803222F0` (row
///   `{ 8010B230, 8006C610, 8006C650 }`).
/// - Observed: `38600001` / `4e800020`; preceded by `bcctr` at `0x8010B22C`
///   and followed by two zero words, then `0x8010B240` repeats the same body.
///
/// # Returns
/// `1` in `r3`.
///
/// # Confidence
/// high - the whole body is the two words above.
pub unsafe fn d_goal_manager_draw() -> u32 {
    1
}

/// Stores zero to `*word` and returns nothing.
///
/// Only `r4` is read; `r3` is untouched, so this is the "clear an out-param"
/// member of the table at `0x803223A8`.
///
/// # Original (untabled)
/// - Address: `0x8010B720`
/// - Extent: `0x8010B720..0x8010B72C` (12 bytes: `li r0,0`; `stw r0,0(r4)`;
///   `blr`).
/// - Terminator: `blr` at `0x8010B728`.
/// - Data-word site: `0x803223B0`, third word of the row at `0x803223A8`
///   (`{ 8010B050, 8010B6C0, 8010B720 }`); three zero words follow.
/// - Observed: `38000000` / `90040000` / `4e800020`; the zero-word at
///   `0x8010B72C` pads before `0x8010B730`.
///
/// # Arguments
/// - `param_2`: the destination word (`r4`), the only register read.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One word store at `param_2`.
///
/// # Confidence
/// high - the base register of the store is `r4`, not `r3`.
pub unsafe fn clear_word_8010b720(_param_1: usize, param_2: usize) {
    platform::write_u32(param_2, 0);
}

/// Forwards to virtual slot `+0x14` of the sub-object at `this + 0x18`.
///
/// The `lwzu` loads the sub-object's vtable pointer and *also* advances `r3` to
/// `this + 0x18`, so the callee receives the sub-object as its receiver.
/// `r4..r10` are never touched and travel through to the callee; the `bcctr`
/// makes this a tail call, so the callee's `r3` becomes this function's result.
///
/// # Original (untabled)
/// - Address: `0x8010B7A0`
/// - Extent: `0x8010B7A0..0x8010B7B0` (16 bytes: `lwzu`; `lwz`; `mtspr ctr`;
///   `bcctr`).
/// - Terminator: `bcctr 20,0` at `0x8010B7AC`.
/// - Data-word site: `0x80322354` and its mirror `0x80322384` (two copies of
///   the same vtable, `0x30` bytes apart).
/// - Observed: `85830018` / `818c0014` / `7d8903a6` / `4e800420`, i.e.
///   `lwzu r12,0x18(r3)` then `lwz r12,0x14(r12)`; the sibling thunks at
///   `0x8010B7B0` (`+0x1C`) and `0x8010B7C0` (`+0x20`) continue the sequence,
///   and `0x8010B220` uses `+0x10` with the same shape.
///
/// # Arguments
/// - `this`: object whose `+0x18` word is the sub-object vtable pointer; the
///   sub-object itself is `this + 0x18`.
///
/// # Returns
/// Whatever slot `+0x14` returns in `r3`.
///
/// # Safety
/// `this + 0x18` must hold a live vtable word and slot `+0x14` must be
/// callable with the sub-object as its only fixed argument.
///
/// # Confidence
/// high - the offset, the slot and the `lwzu` receiver adjustment are literal.
pub unsafe fn dispatch_member18_vslot14_8010b7a0(this: usize) {
    let inner = this + 0x18;
    let vtable = platform::read_u32(inner) as usize;
    platform::call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize, inner as u32);
}

/// Forwards to virtual slot `+0x1C` of the sub-object at `this + 0x18`.
///
/// Same shape as [`dispatch_member18_vslot14_8010b7a0`] with the next but one slot.
///
/// # Original (untabled)
/// - Address: `0x8010B7B0`
/// - Extent: `0x8010B7B0..0x8010B7C0` (16 bytes: `lwzu`; `lwz`; `mtspr ctr`;
///   `bcctr`).
/// - Terminator: `bcctr 20,0` at `0x8010B7BC`.
/// - Data-word site: `0x8032235C` and its mirror `0x8032238C`.
/// - Observed: `85830018` / `818c001c` / `7d8903a6` / `4e800420`.
///
/// # Arguments
/// - `this`: object whose `+0x18` word is the sub-object vtable pointer.
///
/// # Returns
/// Whatever slot `+0x1C` returns in `r3`.
///
/// # Safety
/// Same requirements as [`dispatch_member18_vslot14_8010b7a0`].
///
/// # Confidence
/// high - the slot offset is literal.
pub unsafe fn dispatch_member18_vslot1c_8010b7b0(this: usize) {
    let inner = this + 0x18;
    let vtable = platform::read_u32(inner) as usize;
    platform::call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize, inner as u32);
}

/// Forwards to virtual slot `+0x20` of the sub-object at `this + 0x18`.
///
/// Same shape as [`dispatch_member18_vslot14_8010b7a0`] with the slot after `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8010B7C0`
/// - Extent: `0x8010B7C0..0x8010B7D0` (16 bytes: `lwzu`; `lwz`; `mtspr ctr`;
///   `bcctr`).
/// - Terminator: `bcctr 20,0` at `0x8010B7CC`.
/// - Data-word site: `0x80322360` and its mirror `0x80322390`.
/// - Observed: `85830018` / `818c0020` / `7d8903a6` / `4e800420`; the run
///   continues at `0x8010B7D0` (`+0x24`) and `0x8010B7E0` (`+0x28`).
///
/// # Arguments
/// - `this`: object whose `+0x18` word is the sub-object vtable pointer.
///
/// # Returns
/// Whatever slot `+0x20` returns in `r3`.
///
/// # Safety
/// Same requirements as [`dispatch_member18_vslot14_8010b7a0`].
///
/// # Confidence
/// high - the slot offset is literal.
pub unsafe fn dispatch_member18_vslot20_8010b7c0(this: usize) {
    let inner = this + 0x18;
    let vtable = platform::read_u32(inner) as usize;
    platform::call1(platform::read_u32(vtable + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize, inner as u32);
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010B7D0`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8010B7DC`.
/// - Data-word site: `0x80322364`, slot 7 of the table at `0x80322348`; the
///   duplicate table at `0x80322378` holds the same value at `0x80322394`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`, so the callee's receiver is the
///   embedded member and the other argument registers pass through.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot24_8010b7d0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x28` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010B7E0`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8010B7EC`.
/// - Data-word site: `0x80322368`, slot 8 of the table at `0x80322348`; the
///   duplicate table at `0x80322378` holds the same value at `0x80322398`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x28(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot28_8010b7e0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010B7F0`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8010B7FC`.
/// - Data-word site: `0x8032236C`, slot 9 of the table at `0x80322348`; the
///   duplicate table at `0x80322378` holds the same value at `0x8032239C`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2C(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot2c_8010b7f0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x18` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010D8B0`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8010D8BC`.
/// - Data-word site: `0x80322920`, slot 4 of the table at `0x80322910`; the
///   duplicate table at `0x80322940` holds the same value at `0x80322950`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x18(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot18_8010d8b0(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_CHANGE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x14` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010E750`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8010E75C`.
/// - Data-word site: `0x8032291C`, slot 3 of the table at `0x80322910`; the
///   duplicate table at `0x80322940` holds the same value at `0x8032294C`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x14(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot14_8010e750(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_FINALIZE_STATE_METHOD) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x1C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010E760`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8010E76C`.
/// - Data-word site: `0x80322924`, slot 5 of the table at `0x80322910`; the
///   duplicate table at `0x80322940` holds the same value at `0x80322954`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x1C(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot1c_8010e760(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_REFRESH_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x20` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010E770`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8010E77C`.
/// - Data-word site: `0x80322928`, slot 6 of the table at `0x80322910`; the
///   duplicate table at `0x80322940` holds the same value at `0x80322958`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x20(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot20_8010e770(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_STATE) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x24` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010E780`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8010E78C`.
/// - Data-word site: `0x8032292C`, slot 7 of the table at `0x80322910`; the
///   duplicate table at `0x80322940` holds the same value at `0x8032295C`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x24(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot24_8010e780(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_NEW_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x2C` of the member at `this + 0x18`.
///
/// # Original (untabled)
/// - Address: `0x8010E790`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8010E79C`.
/// - Data-word site: `0x80322934`, slot 9 of the table at `0x80322910`; the
///   duplicate table at `0x80322940` holds the same value at `0x80322964`.
/// - Observed: `lwzu r12,0x18(r3)` / `lwz r12,0x2C(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; `r3` becomes `this + 0x18`.
///
/// # Arguments
/// * `this` - outer object; `[this + 0x18]` is the member's vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_member18_vslot2c_8010e790(this: usize) -> u32 {
    let member = this + 0x18;
    let vt = crate::platform::read_u32(member) as usize;
    let f = crate::platform::read_u32(vt + crate::game::vslot::S_STATE_METHOD_GET_OLD_STATE_ID) as usize;
    crate::platform::call1(f, member as u32)
}

/// Tail-dispatches vtable entry `+0x0C` of `this` itself (vtable at `this + 0`).
///
/// # Original (untabled)
/// - Address: `0x80122140`; extent 16 bytes; no `functions.tsv` row.
/// - Terminator: `bcctr 20,0` at `0x8012214C`.
/// - Data-word site: `0x80324128`, the first of the pair
///   `0x80122140`/`0x80122150`; zero words sit at `0x80324120`/`0x80324124`.
/// - Observed: `lwz r12,0x0(r3)` / `lwz r12,0x0C(r12)` / `mtspr ctr,r12` /
///   `bcctr 20,0`; unlike the `+0x18` thunks, the receiver is not advanced.
///
/// # Arguments
/// * `this` - object whose first word is the vtable pointer.
///
/// # Returns
/// The callee's `r3` (the branch is a tail call).
///
/// # Confidence
/// high - four instructions, every operand literal.
pub unsafe fn dispatch_self_vslot0c_80122140(this: usize) -> u32 {
    let vt = crate::platform::read_u32(this) as usize;
    let f = crate::platform::read_u32(vt + 0x0C) as usize;
    crate::platform::call1(f, this as u32)
}
