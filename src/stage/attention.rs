//! `dAttention_c`: 5 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DAttention, MVec3};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x800690F0 - second constructor: vtable at +0x00 and a singleton latch
// ---------------------------------------------------------------------------

/// Installs the `0x8030F010` vtable at `+0x00` and publishes the object at
/// `0x80429D50`.
///
/// The vtable at offset `0` (rather than `+0x10` as in [`d_heap_allocator_construct`]) makes
/// this the root of a second, smaller class; the SDA word it stores is the only
/// thing that keeps the object reachable.
///
/// # Original
/// - Ghidra: `FUN_800690f0` at `0x800690F0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800690f0_FUN_800690f0.c`
/// - observed: `bclr 20,0` at `0x80069100` right after the `stw` at
///   `0x800690FC`, so the 20-byte `functions.tsv` size is the real extent
///   (`0x80069104` is padding up to `0x80069110`).
/// - observed: `lis r4,0x8031; addi r4,r4,-4080` = `0x8030F010` and
///   `stw r3,-0x5930(r13)` = `0x80429D50`.
///
/// # Arguments
/// - `this`: new object; `+0x00` must be writable.
///
/// # Returns
/// Nothing; `r3` is only incidentally still `this`.
///
/// # Side effects
/// Two stores, one of them in the SDA.
///
/// # Safety
/// `this` must point at four writable bytes.
///
/// # Confidence
/// high - two constant-producing instructions and two stores.
pub unsafe fn d_attention_construct(this: usize) {
    DAttention::at(this).set_unk_0(VTABLE_8030F010_F);
    platform::write_u32(SINGLETON_80429D50_F, this as u32);
}

// ---------------------------------------------------------------------------
// 0x80069110 - release an object when asked, and return it
// ---------------------------------------------------------------------------

