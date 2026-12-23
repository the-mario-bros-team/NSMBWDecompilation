//! `dBaseActor_c`, a game object with a position and a velocity.
//!
//! It adds to `dBase_c` (`d_base.rs`) the position, scale, angles, speed and
//! matrix every actor moves with, and the basic physics that changes them.
//! `dActor_c` (`actor.rs`) builds on it.
//!
//! Start at [`d_base_actor_ctor`], the constructor, then [`d_base_actor_calc_speed`] (turning a
//! heading and speed into a velocity) and [`d_base_actor_pos_move_8006cd00`] (moving). Original
//! address range `0x8006C6D0..0x8006CF40`; the fields are in
//! `layouts/actor/dBaseActor_c.json`.

#![allow(unused_imports)]

use crate::game::layouts::{DBaseActorCAngles, DBaseActorCEntry};
use crate::game::layouts::{PlUnk8006c8f0};
use crate::game::layouts::{MVec3};
use crate::game::player::*;
use crate::game::player::{
    W103_COS_80237C40 as FN_COS_FIDX, W103_SIN_80237BD0 as FN_SIN_FIDX,
    W213A_FN_80107F10_A as FN_RESET_MANAGER, W72_HEAP_FREE_80162920 as FN_F_BASE_DELETE,
};

/// The group type of actors, for creating and listing them (`inferred:` from
/// its use by both `construct` overloads and the actor draw walk).
const GROUP_ACTOR: u32 = 2;
/// Vtable slot of `draw2D`.
const SLOT_DRAW_2D: usize = 0x50;
/// Counts the list's objects with a given profile id.
const FN_COUNT_PROFILE_IN_LIST: usize = 0x8016_2C60;


// ---------------------------------------------------------------------------
// 0x8006C6D0 - the derived-class constructor
// ---------------------------------------------------------------------------

/// Constructs a `dBaseActor_c`: the `dBase_c` part, a link in the list of all
/// actors, then position and angles copied from what `setTmpCtData` stored
/// (when given), scale 1, no centre offset, drawing enabled, and the profile's
/// flags (`+0x120`).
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
pub unsafe fn d_base_actor_ctor(this: usize) -> usize {
    let actor = DBaseActor { addr: this as u32 };
    platform::call1(FN_D_BASE_CTOR, this as u32);
    platform::write_u32(this + DBaseActor::OFFSET_VPTR, VTABLE_D_BASE_ACTOR);
    // The actor-list node: empty links, owned by this actor.
    actor.set_actor_link_prev(0);
    actor.set_actor_link_next(0);
    actor.set_actor_link_owner(this as u32);
    platform::call2(
        FN_ADD_LAST_LINE_NODE,
        SDA_ACTOR_LIST as u32,
        actor.addr + DBaseActor::OFFSET_ACTOR_LINK_PREV as u32,
    );

    // The spawn position (`pos` and `prev_pos`) and angles (`angle` and
    // `move_angle`) come from the SDA pointers the spawner sets.
    let position = platform::read_u32(SDA_CONSTRUCT_POS_PTR) as usize;
    if position != 0 {
        actor.pos().set_x(MVec3::at(position).x());
        actor.pos().set_y(MVec3::at(position).y());
        actor.pos().set_z(MVec3::at(position).z());
        // observed: the SDA pointer is reloaded before the second triplet.
        let position = platform::read_u32(SDA_CONSTRUCT_POS_PTR) as usize;
        actor.prev_pos().set_x(MVec3::at(position).x());
        actor.prev_pos().set_y(MVec3::at(position).y());
        actor.prev_pos().set_z(MVec3::at(position).z());
    }

    let angles = platform::read_u32(SDA_CONSTRUCT_ANGLE_PTR) as usize;
    if angles != 0 {
        // observed: `lha` sign-extends into `r0` and `sth` truncates it again,
        // so the raw halfword is what lands in the object.
        actor.angle().set_x(DBaseActorCAngles::at(angles).unk_0() as i16);
        actor.angle().set_y(DBaseActorCAngles::at(angles).unk_2() as i16);
        actor.angle().set_z(DBaseActorCAngles::at(angles).unk_4() as i16);
        let angles = platform::read_u32(SDA_CONSTRUCT_ANGLE_PTR) as usize;
        actor.move_angle().set_x(DBaseActorCAngles::at(angles).unk_0() as i16);
        actor.move_angle().set_y(DBaseActorCAngles::at(angles).unk_2() as i16);
        actor.move_angle().set_z(DBaseActorCAngles::at(angles).unk_4() as i16);
    }

    let zero = read_f32(BASE_ACTOR_ZERO_8042BC30);
    let one = read_f32(BASE_ACTOR_ONE_8042BC34);
    actor.set_draw_enabled(true);
    actor.center_offset().set_x(zero);
    actor.center_offset().set_y(zero);
    actor.center_offset().set_z(zero);
    actor.scale().set_x(one);
    actor.scale().set_y(one);
    actor.scale().set_z(one);

    // `flags_120` is word `+0x08` of the profile's descriptor.
    let profile = actor.as_d_base().as_f_base().profile_name() as usize;
    let table = platform::read_u32(SDA_PROFILE_TABLE_PTR) as usize;
    let entry = platform::read_u32(table + profile * 4) as usize;
    actor.set_flags_120(DBaseActorCEntry::at(entry).unk_8());

    this
}

