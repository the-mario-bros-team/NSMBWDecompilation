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

use crate::platform::{self, read_u32};
use crate::runtime::cpp::{fn_802dcbfc, Descriptor};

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
pub unsafe fn fn_80114a30(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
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
/// `crate::subsystems::r80014_80040::fn_80037d80`; every branch, call and
/// constant is literal.
pub unsafe fn fn_80115970(this: u32, path: u32) -> u32 {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path, 0x3A);
    if colon != 0 {
        rhs = colon + 1;
    }
    let vtable = platform::read_u32(this as usize) as usize;
    let object_path = platform::call1(platform::read_u32(vtable + 0x20) as usize, this);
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
pub unsafe fn fn_80115a00(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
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
pub unsafe fn fn_80115c20() -> u32 {
    let this = platform::call1(0x8016_28C0, 0x720);
    if this != 0 {
        platform::call1(0x8006_4110, this);
        let base = this as usize;
        platform::write_u32(base + 0x60, 0x8032_3B40);
        platform::write_u32(base + 0x394, 0x8032_3C18);
        platform::write_u32(base + 0x398, this);
        platform::call1(0x8006_9020, this.wrapping_add(0x39C));
        platform::call5(
            0x802D_C9A0,
            this.wrapping_add(0x438),
            0x8001_5E30,
            0x8001_FBF0,
            12,
            6,
        );
        platform::call5(
            0x802D_C9A0,
            this.wrapping_add(0x498),
            0x8001_5E30,
            0x8001_FBF0,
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
pub unsafe fn fn_80115cd0(this: u32, flag: i32) -> u32 {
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
pub unsafe fn fn_80115dc0(this: u32) -> u32 {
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
pub unsafe fn fn_8011b150(this: u32, flag: i32) -> u32 {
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
pub unsafe fn fn_8011b220(this: u32) -> u32 {
    let mut node = this;
    let mut result = 0u32;
    for _ in 0..5 {
        let child = platform::read_u32(node as usize + 0x30);
        let vtable = platform::read_u32(child as usize) as usize;
        result = platform::call1(platform::read_u32(vtable + 0x0C) as usize, child);
        if result != 0 {
            break;
        }
        node = platform::read_u32(node as usize + 0x30);
    }
    let final_node = if result == 0 {
        let child = platform::read_u32(node as usize + 0x30);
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
pub unsafe fn fn_8011b470(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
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
pub unsafe fn fn_80123220(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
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
pub unsafe fn fn_80124b70(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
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
pub unsafe fn fn_80124c70() -> u32 {
    if platform::read_u32(0x8042_AFD0) != 0 {
        let mode = platform::read_u16(0x8042_8732);
        if mode == 3 {
            platform::call0(0x8009_3A50);
        } else if mode == 8 {
            let camera = platform::read_u32(0x8042_A1B8) as usize;
            let first = platform::read_u8(camera + 0x19C);
            let second = platform::read_u8(camera + 0x19D);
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
pub unsafe fn fn_80124d10(this: u32, flag: i32) -> u32 {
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
pub unsafe fn fn_80102ca0(this: u32) -> u32 {
    if platform::read_u32(this as usize + 0x18) == 0 {
        return 0;
    }
    let finished = platform::read_u8(this as usize + 0x0E);
    platform::write_u8(this as usize + 0x0C, 0);
    if finished != 0 {
        return 1;
    }
    if platform::call1(0x8006_A1C0, 0) & 0xFF != 0 {
        let delay = platform::read_u32(this as usize + 0x08);
        if delay > 0 {
            platform::write_u32(this as usize + 0x08, delay - 1);
        }
        if platform::read_u32(this as usize + 0x08) == 0 {
            let index = platform::read_u32(this as usize + 0x04);
            platform::write_u32(this as usize + 0x04, index.wrapping_add(1));
        }
    }
    let table = platform::read_u32(this as usize + 0x18) as usize;
    let index = platform::read_u32(this as usize + 0x04);
    let limit = (platform::read_u16(table) as i16 as i32) as u32;
    if index == limit {
        platform::write_u8(this as usize + 0x0C, 1);
        platform::write_u32(this as usize + 0x04, 0);
        platform::write_f32(this as usize + 0x10, 0.0);
        let value = p10_call_f32_1(0x8010_2E00, this);
        platform::write_f32(this as usize + 0x14, value);
    } else {
        let current = platform::read_f32(this as usize + 0x10);
        let next = platform::fadds(current as f64, 1.0);
        platform::write_f32(this as usize + 0x10, next);
        let value = p10_call_f32_1(0x8010_2E00, this);
        let span = platform::read_f32(this as usize + 0x10);
        platform::write_f32(this as usize + 0x14, platform::fsubs(value as f64, span as f64));
    }
    let running = platform::call1(0x8006_A1F0, 0) & 0xFF;
    platform::write_u8(this as usize + 0x0D, (running != 0) as u8);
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
pub unsafe fn fn_80104050(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_80108a10(this: u32) {
    if platform::call1(0x8010_8EF0, this) != 0 {
        if platform::read_u8(this as usize + 0x1B) != 0 {
            platform::call2(0x8010_8670, this, 4);
            platform::write_u8(this as usize + 0x3E, 1);
        } else if platform::read_u8(this as usize + 0x1A) != 0 {
            platform::call2(0x8010_8670, this, 2);
            platform::write_u8(this as usize + 0x3E, 1);
        }
    } else {
        let arg = platform::read_u32(this as usize + 0x10);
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
pub unsafe fn fn_80108b30(this: u32) {
    if platform::read_u8(this as usize + 0x3E) != 0 && platform::call1(0x8010_8EF0, this) == 0 {
        platform::call1(0x8010_8E80, this);
        platform::call1(0x8010_8D70, this);
    }
    if platform::call1(0x8010_8330, this) != 0 {
        let global = platform::read_u32(0x8042_A040);
        let gate = platform::call1(0x800E_0430, global) == 0
            && (platform::read_u8(this as usize + 0x3D) == 0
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
pub unsafe fn fn_8010b160(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::write_u32(0x8042_A2C4, 0);
        platform::call2(0x8015_F9F0, this.wrapping_add(0x8C), 0);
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
pub unsafe fn fn_8010b6c0(this: u32, child: u32) -> u32 {
    let vtable = platform::read_u32(child as usize) as usize;
    if platform::call1(platform::read_u32(vtable + 0x0C) as usize, child) != 0 {
        platform::write_u32(this as usize + 0x0C, child);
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
pub unsafe fn fn_8010d290(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_8010d3e0(this: u32, deleting: i32) -> u32 {
    if this != 0 {
        platform::write_u32(0x8042_A2D8, 0);
        platform::call2(0x8015_F9F0, this.wrapping_add(0xB24), 0);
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
pub unsafe fn fn_8010d4a0(this: u32) -> u32 {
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
    platform::write_u32(this as usize + 0xB64, 0);
    platform::write_u32(this as usize + 0xB68, 5);
    platform::write_u32(this as usize + 0xB6C, 5);
    platform::write_u32(this as usize + 0xB70, 5);
    platform::write_u8(this as usize + 0xB8C, 0);
    platform::write_u8(0x8042_A2DD, 1);
    platform::write_u8(this as usize + 0xB8D, 0);
    platform::write_u8(this as usize + 0xB8F, 0);
    platform::write_u32(this as usize + 0xB50, 0);
    platform::write_u8(this as usize + 0xB90, 0);
    let source = platform::read_u32(0x8042_A028) as usize;
    if source != 0 {
        for i in 0..4 {
            let object = platform::read_u32(source + 4 + i * 4) as usize;
            platform::write_u32(
                this as usize + 0xB54 + i * 4,
                platform::read_u32(object + 0x10),
            );
        }
    }
    platform::write_u32(this as usize + 0xB7C, 4);
    platform::write_u32(this as usize + 0xB80, 4);
    platform::write_u32(this as usize + 0xB84, 4);
    platform::write_u32(this as usize + 0xB88, 4);
    platform::write_u32(this as usize + 0xB74, 0);
    platform::write_u32(this as usize + 0xB78, 0);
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
pub unsafe fn fn_8010d5e0(this: u32) -> u32 {
    if platform::read_u8(this as usize + 0xB8F) != 0 {
        platform::call1(0x8010_DB90, this);
    } else if platform::read_u8(this as usize + 0xB8E) != 0 {
        platform::call1(0x8010_DC80, this);
    } else if platform::read_u8(this as usize + 0xB8D) != 0 {
        platform::call1(0x8010_D760, this);
    }
    let vtable = platform::read_u32(this as usize + 0xB0C) as usize;
    platform::call1(
        platform::read_u32(vtable + 0x10) as usize,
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
/// [`crate::subsystems::r80014_80040::fn_80037d80`] and
/// [`fn_80115970`]; every branch, call and constant is literal.
pub unsafe fn fn_8010eee0(this: u32, path: u32) -> u32 {
    let mut rhs = path;
    let colon = platform::call2(0x802E_1C40, path, 0x3A);
    if colon != 0 {
        rhs = colon + 1;
    }
    let vtable = platform::read_u32(this as usize) as usize;
    let object_path = platform::call1(platform::read_u32(vtable + 0x20) as usize, this);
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
pub unsafe fn fn_8010fdc0(this: u32, deleting: i32) -> u32 {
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
/// staged as [`fn_8011b220`] from slice s11.
pub unsafe fn fn_8010fe90(this: u32) -> u32 {
    let mut node = this;
    let mut result = 0u32;
    for _ in 0..5 {
        let child = platform::read_u32(node as usize + 0x30);
        let vtable = platform::read_u32(child as usize) as usize;
        result = platform::call1(platform::read_u32(vtable + 0x0C) as usize, child);
        if result != 0 {
            break;
        }
        node = platform::read_u32(node as usize + 0x30);
    }
    let final_node = if result == 0 {
        let child = platform::read_u32(node as usize + 0x30);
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
pub unsafe fn fn_801100e0(object: usize, receiver: usize) -> u32 {
    fn_802dcbfc(receiver, Descriptor::new(object + 0x0C))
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
pub unsafe fn fn_80101be0() {}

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
pub unsafe fn fn_80108ae0() {}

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
pub unsafe fn fn_8010b250() {}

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
pub unsafe fn fn_80113cb0() {}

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
pub unsafe fn fn_80113e30() {}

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
pub unsafe fn fn_80113f80() {}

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
pub unsafe fn fn_80113f90() {}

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
pub unsafe fn fn_80115240() {}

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
pub unsafe fn fn_801152e0() {}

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
pub unsafe fn fn_80115350() {}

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
pub unsafe fn fn_80115420() {}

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
pub unsafe fn fn_8011fbe0() {}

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
pub unsafe fn fn_8011fbf0() {}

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
pub unsafe fn fn_8011fce0() {}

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
pub unsafe fn fn_8011fec0() {}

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
pub unsafe fn fn_801200b0() {}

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
pub unsafe fn fn_80120510() {}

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
pub unsafe fn fn_80120770() {}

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
pub unsafe fn fn_80120940() {}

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
pub unsafe fn fn_80121270() {}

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
pub unsafe fn fn_80121d90() {}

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
pub unsafe fn fn_801240f0() {}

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
pub unsafe fn fn_80124330() {}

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
pub unsafe fn fn_801244b0() {}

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
pub unsafe fn fn_801244c0() {}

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
pub unsafe fn fn_80124530() {}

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
pub unsafe fn fn_80124540() {}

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
pub unsafe fn fn_80124550() {}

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
pub unsafe fn fn_801245a0() {}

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
pub unsafe fn fn_801245b0() {}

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
pub unsafe fn fn_8010b350() {}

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
pub unsafe fn fn_8010b360() {}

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
pub unsafe fn fn_8010b400() {}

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
pub unsafe fn fn_8010b410() {}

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
pub unsafe fn fn_8010b4c0() {}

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
pub unsafe fn fn_8010b4d0() {}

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
pub unsafe fn fn_8010b550() {}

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
pub unsafe fn fn_8010b5e0() {}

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
pub unsafe fn fn_8010b6a0() {}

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
pub unsafe fn fn_8010b6b0() {}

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
pub unsafe fn fn_8010de20() {}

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
pub unsafe fn fn_8010dfc0() {}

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
pub unsafe fn fn_8010dfd0() {}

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
pub unsafe fn fn_8010e080() {}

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
pub unsafe fn fn_8010e090() {}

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
pub unsafe fn fn_8010e110() {}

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
pub unsafe fn fn_8010e120() {}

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
pub unsafe fn fn_8010e1a0() {}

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
pub unsafe fn fn_8010e1b0() {}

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
pub unsafe fn fn_8010e260() {}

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
pub unsafe fn fn_8010e270() {}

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
pub unsafe fn fn_8010e2f0() {}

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
pub unsafe fn fn_8010e300() {}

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
pub unsafe fn fn_8010e3e0() {}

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
pub unsafe fn fn_8010e3f0() {}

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
pub unsafe fn fn_8010e480() {}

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
pub unsafe fn fn_80113940() {}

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
pub unsafe fn fn_80113ad0() {}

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
pub unsafe fn fn_8010d670(this: u32) -> u32 {
    if platform::read_u32((this + 0xB68) as usize) != 5 {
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
pub unsafe fn fn_8010e7a0(interface: u32, object: u32) -> u32 {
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
pub unsafe fn fn_801149a0(this: u32, text: u32) -> u32 {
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

/// Runs a 3x9 field walk and one extra conditional visit.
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
pub unsafe fn fn_80115e20(this: u32) -> u32 {
    platform::call0(0x8011_8760);
    for outer in 0..3u32 {
        for inner in 0..9u32 {
            let slot = platform::read_u32(
                (this + 0x3C4 + outer.wrapping_mul(0x24) + inner.wrapping_mul(4)) as usize,
            );
            platform::call2(0x8011_6050, this, slot);
        }
    }
    let extra = platform::read_u32((this + 0x430) as usize);
    if extra != 0 && platform::read_u8((extra + 0x14) as usize) != 0 {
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
pub unsafe fn fn_8011a2e0(this: u32, deleting: i32) -> u32 {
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
pub unsafe fn fn_8011d720(this: u32) {
    let max_x = platform::read_f32((this + 0x5B4) as usize);
    let mut x = platform::read_f32((this + 0x544) as usize);
    x += platform::read_f32((this + 0x54C) as usize);
    let limit_x = 0.5f32 * max_x - 1.0;
    platform::write_f32((this + 0x544) as usize, x);
    if x >= limit_x {
        x = 1.0;
        platform::write_f32((this + 0x544) as usize, x);
    }

    let max_y = platform::read_f32((this + 0x5B8) as usize);
    let mut y = platform::read_f32((this + 0x548) as usize);
    y += platform::read_f32((this + 0x550) as usize);
    let limit_y = 0.5f32 * max_y - 1.0;
    platform::write_f32((this + 0x548) as usize, y);
    if y >= limit_y {
        y = 1.0;
        platform::write_f32((this + 0x548) as usize, y);
    }

    let child = this + 0x460;
    let half_y = 0.5f32 * max_y;
    unsafe fn set_f32(addr: usize, child: u32, value: f32) {
        let call = crate::platform::guest_fn!(addr, fn(u32, f32));
        call(child, value);
    }
    set_f32(0x8007_FCE0, child, -x);
    set_f32(0x8007_FD10, child, half_y + y);
    set_f32(0x8007_FD40, child, x);
    set_f32(0x8007_FD60, child, half_y - y);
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
pub unsafe fn fn_80123190(this: u32, text: u32) -> u32 {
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
/// `fn_80115970` and `fn_80123190`; every branch and call is literal.
pub unsafe fn fn_80124ae0(this: u32, path: u32) -> u32 {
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
pub unsafe fn fn_8011ed10(this: u32, arg: u32) -> u32 {
    let vtable = platform::read_u32(arg as usize + 0x60);
    let method = platform::read_u32(vtable as usize + 0x6C);
    let object = platform::call2(method as usize, arg, arg);
    let byte = platform::read_u8(object as usize);
    platform::write_u8(this as usize + 0x38D, byte);
    let signed = (byte as i8) as i32 as u32;
    platform::write_u32(this as usize + 0x5C4, signed);
    platform::write_u32(this as usize + 0x498, arg);
    platform::call3(0x8006_5480, this, 17, signed);
    let value = platform::read_u32(this as usize + 0x5C4);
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
pub unsafe fn fn_801299f4() {}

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
pub unsafe fn fn_8012ab38() {}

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
pub unsafe fn fn_8012cf70() {}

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
///   `*(manager+0x338C) * 25880 + 0x3394` and tries masks `4`, `8`, `0x10`,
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
pub unsafe fn fn_80100030(manager: u32, value: u32, out: u32) -> u32 {
    let current = read_u32((manager + 0x338C) as usize);
    let base = manager
        .wrapping_add(current.wrapping_mul(25880))
        .wrapping_add(0x3394);

    let mut bit_index: i32 = -1;
    for (i, mask) in [4u32, 8, 0x10, 0x20, 0x40].iter().enumerate() {
        if platform::call3(0x800F_57A0, base, value, *mask) != 0 {
            bit_index = i as i32;
            break;
        }
    }

    let mask = read_u32((0x802F_3460u32.wrapping_add((bit_index as u32) << 2)) as usize);
    let records = read_u32((manager + 0x3390) as usize);
    let mut record = 0u32;
    while record < records {
        if record != read_u32((manager + 0x338C) as usize) {
            let record_base = manager
                .wrapping_add(record.wrapping_mul(25880))
                .wrapping_add(0x3394);
            let mut slot = 0u32;
            while slot < 192 {
                if platform::call3(0x800F_57A0, record_base, slot, mask) == 0 {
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
pub unsafe fn fn_80100390(manager: u32, value: u32) -> u32 {
    let index = read_u32((manager + 0x338C) as usize);
    let base = manager
        .wrapping_add(index.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    let count = read_u32((base + 0x0C) as usize);
    let mut slot = 0u32;
    while slot < count {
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

/// Probes one world record with two flag masks: `0x100` short-circuits to `47`,
/// `0x80` yields `0`/`1`.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row for `0x80100AA0`.
/// - Address: `0x80100AA0`, extent 152 bytes, ending at the `bclr 20,0` at
///   `0x80100B38`; the preceding words are zero and the following word is zero.
/// - Table: none - no data word in `main.dol` points at it; found by
///   `work/phase15/scan-text.mjs` as an unreferenced `.text` start.
/// - Observed: `stwu r1,-0x20`; the scene word `*(r13-0x54F4)` supplies
///   `+0x338C` (world index); `index * 0x16518 + scene + 0x3394` is passed as
///   the table to `0x800F57A0(table, arg, 0x100)`; a non-zero result returns
///   `47`; otherwise the index is reloaded, the same table is probed with
///   `0x80`, and `(result | -result) >> 31` selects `1`/`0`.
///
/// # Arguments
/// * `index` - record index passed in `r4` (`r3` is forwarded unchanged).
///
/// # Returns
/// `47` when the `0x100` probe hits, else `1` when the `0x80` probe hits and
/// `0` otherwise.
///
/// # Confidence
/// medium - the stride, masks, early `47` and final bit test are literal; the
/// meaning of the two masks follows the `0x800F57A0` mask semantics.
pub unsafe fn fn_80100aa0(index: u32) -> u32 {
    let scene = platform::read_u32(0x8042_A18C);
    let world = platform::read_u32((scene + 0x338C) as usize);
    let record = scene
        .wrapping_add(world.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    if platform::call3(0x800F_57A0, record, index, 0x100) != 0 {
        return 47;
    }
    let world = platform::read_u32((scene + 0x338C) as usize);
    let record = scene
        .wrapping_add(world.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    if platform::call3(0x800F_57A0, record, index, 0x80) != 0 {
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
pub unsafe fn fn_80100b40(object: u32) -> u32 {
    if (platform::call1(0x8010_0940, 0) as i32) > 0 {
        return 5;
    }
    let scene = platform::read_u32(0x8042_A18C);
    let world = platform::read_u32((scene + 0x338C) as usize);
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
pub unsafe fn fn_80100ca0(mode: u32, flag: u32, a: f32, b: f32) -> u32 {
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
pub unsafe fn fn_801012f0() -> u32 {
    let state = platform::read_u32(0x8042_A1A0);
    if platform::read_u8((state + 0x18C) as usize) == 0 {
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
    let world = platform::read_u32((scene + 0x338C) as usize);
    let table = scene
        .wrapping_add(world.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    let first = platform::call2(
        0x800F_56B0,
        table,
        platform::read_u32((state + 0x22C) as usize),
    );
    let world = platform::read_u32((scene + 0x338C) as usize);
    let table = scene
        .wrapping_add(world.wrapping_mul(0x16518))
        .wrapping_add(0x3394);
    let second = platform::call2(
        0x800F_56B0,
        table,
        platform::read_u32((state + 0x230) as usize),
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
pub unsafe fn fn_80101990() {
    let manager = platform::read_u32(0x8042_A1C8);
    let base = platform::read_u32(0x8042_9E98);
    let index = platform::read_u8((manager + 0x120E) as usize) as u32;
    let entry = base.wrapping_add(index.wrapping_mul(0x3B0));
    let object = if platform::read_u32((entry + 0x2C) as usize) != 0 {
        entry
    } else {
        0
    };
    platform::write_u32(0x8042_A208, 0);
    let record = platform::read_u32((object + 0x0C) as usize);
    if (platform::read_u16((record + 0x08) as usize) & 1) == 0 {
        return;
    }
    let selector = platform::read_u8((manager + 0x120F) as usize) as u32;
    let value = platform::call2(0x8008_E740, object, selector) & 0xFFFF;
    let raw = f64::from_bits((0x4330u64 << 32) | ((value ^ 0x8000) as u64));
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
pub unsafe fn fn_801037c0(this: u32) -> u32 {
    if (platform::read_u32((this + 0x18) as usize) as i32) <= 0
        && platform::read_u8((this + 0x28) as usize) == 0
    {
        return 1;
    }
    let timer = platform::read_u32((this + 0x20) as usize) as i32;
    if timer <= 0 {
        return 0;
    }
    let next = timer.wrapping_sub(1);
    platform::write_u32((this + 0x20) as usize, next as u32);
    if next == 0 {
        if platform::read_u8((this + 0x28) as usize) == 0 {
            let count = platform::read_u32((this + 0x18) as usize);
            platform::write_u32((this + 0x18) as usize, count.wrapping_sub(1));
        }
        let reset = platform::read_u32((this + 0x24) as usize);
        platform::write_u32((this + 0x20) as usize, reset);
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
pub unsafe fn fn_801038f0(this: u32, mode: u32, value: u32, position: f32) {
    platform::write_u8((this + 0x28) as usize, 0);
    match mode {
        0 => platform::write_u8((this + 0x28) as usize, 1),
        1 => {
            let record = platform::read_u32((this + 0x3C) as usize);
            let raw = platform::read_u16((record + 0x06) as usize) as i16;
            platform::write_u32((this + 0x18) as usize, raw as i32 as u32);
        }
        2 => platform::write_u32((this + 0x18) as usize, value),
        _ => {}
    }
    let record = platform::read_u32((this + 0x3C) as usize);
    let scale = if position != 0.0 {
        position
    } else {
        platform::read_u16((record + 0x04) as usize) as i16 as f32
    };
    platform::write_f32((this + 0x30) as usize, scale);
    let period = scale as i32;
    let step = if period == 0 { 0 } else { 65535 / period };
    platform::write_u32((this + 0x20) as usize, period as u32);
    platform::write_u32((this + 0x24) as usize, period as u32);
    platform::write_u16((this + 0x1C) as usize, step as u16);
    platform::write_f32((this + 0x34) as usize, 360.0 / scale);
    platform::write_u16((this + 0x04) as usize, 0);
    platform::write_f32((this + 0x38) as usize, 0.0);
    platform::write_f32((this + 0x0C) as usize, 0.0);
    platform::write_f32((this + 0x2C) as usize, 0.0);
    let record = platform::read_u32((this + 0x3C) as usize);
    platform::write_f32((this + 0x08) as usize, platform::read_f32(record as usize));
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
pub unsafe fn fn_80103ca0(this: u32, source: u32) {
    let mut first = platform::GuestLocal::at_frame(0x14, [0f32; 3]);
    let mut second = platform::GuestLocal::at_frame(0x08, [0f32; 3]);
    let track = platform::read_u32((source + 0x04) as usize);
    crate::game::bosses::call_f64_2(
        0x8010_6B40,
        f32::from_bits(0x3DCC_CCCD) as f64,
        first.as_mut_ptr() as u32,
        track,
    );
    let track = platform::read_u32((source + 0x04) as usize);
    crate::game::bosses::call_f64_2(
        0x8010_6B40,
        0.0,
        second.as_mut_ptr() as u32,
        track,
    );
    let x = platform::fsubs(first[0] as f64, second[0] as f64);
    let y = platform::fsubs(first[1] as f64, second[1] as f64);
    let z = platform::fsubs(first[2] as f64, second[2] as f64);
    platform::write_f32(this as usize, x);
    platform::write_f32((this + 0x04) as usize, y);
    platform::write_f32((this + 0x08) as usize, z);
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
pub unsafe fn fn_80105370(this: u32, arg: u32) {
    let node = platform::call1(0x8010_56C0, this);
    if node == 0 {
        return;
    }
    match platform::call2(0x8010_5A20, this, arg) {
        2 => {
            platform::call2(
                0x8019_9810,
                platform::read_u32((this + 0x0C) as usize),
                node,
            );
        }
        3 => {
            platform::call2(
                0x8019_7E30,
                platform::read_u32((this + 0x04) as usize),
                node,
            );
        }
        4 => {
            platform::call2(
                0x8019_8AE0,
                platform::read_u32((this + 0x08) as usize),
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
/// `fn_80105fd0` (`0x14`/`0x0C` strides).
pub unsafe fn fn_80106200(this: u32, free_it: i32) -> u32 {
    if this != 0 {
        let first = platform::read_u32((this + 0x04) as usize);
        if first != 0 {
            platform::call2(0x802D_CB10, first, 0x8000_FBF0);
        }
        let second = platform::read_u32(this as usize);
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
pub unsafe fn fn_80108870(this: u32) {
    let base = this as usize;
    let mut changed = 0u32;

    if platform::read_u32(base + 0x24) as i32 != 0 {
        if platform::read_u32(base + 0x24) as i32 == 2 {
            platform::write_u32(base + 0x24, 0);
            platform::call2(0x8010_8670, this, 4);
            changed = 1;
        } else if platform::read_u32(base + 0x20) == 2 {
            platform::write_u32(base + 0x20, 0);
            platform::call1(0x8010_8470, this);
            changed = 1;
        }
    } else if platform::read_u32(base + 0x20) == 0 {
        if platform::read_u8(base + 0x19) != 0 {
            platform::call2(0x8010_8670, this, 2);
        } else if platform::read_u8(base + 0x18) != 0 {
            platform::call1(0x8010_8470, this);
            changed = 1;
        } else {
            let manager = platform::guest_fn!(0x8010_9340usize, fn() -> u32)();
            if platform::read_u32(manager as usize + 0x1D0) == 2 {
                if platform::read_u8(base + 0x1B) != 0 {
                    let manager = platform::guest_fn!(0x8010_9340usize, fn() -> u32)();
                    if platform::call2(0x8010_A090, manager, 2) != 0 {
                        platform::write_u32(base + 0x24, 1);
                    }
                } else if platform::read_u8(base + 0x1A) != 0 {
                    let manager = platform::guest_fn!(0x8010_9340usize, fn() -> u32)();
                    if platform::call2(0x8010_A090, manager, 1) != 0 {
                        platform::write_u32(base + 0x20, 1);
                    }
                }
            } else if platform::read_u8(base + 0x1B) != 0 {
                platform::call2(0x8010_8670, this, 4);
            } else if platform::read_u8(base + 0x1A) != 0 {
                platform::call1(0x8010_8470, this);
            } else {
                platform::call2(0x8010_8660, this, 0);
            }
        }
    }

    if changed != 0 {
        let object = platform::read_u32(base + 0x04);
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
pub unsafe fn fn_80115ec0(this: u32) -> u32 {
    let base = this as usize;
    let stamp = platform::guest_fn!(0x8016_A5D0usize, fn() -> u32)();
    if stamp != platform::read_u32(base + 0x3B0) {
        let mut row = base;
        for _ in 0..3 {
            let mut cell = row;
            for _ in 0..9 {
                let table = platform::read_u32(cell + 0x3C4) as usize;
                if platform::read_u32(table) != 0 {
                    for index in 0..4 {
                        let table = platform::read_u32(cell + 0x3C4) as usize;
                        let object = platform::read_u32(table + index * 4);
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

        if platform::read_u32(base + 0x430) != 0 {
            for index in 0..4 {
                let table = platform::read_u32(base + 0x430) as usize;
                let object = platform::read_u32(table + index * 4);
                if object == 0 {
                    break;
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
pub unsafe fn fn_8011a470() -> u32 {
    let this = platform::call1(0x8016_28C0, 0x560);
    if this != 0 {
        let base = this as usize;
        platform::call1(0x8006_6FC0, this);
        platform::write_u32(base + 0x60, 0x8030_6A20);
        platform::call2(0x8006_9020, this.wrapping_add(0x3D0), 0x8030_6A20);
        platform::write_u32(base + 0x3EC, 0x8031_7860);
        let default = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x60E8);
        platform::write_f32(base + 0x3FC, default);
        platform::write_u32(base + 0x400, 0);
        platform::write_u32(base + 0x404, 0);
        platform::write_u32(base + 0x408, 0);
        platform::write_u32(base + 0x410, 0);
        platform::write_u32(base + 0x414, 1);
        platform::write_u32(base + 0x428, 0);

        let table = this.wrapping_add(0x42C);
        platform::call1(0x802D_7AA0, table);
        platform::write_u32(table as usize, 0x8032_9958);
        platform::write_u32(base + 0x540, 0);
        platform::write_u32(base + 0x544, 0);
        platform::write_u8(base + 0x548, 0);
        platform::write_u8(base + 0x549, 0);
        platform::write_u32(base + 0x54C, 0);
        platform::write_u32(base + 0x550, 0);
        platform::write_u32(base + 0x60, 0x8032_3D38);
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
///   The halfword is converted by the `psq_l ...,1,3` GQR3 signed halfword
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
pub unsafe fn fn_8011d980(this: u32) {
    let base = this as usize;
    let mut rate = (platform::read_u16(base + 0x5E0) as i16).wrapping_add(0x180);
    platform::write_u16(base + 0x5E0, rate as u16);
    if rate as i32 > 0x5000 {
        rate = 0x5000;
        platform::write_u16(base + 0x5E0, 0x5000);
    }

    let angle = (platform::read_u16(base + 0x5E2) as i16).wrapping_add(rate);
    platform::write_u16(base + 0x5E2, angle as u16);

    let scale = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5AF8);
    let sine = platform::guest_fn!(0x8023_7BD0usize, fn(f32) -> f32)((angle as i16) as f32 * scale);
    let current = platform::read_f32(base + 0x59C);
    platform::write_f32(base + 0x59C, current + sine);

    let value = (platform::read_u16(base + 0x5E4) as i16 as f32) * sine;
    platform::write_u16(base + 0x104, (value as i32) as u16);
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
pub unsafe fn fn_80124d70() -> u32 {
    let this = platform::call1(0x8016_28C0, 0x510);
    if this != 0 {
        let base = this as usize;
        platform::call1(0x8006_4110, this);
        platform::write_u32(base + 0x60, 0x8032_4A3C);
        platform::call5(
            0x802D_C9A0,
            this.wrapping_add(0x3D4),
            0x8006_9020,
            0x8006_9060,
            28,
            5,
        );
        platform::write_u32(base + 0x460, 0x8031_7878);
        let zero = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x59A0);
        platform::write_f32(base + 0x470, zero);
        platform::write_u32(base + 0x474, 0);
        platform::write_u32(base + 0x478, 0);
        platform::call1(0x800C_CD90, this.wrapping_add(0x47C));

        platform::write_u32(base + 0x4B4, 0x8031_7860);
        platform::write_f32(base + 0x4C4, zero);
        platform::write_u32(base + 0x4C8, 0);
        platform::write_u32(base + 0x4CC, 0);
        platform::write_u32(base + 0x4D0, 0x8031_7860);
        platform::write_f32(base + 0x4E0, zero);
        platform::write_u32(base + 0x4E4, 0);
        platform::write_u32(base + 0x4E8, 0);
        platform::write_u32(base + 0x4EC, 0x8031_7848);
        platform::write_f32(base + 0x4F0, platform::read_f32(0x8037_7DC8));
        platform::write_f32(base + 0x4F4, platform::read_f32(0x8037_7DCC));
        platform::write_f32(base + 0x4F8, platform::read_f32(0x8037_7DD0));
        platform::write_f32(base + 0x4FC, zero);
        platform::write_f32(base + 0x500, zero);
        platform::write_u32(base + 0x504, 0);
        platform::write_u32(base + 0x508, 0);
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
pub unsafe fn fn_8011d7e0(this: u32) {
    let half = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5B5C);
    let one = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5B68);

    let max_x = platform::read_f32((this + 0x5B4) as usize);
    let mut x = platform::read_f32((this + 0x544) as usize);
    x += platform::read_f32((this + 0x54C) as usize);
    let limit_x = half * max_x - one;
    platform::write_f32((this + 0x544) as usize, x);
    if x >= limit_x {
        x = one;
        platform::write_f32((this + 0x544) as usize, x);
    }

    let max_y = platform::read_f32((this + 0x5B8) as usize);
    let mut y = platform::read_f32((this + 0x548) as usize);
    y += platform::read_f32((this + 0x550) as usize);
    let limit_y = half * max_y - one;
    platform::write_f32((this + 0x548) as usize, y);
    if y >= limit_y {
        y = one;
        platform::write_f32((this + 0x548) as usize, y);
    }

    let child = this + 0x460;
    let half_y = half * max_y;
    set_f32(0x8007_FCE0, child, -x);
    set_f32(0x8007_FD10, child, half_y + y);
    set_f32(0x8007_FD40, child, x);
    set_f32(0x8007_FD60, child, half_y - y);
}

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
pub unsafe fn fn_80123a10(this: u32, record: u32) {
    if platform::read_u32((record + 0x34) as usize) & 4 == 0 {
        return;
    }
    let flags = platform::read_u8((this + 0xA1) as usize);
    platform::write_u8((this + 0xA1) as usize, flags | 0x02);
    let sub = platform::read_u32((this + 4) as usize);
    let actor = platform::read_u32((record + 4) as usize);
    if platform::read_u8((actor + 0x38C) as usize) == 3 {
        if platform::read_u16((actor + 8) as usize) == 0x1F5 {
            let limit = platform::read_f32(crate::boot::entry::SDA2_BASE - 0x5A10);
            if platform::read_f32((sub + 0xEC) as usize) >= limit {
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
            platform::write_u32((sub + 0x3D4) as usize, 1);
            return;
        }
        platform::write_u32((sub + 0x3D4) as usize, 1);
        return;
    }
    if platform::read_u8((record + 0x2D) as usize) == 6 {
        if platform::read_u16((actor + 8) as usize) == 0x105
            && platform::read_u32((actor + 4) as usize) & 0xF == 1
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
        platform::write_u32((sub + 0x3D4) as usize, 1);
        return;
    }
    if platform::read_u8((record + 0x2C) as usize) == 3 {
        platform::call1(0x8012_3A00, sub);
        platform::write_u32((sub + 0x3D4) as usize, 1);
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
pub unsafe fn fn_80100da0(this: u32, arg: u32, arg5: u32) {
    let base = this as usize;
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
    if platform::read_u32(scene + 0x338C) == 0 {
        if platform::read_u8(0x8042_A24D) == 2 {
            let rate = platform::read_f32(base + 4);
            if !(rate <= -1.0) {
                platform::write_f32(base + 4, -1.0);
            } else if rate >= 1.0 {
                platform::write_f32(base + 4, 1.0);
            } else {
                let x = platform::read_f32(base);
                if x <= -1.0 || x >= 1.0 {
                    platform::write_f32(base, 0.0);
                    platform::write_f32(base + 4, 0.0);
                }
            }
        } else {
            let x = platform::read_f32(base);
            let y = platform::read_f32(base + 4);
            if x <= -1.0 || y <= -1.0 || x >= 1.0 || y >= 1.0 {
                platform::write_f32(base, 0.0);
                platform::write_f32(base + 4, 0.0);
            }
        }
    }
    let holder = platform::read_u32(0x8042_A480) as usize;
    let object = platform::read_u32(holder) as usize;
    let scaled_x = lane_p106_u16_scaled(platform::read_u16(object + 4));
    let x = platform::fmuls(platform::read_f32(base) as f64, scaled_x as f64);
    platform::write_f32(base, x);
    let scaled_y = lane_p106_u16_scaled(platform::read_u16(object + 6));
    let y = platform::fmuls(platform::read_f32(base + 4) as f64, scaled_y as f64);
    platform::write_f32(base + 4, y);
    let record = platform::read_u32(arg as usize + 0x1D0) as usize;
    let index = platform::read_u8(record + 0x152) as usize;
    let table = 0x8032_D39C + index * 8;
    platform::write_f32(
        base,
        platform::fadds(x as f64, platform::read_f32(table + 0x78) as f64),
    );
    platform::write_f32(
        base + 4,
        platform::fadds(y as f64, platform::read_f32(table + 0x7C) as f64),
    );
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
///   `(count+2)*12+16` is allocated and passed with `(0x80015E30, 0x8001FBF0,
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
pub unsafe fn fn_80105fd0(this: u32, count: i32, extra: i32, value: f32) -> u32 {
    let base = this as usize;
    platform::write_u32(base, 0);
    platform::write_u32(base + 4, 0);
    platform::write_u32(base + 8, count as u32);
    platform::write_u32(base + 0xC, extra as u32);
    platform::write_f32(base + 0x10, value);
    if count != 0 {
        let rows = (count + 1) as usize;
        let raw_rows = platform::call1(0x802B_9250, (rows * 20 + 16) as u32);
        platform::write_u32(
            base,
            platform::call5(0x802D_C7E0, raw_rows, 0, 0x8010_6190, 20, rows as u32),
        );
        let slots = (count + 2) as usize;
        let raw_slots = platform::call1(0x802B_9250, (slots * 12 + 16) as u32);
        platform::write_u32(
            base + 4,
            platform::call5(0x802D_C7E0, raw_slots, 0x8001_5E30, 0x8001_FBF0, 12, slots as u32),
        );
        let slot_table = platform::read_u32(base + 4) as usize;
        for index in 0..slots {
            let slot = slot_table + index * 12;
            platform::write_f32(slot, platform::read_f32(0x8037_7DC8));
            platform::write_f32(slot + 4, platform::read_f32(0x8037_7DCC));
            platform::write_f32(slot + 8, platform::read_f32(0x8037_7DD0));
        }
        let row_count = platform::read_u32(base + 8) as usize;
        for index in 0..=row_count {
            let row = platform::read_u32(base) as usize + index * 20;
            platform::write_u32(row + 4, (index + 1) as u32);
            platform::write_u32(
                row + 8,
                platform::call1(0x802B_9250, (extra as usize * 4) as u32),
            );
            platform::write_f32(row + 0xC, 0.0);
            let inner = platform::call1(0x802B_9250, (extra as usize * 12 + 16) as u32);
            platform::call5(
                0x802D_C7E0,
                inner,
                0x8001_5E30,
                0x8001_FBF0,
                12,
                extra as u32,
            );
            platform::write_u32(row + 0x10, inner);
            platform::write_u32(row, 0);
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
pub unsafe fn fn_80103ec0() {}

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
pub unsafe fn fn_80108258() {}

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
pub unsafe fn fn_80108464() {}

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
pub unsafe fn fn_80108768() {}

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
pub unsafe fn fn_8010d0ec() {}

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
pub unsafe fn fn_80110b58() {}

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
pub unsafe fn fn_80111fc0() {}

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
pub unsafe fn fn_80113484() {}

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
pub unsafe fn fn_80113ac8() {}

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
pub unsafe fn fn_801151e0() {}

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
pub unsafe fn fn_80117c00() {}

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
pub unsafe fn fn_801045a0(this: u32) {
    unsafe fn update_sound_handles(obj: u32, info_offset: u32) {
        let mut idx: i32 = 0;
        while idx < 4 {
            let ok = platform::call2(0x8027_5560, obj, idx as u32) as i32;
            if ok > 0 {
                platform::call4(
                    0x8019_ECE0,
                    platform::read_u32(obj as usize + 0x5C),
                    obj.wrapping_add(0x64),
                    obj.wrapping_add(0xA4),
                    0,
                );
                let mut cur = obj;
                let mut i: u32 = 0;
                while i < platform::read_u32(obj as usize + 0x54) {
                    let handle = platform::read_u32(cur as usize + 0x74);
                    if handle != 0 {
                        let mgr = platform::read_u32(0x8042_A488);
                        let sound_id = platform::read_u32(handle as usize + 0x9C);
                        let flags = !platform::call2(0x8019_6660, mgr, sound_id);

                        if (flags & 1) != 0 {
                            let h = platform::read_u32(cur as usize + 0x74);
                            let vol = platform::read_f32(obj as usize + 0x64);
                            if h != 0 {
                                platform::guest_fn!(0x8026_7420usize, fn(u32, u32, f32))(h, 0, vol);
                            }
                        } else {
                            let state = platform::read_u32(0x8042_A4A8);
                            let v14 = platform::read_u32(state as usize + 0x14);
                            if v14 == 3
                                || (v14 == 2 && platform::read_u32(state as usize + 0x10) == 3)
                            {
                                let h = platform::read_u32(cur as usize + 0x74);
                                let vol = platform::read_f32(obj as usize + 0x64);
                                if h != 0 {
                                    platform::guest_fn!(0x8026_7420usize, fn(u32, u32, f32))(
                                        h, 0, vol,
                                    );
                                }
                            }
                        }

                        if (flags & 8) != 0 {
                            let h = platform::read_u32(cur as usize + 0x74);
                            let mgr_sub = platform::read_u32(
                                platform::read_u32(0x8042_A488) as usize + 0x100,
                            );
                            let id = if h != 0 {
                                platform::read_u32(h as usize + 0x9C)
                            } else {
                                0xFFFF_FFFF
                            };
                            let info = platform::GuestLocal::at_frame_unwritten(
                                info_offset,
                                [0u32; 8],
                            );
                            let info_addr = info.as_mut_ptr() as u32;
                            platform::call3(0x8027_5780, mgr_sub, id, info_addr);
                            let prio_delta = platform::read_u32(obj as usize + 0x68) as i32;
                            if prio_delta < 0 {
                                let h2 = platform::read_u32(cur as usize + 0x74);
                                let base_prio = platform::read_u32(info_addr as usize + 0x0C);
                                if h2 != 0 {
                                    platform::call2(
                                        0x8026_7390,
                                        h2,
                                        base_prio.wrapping_add(prio_delta as u32),
                                    );
                                }
                            } else {
                                let h2 = platform::read_u32(cur as usize + 0x74);
                                let base_prio = platform::read_u32(info_addr as usize + 0x0C);
                                if h2 != 0 {
                                    platform::call2(0x8026_7390, h2, base_prio);
                                }
                            }
                        }

                        if (flags & 2) != 0 {
                            let h = platform::read_u32(cur as usize + 0x74);
                            let pan = platform::read_f32(obj as usize + 0x70);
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
    let primary_obj = platform::read_u32(this as usize + 0x10);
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
        let secondary_obj = platform::read_u32(this as usize + 0x20);
        let zero = platform::read_f32(0x8042_D1F4);
        platform::write_f32(secondary_obj as usize + 0xA4, zero);
        platform::write_f32(secondary_obj as usize + 0xA8, zero);
        update_sound_handles(secondary_obj, 0x70);
    } else {
        let secondary_src = platform::read_u32(0x8042_A1A0);
        let secondary_obj = platform::read_u32(this as usize + 0x20);
        let pos2 = platform::GuestLocal::at_frame_unwritten(0x10, [0.0f32; 2]);
        let pos2_addr = pos2.as_mut_ptr() as u32;
        platform::call2(0x8006_A5E0, pos2_addr, secondary_src.wrapping_add(0xAC));
        platform::write_f32(
            secondary_obj as usize + 0xA4,
            platform::read_f32(pos2_addr as usize),
        );
        platform::write_f32(
            secondary_obj as usize + 0xA8,
            platform::read_f32(pos2_addr as usize + 4),
        );
        update_sound_handles(secondary_obj, 0x50);
    }

    let mut node = platform::read_u32(platform::read_u32(0x8042_A1A0) as usize + 0x184);
    while node != 0 {
        if platform::read_u8(node as usize + 0x124) != 0 {
            let p1 = platform::read_u32(node as usize + 0x1CC);
            let p2 = platform::read_u32(p1 as usize + 0x04);
            let slot = platform::read_u8(p2 as usize + 0x151) as u32;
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
        node = platform::read_u32(node as usize + 0x184);
    }

    let key = platform::read_u8(0x8042_A24D) as u32;
    let id = platform::call1(0x800F_D180, key) & 0xFFFF;
    let actor = platform::call2(0x8016_2D50, id, 0);
    if actor != 0 {
        let pos4 = platform::GuestLocal::at_frame_unwritten(0x20, [0.0f32; 2]);
        let pos4_addr = pos4.as_mut_ptr() as u32;
        platform::call2(0x8006_A5E0, pos4_addr, actor.wrapping_add(0xAC));
        let listener = platform::read_u32(this as usize + 0x04);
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
pub unsafe fn fn_801062b0(this: u32) {
    let pts = platform::read_u32(this as usize + 0x04);
    let eq = platform::read_f32(pts as usize) == platform::read_f32(0x8037_7DC8)
        && platform::read_f32(pts as usize + 4) == platform::read_f32(0x8037_7DCC)
        && platform::read_f32(pts as usize + 8) == platform::read_f32(0x8037_7DD0);
    if eq {
        platform::call1(0x8010_68B0, this);
    }

    let mut max_len = platform::read_f32(0x8042_D20C);
    if (platform::read_u32(this as usize + 0x08) as i32) > 1 {
        let mut i: i32 = 1;
        while i < (platform::read_u32(this as usize + 0x08) as i32) {
            let base = platform::read_u32(this as usize + 0x04);
            let p_cur = base.wrapping_add((i as u32).wrapping_mul(12));
            let p_next = base.wrapping_add(((i + 1) as u32).wrapping_mul(12));
            let dx = platform::fsubs(
                platform::read_f32(p_next as usize) as f64,
                platform::read_f32(p_cur as usize) as f64,
            );
            let dy = platform::fsubs(
                platform::read_f32(p_next as usize + 4) as f64,
                platform::read_f32(p_cur as usize + 4) as f64,
            );
            let dz = platform::fsubs(
                platform::read_f32(p_next as usize + 8) as f64,
                platform::read_f32(p_cur as usize + 8) as f64,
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
    platform::write_f32(this as usize + 0x14, zero);
    if (platform::read_u32(this as usize + 0x08) as i32) > 1 {
        let mut seg: i32 = 1;
        while seg < (platform::read_u32(this as usize + 0x08) as i32) {
            let base = platform::read_u32(this as usize + 0x04);
            let max_steps = (platform::read_u32(this as usize + 0x0C) as i32).wrapping_sub(1);
            let p_cur = base.wrapping_add((seg as u32).wrapping_mul(12));
            let p_next = base.wrapping_add(((seg + 1) as u32).wrapping_mul(12));
            let dx = platform::fsubs(
                platform::read_f32(p_next as usize) as f64,
                platform::read_f32(p_cur as usize) as f64,
            );
            let dy = platform::fsubs(
                platform::read_f32(p_next as usize + 4) as f64,
                platform::read_f32(p_cur as usize + 4) as f64,
            );
            let dz = platform::fsubs(
                platform::read_f32(p_next as usize + 8) as f64,
                platform::read_f32(p_cur as usize + 8) as f64,
            );
            let diff = platform::GuestLocal::at_frame(0x20, [dx, dy, dz]);
            let len =
                platform::guest_fn!(0x801C_14C0usize, fn(u32) -> f32)(diff.as_mut_ptr() as u32);
            let ratio = ((len as f64) / (max_len as f64)) as f32;
            let row_off = ((seg - 1) as u32).wrapping_mul(20);
            let row_base0 = platform::read_u32(this as usize).wrapping_add(row_off);
            platform::write_f32(row_base0.wrapping_add(0x0C) as usize, zero);
            let max_steps_f = (max_steps as f64) as f32;
            let row_base1 = platform::read_u32(this as usize).wrapping_add(row_off);
            platform::write_u32(row_base1 as usize, 0);
            let steps = platform::fmuls(max_steps_f as f64, ratio as f64) as i32;
            if steps >= 0 {
                let mut k: i32 = 0;
                while k <= steps {
                    let t = (((k as f64) as f32) as f64 / ((steps as f64) as f32) as f64) as f32;
                    let out_pt = platform::GuestLocal::at_frame_unwritten(0x14, [0.0f32; 3]);
                    let out_addr = out_pt.as_mut_ptr() as u32;
                    let row_ptr = platform::read_u32(this as usize).wrapping_add(row_off);
                    platform::guest_fn!(0x8010_6620usize, fn(u32, u32, u32, f32))(
                        out_addr, this, row_ptr, t,
                    );
                    let pts_arr = platform::read_u32(
                        platform::read_u32(this as usize)
                            .wrapping_add(row_off)
                            .wrapping_add(0x10) as usize,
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
                            platform::read_u32(this as usize)
                                .wrapping_add(row_off)
                                .wrapping_add(0x10) as usize,
                        );
                        let prev = pts_arr2.wrapping_add(((k - 1) as u32).wrapping_mul(12));
                        let cur = pts_arr2.wrapping_add((k as u32).wrapping_mul(12));
                        let sdx = platform::fsubs(
                            platform::read_f32(cur as usize) as f64,
                            platform::read_f32(prev as usize) as f64,
                        );
                        let sdy = platform::fsubs(
                            platform::read_f32(cur as usize + 4) as f64,
                            platform::read_f32(prev as usize + 4) as f64,
                        );
                        let sdz = platform::fsubs(
                            platform::read_f32(cur as usize + 8) as f64,
                            platform::read_f32(prev as usize + 8) as f64,
                        );
                        let seg_diff = platform::GuestLocal::at_frame(0x08, [sdx, sdy, sdz]);
                        let seg_len = platform::guest_fn!(0x801C_14C0usize, fn(u32) -> f32)(
                            seg_diff.as_mut_ptr() as u32,
                        );
                        let row_base = platform::read_u32(this as usize).wrapping_add(row_off);
                        let dist_arr = platform::read_u32(row_base.wrapping_add(0x08) as usize);
                        let dist_slot = dist_arr.wrapping_add(((k - 1) as u32).wrapping_mul(4));
                        platform::write_f32(dist_slot as usize, seg_len);
                        let row_base2 = platform::read_u32(this as usize).wrapping_add(row_off);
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

                    let row_base3 = platform::read_u32(this as usize).wrapping_add(row_off);
                    let cnt = platform::read_u32(row_base3 as usize);
                    platform::write_u32(row_base3 as usize, cnt.wrapping_add(1));
                    k += 1;
                }
            }

            let total = platform::read_f32(this as usize + 0x14);
            let row_len = platform::read_f32(
                platform::read_u32(this as usize)
                    .wrapping_add(row_off)
                    .wrapping_add(0x0C) as usize,
            );
            platform::write_f32(
                this as usize + 0x14,
                platform::fadds(total as f64, row_len as f64),
            );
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
pub unsafe fn fn_80118a20(this: u32, kind: u32, mtx_holder: u32, node_arg: u32) {
    let node = platform::call1(0x8023_B300, node_arg);
    let name_off = platform::read_u32(node as usize + 0x08);
    let name = if name_off != 0 {
        node.wrapping_add(name_off)
    } else {
        0
    };

    if platform::call3(0x802D_F098, name, 0x8042_931C, 6) == 0 {
        let mtx = platform::GuestLocal::at_frame_unwritten(0xA8, [0.0f32; 12]);
        let mtx_addr = mtx.as_mut_ptr() as u32;
        platform::call2(0x801C_0500, platform::read_u32(mtx_holder as usize), mtx_addr);

        let bg_mgr = platform::read_u32(0x8042_9E00);
        let tx = platform::read_f32(mtx_addr as usize + 0x0C);
        let half_w = platform::fmuls(
            platform::read_f32(0x8042_D470) as f64,
            platform::read_f32(bg_mgr as usize + 0x40) as f64,
        );
        let center_x = platform::fadds(
            platform::read_f32(bg_mgr as usize + 0x38) as f64,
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

        let ch = platform::read_u8(name as usize + 6) as i8;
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

        let ch = platform::read_u8(name as usize + 6) as i8;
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
            platform::call3(
                0x8011_89E0,
                tmp_addr,
                platform::read_u32(this as usize + 0x04),
                idx,
            );
            vec[0] = platform::read_f32(tmp_addr as usize);
            vec[1] = platform::read_f32(tmp_addr as usize + 4);
            vec[2] = platform::read_f32(tmp_addr as usize + 8);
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
pub unsafe fn fn_8011e720(ap_this: u32, ap_other: u32) {
    let self_actor = platform::read_u32(ap_this as usize + 0x04);
    let other_actor = platform::read_u32(ap_other as usize + 0x04);
    let x_self = platform::read_f32(self_actor as usize + 0xAC);
    let x_other = platform::read_f32(other_actor as usize + 0xAC);
    let dir: u32 = if x_self <= x_other { 1 } else { 0 };
    let other_id = platform::read_u16(other_actor as usize + 0x08) as u32;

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

    let busy = if platform::read_u32(self_actor as usize + 0x60C) != 0 {
        true
    } else {
        let p = platform::read_u32(self_actor as usize + 0x61C);
        p != 0 && platform::read_u32(p as usize + 0x18) != 0
    };
    if busy {
        return;
    }

    let other_cat = platform::read_u8(ap_other as usize + 0x2D) as u32;
    let other_flags = if other_cat == 4 {
        platform::call3(0x8011_EB00, self_actor, dir, 0xFFFF_FFFF);
        platform::write_u8(
            ap_this as usize + 0xA1,
            platform::read_u8(ap_this as usize + 0xA1) | 0x02,
        );
        return;
    } else {
        let flags = platform::read_u16(ap_other as usize + 0x38);
        if (flags & 0x0200) != 0 {
            platform::call3(0x8011_EB00, self_actor, dir, 0xFFFF_FFFF);
            platform::write_u8(
                ap_this as usize + 0xA1,
                platform::read_u8(ap_this as usize + 0xA1) | 0x02,
            );
            return;
        }
        flags
    };

    if platform::read_u8(ap_this as usize + 0x2D) == 9
        && ((other_flags & 0x0100) != 0 || platform::read_u8(ap_other as usize + 0x2C) == 4)
    {
        let vtbl = platform::read_u32(self_actor as usize + 0x60);
        let res_ptr = platform::call1(platform::read_u32(vtbl as usize + 0x6C) as usize, self_actor);
        let val = (platform::read_u8(res_ptr as usize) as i8) as i32 as u32;
        platform::call3(0x8011_EB00, self_actor, dir, val);
        platform::write_u8(
            ap_this as usize + 0xA1,
            platform::read_u8(ap_this as usize + 0xA1) | 0x02,
        );
        return;
    }

    if (platform::read_u32(self_actor as usize + 0x608) & 1) == 0 {
        return;
    }

    if (other_cat.wrapping_add(237) & 0xFF) <= 1 {
        platform::call3(0x8011_D100, self_actor, dir, other_actor);
        platform::write_u8(
            ap_this as usize + 0xA1,
            platform::read_u8(ap_this as usize + 0xA1) | 0x02,
        );
        return;
    }

    if other_cat == 9 {
        if platform::call2(0x8006_5FC0, other_actor, 0) != 0 {
            return;
        }
        if platform::read_u8(other_actor as usize + 0x38C) == 3
            && (platform::read_u32(other_actor as usize + 0x4FC) & 1) != 0
        {
            return;
        }
        platform::call3(0x8011_D100, self_actor, dir, other_actor);
        platform::write_u8(
            ap_this as usize + 0xA1,
            platform::read_u8(ap_this as usize + 0xA1) | 0x02,
        );
        return;
    }

    let st = platform::read_u8(other_actor as usize + 0x38C);
    if st != 3 && st != 0 {
        return;
    }

    if platform::read_u8(ap_other as usize + 0x2C) == 7 {
        platform::call3(0x8011_EB00, self_actor, dir, 0xFFFF_FFFF);
        platform::write_u8(
            ap_this as usize + 0xA1,
            platform::read_u8(ap_this as usize + 0xA1) | 0x02,
        );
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
    if (platform::read_u32(ap_other as usize + 0x34) & 0x0200) == 0 {
        return;
    }
    if platform::read_u16(other_actor as usize + 0x08) == 0x11F {
        return;
    }

    let vtbl3 = platform::read_u32(self_actor as usize + 0x60);
    let res_ptr = platform::call1(platform::read_u32(vtbl3 as usize + 0x6C) as usize, self_actor);
    let val = (platform::read_u8(res_ptr as usize) as i8) as i32 as u32;
    platform::call3(0x8011_EB00, self_actor, dir, val);
    platform::write_u8(
        ap_this as usize + 0xA1,
        platform::read_u8(ap_this as usize + 0xA1) | 0x02,
    );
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
///   ([`crate::boot::init_tables::fn_80105f40`]). No frame is built, so the
///   branch keeps the caller's LR and every register it does not write.
/// - Table: the data word at `0x80321BA0` is the only reference - a full-image
///   scan finds no `b`/`bl`/`bc` to `0x80105F30` in `main.dol`, and the word pair
///   `7CA50734 480942BC` occurs once in the image. The word is slot 10 of the
///   14-word world-map cue-object method run whose slot 0 is the deleting
///   destructor `0x80104050` (its doc names it "slot 0 of the 14-word run at
///   `0x80321B78`"), i.e. `+0x28` from `0x80321B78` and `+0x40` from the
///   `0x80321B60` word that
///   [`crate::game::worldmap::fn_80103e40`] installs at `+0x00` of the effect
///   pool. Slots 1..5 of the same run are the shared forwarders
///   `0x802755D0`/`0x80275610`/`0x80275590`/`0x802755B0`/`0x80197570`
///   documented in `audio::seq`/`audio::ax`; slot 12 is
///   [`crate::audio::ax::fn_8019a490`] and slot 13 is its sibling
///   [`crate::audio::ax::fn_8019a580`].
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
pub unsafe fn fn_80105f30(this: usize, id: u32, param_3: u32, param_4: u32) -> u32 {
    let narrowed = (param_3 as u16 as i16 as i32) as u32;
    platform::call4(0x8019_A1F0, this as u32, id, narrowed, param_4)
}
