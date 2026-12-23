//! `dBaseActor_c`: 25 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8006C6D0 - the derived-class constructor
// ---------------------------------------------------------------------------

/// Constructs the derived class in place and returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8006c6d0` at `0x8006C6D0` (280 bytes)
/// - Symbol: `dBaseActor_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8006c6d0_FUN_8006c6d0.c`
/// - Prologue 20 bytes at `0x8006C6D0`, `blr` at `0x8006C7E4`; real extent
///   `0x118` = 280 bytes, matching the tsv.
///
/// # Arguments
/// - `this`: storage for the object. `+0x08` is read as the `u16` id that
///   indexes the descriptor table.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// - `0x8006C420(this)` (base constructor: installs `0x8030F1D8`, sets
///   `+0x64 = 0`, `+0x68 = vtable[0x4C](this)`, `+0x6C = 0x801017B0(id)`).
/// - Installs the derived vtable `0x8030F228` at `+0x60`.
/// - Builds the intrusive list node `{0, 0, this}` at `+0x70..+0x78` and
///   pushes it onto the SDA list `0x80429DA0` via `0x80160FE0`.
/// - Copies `*(0x80429D98)[0..3]` into `+0xAC..+0xB4` and again into
///   `+0xB8..+0xC0`, and `*(0x80429D9C)[0..3]` into `+0x100..+0x104` and
///   again into `+0x106..+0x10A`, when those SDA pointers are non-null. The
///   SDA pointer is reloaded between the two copies, exactly as in the image.
/// - Sets the byte `+0x124 = 1`, the three `float`s at `+0xD0` to `0.0f` and
///   the three at `+0xDC` to `1.0f`.
/// - Stores `moduledescriptor[id] + 8` at `+0x120`.
///
/// # Safety
/// `this` must be at least `0x125` bytes and writable; the SDA list and the
/// descriptor table must be live when the corresponding branches run.
///
/// # Confidence
/// high - every store offset, SDA address and branch is literal. The field
/// meanings (position pair, angle pair, behaviour word) are `// inferred:`
/// from the way the later `0x8006C8F0`/`0x8006C980` slab reads them.
pub unsafe fn fn_8006c6d0(this: usize) -> usize {
    let actor = DBaseActor { addr: this as u32 };
    platform::call1(W213F_FN_8006_C420, this as u32);
    platform::write_u32(this + DBaseActor::OFFSET_VPTR, W213F_VTABLE_8030F228);
    // The actor-list node: empty links, owned by this actor.
    actor.set_actor_link_prev(0);
    actor.set_actor_link_next(0);
    actor.set_actor_link_owner(this as u32);
    platform::call2(
        LIST_PUSH_80160FE0_F,
        W213F_SDA_LIST_80429DA0 as u32,
        actor.addr + DBaseActor::OFFSET_ACTOR_LINK_PREV as u32,
    );

    // The spawn position (`pos` and `prev_pos`) and angles (`angle` and
    // `move_angle`) come from the SDA pointers the spawner sets.
    let position = platform::read_u32(W213F_SDA_POS_80429D98) as usize;
    if position != 0 {
        actor.pos().set_x(read_f32(position));
        actor.pos().set_y(read_f32(position + 4));
        actor.pos().set_z(read_f32(position + 8));
        // observed: the SDA pointer is reloaded before the second triplet.
        let position = platform::read_u32(W213F_SDA_POS_80429D98) as usize;
        actor.prev_pos().set_x(read_f32(position));
        actor.prev_pos().set_y(read_f32(position + 4));
        actor.prev_pos().set_z(read_f32(position + 8));
    }

    let angles = platform::read_u32(W213F_SDA_ANGLE_80429D9C) as usize;
    if angles != 0 {
        // observed: `lha` sign-extends into `r0` and `sth` truncates it again,
        // so the raw halfword is what lands in the object.
        actor.angle().set_x(platform::read_u16(angles) as i16);
        actor.angle().set_y(platform::read_u16(angles + 2) as i16);
        actor.angle().set_z(platform::read_u16(angles + 4) as i16);
        let angles = platform::read_u32(W213F_SDA_ANGLE_80429D9C) as usize;
        actor.move_angle().set_x(platform::read_u16(angles) as i16);
        actor.move_angle().set_y(platform::read_u16(angles + 2) as i16);
        actor.move_angle().set_z(platform::read_u16(angles + 4) as i16);
    }

    let zero = read_f32(W213F_F32_ZERO_8042BC30);
    let one = read_f32(W213F_F32_ONE_8042BC34);
    actor.set_draw_enabled(true);
    actor.center_offset().set_x(zero);
    actor.center_offset().set_y(zero);
    actor.center_offset().set_z(zero);
    actor.scale().set_x(one);
    actor.scale().set_y(one);
    actor.scale().set_z(one);

    // `flags_120` is word `+0x08` of the profile's descriptor.
    let profile = actor.as_d_base().as_f_base().profile_name() as usize;
    let table = platform::read_u32(W213F_DESC_TABLE_8042A3B8) as usize;
    let entry = platform::read_u32(table + profile * 4) as usize;
    actor.set_flags_120(platform::read_u32(entry + 0x08));

    this
}

// ---------------------------------------------------------------------------
// 0x8006C7F0 - the derived-class destructor (vtable slot +0x48)
// ---------------------------------------------------------------------------