// ---------------------------------------------------------------------------
// 0x8006C7F0 - the derived-class destructor (vtable slot +0x48)
// ---------------------------------------------------------------------------

/// Destructs a `dBaseActor_c`: unlinks it from the actor list, destructs the
/// `dBase_c` part and, when `mode` is positive, frees the memory.
///
/// Returns
/// `this`.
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
pub unsafe fn d_base_actor_dtor(this: usize, mode: i32) -> usize {
    if this != 0 {
        platform::write_u32(this + DBaseActor::OFFSET_VPTR, VTABLE_D_BASE_ACTOR);
        platform::call2(
            FN_REMOVE_LINE_NODE,
            SDA_ACTOR_LIST as u32,
            (this + DBaseActor::OFFSET_ACTOR_LINK_PREV) as u32,
        );
        platform::call2(FN_D_BASE_DTOR, this as u32, 0);
        if mode > 0 {
            platform::call1(FN_F_BASE_DELETE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8006C870 - derived override of the base "is active" slot (+0xC)
// ---------------------------------------------------------------------------

/// Whether creation may go ahead (`dBase_c::preCreate` as 0 or 1).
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
pub unsafe fn d_base_actor_pre_create() -> u32 {
    let value = call0_u32(FN_D_BASE_PRE_CREATE);
    (value.wrapping_neg() | value) >> 31
}

// ---------------------------------------------------------------------------
// 0x8006C8A0 - derived vtable slot +0x10
// ---------------------------------------------------------------------------

/// Forwards to `dBase_c::postCreate`.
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
/// Those of [`d_base_post_create`]: for `stage == 2` two record copies from the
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
/// and the target is already translated as [`d_base_post_create`].
///
/// Symbol: `dBaseActor_c::postCreate(fBase_c::MAIN_STATE_e)`
pub unsafe fn d_base_actor_post_create(this: usize, stage: u32) {
    d_base_post_create(this, stage);
}

// ---------------------------------------------------------------------------
// 0x8006C8B0 - derived vtable slot +0x18
// ---------------------------------------------------------------------------

/// Whether deletion may go ahead (`dBase_c::preDelete` as 0 or 1).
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
/// The sign bit of `(-v | v)` where `v = d_base_pre_delete(this)`. That predicate
/// already returns only `0` or `1`, so the fold is exactly `v != 0`.
///
/// # Side effects
/// One call to [`d_base_pre_delete`], which reads `+0x50` and calls `0x80161EF0` /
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
pub unsafe fn d_base_actor_pre_delete(this: usize) -> u32 {
    let value = d_base_pre_delete(this);
    (value.wrapping_neg() | value) >> 31
}

// ---------------------------------------------------------------------------
// 0x8006C8E0 - postDelete: forwards to the dBase_c one
// ---------------------------------------------------------------------------

/// Forwards to `dBase_c::postDelete`.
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
/// Those of [`d_base_post_delete`] (for `mode == 2` the object is unlinked and freed).
///
/// # Safety
/// As [`d_base_post_delete`].
///
/// # Confidence
/// high - a single tail branch with both argument registers unchanged.
///
/// Symbol: `dBaseActor_c::postDelete(fBase_c::MAIN_STATE_e)`
pub unsafe fn d_base_actor_post_delete(this: usize, mode: u32) {
    crate::actors::base::d_base::d_base_post_delete(this, mode);
}

// ---------------------------------------------------------------------------
// 0x8006C8F0 - derived vtable slot +0x24
// ---------------------------------------------------------------------------

/// Whether this frame's update may run: `dBase_c::preExecute` allows it, and
/// neither of the reset manager's state words is 1 or 5.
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
/// `1` when [`d_base_pre_execute`]'s trailing predicate is non-zero *and* neither
/// `*(i32 *)(layout + 0x0C)` nor `*(i32 *)(layout + 0x08)` equals `1` or `5`;
/// `0` otherwise. When the predicate is zero the image skips the layout read
/// entirely.
///
/// # Side effects
/// - `vtable[+0x4C](this)` (`0x8006C660` for both tables of this family, the
///   class-descriptor getter) and `0x801620E0(this)`, both through
///   [`d_base_pre_execute`] (`0x8006C8FC: bl 0x8006C5C0`).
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
pub unsafe fn d_base_actor_pre_execute(this: usize) -> u32 {
    // `0x8006C5C0`'s own body; its result stays in `r3` for the gate below.
    let gate = d_base_pre_execute(this);
    if gate == 0 {
        return 0;
    }

    let reset = call0_r_A(FN_RESET_MANAGER) as usize;
    let second = PlUnk8006c8f0::at(reset).unk_c() as i32;
    let first = PlUnk8006c8f0::at(reset).unk_8() as i32;
    // Actors stand still while either state word is 1 or 5.
    let frozen = first == 1 || second == 1 || first == 5 || second == 5;
    u32::from(!frozen)
}

// ---------------------------------------------------------------------------
// 0x8006C980 - derived vtable slot +0x28
// ---------------------------------------------------------------------------

/// After a successful update, records how far the actor moved this frame
/// (`pos_change = pos - prev_pos`) and remembers the position for next frame.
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
/// previous position. Then [`d_base_post_execute`], the tail branch to the empty leaf
/// `0x80162110` (base vtable slot `+0x28`), is called unconditionally.
///
/// # Safety
/// `this + 0xAC..+0xD0` must be readable and writable.
///
/// # Confidence
/// high - all six loads, the three `fsubs` and the six stores are literal, and
/// the `(this, stage)` shape matches the base slot it replaces: the base table's
/// `+0x28` is the empty hook [`d_base_post_execute`], which this override still runs.
///
/// Symbol: `dBaseActor_c::postExecute(fBase_c::MAIN_STATE_e)`
pub unsafe fn d_base_actor_post_execute_8006c980(this: usize, stage: u32) {
    if stage == MAIN_STATE_SUCCESS {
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
    d_base_post_execute();
}

// ---------------------------------------------------------------------------
// 0x8006C9F0 - derived vtable slot +0x30
// ---------------------------------------------------------------------------

/// Whether the actor may draw: `dBase_c::preDraw` allows it and `draw_enabled`
/// is set.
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
/// The two steps of [`d_base_pre_draw`] (`0x8006CA04: bl 0x8006C610`):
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
pub unsafe fn d_base_actor_pre_draw_8006c9f0(this: usize) -> u32 {
    let gate = d_base_pre_draw(this);
    if gate == 0 {
        return 0;
    }

    let flag = DBaseActor { addr: this as u32 }.draw_enabled() as u32;
    (flag.wrapping_neg() | flag) >> 31
}

// ---------------------------------------------------------------------------
// 0x8006CA40 - postDraw: forwards to the dBase_c one
// ---------------------------------------------------------------------------

/// Forwards to `dBase_c::postDraw`, which does nothing.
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
pub unsafe fn d_base_actor_post_draw(_this: usize, _mode: u32) {
    noop_8006c650();
}

// ---------------------------------------------------------------------------
// 0x8006CA70 - publish the two placement pointers
// ---------------------------------------------------------------------------

/// Stores the position and angles the next constructed actor will start with.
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
///   `+0xB8..+0xC0` by [`d_base_actor_ctor`]; `0` disables that copy.
/// - `angles`: address of the `int16[3]` copied into `+0x100..+0x10A`; `0`
///   disables that copy.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two SDA word stores. Since [`d_base_actor_ctor`] reloads and re-checks both
/// pointers, the pair is the family's "next instance placement" record: the two
/// bank constructors [`d_base_actor_construct_8006ca80`] / [`d_base_actor_construct_8006cba0`] publish it immediately
/// before they enter the factory `0x80162B00`.
///
/// # Safety
/// Both SDA words must be writable.
///
/// # Confidence
/// high - two literal stores at the offsets the constructor reads.
///
/// Symbol: `dBaseActor_c::setTmpCtData(const mVec3_c*, const mAng3_c*)`
pub unsafe fn d_base_actor_set_tmp_ct_data(position: u32, angles: u32) {
    platform::write_u32(SDA_CONSTRUCT_POS_PTR, position);
    platform::write_u32(SDA_CONSTRUCT_ANGLE_PTR, angles);
}

// ---------------------------------------------------------------------------
// 0x8006CA80 - bank constructor for a mode-keyed owner
// ---------------------------------------------------------------------------

/// Creates an actor of profile `id` at `position` and `angles`, as a child of
/// the object with the profile in `SDA_ACTOR_PARENT_PROFILE`.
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
/// - `position`, `angles`: published through [`d_base_actor_set_tmp_ct_data`].
///
/// # Returns
/// The factory's object, or `0` when the registry lookup found no owner (the
/// factory short-circuits on a zero owner). Ghidra declares the function
/// `void`, but `r3` is the factory's result and the caller `0x8007EA80` does
/// test it and then dereferences it, so the value is returned here.
///
/// # Side effects
/// The two SDA stores of [`d_base_actor_set_tmp_ct_data`] plus whatever `0x80162A70` performs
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
pub unsafe fn d_base_actor_construct_8006ca80(id: u32, arg_c: u32, position: u32, angles: u32) -> u32 {
    d_base_actor_set_tmp_ct_data(position, angles);
    let parent_profile = platform::read_u16(SDA_ACTOR_PARENT_PROFILE) as u32;
    let owner = d_base_search_base_by_prof_name(parent_profile, 0);
    d_base_create_base(id, owner, arg_c, GROUP_ACTOR)
}

// ---------------------------------------------------------------------------
// 0x8006CAE0 - walk every registry node of type 2
// ---------------------------------------------------------------------------

/// Calls `draw2D` on every actor.
///
/// In this class `draw2D` is empty.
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
/// `crate::resource::registry::f_manager_search_base_by_group_type`.
///
/// Symbol: `dBaseActor_c::draw2DActorOnLyt1()`
pub unsafe fn d_base_actor_draw2_d_actor_on_lyt1() {
    let mut cursor = 0u32;
    loop {
        let object = crate::resource::registry::f_manager_search_base_by_group_type(GROUP_ACTOR, cursor);
        if object == 0 {
            break;
        }
        cursor = object;
        let vtable = platform::read_u32(object as usize + DBaseActor::OFFSET_VPTR) as usize;
        let method = platform::read_u32(vtable + SLOT_DRAW_2D) as usize;
        platform::call1(method, object);
    }
}

// ---------------------------------------------------------------------------
// 0x8006CBA0 - bank constructor variant with an explicit owner
// ---------------------------------------------------------------------------

/// Creates an actor of profile `id` at `position` and `angles` as a child of
/// `owner`.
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
/// - `position`, `angles`: published through [`d_base_actor_set_tmp_ct_data`].
///
/// # Returns
/// The factory's object, or `0` for a zero owner. Declared `void` by Ghidra,
/// but `r3` is the factory's result, so it is returned here; the known caller
/// `0x80064680` discards it.
///
/// # Side effects
/// The two SDA stores of [`d_base_actor_set_tmp_ct_data`] plus `0x80162A70`'s work.
///
/// # Safety
/// The factory table must be live and `owner` must be `0` or a live object.
///
/// # Confidence
/// high - the full register permutation is visible in the disassembly and the
/// tail call is unchanged from [`d_base_actor_construct_8006ca80`].
///
/// Symbol: `dBaseActor_c::construct(unsigned short, dBase_c*, unsigned long, const mVec3_c*, const mAng3_c*)`
pub unsafe fn d_base_actor_construct_8006cba0(id: u32, owner: u32, arg_c: u32, position: u32, angles: u32) -> u32 {
    d_base_actor_set_tmp_ct_data(position, angles);
    d_base_create_base(id, owner, arg_c, GROUP_ACTOR)
}

// ---------------------------------------------------------------------------
// 0x8006CC00 - velocity from heading and speed
// ---------------------------------------------------------------------------

/// Turns the movement heading and forward speed into a velocity: X and Z from
/// the sine and cosine of `move_angle.y`, Y from gravity, limited by the fall
/// speed limit.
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
pub unsafe fn d_base_actor_calc_speed(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    // observed: `psq_l` through GQR3, which the game sets to 0x00050005 (u16,
    // as OSInitFastCast does): the angle is read unsigned, so 0x80BC is
    // 32956.0, not -32580.0. The table lookup rounds differently for the two.
    let heading = actor.move_angle().y() as u16 as f32 * read_f32(F32_FIDX_PER_ANGLE_UNIT);
    // observed: sine and cosine stay double in f31/f1; each product is one
    // `fmuls` (forward speed times the 25-bit multiplier), rounded once.
    let sine = w103_sin_cos_f1(FN_SIN_FIDX, heading);
    let cosine = w103_sin_cos_f1(FN_COS_FIDX, heading);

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

/// Rebuilds the model matrix from the position and the yaw.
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
pub unsafe fn d_base_actor_make_mtx(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    let pos = actor.pos();
    w211a_call_3f_1u(FN_PSMTX_TRANS, pos.x(), pos.y(), pos.z(), actor.matrix_addr());

    // The yaw (`angle.y`) goes through a stack halfword, as in the original.
    let yaw = crate::platform::GuestLocal::new(actor.angle().y() as u16);
    platform::call2(FN_MTX_ROTATE_Y, actor.matrix_addr(), yaw.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x8006CD00 - position += vector
// ---------------------------------------------------------------------------

/// Moves the actor by `delta`.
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
pub unsafe fn d_base_actor_pos_move_8006cd00(object: usize, delta: usize) {
    let pos = DBaseActor { addr: object as u32 }.pos();
    let delta = Vec3 { addr: delta as u32 };
    pos.set_x(pos.x() + delta.x());
    pos.set_y(pos.y() + delta.y());
    pos.set_z(pos.z() + delta.z());
}

// ---------------------------------------------------------------------------
// 0x8006CD40 - integrate the velocity into the position
// ---------------------------------------------------------------------------

/// Moves the actor by its own velocity.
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
/// The three stores of [`d_base_actor_pos_move_8006cd00`].
///
/// # Safety
/// Same as [`d_base_actor_pos_move_8006cd00`]; the velocity triple must be readable.
///
/// # Confidence
/// high - the tail call and its argument are literal.
///
/// Symbol: `dBaseActor_c::posMove()`
pub unsafe fn d_base_actor_pos_move_8006cd40(object: usize) {
    d_base_actor_pos_move_8006cd00(object, DBaseActor { addr: object as u32 }.speed().addr as usize);
}

// ---------------------------------------------------------------------------
// 0x8006CD50 - speed ramp, then re-seat the horizontal velocity
// ---------------------------------------------------------------------------

/// Applies acceleration to the forward speed, copies it to the X velocity and
/// applies gravity.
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
/// The conditional store of [`d_base_actor_calc_speed_f`], one unconditional store at
/// `+0xE8`, and the conditional store of [`d_base_actor_calc_fall_speed`].
///
/// # Safety
/// `object` must be live through `+0x11C`.
///
/// # Confidence
/// high - the call order, the copied word and the one store are literal.
///
/// Symbol: `dBaseActor_c::calcSpeedXY()`
pub unsafe fn d_base_actor_calc_speed_xy(object: usize) {
    let actor = DBaseActor { addr: object as u32 };
    d_base_actor_calc_speed_f(object);
    actor.speed().set_x(actor.forward_speed());
    d_base_actor_calc_fall_speed(object);
}

// ---------------------------------------------------------------------------
// 0x8006CD90 - step the horizontal velocity toward +0xF4
// ---------------------------------------------------------------------------

/// Moves the X velocity towards its target by one acceleration step.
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
pub unsafe fn d_base_actor_calc_speed_x(object: usize) {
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

/// Applies gravity to the Y velocity, not going below the Y target speed.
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
pub unsafe fn d_base_actor_calc_speed_y(object: usize) {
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

/// Moves the forward speed towards its target by one acceleration step.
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
pub unsafe fn d_base_actor_calc_speed_f(object: usize) {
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

/// Moves the Y velocity towards the fall speed limit by one gravity step.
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
pub unsafe fn d_base_actor_calc_fall_speed(object: usize) {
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

/// Writes the actor's centre (`pos + center_offset`) to `out`.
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
pub unsafe fn d_base_actor_get_center_pos_8006ced0(out: usize, src: usize) {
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

/// Counts the live actors with profile `prof_name`.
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
pub unsafe fn d_base_actor_get_prof_name_actor_num(_this: usize, prof_name: u32) -> u32 {
    platform::call2(FN_COUNT_PROFILE_IN_LIST, SDA_ACTOR_LIST as u32, prof_name)
}
