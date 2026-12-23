//! `dBase_c`, the root of every game object class.
//!
//! `dBase_c` sits between the framework class `fBase_c` (creation, deletion and
//! the per-frame `execute`/`draw` passes, in `resource/registry.rs`) and
//! `dBaseActor_c` (`base_actor.rs`, objects with a position). Its methods are
//! mostly the `pre*`/`post*` hooks the framework calls around each pass, each
//! forwarding to `fBase_c`.
//!
//! Start at [`d_base_ctor`], the constructor. Original address range
//! `0x8006C420..0x8006C6D0`; the class layout is `layouts/actor/dBase_c.json`.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8006c420ThisArr};
use crate::game::layouts::{DBase, FBase};
use crate::game::player::*;

/// Vtable slot of `getKindString`.
const SLOT_GET_KIND_STRING: usize = 0x4C;


// ---------------------------------------------------------------------------
// 0x8006C420 - constructor of the `dBase_c`-derived non-actor
// ---------------------------------------------------------------------------

/// Constructs a `dBase_c`: runs the framework constructor, clears the list of
/// owned objects (`+0x64`), installs the vtable, then caches the two debug
/// strings, the class kind (`+0x68`, from the virtual `getKindString`) and the
/// profile name (`+0x6C`, from `dProf_getName`).
///
/// # Original
/// - Ghidra: `FUN_8006C420` at `0x8006C420` (104 bytes)
/// - Symbol: `dBase_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8006c420_FUN_8006c420.c`
/// - observed: `0x8006C438: lis r4,0x8031` + `addi r4,r4,-3624` = `0x8030F1D8`;
///   `0x8006C45C: bcctr 20,0` is the `+0x4C` dispatch; `0x8006C464:
///   lhz r3,0x8(r31)` feeds `0x801017B0`.
///
/// # Arguments
/// - `this`: fresh block large enough for the base node plus `+0x64..+0x6F`.
///
/// # Returns
/// `this`, so the constructor composes like a C++ `__ct`.
///
/// # Side effects
/// The base constructor's writes plus four stores to `+0x60`, `+0x64`, `+0x68`
/// and `+0x6C`, and one virtual call.
///
/// # Safety
/// `this` must be a live, exclusively owned block and the registry roots the
/// base constructor touches must already be initialised.
///
/// # Confidence
/// high - every store, the vtable word and the two call sites are literal; the
/// `+0x68` string identity comes from `0x8006C660`'s export.
pub unsafe fn d_base_ctor(this: usize) -> usize {
    crate::resource::registry::f_base_construct(this);
    ActUnk8006c420ThisArr::at(this).set_unk_64(0);
    platform::write_u32(this + DBase::OFFSET_VPTR, VTABLE_D_BASE as u32);
    let kind_string = call_actor_slot1(this, SLOT_GET_KIND_STRING);
    DBase::at(this).set_kind_string(kind_string);
    let profile = FBase::at(this).profile_name();
    let profile_string = crate::engine::globals::d_prof_get_name(profile as u32);
    DBase::at(this).set_profile_name_string(profile_string);
    this
}

// ---------------------------------------------------------------------------
// 0x8006C490 - destructor / optional free
// ---------------------------------------------------------------------------