/// Tears the object down and returns it, freeing it when `mode > 0`.
///
/// # Original
/// - Ghidra: `FUN_8006c7f0` at `0x8006C7F0` (116 bytes)
/// - Symbol: `dBaseActor_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8006c7f0_FUN_8006c7f0.c`
/// - Prologue 20 bytes at `0x8006C7F0`, `blr` at `0x8006C860`; real extent
///   `0x74` = 116 bytes, matching the tsv. It is `vtable + 0x48` of
///   `0x8030F228`.
///
/// # Arguments
/// - `this`: object to destroy; a null pointer skips every step.
/// - `mode`: signed delete flag; `> 0` frees the block.
///
/// # Returns
/// `this`, unchanged (including after the free).
///
/// # Side effects
/// When `this != 0`: restore the derived vtable at `+0x60`, unlink the
/// `+0x70` node from the SDA list `0x80429DA0` (`0x80160F60`), run the base
/// teardown `0x8006C490(this, 0)`, and, for `mode > 0`, free the block with
/// `0x80162920`.
///
/// # Safety
/// `this` must be 0 or a live instance of the family; after a `mode > 0` call
/// the pointer is dangling, exactly as in the original.
///
/// # Confidence
/// high - every branch, call and store is literal; only the meaning of `mode`
/// is conventional (the usual `(this, flags)` deleting destructor shape).
pub unsafe fn fn_8006c7f0(this: usize, mode: i32) -> usize {
    if this != 0 {
        platform::write_u32(this + DBaseActor::OFFSET_VPTR, W213F_VTABLE_8030F228);
        platform::call2(
            W213F_FN_8016_0F60,
            W213F_SDA_LIST_80429DA0 as u32,
            (this + 0x70) as u32,
        );
        platform::call2(W213F_FN_8006_C490, this as u32, 0);
        if mode > 0 {
            platform::call1(W72_HEAP_FREE_80162920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8006C870 - derived override of the base "is active" slot (+0xC)
// ---------------------------------------------------------------------------

/// Returns `1` when `0x8006C540()` is non-zero, `0` otherwise.
///
/// # Original
/// - Ghidra: `FUN_8006c870` at `0x8006C870` (44 bytes)
/// - Symbol: `dBaseActor_c::preCreate()`
/// - Evidence: `work/ghidra/main-gb/export/8006c870_FUN_8006c870.c`
/// - Prologue 12 bytes at `0x8006C870`, `blr` at `0x8006C898`; real extent
///   `0x2C` = 44 bytes, matching the tsv. The word at `0x8006C880` decodes as
///   `neg r0,r3` (`0x7C0300D0`, XO 104), which is why the raw disassembler
///   prints an unnamed `X31_104` mnemonic.
///
/// # Arguments
/// None.
///
/// # Returns
/// The sign bit of `(-v | v)` where `v = 0x8006C540()`; `0x8006C540` itself
/// returns `0` or `1`, so this is exactly "the base predicate is true".
///
/// # Side effects
/// One call to `0x8006C540`, which in turn calls `0x80161D90()`.
///
/// # Safety
/// None beyond the base predicate's own preconditions (`r3` is not read).
///
/// # Confidence
/// high - the negation/extract idiom is the standard boolean fold and the
/// constant-folded operand order is literal.
pub unsafe fn fn_8006c870() -> u32 {
    let value = call0_u32(W213F_FN_8006_C540);
    (value.wrapping_neg() | value) >> 31
}

// ---------------------------------------------------------------------------
// 0x8006C8A0 - derived vtable slot +0x10
// ---------------------------------------------------------------------------

/// Four-byte branch to `0x8006C570`, which is itself a four-byte branch to
/// `0x80161DA0`. Both argument registers pass through unchanged.
///
/// # Original
/// - Ghidra: thunk_FUN_80161da0 at 0x8006C8A0 (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c8a0_thunk_FUN_80161da0.c`
/// - observed: the single word `0x4BFFFCD0` is `b 0x8006C570` - `LI` =
///   `0x03FFFCD0` (bit 25 set, so `-0x330`), and `0x8006C8A0 - 0x330 =
///   0x8006C570` - followed by twelve zero bytes up to the next entry at
///   `0x8006C8B0`. The chain established by wave 211 lane B is therefore
///   `0x8006C8A0 -> 0x8006C570 -> 0x80161DA0`, and this body occupies slot
///   `+0x10` of `0x8030F228` (`0x8030F238` holds `0x8006C8A0`).
///
/// # Arguments
/// - `this`: object handed to the two-stage handler.
/// - `stage`: `1` or `2`; any other value makes `0x80161DA0` return at once.
///
/// # Returns
/// Nothing; both hops are `void`.
///
/// # Side effects
/// Those of [`fn_8006c570`]: for `stage == 2` two record copies from the
/// `0x80377A20` / `0x80377A34` / `0x80377A48` tables into `this + 0x24` and
/// `this + 0x34` plus one of the bytes `+0x0C` / `+0x0A`; for `stage == 1` a
/// `0x80162510(this)` call.
///
/// # Safety
/// `this` must satisfy `0x80161DA0`'s contract (`+0x24`/`+0x34` writable when
/// `stage == 2`).
///
/// # Confidence
/// high - 4 bytes is exactly one `b`, the target was recomputed from the word,
/// and the target is already translated as [`fn_8006c570`].
///
/// Symbol: `dBaseActor_c::postCreate(fBase_c::MAIN_STATE_e)`
pub unsafe fn fn_8006c8a0(this: usize, stage: u32) {
    fn_8006c570(this, stage);
}

// ---------------------------------------------------------------------------
// 0x8006C8B0 - derived vtable slot +0x18
// ---------------------------------------------------------------------------

/// Returns the boolean form of `0x8006C580(this)`, i.e. `1` when the base
/// "object is finished" predicate is non-zero.
///
/// # Original
/// - Ghidra: FUN_8006c8b0 at 0x8006C8B0 (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c8b0_FUN_8006c8b0.c`
/// - Prologue 12 bytes at `0x8006C8B0` (`stwu`/`mfspr`/`stw`), `blr` at
///   `0x8006C8D8`; real extent `0x2C` = 44 bytes, matching the tsv.
/// - observed: `0x8006C8BC: bl 0x8006C580` with `r3` untouched since entry
///   (Ghidra prints the call argument-less), then `neg r0,r3`
///   (`0x7C0300D0`, the unnamed `X31_104` mnemonic), `or r0,r0,r3` and
///   `rlwinm r3,r0,1,31,31`.
///
/// # Arguments
/// - `this`: object forwarded to the base predicate in `r3`.
///
/// # Returns
/// The sign bit of `(-v | v)` where `v = fn_8006c580(this)`. That predicate
/// already returns only `0` or `1`, so the fold is exactly `v != 0`.
///
/// # Side effects
/// One call to [`fn_8006c580`], which reads `+0x50` and calls `0x80161EF0` /
/// `0x801625B0`.
///
/// # Safety
/// `this + 0x50` must be readable and the object live.
///
/// # Confidence
/// high - the pass-through of `r3`, the call and the three-instruction fold are
/// literal.
///
/// Symbol: `dBaseActor_c::preDelete()`
pub unsafe fn fn_8006c8b0(this: usize) -> u32 {
    let value = fn_8006c580(this);
    (value.wrapping_neg() | value) >> 31
}

// ---------------------------------------------------------------------------
// 0x8006C8E0 - postDelete: forwards to the dBase_c one
// ---------------------------------------------------------------------------

/// `dBaseActor_c::postDelete`: the class adds nothing; it is
/// `dBase_c::postDelete` ([`fn_8006c5b0`]) with the same `this` and state.
///
/// # Original
/// - `0x8006C8E0`, one word: `4BFFFCD0` = `b 0x8006C5B0` (r3/r4 untouched).
///
/// # Arguments
/// - `this`: the actor, passed on in `r3`.
/// - `mode`: the `fBase_c::MAIN_STATE_e` result, passed on in `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Those of [`fn_8006c5b0`] (for `mode == 2` the object is unlinked and freed).
///
/// # Safety
/// As [`fn_8006c5b0`].
///
/// # Confidence
/// high - a single tail branch with both argument registers unchanged.
///
/// Symbol: `dBaseActor_c::postDelete(fBase_c::MAIN_STATE_e)`
pub unsafe fn fn_8006c8e0(this: usize, mode: u32) {
    crate::actors::base::d_base::fn_8006c5b0(this, mode);
}

// ---------------------------------------------------------------------------
// 0x8006C8F0 - derived vtable slot +0x24
// ---------------------------------------------------------------------------

/// "The base predicate holds and the layout object's two state words are
/// neither `1` nor `5`".
///
/// # Original
/// - Ghidra: FUN_8006c8f0 at 0x8006C8F0 (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c8f0_FUN_8006c8f0.c`
/// - Prologue 12 bytes at `0x8006C8F0`, `blr` at `0x8006C97C`; real extent
///   `0x90` = 144 bytes, matching the tsv.
/// - observed: `0x8006C8FC: bl 0x8006C5C0` (again with `r3` live, so the
///   callee's trailing `0x801620E0(this)` result is what `cmpi cr0,3,r3,0`
///   tests at `0x8006C900`); `0x8006C910: bl 0x80107F10`;
///   `0x8006C914: lwz r6,0xC(r3)`; `0x8006C928: lwz r0,0x8(r3)`;
///   the second test at `0x8006C940..0x8006C954` compares the same two words
///   with `5`; `0x8006C968: cntlzw r0,r5` then
///   `0x8006C96C: rlwinm r3,r0,27,5,31` (`clz >> 5`).
///
/// # Arguments
/// - `this`: object forwarded to the slot `+0x4C` dispatch and the base
///   predicate.
///
/// # Returns
/// `1` when [`fn_8006c5c0`]'s trailing predicate is non-zero *and* neither
/// `*(i32 *)(layout + 0x0C)` nor `*(i32 *)(layout + 0x08)` equals `1` or `5`;
/// `0` otherwise. When the predicate is zero the image skips the layout read
/// entirely.
///
/// # Side effects
/// - `vtable[+0x4C](this)` (`0x8006C660` for both tables of this family, the
///   class-descriptor getter) and `0x801620E0(this)`, both through
///   [`fn_8006c5c0`] (`0x8006C8FC: bl 0x8006C5C0`).
/// - `0x80107F10()`, the layout-object getter `*(u32 *)(r13 - 0x53D4)`.
///
/// # Safety
/// `this + 0x60` must hold a live vtable, `this` must satisfy the predicate's
/// `+0xB`/`+0xF` preconditions, and the layout object must be non-null with
/// `+0x08`/`+0x0C` readable.
///
/// # Confidence
/// high - every load offset, immediate, branch and the `cntlzw`/`rlwinm` fold
/// are literal.
///
/// Symbol: `dBaseActor_c::preExecute()`
pub unsafe fn fn_8006c8f0(this: usize) -> u32 {
    // `0x8006C5C0`'s own body; its result stays in `r3` for the gate below.
    let gate = fn_8006c5c0(this);
    if gate == 0 {
        return 0;
    }

    let layout = call0_r_A(W213A_FN_80107F10_A) as usize;
    let second = platform::read_u32(layout + 0x0C) as i32;
    let first = platform::read_u32(layout + 0x08) as i32;

    // `r5` starts at 1 and is cleared only when `first` and `second` match
    // neither `1` nor `5`.
    let mut flag: u32 = 1;
    if first != 1 && second != 1 {
        flag = 0;
        if first == 5 || second == 5 {
            flag = 1;
        }
    }
    flag.leading_zeros() >> 5
}

// ---------------------------------------------------------------------------
// 0x8006C980 - derived vtable slot +0x28
// ---------------------------------------------------------------------------

/// Latches the position delta into `+0xC4..+0xCC` and the position into
/// `+0xB8..+0xC0` for stage `2`, then runs the empty
/// `0x80162110` hook.
///
/// # Original
/// - Ghidra: FUN_8006c980 at 0x8006C980 (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c980_FUN_8006c980.c`
/// - Prologue 12 bytes at `0x8006C980`, `blr` at `0x8006C9EC`; real extent
///   `0x70` = 112 bytes, matching the tsv.
/// - observed: `0x8006C988: cmpi cr0,4,r4,2` guards everything up to
///   `0x8006C9DC`; the six `lfs` at `0x8006C994..0x8006C9B0` read
///   `+0xB4`, `+0xC0`, `+0xB0`, `+0xBC`, `+0xAC`, `+0xB8` before any store;
///   `0x8006C9DC: bl 0x8006C600` is the unconditional tail call.
///
/// # Arguments
/// - `this`: object whose `float` fields are latched.
/// - `stage`: only `2` performs the six stores; every other value skips
///   straight to the hook.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For `stage == 2`:
/// `+0xC4 = +0xAC - +0xB8`, `+0xC8 = +0xB0 - +0xBC`,
/// `+0xCC = +0xB4 - +0xC0`, then `+0xB8 = +0xAC`, `+0xBC = +0xB0`,
/// `+0xC0 = +0xB4`. `// inferred:` this turns `+0xAC..` into the current
/// position and `+0xC4..` into the frame delta, while `+0xB8..` keeps the
/// previous position. Then [`fn_8006c600`], the tail branch to the empty leaf
/// `0x80162110` (base vtable slot `+0x28`), is called unconditionally.
///
/// # Safety
/// `this + 0xAC..+0xD0` must be readable and writable.
///
/// # Confidence
/// high - all six loads, the three `fsubs` and the six stores are literal, and
/// the `(this, stage)` shape matches the base slot it replaces: the base table's
/// `+0x28` is the empty hook [`fn_8006c600`], which this override still runs.
///
/// Symbol: `dBaseActor_c::postExecute(fBase_c::MAIN_STATE_e)`
pub unsafe fn fn_8006c980(this: usize, stage: u32) {
    if stage == 2 {
        let actor = DBaseActor { addr: this as u32 };
        let (pos, prev, change) = (actor.pos(), actor.prev_pos(), actor.pos_change());
        let (x, y, z) = (pos.x(), pos.y(), pos.z());
        let (previous_x, previous_y, previous_z) = (prev.x(), prev.y(), prev.z());

        change.set_x(platform::fsubs(x.into(), previous_x.into()));
        change.set_y(platform::fsubs(y.into(), previous_y.into()));
        change.set_z(platform::fsubs(z.into(), previous_z.into()));
        prev.set_x(x);
        prev.set_y(y);
        prev.set_z(z);
    }
    fn_8006c600();
}

// ---------------------------------------------------------------------------
// 0x8006C9F0 - derived vtable slot +0x30
// ---------------------------------------------------------------------------

/// Returns "the `+0x124` flag byte is non-zero", gated on the `0x801621E0`
/// predicate that [`fn_8006c610`] leaves in `r3`.
///
/// # Original
/// - Ghidra: FUN_8006c9f0 at 0x8006C9F0 (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c9f0_FUN_8006c9f0.c`
/// - Prologue 20 bytes at `0x8006C9F0` (`stwu`/`mfspr`/`stw`/`stw`/`mr`),
///   `blr` at `0x8006CA38`; real extent `0x4C` = 76 bytes, matching the tsv
///   (four zero bytes then sit between the epilogue and the `0x8006CA40`
///   thunk).
/// - observed: `0x8006CA04: bl 0x8006C610` with `r3` live both ways, then
///   `0x8006CA08: cmpi cr0,3,r3,0` / `beq -> li r3,0`;
///   `0x8006CA18: lbz r3,0x124(r31)`, `neg r0,r3`, `or r0,r0,r3`,
///   `rlwinm r3,r0,1,31,31`.
///
/// # Arguments
/// - `this`: object whose `+0x124` byte is tested; also forwarded to the
///   `0x8006C610` sequence.
///
/// # Returns
/// `0` when the `0x801621E0(this)` predicate is zero, otherwise the sign bit of
/// `(-b | b)` for `b = *(u8 *)(this + 0x124)`, which is `1` exactly when `b` is
/// non-zero.
///
/// # Side effects
/// The two steps of [`fn_8006c610`] (`0x8006CA04: bl 0x8006C610`):
/// `0x800B2EC0()` is read into SDA `0x80429D90`, then `0x801621E0(this)` runs
/// and its `r3` becomes this body's gate.
///
/// # Safety
/// `this` must satisfy `0x801621E0`'s `+0xB`/`+0xF` preconditions and
/// `this + 0x124` must be readable.
///
/// # Confidence
/// high - the call, the gate, the byte load and the three-instruction fold are
/// literal, and `0x8006C610`'s body was re-read from the image to confirm the
/// predicate is its last call.
///
/// Symbol: `dBaseActor_c::preDraw()`
pub unsafe fn fn_8006c9f0(this: usize) -> u32 {
    let gate = fn_8006c610(this);
    if gate == 0 {
        return 0;
    }

    let flag = DBaseActor { addr: this as u32 }.draw_enabled() as u32;
    (flag.wrapping_neg() | flag) >> 31
}

// ---------------------------------------------------------------------------
// 0x8006CA40 - postDraw: forwards to the dBase_c one
// ---------------------------------------------------------------------------

/// `dBaseActor_c::postDraw`: tail-branches to `dBase_c::postDraw`
/// ([`fn_8006c650`]), which tail-branches to `fBase_c::postDraw`
/// (`0x80162210`), a bare `blr`. Nothing is read or written.
///
/// # Original
/// - `0x8006CA40`, one word: `4BFFFC10` = `b 0x8006C650`;
///   `0x8006C650` is `b 0x80162210`; `0x80162210` is `4E800020` (`blr`).
///
/// # Arguments
/// - `_this`, `_mode`: passed on in `r3`/`r4` and never read.
///
/// # Returns
/// Nothing; `r3` is left as it came in.
///
/// # Side effects
/// None.
///
/// # Safety
/// Callable with any arguments.
///
/// # Confidence
/// high - three words, all re-read from the image.
///
/// Symbol: `dBaseActor_c::postDraw(fBase_c::MAIN_STATE_e)`
pub unsafe fn fn_8006ca40(_this: usize, _mode: u32) {
    fn_8006c650();
}

// ---------------------------------------------------------------------------
// 0x8006CA70 - publish the two placement pointers
// ---------------------------------------------------------------------------

/// Stores the two words in the SDA pair `0x80429D98` / `0x80429D9C`.
///
/// # Original
/// - Ghidra: FUN_8006ca70 at 0x8006CA70 (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006ca70_FUN_8006ca70.c`
/// - observed: `0x8006CA70: stw r3,-0x58E8(r13)` and
///   `0x8006CA74: stw r4,-0x58E4(r13)`, then `blr`. Real extent 12 bytes,
///   matching the tsv.
///
/// # Arguments
/// - `position`: address of the `float[3]` copied into `+0xAC..+0xB4` and
///   `+0xB8..+0xC0` by [`fn_8006c6d0`]; `0` disables that copy.
/// - `angles`: address of the `int16[3]` copied into `+0x100..+0x10A`; `0`
///   disables that copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two SDA word stores. Since [`fn_8006c6d0`] reloads and re-checks both
/// pointers, the pair is the family's "next instance placement" record: the two
/// bank constructors [`fn_8006ca80`] / [`fn_8006cba0`] publish it immediately
/// before they enter the factory `0x80162B00`.
///
/// # Safety
/// Both SDA words must be writable.
///
/// # Confidence
/// high - two literal stores at the offsets the constructor reads.
///
/// Symbol: `dBaseActor_c::setTmpCtData(const mVec3_c*, const mAng3_c*)`
pub unsafe fn fn_8006ca70(position: u32, angles: u32) {
    platform::write_u32(W213F_SDA_POS_80429D98, position);
    platform::write_u32(W213F_SDA_ANGLE_80429D9C, angles);
}

// ---------------------------------------------------------------------------
// 0x8006CA80 - bank constructor for a mode-keyed owner
// ---------------------------------------------------------------------------

/// Publishes the placement pair, resolves the owner from the global mode word,
/// and enters the bank factory with selector `2`.
///
/// # Original
/// - Ghidra: FUN_8006ca80 at 0x8006CA80 (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006ca80_FUN_8006ca80.c`
/// - Prologue 36 bytes at `0x8006CA80` (`stwu`/`mfspr`/`stw`/`stw`/`mr`/
///   `mr`/`stw`/`mr`/`mr` = nine instructions), `blr` at `0x8006CADC`; real
///   extent `0x60` = 96 bytes, matching the tsv.
/// - observed: `0x8006CAA0: mr r3,r5` / `0x8006CA94: mr r4,r6` then
///   `0x8006CAA4: bl 0x8006CA70` (so the pair is `(param_3, param_4)`);
///   `0x8006CAA8: lhz r3,-0x6F4E(r13)`; `0x8006CAAC: li r4,0`;
///   `0x8006CAB0: bl 0x8006C500`; then `r30` (`param_1`) to `r3`,
///   `r3` (the lookup) to `r4`, `r31` (`param_2`) to `r5`, `li r6,2` and
///   `0x8006CAC4: bl 0x8006C6B0`.
///
/// # Arguments
/// - `id`: bank id, forwarded as the factory's `id`.
/// - `arg_c`: flags word, forwarded as the factory's third argument. The known
///   caller `0x8007EA80` passes `*(u32 *)(record + 0x1C) | (flags << 8)`.
/// - `position`, `angles`: published through [`fn_8006ca70`].
///
/// # Returns
/// The factory's object, or `0` when the registry lookup found no owner (the
/// factory short-circuits on a zero owner). Ghidra declares the function
/// `void`, but `r3` is the factory's result and the caller `0x8007EA80` does
/// test it and then dereferences it, so the value is returned here.
///
/// # Side effects
/// The two SDA stores of [`fn_8006ca70`] plus whatever `0x80162A70` performs
/// while building the bank.
///
/// # Safety
/// The `0x80377A10` node list and the factory table must be live.
///
/// # Confidence
/// high - the argument permutation, the `lhz` source and the `li r6,2` are
/// literal, and `0x8007EA80` confirms both the return value and the second
/// argument's shape.
///
/// Symbol: `dBaseActor_c::construct(unsigned short, unsigned long, const mVec3_c*, const mAng3_c*)`
pub unsafe fn fn_8006ca80(id: u32, arg_c: u32, position: u32, angles: u32) -> u32 {
    fn_8006ca70(position, angles);
    let key = platform::read_u16(W214A_MODE_80428732_A) as u32;
    let owner = fn_8006c500(key, 0);
    fn_8006c6b0(id, owner, arg_c, 2)
}

// ---------------------------------------------------------------------------
// 0x8006CAE0 - walk every registry node of type 2
// ---------------------------------------------------------------------------

/// Calls vtable slot `+0x50` on every type-`2` node of the registry, using the
/// previous node as the search cursor.
///
/// # Original
/// - Ghidra: FUN_8006cae0 at 0x8006CAE0 (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cae0_FUN_8006cae0.c`
/// - Prologue 16 bytes at `0x8006CAE0`, `blr` at `0x8006CB34`; real extent
///   `0x54` = 84 bytes. The tsv's 88 is the aligned slot: twelve zero bytes
///   fill `0x8006CB38..0x8006CB40`, where the next entry starts.
/// - observed: `0x8006CAF0: li r31,0`; the loop head at `0x8006CB0C` passes
///   `li r3,2` / `mr r4,r31` to `0x80162DB0` and stores the result back into
///   `r31` (`0x8006CB1C`) *before* the zero test at `0x8006CB20`, so the body
///   at `0x8006CAF8` loads `lwz r12,0x60(r31)`, then
///   `lwz r12,0x50(r12)`, `mtspr CTR`, `bcctr` with `mr r3,r31`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x80162DB0(2, cursor)` lookup per iteration and one indirect call per
/// node. `// inferred:` slot `+0x50` of `0x8030F228` is `0x8006CA50` (a bare
/// `blr`) and slot `+0x54` is `0x8006CA60` (also a bare `blr`), so for this
/// family the walk is a no-op tick; the type-`2` key selects the object class,
/// not the callback.
///
/// # Safety
/// Every returned node must have a readable `+0x60` vtable with a callable
/// `+0x50` entry, and the registry must not be mutated during the walk.
///
/// # Confidence
/// high - the loop, the cursor update order and the two-step vtable load are
/// literal; the `0x80377A10` walker is already translated as
/// `crate::resource::registry::fn_80162db0`.
///
/// Symbol: `dBaseActor_c::draw2DActorOnLyt1()`
pub unsafe fn fn_8006cae0() {
    let mut cursor = 0u32;
    loop {
        let object = crate::resource::registry::fn_80162db0(2, cursor);
        if object == 0 {
            break;
        }
        cursor = object;
        let vtable = platform::read_u32(object as usize + DBaseActor::OFFSET_VPTR) as usize;
        let method = platform::read_u32(vtable + 0x50) as usize;
        platform::call1(method, object);
    }
}

// ---------------------------------------------------------------------------
// 0x8006CBA0 - bank constructor variant with an explicit owner
// ---------------------------------------------------------------------------

/// Publishes the placement pair and enters the bank factory with the caller's
/// owner and selector `2`.
///
/// # Original
/// - Ghidra: FUN_8006cba0 at 0x8006CBA0 (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cba0_FUN_8006cba0.c`
/// - Prologue 44 bytes at `0x8006CBA0` (eleven instructions:
///   `stwu`/`mfspr`/`stw`/`stw`/`mr`/`stw`/`mr`/`mr`/`stw`/`mr`/`mr`), `blr` at
///   `0x8006CBFC`; real extent `0x60` = 96 bytes, matching the tsv.
/// - observed: `0x8006CBC8: mr r3,r6` / `0x8006CBBC: mr r4,r7` then
///   `0x8006CBCC: bl 0x8006CA70` (the pair is `(param_4, param_5)`); then
///   `r29` (`param_1`), `r30` (`param_2`), `r31` (`param_3`) are reloaded into
///   `r3`/`r4`/`r5`, `li r6,2`, `0x8006CBE0: bl 0x8006C6B0`. The
///   `FUN_802dcd74()` Ghidra shows in the caller `0x80064680` is one of the
///   outlined register-save entry points, not an argument of this function.
///
/// # Arguments
/// - `id`: bank id.
/// - `owner`: owning object, passed straight to the factory (a zero owner makes
///   it return `0`).
/// - `arg_c`: factory's third argument.
/// - `position`, `angles`: published through [`fn_8006ca70`].
///
/// # Returns
/// The factory's object, or `0` for a zero owner. Declared `void` by Ghidra,
/// but `r3` is the factory's result, so it is returned here; the known caller
/// `0x80064680` discards it.
///
/// # Side effects
/// The two SDA stores of [`fn_8006ca70`] plus `0x80162A70`'s work.
///
/// # Safety
/// The factory table must be live and `owner` must be `0` or a live object.
///
/// # Confidence
/// high - the full register permutation is visible in the disassembly and the
/// tail call is unchanged from [`fn_8006ca80`].
///
/// Symbol: `dBaseActor_c::construct(unsigned short, dBase_c*, unsigned long, const mVec3_c*, const mAng3_c*)`
pub unsafe fn fn_8006cba0(id: u32, owner: u32, arg_c: u32, position: u32, angles: u32) -> u32 {
    fn_8006ca70(position, angles);
    fn_8006c6b0(id, owner, arg_c, 2)
}

// ---------------------------------------------------------------------------
// 0x8006CC00 - velocity from heading and speed
// ---------------------------------------------------------------------------

/// Rebuilds the velocity triple from the stored heading and speed.
///
/// The signed heading at `+0x108` is converted to the 256-per-turn angle space
/// (`* 1/256`) and evaluated twice - once by the sine wrapper and once by the
/// cosine wrapper. Then:
///
/// ```text
/// +0xEC = max(+0xEC + +0x114, +0x118)   // vertical ramp, clamped to the floor
/// +0xF0 = +0x10C * cos(heading)         // z
/// +0xE8 = +0x10C * sin(heading)         // x
/// ```
///
/// The original loads `+0x108` twice (once per trig call) and `+0x10C` twice
/// (once per horizontal store); no store in between touches either word, so
/// the single reads here are equivalent.
///
/// # Original
/// - Ghidra: FUN_8006CC00 at 0x8006CC00 (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cc00_FUN_8006cc00.c`
/// - Prologue (`stwu`, `mfspr`, `stw`, `addi`, `stfd`, `psq_st`, `stw`) ends at
///   `0x8006CC20`, `blr` at `0x8006CCAC`; real extent `0xAC`-`0xAF` inclusive =
///   176 bytes, matching `functions.tsv`.
///
/// # Arguments
/// - `object`: actor whose velocity triple is rewritten.
///
/// # Side effects
/// Three `f32` stores (`+0xE8`, `+0xEC`, `+0xF0`) and two trig-table calls.
///
/// # Safety
/// `object` must be live through `+0x11C`; the two trig wrappers must be the
/// table-driven `0x80237BD0`/`0x80237C40` pair.
///
/// # Confidence
/// medium - the two call targets are the shared sine/cosine wrappers
/// (`// inferred:` from the axes their results feed, as in the wave-103 lane),
/// and the `psq_l`-with-`s16`-quantisation sequence around the `+0x108` load
/// is read as the plain `(s16) -> f32` conversion that Ghidra's quantised
/// decomposition describes. All offsets, constants and stores are literal.
///
/// Symbol: `dBaseActor_c::calcSpeed()`
pub unsafe fn fn_8006cc00(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    // observed: `psq_l` through GQR3, which the game sets to 0x00050005 (u16,
    // as OSInitFastCast does): the angle is read unsigned, so 0x80BC is
    // 32956.0, not -32580.0. The table lookup rounds differently for the two.
    let heading = actor.move_angle().y() as u16 as f32 * read_f32(F32_ANGLE_UNIT_8042BC38_B);
    // observed: sine and cosine stay double in f31/f1; each product is one
    // `fmuls` (forward speed times the 25-bit multiplier), rounded once.
    let sine = w103_sin_cos_f1(W103_SIN_80237BD0, heading);
    let cosine = w103_sin_cos_f1(W103_COS_80237C40, heading);

    let mut vertical = platform::fadds(actor.speed().y().into(), actor.gravity().into());
    let floor = actor.fall_speed_limit();
    if vertical < floor {
        vertical = floor;
    }
    let speed = f64::from(actor.forward_speed());

    actor.speed().set_y(vertical);
    actor.speed().set_z(platform::fmuls(speed, cosine));
    actor.speed().set_x(platform::fmuls(speed, sine));
}

// ---------------------------------------------------------------------------
// 0x8006CCB0 - re-place the pose matrix
// ---------------------------------------------------------------------------

/// Rebuilds the `+0x7C` pose matrix from the world position and re-applies the
/// `+0x102` angle to it.
///
/// The position `+0xAC..+0xB4` becomes the translation of the matrix at
/// `+0x7C` (`0x801C0BD0`), and the `u16` at `+0x102` is handed to
/// `0x8016EDD0` together with that matrix.
///
/// # Original
/// - Ghidra: FUN_8006CCB0 at 0x8006CCB0 (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006ccb0_FUN_8006ccb0.c`
/// - Prologue 16 bytes at `0x8006CCB0`, `blr` at `0x8006CCFC`; real extent
///   80 bytes, matching `functions.tsv`.
///
/// # Arguments
/// - `object`: actor whose pose matrix is refreshed.
///
/// # Side effects
/// Writes the 12-word matrix at `+0x7C` and submits the `+0x102` angle packet
/// (a zero angle makes the second callee return without building a packet).
///
/// # Safety
/// `object` must be live through `+0x104`; both callees must be the shipped
/// `0x801C0BD0` and `0x8016EDD0`.
///
/// # Confidence
/// medium - the call arguments, the stack copy of the halfword and the two
/// destinations are literal; "matrix translation" and "angle packet" are the
/// documented roles of the two callees in `runtime::dvd` and
/// `resource::registry`, and the `+0x102` field is the second of the
/// `+0x100..+0x104` angle triple recorded for this actor family.
///
/// Symbol: `dBaseActor_c::makeMtx()`
pub unsafe fn fn_8006ccb0(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    let pos = actor.pos();
    w211a_call_3f_1u(FN_801C0BD0_A, pos.x(), pos.y(), pos.z(), actor.matrix_addr());

    // The yaw (`angle.y`) goes through a stack halfword, as in the original.
    let yaw = crate::platform::GuestLocal::new(actor.angle().y() as u16);
    platform::call2(FN_8016EDD0_B, actor.matrix_addr(), yaw.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x8006CD00 - position += vector
// ---------------------------------------------------------------------------

/// Adds the three-float vector at `delta` to the world position.
///
/// # Original
/// - Ghidra: FUN_8006CD00 at 0x8006CD00 (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cd00_FUN_8006cd00.c`
/// - No prologue; `blr` at `0x8006CD30`, so the reported 52 bytes are exactly
///   the instructions (the twelve zero bytes at `0x8006CD34..0x8006CD3F` lie
///   outside the size), matching `functions.tsv`.
///
/// # Arguments
/// - `object`: actor whose position is advanced.
/// - `delta`: readable, aligned `f32[3]`; `0x8006CD40` passes `object + 0xE8`.
///
/// # Side effects
/// Three `f32` stores at `+0xAC`, `+0xB0`, `+0xB4`.
///
/// # Safety
/// `delta` must be readable for 12 bytes; `object` must be writable through
/// `+0xB4`. `delta` may equal `object + 0xE8`, as in `0x8006CD40`.
///
/// # Confidence
/// high - three load/add/store sequences, every offset literal.
///
/// Symbol: `dBaseActor_c::posMove(mVec3_c&)`
pub unsafe fn fn_8006cd00(object: usize, delta: usize) {
    let pos = DBaseActor { addr: object as u32 }.pos();
    let delta = Vec3 { addr: delta as u32 };
    pos.set_x(pos.x() + delta.x());
    pos.set_y(pos.y() + delta.y());
    pos.set_z(pos.z() + delta.z());
}

// ---------------------------------------------------------------------------
// 0x8006CD40 - integrate the velocity into the position
// ---------------------------------------------------------------------------

/// Advances the world position by the velocity triple `+0xE8..+0xF0`.
///
/// The shipped body is a single `addi r4,r3,0xE8` followed by a tail branch to
/// `0x8006CD00`, i.e. [`fn_8006cd00`]`(object, object + 0xE8)`.
///
/// # Original
/// - Ghidra: FUN_8006CD40 at 0x8006CD40 (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cd40_FUN_8006cd40.c`
/// - The body is the 8-byte `addi r4,r3,0xE8` / `b 0x8006CD00` pair, so the real
///   extent is 8 bytes, matching `functions.tsv` (the eight zero bytes at
///   `0x8006CD48..0x8006CD4F` are outside the size).
///
/// # Arguments
/// - `object`: actor whose position is advanced.
///
/// # Side effects
/// The three stores of [`fn_8006cd00`].
///
/// # Safety
/// Same as [`fn_8006cd00`]; the velocity triple must be readable.
///
/// # Confidence
/// high - the tail call and its argument are literal.
///
/// Symbol: `dBaseActor_c::posMove()`
pub unsafe fn fn_8006cd40(object: usize) {
    fn_8006cd00(object, DBaseActor { addr: object as u32 }.speed().addr as usize);
}

// ---------------------------------------------------------------------------
// 0x8006CD50 - speed ramp, then re-seat the horizontal velocity
// ---------------------------------------------------------------------------

/// Runs the speed ramp, copies the speed into the horizontal velocity and runs
/// the vertical ramp.
///
/// ```text
/// 0x8006CE10(object);        // +0x10C toward +0x110
/// +0xE8 = +0x10C;
/// 0x8006CE70(object);        // +0xEC against +0x118
/// ```
///
/// The first call is emitted with `r3` untouched, so the implicit argument is
/// the same `object`.
///
/// # Original
/// - Ghidra: FUN_8006CD50 at 0x8006CD50 (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cd50_FUN_8006cd50.c`
/// - Prologue 16 bytes at `0x8006CD50`, `blr` at `0x8006CD88`; real extent
///   60 bytes, matching `functions.tsv`.
///
/// # Arguments
/// - `object`: actor whose speed and velocity are stepped.
///
/// # Side effects
/// The conditional store of [`fn_8006ce10`], one unconditional store at
/// `+0xE8`, and the conditional store of [`fn_8006ce70`].
///
/// # Safety
/// `object` must be live through `+0x11C`.
///
/// # Confidence
/// high - the call order, the copied word and the one store are literal.
///
/// Symbol: `dBaseActor_c::calcSpeedXY()`
pub unsafe fn fn_8006cd50(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    fn_8006ce10(object);
    actor.speed().set_x(actor.forward_speed());
    fn_8006ce70(object);
}

// ---------------------------------------------------------------------------
// 0x8006CD90 - step the horizontal velocity toward +0xF4
// ---------------------------------------------------------------------------

/// Moves the horizontal velocity `+0xE8` toward the reference `+0xF4` by one
/// step `+0x11C`, clamped so it never passes the reference.
///
/// Both directions store unconditionally, so unlike [`fn_8006ce10`] the value
/// is rewritten even when it already equals the reference.
///
/// # Original
/// - Ghidra: FUN_8006CD90 at 0x8006CD90 (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cd90_FUN_8006cd90.c`
/// - No prologue; `blr` at `0x8006CDD4`. Real instruction extent is 68 bytes
///   (`0x8006CD90..0x8006CDD8`); `functions.tsv` counts 72, which includes the
///   four padding bytes at `0x8006CDD8`.
///
/// # Arguments
/// - `object`: actor whose `+0xE8` is stepped.
///
/// # Side effects
/// One `f32` store at `+0xE8`.
///
/// # Safety
/// `object` must be live through `+0x11C`.
///
/// # Confidence
/// high - the two comparison/branch pairs and the `fadds`/`fsubs` halves are
/// literal in `main.elf`; only the field's plain-English name is inferred.
///
/// Symbol: `dBaseActor_c::calcSpeedX()`
pub unsafe fn fn_8006cd90(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    let step = actor.accel();
    let reference = actor.speed_target().x();
    let mut value = actor.speed().x();

    if reference < value {
        value -= step;
        if value < reference {
            value = reference;
        }
    } else if value < reference {
        value += step;
        if reference < value {
            value = reference;
        }
    }

    actor.speed().set_x(value);
}

// ---------------------------------------------------------------------------
// 0x8006CDE0 - vertical ramp with a floor
// ---------------------------------------------------------------------------

/// Advances the vertical velocity `+0xEC` by `+0x114` and clamps it to the
/// floor `+0xF8`.
///
/// ```text
/// +0xEC = max(+0xEC + +0x114, +0xF8)
/// ```
///
/// This is the vertical half of [`fn_8006cc00`] without the velocity rebuild.
///
/// # Original
/// - Ghidra: FUN_8006CDE0 at 0x8006CDE0 (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cde0_FUN_8006cde0.c`
/// - No prologue; `blr` at `0x8006CE00`. Real instruction extent is 32 bytes
///   (`0x8006CDE0..0x8006CE04`); `functions.tsv` counts 36, which includes the
///   four padding bytes at `0x8006CE04`.
///
/// # Arguments
/// - `object`: actor whose `+0xEC` is advanced.
///
/// # Side effects
/// One `f32` store at `+0xEC`.
///
/// # Safety
/// `object` must be live through `+0xF8`.
///
/// # Confidence
/// high - `fadds`, one `fcmpu` and one conditional `fmr`, all literal.
///
/// Symbol: `dBaseActor_c::calcSpeedY()`
pub unsafe fn fn_8006cde0(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    let mut value = actor.speed().y() + actor.gravity();
    let floor = actor.speed_target().y();
    if value < floor {
        value = floor;
    }
    actor.speed().set_y(value);
}

// ---------------------------------------------------------------------------
// 0x8006CE10 - step the speed toward +0x110
// ---------------------------------------------------------------------------

/// Moves the speed `+0x10C` toward its target `+0x110` by one step `+0x11C`,
/// clamped at the target.
///
/// The store only happens on the two paths that change the value: when the
/// speed already equals the target the body returns without writing.
///
/// # Original
/// - Ghidra: FUN_8006CE10 at 0x8006CE10 (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006ce10_FUN_8006ce10.c`
/// - No prologue; `blr` at `0x8006CE60`. Real instruction extent is 80 bytes
///   (`0x8006CE10..0x8006CE64`); `functions.tsv` counts 84, which includes the
///   four padding bytes at `0x8006CE64`.
///
/// # Arguments
/// - `object`: actor whose `+0x10C` is stepped.
///
/// # Side effects
/// At most one `f32` store at `+0x10C`.
///
/// # Safety
/// `object` must be live through `+0x11C`.
///
/// # Confidence
/// high - the mirror-image `fadds`/`fsubs` halves, the redundant `bclr 4,1`
/// guard at `0x8006CE40` and the two clamps are literal.
///
/// Symbol: `dBaseActor_c::calcSpeedF()`
pub unsafe fn fn_8006ce10(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    let step = actor.accel();
    let target = actor.forward_speed_target();
    let mut value = actor.forward_speed();

    if value < target {
        value += step;
        if target < value {
            value = target;
        }
        actor.set_forward_speed(value);
        return;
    }
    if target < value {
        value -= step;
        if value < target {
            value = target;
        }
        actor.set_forward_speed(value);
    }
}

// ---------------------------------------------------------------------------
// 0x8006CE70 - step the vertical velocity away from +0x118
// ---------------------------------------------------------------------------

/// Moves the vertical velocity `+0xEC` by the step `+0x114` away from the
/// reference `+0x118`, stopping at the reference.
///
/// This is the counterpart of [`fn_8006ce10`] with the sense of the two
/// branches swapped: below the reference the body subtracts the step, above it
/// the body adds the step, and each half clamps on the reference so the value
/// never crosses it. The store only happens on the two paths that change the
/// value. With the step stored as the (negative) vertical acceleration seen in
/// [`fn_8006cde0`] this becomes a ramp *toward* the reference.
///
/// # Original
/// - Ghidra: FUN_8006CE70 at 0x8006CE70 (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006ce70_FUN_8006ce70.c`
/// - No prologue; `blr` at `0x8006CEC0`. Real instruction extent is 80 bytes
///   (`0x8006CE70..0x8006CEC4`); `functions.tsv` counts 84, which includes the
///   four padding bytes at `0x8006CEC4`.
///
/// # Arguments
/// - `object`: actor whose `+0xEC` is stepped.
///
/// # Side effects
/// At most one `f32` store at `+0xEC`.
///
/// # Safety
/// `object` must be live through `+0x118`.
///
/// # Confidence
/// high - both halves and both clamps were read instruction by instruction in
/// `main.elf` (`fsubs` at `0x8006CE84`, `fadds` at `0x8006CEA8`) and agree
/// with the Ghidra C; only the field name is inferred.
///
/// Symbol: `dBaseActor_c::calcFallSpeed()`
pub unsafe fn fn_8006ce70(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    let step = actor.gravity();
    let reference = actor.fall_speed_limit();
    let mut value = actor.speed().y();

    if value < reference {
        value -= step;
        if reference < value {
            value = reference;
        }
        actor.speed().set_y(value);
        return;
    }
    if reference < value {
        value += step;
        if value < reference {
            value = reference;
        }
        actor.speed().set_y(value);
    }
}

// ---------------------------------------------------------------------------
// 0x8006CED0 - position + offset
// ---------------------------------------------------------------------------

/// Writes `out = (src + 0xAC) + (src + 0xD0)` as one `float[3]`.
///
/// # Original
/// - Ghidra: `FUN_8006ced0` at `0x8006CED0` (52 bytes)
/// - Symbol: `dBaseActor_c::getCenterPos() const`
/// - Evidence: `work/ghidra/main-gb/export/8006ced0_FUN_8006ced0.c`
/// - observed: no prologue at all; three `lfs` pairs and three `fadds`, `blr`
///   at `0x8006CF00`; real extent `0x34` = 52 bytes, matching the tsv.
///
/// # Arguments
/// - `out`: destination of the three `f32` (written `z`, `y`, `x` order).
/// - `src`: the object; `+0xAC..+0xB4` is one `float[3]`, `+0xD0..+0xD8` the
///   other.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three `f32` stores at `out`. The sums are single precision (`fadds`).
///
/// # Safety
/// `out` must be writable for 12 bytes and `src` readable up to `+0xD8`.
///
/// # Confidence
/// high - every load, add and store is literal. `// inferred:` the first
/// triplet is the object position and the second a per-frame offset, because
/// the same `+0xAC` triplet is the position vector the actor cluster reads.
pub unsafe fn fn_8006ced0(out: usize, src: usize) {
    // observed: the image stores z, then y, then x.
    let actor = DBaseActor { addr: src as u32 };
    let (pos, offset) = (actor.pos(), actor.center_offset());
    let out = Vec3 { addr: out as u32 };
    out.set_z(pos.z() + offset.z());
    out.set_y(pos.y() + offset.y());
    out.set_x(pos.x() + offset.x());
}

// ---------------------------------------------------------------------------
// 0x8006CF10 - GetProfNameActorNum: count live actors with a profile name
// ---------------------------------------------------------------------------

/// `dBaseActor_c::GetProfNameActorNum`: how many actors on the actor list
/// (`0x80429DA0`, the SDA list every `dBaseActor_c` joins in its
/// constructor) have the profile name `prof_name`.
///
/// # Original
/// - `0x8006CF10`: `addi r3,r13,-0x58E0` (`0x80429DA0`) then
///   `b 0x80162C60` (`fLiMgBa_c::countNodeByProfName`). `r4` is not touched,
///   so the profile name arrives in `r4`; the incoming `r3` is dropped (the
///   callers pass an object there: `abi_call2!(0x8006_CF10, this, 0x184)`).
/// - `0x80162C60` walks `*list`, `node+4` to the next node, and counts the
///   nodes whose object (`node+8`) has `+0x08` (`lhz`) equal to `r4` compared
///   as a full word (`cmpl`), so `prof_name` is passed on unchanged.
///
/// # Arguments
/// - `_this`: ignored.
/// - `prof_name`: the profile name to count, in `r4`.
///
/// # Returns
/// The count.
///
/// # Side effects
/// None; the walk only reads.
///
/// # Safety
/// The actor list must be initialised (it is from boot).
///
/// # Confidence
/// high - two words; the list address is `r13 = 0x8042F680` minus `0x58E0`.
///
/// Symbol: `dBaseActor_c::GetProfNameActorNum(unsigned short)`
pub unsafe fn fn_8006cf10(_this: usize, prof_name: u32) -> u32 {
    platform::call2(0x8016_2C60, 0x8042_9DA0, prof_name)
}