/// Frees `this` when it is non-null and `count` is positive, then returns it.
///
/// This is the shorter twin of [`d_heap_allocator_destroy`]: no base reset, just the
/// allocator call. Every call site ignores the result, which is the `mr r3,r31`
/// the compiler emits for a `return this` tail.
///
/// # Original
/// - Ghidra: `FUN_80069110` at `0x80069110` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069110_FUN_80069110.c`
/// - observed: `bclr 20,0` at `0x8006914C`, so the 64-byte `functions.tsv` size
///   is the real extent.
/// - observed: the count test is `cmpi cr0,r4,0` + `bc 4,1`, i.e. "skip when
///   `count <= 0`".
///
/// # Arguments
/// - `this`: object to free; `0` skips everything.
/// - `count`: signed; a positive value frees `this`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// At most one `0x802B9280(this)`.
///
/// # Safety
/// `this` must be a heap object accepted by the allocator.
///
/// # Confidence
/// high - both guards, the single call and the returned register are literal.
pub unsafe fn d_attention_destruct(this: usize, count: i32) -> usize {
    if this != 0 && count > 0 {
        platform::call1(FN_802B9280_D, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80069240 - append one word to a ten-entry list
// ---------------------------------------------------------------------------

/// Appends `value` to the ten-entry word list at `this + 8`.
///
/// `this + 4` is the count; the guard `count < 10` comes from the `bclr 4,0`
/// that returns when `count >= 10`, so a full list silently drops the value.
/// The slot index is `count * 4`, the count is re-read after the store and then
/// incremented, exactly as the instruction stream does.
///
/// # Original
/// - Ghidra: `FUN_80069240` at `0x80069240` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069240_FUN_80069240.c`
/// - observed: `bclr 4,0` at `0x80069248` is the early return and
///   `bclr 20,0` at `0x80069264` the normal one, so the 40-byte
///   `functions.tsv` size is the real extent.
/// - observed: `rlwinm r0,r0,2,0,29` is `count * 4` and the store is
///   `stw r4,0x8(r5)` with `r5 = this + count * 4`.
///
/// # Arguments
/// - `this`: object with the count at `+4` and ten slots from `+8`.
/// - `value`: word to append.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One slot store and one count store, or nothing when the list is full.
///
/// # Safety
/// `this + 4` must be readable and `this + 8 + 4 * count` writable.
///
/// # Confidence
/// high - six instructions, all literal.
pub unsafe fn d_attention_entry(this: usize, value: u32) {
    let attention = DAttention::at(this);
    let count = attention.unk_4();
    if count >= 10 {
        return;
    }
    crate::game::layouts::RecDAttentionEntryThis::at(this as usize).set_targets((count as usize), value);
    let current = attention.unk_4();
    attention.set_unk_4(current.wrapping_add(1));
}

// ---------------------------------------------------------------------------
// 0x80069270 - nearest actor of up to ten candidate ids
// ---------------------------------------------------------------------------

/// Returns the nearest of up to ten candidate actors, measured on the x/y plane.
///
/// The ten ids live at `this + 0x30 .. this + 0x54` and each is resolved with
/// `0x80162D00`. An actor is skipped when it resolves to `0` or when bit `3` of
/// its `+0x120` word is clear.
///
/// For a surviving actor:
/// * `bias = 0x802EF398[actor + 0x380]`;
/// * two calls to the class slot `+0x70` fill two eight-byte result blocks; the
///   x of the first is used and the y of the second;
/// * `dx = first.x - origin[0]` and `dy = second.y - origin[1]`.
///
/// The winner is chosen with the original's two-level comparison: the first
/// candidate is accepted when `bias < 0.0` (unconditionally) or when
/// `bias > dxÂ² + dyÂ²`; from the second candidate on, the strictly smaller
/// squared distance wins, so ties keep the earlier id.
///
/// `_near` is unused: the original's `f30` is the `bias` table value
/// (`lfsx f30,r31,r0` at `0x800692F4`), kept only for the adapter's signature.
///
/// # Original
/// - Ghidra: `FUN_80069270` at `0x80069270` (360 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80069270_FUN_80069270.c`
/// - observed: `bclr 20,0` at `0x800693D4`, so the 360-byte `functions.tsv` size
///   is the real extent; `bl 0x802DCD70` at `0x80069298` and
///   `bl 0x802DCDBC` at `0x800693C4` are the save/restore prologue pair.
/// - observed: the loop is `i < 10` (`cmpli cr7,r27,10`) and walks the id array
///   with `addi r29,r29,4`; the selected actor is kept in `r28` and returned by
///   `mr r3,r28` at `0x800693A8`.
/// - observed: `lfs f29,r2-0x7498` = `0x8042BBE8` = `-1.0f` (sentinel) and
///   `lfs f31,r2-0x7494` = `0x8042BBEC` = `0.0f` (pivot).
/// - observed: `lfsx f0,r31,r0` with `r31 = 0x802EF398` and `r0 = [+0x380]*4`.
///
/// # Arguments
/// - `this`: object whose `+0x30..+0x57` hold ten actor ids.
/// - `origin`: three readable floats; `[0]` and `[1]` are used.
/// - `_near`: unused (see above).
///
/// # Returns
/// The winning actor, or `0` when none qualified.
///
/// # Side effects
/// Up to ten `0x80162D00` lookups and up to twenty class-slot calls; no stores.
///
/// # Safety
/// `this` must be readable through `+0x57`, `origin` through `+0x0B`, every
/// resolved actor must have a live `+0x60` vtable, and `near` must stand in for
/// the register the original reads.
///
/// # Confidence
/// medium - the loop bound, filters, table lookup, offsets, comparisons and
/// return are literal; the role of `f30` is observed (never written) rather than
/// inferred from a reported signature, and the slot `+0x70` result is described
/// only as the two singles the body consumes.
pub unsafe fn d_attention_search(this: usize, origin: usize, _near: f32) -> usize {
    let sentinel = platform::read_f32(F_8042BBE8_F);
    let pivot = platform::read_f32(F_8042BBEC_F);
    let mut best = 0usize;
    let mut best_distance = sentinel;

    let mut index = 0u32;
    while index < 10 {
        let id = crate::game::layouts::RecDAttentionSearchThis::at(this as usize).unk_30((index as usize));
        let actor = platform::call1(FN_80162D00_F, id) as usize;
        if actor != 0 && (DAttention::at(actor as usize).unk_120() & 8) != 0 {
            let slot = DAttention::at(actor as usize).unk_380() as usize;
            let bias = crate::game::layouts::GlbOffsetTable802ef398FAt802ef398::at(OFFSET_TABLE_802EF398_F as usize).unk_0(slot);

            let mut first = crate::platform::GuestLocal::new( [0f32; 2]);
            let mut second = crate::platform::GuestLocal::new( [0f32; 2]);
            call_actor_pos_F(actor, first.as_mut_ptr());
            call_actor_pos_F(actor, second.as_mut_ptr());

            // observed 0x80069318..0x80069330: x and y both subtract the
            // origin (`lfs f0,0(r26)`, `lfs f2,4(r26)`); `f30` is the table
            // value (`lfsx f30,r31,r0` at 0x800692F4), the first candidate's
            // limit.
            let dx = first[0] - MVec3::at(origin).x();
            let dy = second[1] - MVec3::at(origin).y();
            let distance = dx * dx + dy * dy;

            if best_distance < pivot {
                // observed: first candidate - the bias decides.
                if bias < pivot || bias > distance {
                    best = actor;
                    best_distance = distance;
                }
            } else if best_distance > distance {
                best = actor;
                best_distance = distance;
            }
        }
        index += 1;
    }
    best
}

// ---------------------------------------------------------------------------
// 0x800693E0 - nearest non-self player within 256 units
// ---------------------------------------------------------------------------

/// Returns the nearest of the four player slots that is not excluded, carries
/// no event flag `0x53`, and lies within `65536.0f` squared x/y distance of an
/// origin.
///
/// Unlike its sibling [`d_attention_search`], which resolves ids through
/// `0x80162D00`, this query walks the slot table with `0x8005F900(slot)` and
/// filters on three tests:
///
/// 1. the actor is non-zero and differs from the excluded argument;
/// 2. `0x8004DD00(actor)` is zero;
/// 3. `0x80056CF0(actor, 0x53)` is zero (event flag `0x53` clear).
///
/// The distance is the squared dx/dy pair, and the winner is the *nearest*: the
/// `fcmpu` at `0x800694B0` is merged with `cror 2,0,2` into "`distance <=
/// bound`" and the following `bc 4,2` leaves the update when that is false, so
/// the bound shrinks monotonically from `65536.0f`.
///
/// # Original
/// - Ghidra: `FUN_800693e0` at `0x800693E0` (276 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800693e0_FUN_800693e0.c`
/// - observed: `bclr 20,0` at `0x800694F0`, so the 276-byte `functions.tsv` size
///   is the real extent (`0x800694F4..0x80069500` is padding). The
///   `bl 0x802DCD74` at `0x800693F8` and the `bl 0x802DCDC0` at `0x800694E0`
///   are the `__savegprlr`/`__restgprlr` prologue pair and carry no arguments.
/// - observed: the export's `ldexpf`/`CONCAT` prologue is Ghidra's model of the
///   `psq_st f31,0x48(r1)` save at `0x800693F4`; the body saves one single
///   accumulator and does no scaling arithmetic.
/// - observed: `lfs r31,0xffff8b70(r2)` = `0x8042BBF0` = `65536.0f`; the loop
///   is `i < 4` (`cmpi cr0,29,r29,4` + `bc 12,0` at `0x800694CC`) and the
///   winner is returned by `mr r3,r30` at `0x800694D4`.
/// - observed: both position calls go through `actor + 0x60`'s slot `+0x70`
///   (`lwz r12,0x60(r31)` / `lwz r12,0x70(r12)` at `0x80069438` and
///   `0x80069450`), the same pair [`call_actor_pos_F`] models.
/// - observed: the export keeps `iVar5 = iVar2` inside the distance test but
///   prints `dVar6 <= dVar7`; the raw `fcmpu cr0,f0,f31` + `cror 2,0,2` +
///   `bc 4,2` triple confirms `<=` and the *nearest* reading.
///
/// # Arguments
/// - `_unused`: `r3`; the body overwrites it with the position buffer before
///   every call and never reads the incoming value.
/// - `exclude`: actor to skip, typically the querying player itself.
/// - `origin`: two readable floats; `+0x00` is x and `+0x04` is y.
///
/// # Returns
/// The winning actor, or `0` when none qualified.
///
/// # Side effects
/// Four `0x8005F900` slot lookups, up to four `0x8004DD00` and
/// `0x80056CF0` tests, and up to eight class-slot `+0x70` calls; no stores.
///
/// # Safety
/// Every non-zero actor returned by `0x8005F900` must have a live `+0x60`
/// vtable, `origin` must be readable for eight bytes, and the vtable slot must
/// accept an eight-byte output buffer.
///
/// # Confidence
/// high - the loop bound, all three filters, both position calls, the offsets,
/// the `65536.0f` ceiling and the `<=` direction are literal in the
/// instruction stream; only the role of the excluded argument is inferred from
/// its single call site in [`da_pl_base_calc_head_attention_angle`], where it is the querying player.
pub unsafe fn d_attention_search_player(_unused: u32, exclude: usize, origin: usize) -> usize {
    let mut best = 0usize;
    let mut bound = read_f32(W213A_CEILING_8042BBF0_A);

    let mut slot = 0usize;
    while slot < 4 {
        let actor = da_py_mng_get_player(slot) as usize;
        if actor != 0 && actor != exclude && crate::platform::in_frame(0x8004_DD00, || da_pl_base_is_demo(actor)) == 0 {
            let mut first = crate::platform::GuestLocal::new( [0f32; 2]);
            let mut second = crate::platform::GuestLocal::new( [0f32; 2]);
            call_actor_pos_F(actor, first.as_mut_ptr());
            call_actor_pos_F(actor, second.as_mut_ptr());

            let dx = first[0] - MVec3::at(origin).x();
            let dy = second[1] - MVec3::at(origin).y();

            if da_pl_base_is_status(actor, 0x53) == 0 {
                let distance = dx * dx + dy * dy;
                if distance <= bound {
                    best = actor;
                    bound = distance;
                }
            }
        }
        slot += 1;
    }
    best
}