/// Destructs a `dBase_c`: clears its list of owned objects, runs the framework
/// destructor and, when `destroy` is positive, frees the memory.
///
/// Returns
/// `this`.
///
/// The guard before the clear tests the list's address `this + 0x64`, not its
/// contents (`addic. r3,r3,100`).
///
/// # Original
/// - Ghidra: `FUN_8006C490` at `0x8006C490` (104 bytes)
/// - Symbol: `dBase_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8006c490_FUN_8006c490.c`
/// - observed: `0x8006C4B4: 34630064 addic. r3,r3,100` then
///   `bl 0x801618C0`, `bl 0x80161C40(this,0)`, and `bl 0x80162920` only when
///   `0 < param_2`.
///
/// # Arguments
/// - `this`: object to destroy; `0` skips everything.
/// - `destroy`: signed count; only `> 0` frees the block.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// `0x801618C0(this + 0x64)`, `0x80161C40(this, 0)` and, when freeing,
/// `0x80162920(this)`. This is also vtable slot `+0x48` of
/// [`VTABLE_D_BASE`], so a virtual delete reaches it with `destroy = 1`
/// (`0x80161F60` dispatches `(+0x48)(this, 1)`).
///
/// # Safety
/// `this` must be null or a live object of this class; after a positive
/// `destroy` the pointer must not be used again.
///
/// # Confidence
/// high - the three guards and the three calls are literal, and the callees
/// already exist as `crate::resource::registry::{c_unary_tree_mg_clear, f_base_destroy,
/// f_base_operator_delete}`.
pub unsafe fn d_base_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 {
        // `addic. r3,r3,100`: the tested value is the 32-bit address, so
        // `this == 0xFFFFFF9C` (-100) is the one input that skips the clear.
        let list = (this as u32).wrapping_add(DBase::OFFSET_OWNER_SET as u32);
        if list != 0 {
            crate::resource::registry::c_unary_tree_mg_clear(list as usize);
        }
        crate::resource::registry::f_base_destroy(this, 0);
        if destroy > 0 {
            crate::resource::registry::f_base_operator_delete(this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8006C500 - registry lookup by key
// ---------------------------------------------------------------------------

/// Finds the next live object with profile id `key`, starting after `previous`
/// (`0` to start).
///
/// Returns `0` when there is none.
///
/// # Original
/// - Ghidra: `FUN_8006C500` at `0x8006C500` (64 bytes)
/// - Symbol: `dBase_c::searchBaseByProfName(unsigned short, const dBase_c*)`
/// - Evidence: `work/ghidra/main-gb/export/8006c500_FUN_8006c500.c`
/// - observed: `0x8006C508: 2C040000 cmpi cr0,4,r4,0` (the `4` is the `r4`
///   field, the condition register is `cr0`), then
///   `0x8006C51C: 480F6835 bl 0x80162D50`.
///
/// # Arguments
/// - `key`: lookup key forwarded in `r3` (callers pass class ids such as
///   `0x2B9`, or the `u16` at `r13 - 0x6F4E`).
/// - `previous`: previous match forwarded in `r4`; `0` starts the walk.
///
/// # Returns
/// The callee's result: the found node's `+0x10` word, or `0`.
///
/// # Side effects
/// None beyond the callee's list walk.
///
/// # Safety
/// The `0x80377A10` list must be initialised.
///
/// # Confidence
/// high - one compare, one dead store and one call; the `== 0` test is
/// reproduced literally even though it is a no-op.
pub unsafe fn d_base_search_base_by_prof_name(key: u32, previous: u32) -> u32 {
    let previous = if previous == 0 { 0 } else { previous };
    crate::resource::registry::f_manager_search_base_by_prof_name(key, previous)
}

// ---------------------------------------------------------------------------
// 0x8006C540 - vtable +0x0C predicate
// ---------------------------------------------------------------------------

/// Whether creation may go ahead: the framework's `preCreate` as 0 or 1.
///
/// # Original
/// - Ghidra: `FUN_8006C540` at `0x8006C540` (44 bytes)
/// - Symbol: `dBase_c::preCreate()`
/// - Evidence: `work/ghidra/main-gb/export/8006c540_FUN_8006c540.c`
/// - observed: `0x8006C54C: 480F5845 bl 0x80161D90`, then
///   `0x8006C550: 7C0300D0 neg r0,r3`, `0x8006C554: 7C001B78 or r0,r0,r3`,
///   `0x8006C558: 54030FFE rlwinm r3,r0,1,31,31`.
///
/// # Arguments
/// None (the leaf ignores `r3`).
///
/// # Returns
/// `1` for the value this build's callee returns, `0` for `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No preconditions.
///
/// # Confidence
/// high - three literal instructions around one call; the `rlwinm
/// r0,r0,1,31,31` fold is the same word the module already reads as
/// `(x.wrapping_neg() | x) >> 31` in `nw4r_snd_sound_archive_is_available`.
pub unsafe fn d_base_pre_create() -> u32 {
    let value = crate::resource::registry::f_base_pre_create();
    (value.wrapping_neg() | value) >> 31
}

// ---------------------------------------------------------------------------
// 0x8006C570 - vtable +0x10 thunk into 0x80161DA0
// ---------------------------------------------------------------------------

/// Forwards to the framework's `postCreate`.
///
/// # Original
/// - Ghidra: `thunk_FUN_80161da0` at `0x8006C570` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c570_thunk_FUN_80161da0.c`
/// - observed: the single word `0x480F5830` is `b 0x80161DA0`
///   (`0x8006C570 + 0x0F5830`), followed by twelve bytes of zero padding (the
///   next 16-byte-aligned entry starts at `0x8006C580`). This confirms the
///   wave 211 lane B chain `0x8006C8A0 -> 0x8006C570 -> 0x80161DA0`:
///   `0x8006C8A0` is `b 0x8006C570` (`0x4BFFFCD0`).
///
/// # Arguments
/// - `this`: object handed to the two-stage handler.
/// - `stage`: `1` or `2`; other values make the callee return at once.
///
/// # Returns
/// Nothing; the ultimate callee is `void`.
///
/// # Side effects
/// For `stage == 2`: two record copies from the `0x80377A20`/`0x80377A34`/
/// `0x80377A48` tables into `this + 0x24` / `this + 0x34` and the `+0x0C` or
/// `+0x0A` byte. For `stage == 1`: `0x80162510(this)`.
///
/// # Safety
/// `this` must satisfy `0x80161DA0`'s contract: `+0x24`/`+0x34` writable when
/// `stage == 2`, and a live object when `stage == 1`.
///
/// # Confidence
/// high for the body and the extent - 4 bytes is exactly one `b`, the branch
/// target was recomputed from the word, and the target is already translated as
/// `crate::resource::registry::f_base_post_create`.
///
/// Symbol: `dBase_c::postCreate(fBase_c::MAIN_STATE_e)`
pub unsafe fn d_base_post_create(this: usize, stage: u32) {
    crate::resource::registry::f_base_post_create(this, stage);
}

// ---------------------------------------------------------------------------
// 0x8006C580 - vtable +0x18 predicate
// ---------------------------------------------------------------------------

/// Whether deletion may go ahead: the framework's `preDelete` as 0 or 1.
///
/// # Original
/// - Ghidra: `FUN_8006C580` at `0x8006C580` (44 bytes)
/// - Symbol: `dBase_c::preDelete()`
/// - Evidence: `work/ghidra/main-gb/export/8006c580_FUN_8006c580.c`
/// - observed: `0x8006C58C: 480F5965 bl 0x80161EF0` with `r3` untouched since
///   entry (Ghidra prints the call as argument-less), then
///   `neg r0,r3` / `or r0,r0,r3` / `rlwinm r3,r0,1,31,31`.
///
/// # Arguments
/// - `this`: object forwarded in `r3`.
///
/// # Returns
/// `1` when the callee's flag is non-zero, `0` otherwise.
///
/// # Side effects
/// None; the callee only reads `+0x50` and calls two predicates.
///
/// # Safety
/// `this + 0x50` must be readable and the object live.
///
/// # Confidence
/// high - the passthrough of `r3`, the call and the three-instruction fold are
/// literal; the callee is already translated as
/// `crate::resource::registry::f_base_pre_delete`.
pub unsafe fn d_base_pre_delete(this: usize) -> u32 {
    let value = crate::resource::registry::f_base_pre_delete(this) as u32;
    (value.wrapping_neg() | value) >> 31
}

// ---------------------------------------------------------------------------
// 0x8006C5B0 - vtable +0x1C thunk into 0x80161F60
// ---------------------------------------------------------------------------

/// Forwards to the framework's `postDelete`.
///
/// # Original
/// - Ghidra: `thunk_FUN_80161f60` at `0x8006C5B0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c5b0_thunk_FUN_80161f60.c`
/// - observed: the single word `0x480F59B0` is `b 0x80161F60`
///   (`0x8006C5B0 + 0x0F59B0`), followed by twelve bytes of zero padding
///   (the next entry starts at `0x8006C5C0`).
///
/// # Arguments
/// - `this`: object handed to the teardown.
/// - `mode`: only `2` does anything; every other value returns immediately.
///
/// # Returns
/// Nothing; the ultimate callee is `void`.
///
/// # Side effects
/// For `mode == 2`: unlinks `this + 0x10` from the actor root, unlinks
/// `this + 0x44` from the group table, unlinks `this + 0x24`, releases the
/// `+0x5C` owner through its own vtable `+0x1C`, releases `+0x50` through
/// `0x80161920`, and then calls vtable `+0x48` as `(this, 1)` - i.e. it ends in
/// [`d_base_dtor`]'s virtual delete.
///
/// # Safety
/// `this` must be a live object of this class; after `mode == 2` it is freed.
///
/// # Confidence
/// high for the body and the extent - 4 bytes is exactly one `b`, the branch
/// target was recomputed from the word, and the target is already translated as
/// `crate::resource::registry::f_base_post_delete`.
///
/// Symbol: `dBase_c::postDelete(fBase_c::MAIN_STATE_e)`
pub unsafe fn d_base_post_delete(this: usize, mode: u32) {
    crate::resource::registry::f_base_post_delete(this, mode);
}

// ---------------------------------------------------------------------------
// 0x8006C5C0 - base-vtable slot +0x24
// ---------------------------------------------------------------------------

/// Whether this frame's update may run: calls the virtual `getKindString` (its
/// result is unused), then returns the framework's `preExecute`.
///
/// # Original
/// - Ghidra: `FUN_8006c5c0` at `0x8006C5C0` (64 bytes)
/// - Symbol: `dBase_c::preExecute()`
/// - Evidence: `work/ghidra/main-gb/export/8006c5c0_FUN_8006c5c0.c`
/// - Prologue 20 bytes at `0x8006C5C0` (`stwu`/`mfspr`/`stw`/`stw`/`mr`),
///   `blr` at `0x8006C5FC`; real extent `0x3C` = 60 bytes. The tsv's 64 is the
///   aligned slot up to the next entry at `0x8006C600`.
///
/// # Arguments
/// - `this`: live instance; `+0x60` holds the class vtable.
///
/// # Returns
/// `0x801620E0(this)`: `1` when `+0xB` is zero and bit 1 of `+0xF` is clear,
/// `0` otherwise. The epilogue restores only `r1`/`r31`, so the predicate's
/// `r3` is the function's own result - the sub-override `0x8006C8F0` consumes
/// it (`0x8006C8FC: bl 0x8006C5C0`, then `0x8006C900: cmpi cr0,3,r3,0`).
///
/// # Side effects
/// One indirect call through `vtable[0x4C]` (for both known vtables that is
/// [`d_base_get_kind_string`], the descriptor getter) with `this` as the only argument,
/// then `0x801620E0(this)`.
///
/// # Safety
/// `this + 0x60` must hold a live vtable and slot `+0x4C` must be a function
/// entry; `this` must satisfy the predicate's `+0xB`/`+0xF` preconditions.
///
/// # Confidence
/// high - the two-step vtable load, the `bcctr`, the `bl` target and the
/// surviving `r3` are all literal. `// unknown:` why the slot result itself is
/// discarded; the call is kept because it is unconditional in the image.
pub unsafe fn d_base_pre_execute(this: usize) -> u32 {
    // observed: `lwz r12,0x60(r3)` / `lwz r12,0x4c(r12)` / `mtspr CTR` /
    // `bcctr`; `r3` is never rewritten, so the slot receives `this` and no
    // other argument (`r4` is untouched and therefore not part of the call).
    let vtable = platform::read_u32(this + FBase::OFFSET_VPTR) as usize;
    let method = platform::read_u32(vtable + SLOT_GET_KIND_STRING) as usize;
    platform::call1(method, this as u32);
    platform::call1(FN_F_BASE_PRE_EXECUTE, this as u32)
}

// ---------------------------------------------------------------------------
// 0x8006C600 - tail-branch thunk to the empty `0x80162110`
// ---------------------------------------------------------------------------

/// Forwards to the framework's `postExecute`, which does nothing.
///
/// # Original
/// - Ghidra: `thunk_FUN_80162110` at `0x8006C600` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c600_thunk_FUN_80162110.c`
/// - Raw word `0x480F5B10` = `b 0x80162110` (`LI` = `+0x000F5B10`,
///   `0x8006C600 + 0xF5B10 = 0x80162110`). The tsv's 4 bytes is the whole
///   body; the following 8 bytes belong to the next 4-byte-aligned entry.
///
/// # Arguments
/// None. The tail branch forwards whatever the caller left in `r3..`, but the
/// target is a bare `blr` (4 bytes, `void FUN_80162110(void)`), so no
/// argument is observed.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None; the target is an empty leaf. The body exists only to occupy base
/// vtable slot `+0x28`.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - one raw branch word; the target's body was checked to be `blr`.
///
/// Symbol: `dBase_c::postExecute(fBase_c::MAIN_STATE_e)`
pub unsafe fn d_base_post_execute() {
    platform::call0(FN_F_BASE_POST_EXECUTE);
}

// ---------------------------------------------------------------------------
// 0x8006C610 - base-vtable slot +0x30
// ---------------------------------------------------------------------------

/// Saves the game's random seed (into `0x80429D90`), then returns whether the
/// object may draw, from the framework's `preDraw`.
///
/// # Original
/// - Ghidra: `FUN_8006c610` at `0x8006C610` (56 bytes)
/// - Symbol: `dBase_c::preDraw()`
/// - Evidence: `work/ghidra/main-gb/export/8006c610_FUN_8006c610.c`
/// - Prologue 20 bytes at `0x8006C610`, `blr` at `0x8006C644`; real extent
///   `0x34` = 52 bytes. The tsv's 56 is the aligned slot up to `0x8006C650`
///   (whose own 4-byte `b 0x80162210` thunk is a separate entry).
///
/// # Arguments
/// - `this`: instance handed to the predicate.
///
/// # Returns
/// `0x801621E0(this)`: the same `+0xB`/`+0xF`-bit predicate as
/// [`FN_F_BASE_PRE_EXECUTE`], testing bit 3. The epilogue restores only
/// `r1`/`r31`, so that result is left in `r3` and is the function's own return
/// value - the sub-override `0x8006C9F0` consumes it
/// (`0x8006CA04: bl 0x8006C610`, then `0x8006CA08: cmpi cr0,3,r3,0`).
///
/// # Side effects
/// `0x800B2EC0()` is read and stored at `0x80429D90`, then `0x801621E0(this)`
/// is called. `// inferred:` the pair mirrors the base class's "publish the
/// current scale record, then test the resource state" refresh.
///
/// # Safety
/// `this` must satisfy the predicate's `+0xB`/`+0xF` preconditions.
///
/// # Confidence
/// high - the call, the SDA store address, the argument and the surviving `r3`
/// are literal.
pub unsafe fn d_base_pre_draw(this: usize) -> u32 {
    let value = call0_u32(FN_GET_RANDOM_SEED);
    platform::write_u32(SDA_SAVED_RANDOM_SEED, value);
    platform::call1(FN_F_BASE_PRE_DRAW, this as u32)
}

// ---------------------------------------------------------------------------
// 0x8006C660 - class-descriptor getter (vtable slot +0x4C)
// ---------------------------------------------------------------------------

/// Returns the class kind string, a Shift-JIS label meaning "other (non-actor
/// derived from dBase_c)".
///
/// # Original
/// - Ghidra: `FUN_8006c660` at `0x8006C660` (12 bytes)
/// - Symbol: `dBase_c::getKindString() const`
/// - Evidence: `work/ghidra/main-gb/export/8006c660_FUN_8006c660.c`
/// - Literal `lis r3,0x8031` / `addi r3,r3,-0x0E48` / `blr`; real extent
///   12 bytes, matching the tsv.
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x8030F1B8`. `+0xA` of that block holds the ASCII bytes `Base_c`, so the
/// block is read as the class-name/type record; it is reached through vtable
/// slot `+0x4C` of both `0x8030F1D8` and `0x8030F228`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the result is a static address, not a dereference.
///
/// # Confidence
/// high - the two immediates are the whole body; the "class descriptor"
/// reading is `// inferred:` from the embedded `Base_c` name.
pub unsafe fn d_base_get_kind_string() -> usize {
    KIND_STRING_D_BASE
}

// ---------------------------------------------------------------------------
// 0x8006C690 - install the two SDA callbacks
// ---------------------------------------------------------------------------

/// Installs the two callbacks of the resource loader: a function returning `2`
/// and an empty one.
///
/// # Original
/// - Ghidra: `FUN_8006c690` at `0x8006C690` (28 bytes)
/// - Symbol: `dBase_c::initLoader()`
/// - Evidence: `work/ghidra/main-gb/export/8006c690_FUN_8006c690.c`
/// - Seven instructions, `blr` at `0x8006C6A8`; real extent `0x1C` = 28 bytes,
///   matching the tsv.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two SDA word stores. The second operand Ghidra prints as `DAT_8006c680` is
/// in fact a 4-byte `blr` leaf; the first, `LAB_8006c670`, is `li r3,2; blr`.
/// `// inferred:` this is a static class-registration hook that publishes a
/// "type id = 2" getter and a no-op destructor for the family.
///
/// # Safety
/// Both SDA words must be writable.
///
/// # Confidence
/// medium - the stores and addresses are literal; the role of the pair is
/// inferred from the stub bodies only.
pub unsafe fn d_base_init_loader() {
    platform::write_u32(SDA_LOADER_CALLBACK_A, FN_LOADER_RETURN_TWO as u32);
    platform::write_u32(SDA_LOADER_CALLBACK_B, FN_LOADER_NOTHING as u32);
}

/// Creates a new object of profile `id` as a child of `owner`
/// (`fBase_c::createChild`).
///
/// Returns `0` without an owner.
///
/// # Original
/// - Ghidra: `thunk_FUN_80162b00` at `0x8006C6B0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c6b0_thunk_FUN_80162b00.c`
/// - observed: the raw word `0x480F6450` is `b 0x80162B00`
///   (`0x8006C6B0 + 0xF6450 = 0x80162B00`); the following 12 bytes are padding.
///   The target is `cmpi r4,0` / `beq -> li r3,0` / `addi r4,r4,16` /
///   `b 0x80162A70`, so a zero owner short-circuits to `0` and otherwise the
///   factory is entered with `owner + 0x10`.
///
/// # Arguments
/// * `id` - bank id; only the low 16 bits index the factory table.
/// * `owner` - owning object; `0` makes the call return `0`.
/// * `arg_c`, `flag` - passed through unchanged in `r5`/`r6`.
///
/// # Returns
/// The factory's object, or `0` when `owner` is zero or the build fails.
///
/// # Side effects
/// Whatever `0x80162A70` does.
///
/// # Safety
/// The factory table and the selected entry must be live.
///
/// # Confidence
/// high - a single `b`, and the target's guard and offset are literal.
///
/// Symbol: `dBase_c::createBase(unsigned short, dBase_c*, unsigned long, unsigned char)`
pub unsafe fn d_base_create_base(id: u32, owner: u32, arg_c: u32, flag: u32) -> u32 {
    if owner == 0 {
        return 0;
    }
    // `b 0x80162B00` / `b 0x80162A70`: the factory's 0x10 frame sits right under the caller's.
    platform::in_frame(0x8016_2A70, || crate::resource::registry::f_base_f_base_make(id, owner.wrapping_add(0x10), arg_c, flag))
}

/// Creates a new object of profile `id` with no parent (`fBase_c::createRoot`).
///
/// # Original
/// - Ghidra: `thunk_FUN_80162b20` at `0x8006C6C0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006c6c0_thunk_FUN_80162b20.c`
/// - observed: the raw word `0x480F6460` is `b 0x80162B20`
///   (`0x8006C6C0 + 0xF6460 = 0x80162B20`); the following 12 bytes are padding.
///   The target is `mr r0,r4` / `mr r6,r5` / `li r4,0` / `mr r5,r0` /
///   `b 0x80162A70`, i.e. the fourth argument is dropped into the second slot.
///
/// # Arguments
/// * `id` - bank id; only the low 16 bits index the factory table.
/// * `arg_b` - forwarded as the third factory argument (`r5`).
/// * `flag` - forwarded as the fourth factory argument (`r6`).
///
/// # Returns
/// The factory's object, or `0` when the build fails.
///
/// # Side effects
/// Whatever `0x80162A70` does.
///
/// # Safety
/// The factory table and the selected entry must be live.
///
/// # Confidence
/// high - a single `b`, and the register permutation is read directly from the
/// five-word target body.
///
/// Symbol: `dBase_c::createRoot(unsigned short, unsigned long, unsigned char)`
pub unsafe fn d_base_create_root(id: u32, arg_b: u32, flag: u32) -> u32 {
    platform::in_frame(0x8016_2A70, || crate::resource::registry::f_base_f_base_make(id, 0, arg_b, flag))
}
