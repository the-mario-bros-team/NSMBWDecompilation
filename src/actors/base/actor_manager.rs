//! `dActorMng_c`: 17 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80066a40ObjectArr, ActUnk80066ec0ObjectArr};
use crate::game::layouts::{ActUnk80066ec0VtableView};
use crate::game::layouts::{DActorMngCArgCursor, DActorMngCCursor, DActorMngCPoint, DActorMngCRecord, DActorMngCSource, DActorMngCTypeCursor};
use crate::game::layouts::{PlUnk80066a40, PlUnk80429d40};
use crate::game::layouts::{DBgParameter, DScStage, MVec3};
use crate::game::layouts::{DActor, DActorMng, DBaseActor, DaPlBase, FBase};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x800663E0 - (ptr, count) releaser
// ---------------------------------------------------------------------------

/// Frees `object` when `count` is positive, and returns `object` either way.
///
/// This is the element releaser handed to `0x802DCA98` by [`d_actor_mng_dtor`]; it
/// is the same `(ptr, count)` shape as `s_f_state_id_c_da_rot_objs_base_c_dt`, minus the `0x8015F800`
/// teardown.
///
/// # Original
/// - Ghidra: `FUN_800663e0` at `0x800663E0` (64 bytes)
/// - Symbol: `dActorMng_c::FloorEntryInfo::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/800663e0_FUN_800663e0.c`
/// - observed: `blr` at `0x8006641C`, so the 64-byte size is the real extent.
///
/// # Arguments
/// - `object`: block to release; `0` is a no-op.
/// - `count`: when `> 0` the block is freed, otherwise it is left alone. The
///   export's `0 < param_2` and the `bc 4,1` at `0x80066400` agree.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// `0x802B9280(object)` on the `count > 0` path.
///
/// # Safety
/// `object` must be a live allocation or `0`.
///
/// # Confidence
/// high - two compares, one call, one `blr`.
pub unsafe fn d_actor_mng_c_floor_entry_info_dtor(object: u32, count: i32) -> u32 {
    if object != 0 && count > 0 {
        platform::call1(DEALLOC_802B9280, object);
    }
    object
}

// ---------------------------------------------------------------------------
// 0x80066420 - clear the +0x48 container and reset the angle source
// ---------------------------------------------------------------------------

/// Destructor of the effect object: drops the `0x20`-element container at
/// `+0x48`, resets the angle source word, and frees the object when asked.
///
/// Sequence (observed):
/// 1. `0x80429D40` is cleared to `0` (the same word `0x800665D0` reads as its
///    first argument and `ride_lift_init_set` reads as the angle source);
/// 2. `0x802DCA98(this + 0x48, 0x800663E0, 0x10, 0x20)` - the container at
///    `+0x48` is dropped with [`d_actor_mng_c_floor_entry_info_dtor`] as the per-element releaser,
///    element stride `0x10` and `0x20` elements;
/// 3. `0x802B9280(this)` when `count > 0`;
/// 4. returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80066420` at `0x80066420` (112 bytes)
/// - Symbol: `dActorMng_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/80066420_FUN_80066420.c`
/// - observed: `blr` at `0x8006648C`, so the 112-byte size is the real extent.
/// - observed: `stw r0,-0x5940(r13)` at `0x8006644C` is `0x80429D40`, the
///   angle-source word, not a local.
///
/// # Arguments
/// - `this`: object owning the container at `+0x48`.
/// - `count`: forwarded to the free decision; `> 0` frees `this`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Clears one SDA word, drops up to `0x20` container elements, may free `this`.
///
/// # Safety
/// `this` must be `0` or a live object with a valid container at `+0x48`.
///
/// # Confidence
/// high - the export matches the disassembly instruction for instruction; the
/// container role of `0x802DCA98` is inferred from the releaser argument and
/// from the existing `W92_TIMER_REMOVE_802DCA98` name, which records a
/// different argument shape (`(record, callback, 8, 6)`) at another site.
pub unsafe fn d_actor_mng_dtor(this: u32, count: i32) -> u32 {
    if this != 0 {
        platform::write_u32(W92_ANGLE_SOURCE_80429D40, 0);
        platform::call4(
            W92_TIMER_REMOVE_802DCA98,
            this.wrapping_add(0x48),
            0x8006_63E0,
            0x10,
            0x20,
        );
        if count > 0 {
            platform::call1(DEALLOC_802B9280, this);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80066490 - reset the effect object
// ---------------------------------------------------------------------------

/// Zeroes nine words of the effect object and seeds the `+0x44` float with
/// `-8000.0f`, then runs the two reset callees.
///
/// The stores are `+0x18`, `+0x1C`, `+0x44` (`stfs`, `-8000.0f`), `+0x30`,
/// `+0x20`, `+0x3C`, `+0x38`, `+0x14`, `+0x28`. The `li r0,0` at `0x800664A0`
/// between the float load and the float store writes the *integer* register
/// `r0`, not `f0`, which is why `+0x44` keeps the sentinel.
///
/// # Original
/// - Ghidra: `FUN_80066490` at `0x80066490` (96 bytes)
/// - Symbol: `dActorMng_c::ActorInfoAllClear()`
/// - Evidence: `work/ghidra/main-gb/export/80066490_FUN_80066490.c`
/// - observed: `blr` at `0x800664EC`, so the 96-byte size is the real extent.
/// - observed: `lfs r0,r2-0x74EC` resolves to `0x8042BB94` = `-8000.0f` with
///   `r2 = 0x80433080`.
///
/// # Arguments
/// - `this`: effect object; `+0x14..+0x44` must be writable.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Nine stores, then `0x80066820(this)` and `0x800DBE30(this)`.
///
/// # Safety
/// `this` must point to a live object.
///
/// # Confidence
/// medium - the stores and constants are literal; both callees are untranslated
/// and their role is only known as "part of the reset sequence".
pub unsafe fn d_actor_mng_actor_info_all_clear(this: usize) {
    let sentinel = platform::read_f32(INIT_8042BB94_F);
    DActorMng::at(this).set_unk_18(0);
    DActorMng::at(this).set_unk_1c(0);
    DActorMng::at(this).set_unk_44(sentinel);
    DActorMng::at(this).set_unk_30(0);
    DActorMng::at(this).set_unk_20(0);
    DActorMng::at(this).set_unk_3c(0);
    DActorMng::at(this).set_unk_38(0);
    DActorMng::at(this).set_unk_14(0);
    DActorMng::at(this).set_unk_28(0);
    platform::call1(FN_80066820_F, this as u32);
    platform::call1(FN_800DBE30_F, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800664F0 - stage id of the active player slot
// ---------------------------------------------------------------------------

/// Returns the 16-bit scene/stage id of the active player slot.
///
/// `0x80429E98 + 0x3B0 * [0x8042A1C8][0x120E]` is the stage record; a zero word
/// at its `+0x2C` means "no record" and turns the first argument into `0`. The
/// variant byte `+0x120F` is the second argument. The result is truncated with
/// `rlwinm r3,r3,0,16,31`, i.e. zero-extended to 16 bits.
///
/// The record lookup is the sequence already factored out into
/// [`w18_stage_record`], so that helper is reused.
///
/// # Original
/// - Ghidra: `FUN_800664f0` at `0x800664F0` (80 bytes)
/// - Symbol: `dActorMng_c::getEnvLightNo()`
/// - Evidence: `work/ghidra/main-gb/export/800664f0_FUN_800664f0.c`
/// - observed: `blr` at `0x8006653C`, so the 80-byte size is the real extent.
///
/// # Arguments
/// None; the slot index and the variant byte both come from the live player
/// array.
///
/// # Returns
/// The low 16 bits of `0x8008E6B0(record, variant)`.
///
/// # Side effects
/// Reads three SDA words / two bytes; no writes.
///
/// # Safety
/// `[0x8042A1C8]` and `[0x80429E98]` must be live if a record is expected.
///
/// # Confidence
/// high - the arithmetic, the zero test and the truncation are literal; the
/// "stage id" reading comes from `crate::game::bases::bind_stage_env_resources_807b8cb0`, which uses
/// the same callee for the same purpose.
pub unsafe fn d_actor_mng_get_env_light_no() -> u16 {
    let players = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    let variant = DScStage::at(players).unk_120f() as u32;
    platform::call2(
        SCENE_ID_8008E6B0_F,
        w18_stage_record() as u32,
        variant,
    ) as u16
}

// ---------------------------------------------------------------------------
// 0x80066540 - predicate: the stage id is 2
// ---------------------------------------------------------------------------

/// Reports whether [`d_actor_mng_get_env_light_no`] returns `2`.
///
/// The original computes `cntlzw(value - 2) >> 5`, which is `1` only for
/// `value == 2`; the shift form is kept so the body reads like the instruction
/// stream.
///
/// # Original
/// - Ghidra: `FUN_80066540` at `0x80066540` (44 bytes)
/// - Symbol: `dActorMng_c::envAllWaterCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80066540_FUN_80066540.c`
/// - observed: `blr` at `0x80066568`, so the 44-byte size is the real extent.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when the stage id is `2`, else `0`.
///
/// # Side effects
/// Same read-only stage lookup as [`d_actor_mng_get_env_light_no`].
///
/// # Safety
/// Same requirement as [`d_actor_mng_get_env_light_no`].
///
/// # Confidence
/// high - three instructions after the call.
pub unsafe fn d_actor_mng_env_all_water_check() -> u32 {
    let value = d_actor_mng_get_env_light_no() as u32;
    value.wrapping_sub(2).leading_zeros() >> 5
}

// ---------------------------------------------------------------------------
// 0x80066570 - predicate: the stage id is 12
// ---------------------------------------------------------------------------

/// Reports whether [`d_actor_mng_get_env_light_no`] returns `12`.
///
/// Same `cntlzw` idiom as [`d_actor_mng_env_all_water_check`], with `12` as the bias.
///
/// # Original
/// - Ghidra: `FUN_80066570` at `0x80066570` (44 bytes)
/// - Symbol: `dActorMng_c::envObakeCheck()`
/// - Evidence: `work/ghidra/main-gb/export/80066570_FUN_80066570.c`
/// - observed: `blr` at `0x80066598`, so the 44-byte size is the real extent.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` when the stage id is `12`, else `0`.
///
/// # Side effects
/// Same read-only stage lookup as [`d_actor_mng_get_env_light_no`].
///
/// # Safety
/// Same requirement as [`d_actor_mng_get_env_light_no`].
///
/// # Confidence
/// high - three instructions after the call.
pub unsafe fn d_actor_mng_env_obake_check() -> u32 {
    let value = d_actor_mng_get_env_light_no() as u32;
    value.wrapping_sub(12).leading_zeros() >> 5
}

// ---------------------------------------------------------------------------
// 0x800665D0 - 32-entry angle ramp
// ---------------------------------------------------------------------------

/// Returns the current angle of a 32-entry ramp and advances the source.
///
/// The source object keeps a 5-bit index in the low bits of its `+0x0C` byte.
/// The returned value is `base - 8.0f * index` with `base = 400.0f` for
/// `mode != 1` and `base = -3100.0f` for `mode == 1`; the index is then stored
/// back as `(index + 1) & 0x1F`. The index is read *before* the store, and the
/// u32-to-double conversion is the usual `0x43300000` bias pair, so
/// `8.0f * (index as f32)` is exact.
///
/// The hardware result is in `f1` (a single), which is why the export types the
/// return as `double`; this body returns `f32`.
///
/// # Original
/// - Ghidra: `FUN_800665d0` at `0x800665D0` (84 bytes)
/// - Symbol: `dActorMng_c::getObjBgZpos(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/800665d0_FUN_800665d0.c`
/// - observed: `blr` at `0x80066620`, so the 84-byte size is the real extent.
/// - observed: `0x8042BB98` = `400.0f`, `0x8042BB9C` = `-3100.0f`,
///   `0x8042BBA0` = `8.0f`, `0x8042BBA8` = `2^52` with `r2 = 0x80433080`.
///
/// # Arguments
/// - `source`: object whose `+0x0C` byte holds the 5-bit index. `ride_lift_init_set`
///   passes the word at `0x80429D40` here with `mode = 0`.
/// - `mode`: `1` selects the alternate base, anything else the `400.0f` one.
///
/// # Returns
/// `base - 8.0f * index`, as a single.
///
/// # Side effects
/// Advances the index byte at `source + 0x0C` modulo 32.
///
/// # Safety
/// `source + 0x0C` must be readable and writable.
///
/// # Confidence
/// high - the ring arithmetic and both constants are literal; "angle" is the
/// role this module already records for the call site in `ride_lift_init_set`.
pub unsafe fn d_actor_mng_get_obj_bg_zpos(source: usize, mode: u32) -> f32 {
    let mut base = platform::read_f32(ANGLE_BASE_8042BB98_F);
    let index = (DActorMngCSource::at(source).unk_c() & 0x1F) as u32;
    if mode == 1 {
        base = platform::read_f32(ANGLE_ALT_8042BB9C_F);
    }
    let step = platform::read_f32(STEP_8042BBA0_F);
    DActorMngCSource::at(source).set_unk_c(((index + 1) & 0x1F) as u8);
    base - step * (index as f32)
}

// ---------------------------------------------------------------------------
// 0x80066630 - spawn a burst of type-0x193 actors
// ---------------------------------------------------------------------------

/// Spawns `count` type-`0x193` actors at the given position, walking the x
/// coordinate down by `8.0f` per actor, and hands each one the same id `packed`
/// from the selector byte and the loop index.
///
/// Sequence (observed):
/// 1. the three position floats are copied to a stack block; the x component is
///    then replaced by `0x80101AA0(x)`, which takes only `f1`;
/// 2. the z component is overwritten with `500.0f` when `kind == 0` and with
///    `-3000.0f` otherwise, and `kind` is latched into `0x80429D28`;
/// 3. for `i in 0..count`: `0x80064610(0x193, i | (selector & 0xFF) << 4,
///    &block, 0, kind)`; when it returns an object, the block is reloaded from
///    that object, its x is decremented by `8.0f` and the triple is stored back;
/// 4. `selector` becomes `(selector == 0) as u32` after every iteration, so the
///    packed high nibble only affects the first spawn.
///
/// The `0x80064610` result word is `r3`; the export types the callee `void`
/// because its own tail call returns nothing useful, but this module already
/// relies on the same returned word in `da_pl_base_get_power_change_type`'s neighbours.
///
/// # Original
/// - Ghidra: `FUN_80066630` at `0x80066630` (272 bytes)
/// - Symbol: `dActorMng_c::createUpCoin(const mVec3_c&, unsigned char, unsigned char, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80066630_FUN_80066630.c`
/// - observed: `blr` at `0x8006673C`, and the next entry starts at `0x80066740`,
///   so the real extent is 272 bytes. The older
///   `work/ghidra/main/export/functions.tsv` lists 28 bytes for this address;
///   that is a split artefact and is not used.
/// - observed: `lfs f1,0(r4)`, `lfs f2,4(r4)`, `lfs f0,8(r4)` are the three
///   components, and `stfs f1,8(r1)` after `bl 0x80101AA0` re-writes only the
///   first of them.
/// - observed: `rlwinm r4,5,20,27` (i.e. `(selector & 0xFF) << 4`) matches the
///   export's `(param_3 & 0xff) << 4`; `0x8042BBB0` = `500.0f` and
///   `0x8042BBB4` = `-3000.0f`.
///
/// # Arguments
/// - `owner`: not read. Every call site passes the word at `0x80429D40`.
/// - `pos`: three readable floats; only the first is transformed.
/// - `selector`: bits `0..=7` become the high nibble of the first spawn id.
/// - `count`: number of actors, signed.
/// - `kind`: `0` or not; picks the z seed and is forwarded to the spawner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Latches `kind` at `0x80429D28`, spawns up to `count` actors, and rewrites the
/// x of every actor it spawned.
///
/// # Safety
/// `pos` must be readable for three floats; the spawner and the x transform
/// must be live.
///
/// # Confidence
/// medium - the control flow, the constants, the id packing and the per-actor
/// rewrite are literal; `0x80101AA0` is untranslated and `owner` is unused, so
/// the "transform" reading rests on `crate::game::bases`'s call site.
pub unsafe fn d_actor_mng_create_up_coin(owner: u32, pos: usize, selector: u32, count: i32, kind: u32) {
    let _ = owner;
    // observed 0x800666B8 `addi r5,r1,8`: the block is the original's `r1+8`;
    // 0x8006CA70 keeps its address in 0x80429D98.
    let mut block = crate::platform::GuestLocal::at_frame(8, [
        MVec3::at(pos).x(),
        MVec3::at(pos).y(),
        MVec3::at(pos).z(),
    ]);
    let transform = crate::platform::guest_fn!(XFORM_80101AA0_F, fn(f32) -> f32);
    block[0] = transform(block[0]);
    block[2] = if kind == 0 {
        platform::read_f32(BURST_Z_A_8042BBB0_F)
    } else {
        platform::read_f32(BURST_Z_B_8042BBB4_F)
    };
    platform::write_u8(BURST_KIND_80429D28_F, kind as u8);
    let step = platform::read_f32(STEP_8042BBA0_F);

    let mut packed_selector = selector;
    let mut index: i32 = 0;
    while index < count {
        let packed = (index as u32) | ((packed_selector & 0xFF) << 4);
        let spawned = platform::call5(
            SPAWN_80064610,
            0x193,
            packed,
            block.as_mut_ptr() as u32,
            0,
            kind,
        ) as usize;
        if spawned != 0 {
            block[0] = DBaseActor::at(spawned).pos().x() - step;
            block[1] = DBaseActor::at(spawned).pos().y();
            block[2] = DBaseActor::at(spawned).pos().z();
            DBaseActor::at(spawned).pos().set_x(block[0]);
            DBaseActor::at(spawned).pos().set_y(block[1]);
            DBaseActor::at(spawned).pos().set_z(block[2]);
        }
        // observed 0x80066704: `cntlzw` + `rlwinm r31,r0,27,24,31`, which keeps
        // the selector alive for the first iteration only.
        packed_selector = (packed_selector.leading_zeros() >> 5) & 0xFF;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80066740 / 0x800667B0 - spawn a run of type-0x191 actors
// ---------------------------------------------------------------------------

/// Spawns `count` type-`0x191` actors with spawn selector `0x0C`.
///
/// The run starts at selector `0` and advances by `0x10` per actor, so the
/// selectors are `0x0C, 0x1C, 0x2C, ...`; the second argument of the spawn call
/// is the actor's owner block and the fifth is the tag byte latched into
/// `0x80429D10`. [`d_actor_mng_create_block_down_coin`] is the identical run with selector base `0x6`.
///
/// # Original
/// - Ghidra: `FUN_80066740` at `0x80066740` (108 bytes)
/// - Symbol: `dActorMng_c::createJumpCoin(const mVec3_c&, unsigned char, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/80066740_FUN_80066740.c`
/// - observed: save stub at `0x802DCD74`, the `blr` at `0x800667A8`;
///   108 bytes exact.
///
/// # Arguments
/// - `_unused`: `r3`, never read. The callers use it as a scratch register and
///   the save stub hands it back untouched.
/// - `owner`: third argument of [`d_actor_construct_80064610`].
/// - `count`: number of actors, compared signed (`cmp` + `bge`).
/// - `tag`: fifth argument of [`d_actor_construct_80064610`], latched as a byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `count` actor creations and `count` writes of the SDA tag byte.
///
/// # Safety
/// `owner` must be a valid third argument of `0x8006CA80` and `count` must be
/// non-negative.
///
/// # Confidence
/// high - the constant `0x191`, the `ori` selector bias and the `0x10` step are
/// literal; the export's `extraout_r4` is the caller's `r4`, which the
/// disassembly shows moved into `r5` (`mr r5,r27` at `0x8006676C`).
pub unsafe fn d_actor_mng_create_jump_coin(_unused: u32, owner: u32, count: i32, tag: u32) {
    let mut selector: u32 = 0;
    let mut index: i32 = 0;
    while index < count {
        d_actor_construct_80064610(0x191, selector | 0x0C, owner, 0, tag);
        selector += 0x10;
        index += 1;
    }
}

/// Spawns `count` type-`0x191` actors with spawn selector base `0x6`.
///
/// Byte-for-byte the same loop as [`d_actor_mng_create_jump_coin`] with `ori r4,r31,0x6`
/// instead of `0x0C`, so the selectors are `0x06, 0x16, 0x26, ...`.
///
/// # Original
/// - Ghidra: `FUN_800667B0` at `0x800667B0` (108 bytes)
/// - Symbol: `dActorMng_c::createBlockDownCoin(const mVec3_c&, unsigned char, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/800667b0_FUN_800667b0.c`
/// - observed: save stub at `0x802DCD74`, the `blr` at `0x80066818`;
///   108 bytes exact.
///
/// # Arguments
/// Same as [`d_actor_mng_create_jump_coin`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `count` actor creations and `count` writes of the SDA tag byte.
///
/// # Safety
/// Same as [`d_actor_mng_create_jump_coin`].
///
/// # Confidence
/// high - the only difference from [`d_actor_mng_create_jump_coin`] is the `0x6` selector bias
/// at `0x800667E4`, which the export prints literally.
pub unsafe fn d_actor_mng_create_block_down_coin(_unused: u32, owner: u32, count: i32, tag: u32) {
    let mut selector: u32 = 0;
    let mut index: i32 = 0;
    while index < count {
        d_actor_construct_80064610(0x191, selector | 0x06, owner, 0, tag);
        selector += 0x10;
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x80066820 - clear the 32-entry effect-slot array
// ---------------------------------------------------------------------------

/// Clears the `+0x10` word and the 32 sixteen-byte effect slots at
/// `+0x48..+0x248`.
///
/// Each slot is `(x, y, radius, active)` - `f32, f32, f32, u32` - matching the
/// reader [`d_actor_mng_floor_entry_buffer_check`]. Every float is set to `0.0f` and the trailing word to
/// `0`, so "cleared" and "inactive" coincide.
///
/// # Original
/// - Ghidra: `FUN_80066820` at `0x80066820` (56 bytes)
/// - Symbol: `dActorMng_c::floorEntryBufferAllClear()`
/// - Evidence: `work/ghidra/main-gb/export/80066820_FUN_80066820.c`
/// - observed: no prologue at all, the `blr` at `0x80066854`; 56 bytes exact.
///
/// # Arguments
/// - `object`: object whose `+0x10` word and `+0x48..+0x248` slots are cleared.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x202` bytes (`0x10` plus 32 Ã— `0x10`).
///
/// # Safety
/// `object` must be writable for `0x248` bytes.
///
/// # Confidence
/// high - the bound `object + 0x248` and the `0x10` step are literal; the
/// cleared float is `0x8042BBB8` (`0.0f`), not the `-8000.0f` sentinel at
/// `0x8042BB94` that the sibling `0x80066C60` uses.
pub unsafe fn d_actor_mng_floor_entry_buffer_all_clear(object: usize) {
    DActorMng::at(object).set_unk_10(0);
    let fill = read_f32(F32_ZERO_8042BBB8_A);
    let mut cursor = object + 0x48;
    while cursor < object + 0x248 {
        DActorMngCCursor::at(cursor as usize).set_unk_0(fill);
        DActorMngCCursor::at(cursor as usize).set_unk_4(fill);
        DActorMngCCursor::at(cursor as usize).set_unk_8(fill);
        DActorMngCCursor::at(cursor as usize).set_unk_c(0);
        cursor += 0x10;
    }
}

// ---------------------------------------------------------------------------
// 0x800668F0 - is a point inside one of the occupied effect-slot circles
// ---------------------------------------------------------------------------

/// Reports whether `point` lies strictly inside one of the 32 effect-slot
/// circles that the `+0x54` word marks occupied.
///
/// The walk stops at the first occupied slot whose stored radius `+0x50` is
/// greater than the distance from the slot's `(+0x48, +0x4C)` centre; an
/// unoccupied slot (or one whose radius does not cover the point) is skipped.
/// Both centre components are compared through `abs`, so the test uses the
/// axis-aligned deltas.
///
/// # Original
/// - Ghidra: `FUN_800668F0` at `0x800668F0` (188 bytes)
/// - Symbol: `dActorMng_c::floorEntryBufferCheck(mVec2_c*)`
/// - Evidence: `work/ghidra/main-gb/export/800668f0_FUN_800668f0.c`
/// - observed: prologue through the three `stw` saves, the `blr` at
///   `0x800669A8`; 188 bytes exact.
///
/// # Arguments
/// - `record`: first of the 32 sixteen-byte slots (nominally `object + 0x48`).
/// - `point`: two readable `f32` (x, y).
///
/// # Returns
/// `1` when an occupied circle contains the point, `0` after all 32 slots.
///
/// # Side effects
/// None; the two spill slots at `0x80066948`/`0x80066950` only keep the
/// absolute deltas live across the call.
///
/// # Safety
/// `record` must be readable for 32 Ã— `0x10` bytes and `point` for 8 bytes.
///
/// # Confidence
/// high - the bounds, the `abs`, the strict `radius > distance` exit and the
/// `0x20` iteration count are literal. The root goes through the already
/// translated `crate::resource::archive::egg_math_float_sqrt`, whose `f32`-narrowed
/// result matches the `frsp` at `0x80066968`.
pub unsafe fn d_actor_mng_floor_entry_buffer_check(mut record: usize, point: usize) -> u32 {
    let mut index: u32 = 0;
    loop {
        if DActorMngCRecord::at(record).unk_54() != 0 {
            let dx = (DActorMngCRecord::at(record).unk_48() - DActorMngCPoint::at(point).unk_0()).abs();
            let dy = (DActorMngCRecord::at(record).unk_4c() - DActorMngCPoint::at(point).unk_4()).abs();
            let length =
                crate::resource::archive::egg_math_float_sqrt((dx * dx + dy * dy) as f64).abs() as f32;
            if DActorMngCRecord::at(record).unk_50() > length {
                return 1;
            }
        }

        index += 1;
        record += 0x10;
        if index > 0x1F {
            return 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80066A40 - retire eligible actors and queue their rewards
// ---------------------------------------------------------------------------

/// Walks every actor of kind `2`, retires the flagged ones, and queues a spawn
/// effect plus a score/sound amount for each that survives four further tests.
///
/// The tests, in order:
/// 1. `+0x120` must have bit `0x10` or bit `0x20` set;
/// 2. when `mode == 2`, the class slot `+0xB0` is called and the actor retired
///    with `0x80162510`; otherwise that only happens when the `+0x08` id is not
///    `0x1F1`;
/// 3. eligibility starts as: `+0x38C == 3` with both `+0x432` and `+0x390`
///    clear, or `+0x38C != 3` with `+0x390` clear;
/// 4. bit `0x20` of `+0x120` clears it, and so does an out-of-rectangle
///    position ([`hash_b4519_b49_edf65_aac`]);
/// 5. finally the id must not be `0x153` and `mode` must be `1` or `2`.
///
/// Each accepted actor advances both reward tables by one entry (entry
/// `count + 1` is read, matching the two `addi r31/r30,4` at `0x80066B80`) and
/// is either queued (`count < 8`) or, once the queue is full, flushed and
/// settled. The far branch differs by whether exactly one player is present:
/// `0x80060690(amount, 0)` for one player, `0x80060690(amount, -1)` otherwise.
///
/// # Original
/// - Ghidra: `FUN_80066A40` at `0x80066A40` (540 bytes)
/// - Symbol: `dActorMng_c::allEnemyDeath(int)`
/// - Evidence: `work/ghidra/main-gb/export/80066a40_FUN_80066a40.c`
/// - observed: save stub at `0x802DCD68`, epilogue at `0x802DCDB4`, the `blr`
///   at `0x80066C58`; 540 bytes exact.
///
/// # Arguments
/// - `arg1`: only forwarded as the dead `r3` of [`hash_b4519_b49_edf65_aac`]
///   (`mr r3,r26` at `0x80066B44`); never read for a decision.
/// - `mode`: compared with `2` (`cmpi cr0,27,r27,2` at `0x80066A94`) and with
///   `1`/`2` at the end (`addi r0,r27,-1` + `cmpli ... ,0x1`).
///
/// # Returns
/// The number of actors that reached the reward branch (`r29`, returned by
/// `mr r3,r29` at `0x80066C44`).
///
/// # Side effects
/// Up to two indirect calls per candidate, up to 32 position queries, and the
/// `0x800B3540`/`0x800B35B0`/`0x80060690`/`0x80060460`/`0x80060590` effect and
/// score paths.
///
/// # Safety
/// Every actor returned by `0x80162DB0` must be a live object with readable
/// `+0x08`, `+0x120`, `+0x38C`, `+0x390`, `+0x432` and a class vtable at
/// `+0x60`; the two reward tables and the SDA slot mask must be initialised.
///
/// # Confidence
/// medium - every branch, call and constant is literal, but two export
/// artefacts had to be corrected against the disassembly: the `mode == 2` test
/// is on the *second* argument (the export's `(int)uVar10` is `r4`), and the
/// `cntlzw` test at `0x80066B98` selects `count == 1` (Ghidra's `clz >> 5 == 0`
/// label names the opposite branch while its bodies agree with the code).
pub unsafe fn d_actor_mng_all_enemy_death(arg1: u32, mode: u32) -> u32 {
    let mut type_cursor = TYPE_TABLE_802EF340_A;
    let mut arg_cursor = ARG_TABLE_802EF368_A;
    let mut spawned: u32 = 0;
    let mut cursor: u32 = 0;

    loop {
        let object = platform::call2(FN_80162DB0_A, 2, cursor) as usize;
        if object == 0 {
            break;
        }
        cursor = object as u32;

        let flags = DBaseActor::at(object).flags_120();
        if flags & 0x10 == 0 && flags & 0x20 == 0 {
            continue;
        }

        let id = FBase::at(object).profile_name();
        if mode == 2 || id != 0x1F1 {
            crate::game::worldmap::vcall60_0(object, 0xB0);
            platform::call1(FN_80162510_B, object as u32);
        }

        let mut eligible = false;
        if DActor::at(object).kind() == 3 {
            let blocked = PlUnk80066a40::at(object).unk_432() != 0
                || ActUnk80066a40ObjectArr::at(object).unk_390() != 0;
            if !blocked {
                eligible = true;
            }
        } else if ActUnk80066a40ObjectArr::at(object).unk_390() == 0 {
            eligible = true;
        }

        // observed: the flag word is re-loaded here (`lwz r0,0x120(r28)` at
        // `0x80066B34`), after the retire calls above.
        if DBaseActor::at(object).flags_120() & 0x20 != 0 {
            eligible = false;
        }
        if platform::call2(0x8006_69B0, arg1, object as u32) != 0 {
            eligible = false;
        }

        if !eligible || id == 0x153 || mode.wrapping_sub(1) >= 2 {
            continue;
        }

        type_cursor += 0x04;
        arg_cursor += 0x04;
        spawned += 1;

        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call2(
            FN_8006CED0_A,
            position.as_mut_ptr() as u32,
            object as u32,
        );

        let players = da_py_mng_get_num_in_game() as u32;
        // observed 0x80066B9C: `rlwinm r0,r0,27,5,31` on the `cntlzw` word keeps
        // `clz >> 5`, so the flag is 1 only for `players == 1`.
        let single = players.wrapping_sub(1).leading_zeros() >> 5 == 1;

        if single {
            if spawned < 8 {
                platform::call4(
                    FN_800B3540_A,
                    position.as_ptr() as u32,
                    DActorMngCTypeCursor::at(type_cursor as usize).unk_0(),
                    0xFFFF_FFFF,
                    0,
                );
                da_py_mng_add_score(DActorMngCArgCursor::at(arg_cursor as usize).unk_0() as i32, 0);
            } else {
                platform::call1(FN_800B35B0_A, position.as_ptr() as u32);
                da_py_mng_add_rest(0, 1, 1);
            }
        } else if spawned < 8 {
            platform::call4(
                FN_800B3540_A,
                position.as_ptr() as u32,
                DActorMngCTypeCursor::at(type_cursor as usize).unk_0(),
                0xFFFF_FFFF,
                0,
            );
            da_py_mng_add_score(DActorMngCArgCursor::at(arg_cursor as usize).unk_0() as i32, 0xFFFF_FFFF);
        } else {
            platform::call1(FN_800B35B0_A, position.as_ptr() as u32);
            da_py_mng_inc_rest_all(1);
        }
    }

    spawned
}

// ---------------------------------------------------------------------------
// 0x80066C60 - pick the next character and post the two pick cues
// ---------------------------------------------------------------------------

/// Advances the character-pick state machine one frame: chooses a new character
/// when the current one is unavailable, counts the delay down, and posts the two
/// cue effects when it reaches `1`.
///
/// The pick path runs only when at least two players are present (the
/// `xori`/`srawi`/`and`/`subf` sequence at `0x80066C7C` is `count >= 2`) and the
/// manager's `+0xD` byte is non-zero. The current pick `+0xE` is dropped when
/// that player is missing, has event flag `4` or flag `0x53`; the replacement is
/// drawn pseudo-randomly from the present slots that lack flag `0x53` and whose
/// class slot `+0xE0` is clear. A successful pick latches
/// `min(current + 1)` from the new player's `+0x14D4`, records the slot in
/// `0x80429D40`'s `+0xD`/`+0xE`/`+0xF`, and arms a three-frame delay at `+0x34`.
///
/// The cue path uses the scene object's `+0x48`/`+0x4C` as the position with a
/// `0.0f` z, offsets it through `0x8006A4B0`, and posts ids `0x2A7` then `0x2A6`
/// through `0x80198C30` with `0x80069530(slot)` as the owning mask.
///
/// # Original
/// - Ghidra: `FUN_80066C60` at `0x80066C60` (572 bytes)
/// - Symbol: `dActorMng_c::soroban_playercheck()`
/// - Evidence: `work/ghidra/main-gb/export/80066c60_FUN_80066c60.c`
/// - observed: save stub at `0x802DCD70`, epilogue at `0x802DCDBC`, the `blr`
///   at `0x80066E98`; 572 bytes exact.
///
/// # Arguments
/// - `manager`: the pick object. `+0x0D` is the "pick armed" byte, `+0x0E` the
///   current pick, `+0x34` the delay word and `+0x40` the pending pick.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the manager's `+0x0D`, `+0x34` and `+0x40`, the `0x80429D40` record's
/// `+0x0E`/`+0x0F`, and up to two `0x80198C30` cue binds.
///
/// # Safety
/// `manager` must be writable for `0x48` bytes, the SDA records at
/// `0x80429D40`/`0x80429D60`/`0x80429E00` must be live, and every present slot
/// must resolve through [`da_py_mng_get_player`].
///
/// # Confidence
/// medium - the control flow, both flag tests, the four-byte candidate list and
/// the two cue ids are literal. Two details needed the disassembly: the
/// `count == 1` predicate hidden in the `cntlzw` word at `0x80066B98`'s sibling
/// form at `0x80066C7C`, and the fact that the `+0x34` store reads a fresh word
/// (the two `lwz` at `0x80066DE0`/`0x80066DF4`), so a zero delay is not
/// decremented below zero.
pub unsafe fn d_actor_mng_soroban_playercheck(manager: usize) {
    let occupied = da_py_mng_get_entry_num();
    let inverted = (occupied ^ 1) as i32;
    let half = inverted >> 1;
    let masked = inverted & occupied as i32;

    if half.wrapping_sub(masked) < 0 {
        if (DActorMng::at(manager).unk_d()) as i8 != 0 {
            let current = da_py_mng_get_player((DActorMng::at(manager).unk_e()) as i8 as usize) as usize;
            let mut dropped = current == 0;
            if current != 0 {
                if da_pl_base_is_status(current, 4) != 0 {
                    dropped = true;
                }
                if da_pl_base_is_status(current, 0x53) != 0 {
                    dropped = true;
                }
            }

            if dropped {
                let mut candidates = [0xFFu8; 4];
                let mut found: u32 = 0;
                let mut index: u32 = 0;
                while index < 4 {
                    let player = da_py_mng_get_player(index as usize) as usize;
                    if player != 0
                        && u32::from(platform::read_u8(SDA_SLOT_MASK_80429CA8)) & (1u32 << index)
                            != 0
                        && da_pl_base_is_status(player, 0x53) == 0
                        && crate::game::worldmap::vcall60_0(player, 0xE0) == 0
                    {
                        candidates[found as usize] = index as u8;
                        found += 1;
                    }
                    index += 1;
                }

                if found != 0 {
                    let pick = platform::call1(FN_800B2EE0_A, found) as usize;
                    let chosen = candidates[pick] as i8;
                    let record = platform::read_u32(W92_ANGLE_SOURCE_80429D40) as usize;
                    if PlUnk80429d40::at(record).unk_d() == 0 {
                        PlUnk80429d40::at(record).set_unk_f(1);
                    }
                    let player = da_py_mng_get_player(chosen as usize) as usize;
                    let delay = (DaPlBase::at(player).unk_14d4() as u8).wrapping_add(1);
                    DActorMng::at(manager).set_unk_d(delay);
                    PlUnk80429d40::at(record).set_unk_e(chosen as u8);
                    DActorMng::at(manager).set_unk_34(3);
                    DActorMng::at(manager).set_unk_40(chosen as u8);
                }
            }
        }

        let remaining = DActorMng::at(manager).unk_34();
        if remaining != 0 {
            DActorMng::at(manager).set_unk_34(remaining - 1);
        }

        if DActorMng::at(manager).unk_34() == 1 {
            let scene = platform::read_u32(W22_SCENE_80429E00) as usize;
            let mut corner = crate::platform::GuestLocal::new( [0f32; 3]);
            corner[0] = DBgParameter::at(scene).unk_48();
            corner[1] = f32::from_bits(DBgParameter::at(scene).unk_4c());
            corner[2] = read_f32(F32_ZERO_8042BBB8_A);

            let mask = platform::call1(
                W210_SLOT_MASK_80069530_A,
                (DActorMng::at(manager).unk_40()) as i8 as i32 as u32,
            );
            let mut first = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call2(
                W97_POSITION_COPY_8006A4B0,
                first.as_mut_ptr() as u32,
                corner.as_ptr() as u32,
            );
            platform::call4(
                W97_DESCRIPTOR_BIND_80198C30,
                platform::read_u32(W97_EFFECT_OWNER_80429D60),
                0x2A7,
                first.as_ptr() as u32,
                mask,
            );

            let mask_b = platform::call1(
                W210_SLOT_MASK_80069530_A,
                (DActorMng::at(manager).unk_40()) as i8 as i32 as u32,
            );
            let mut second = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call2(
                W97_POSITION_COPY_8006A4B0,
                second.as_mut_ptr() as u32,
                corner.as_ptr() as u32,
            );
            platform::call4(
                W97_DESCRIPTOR_BIND_80198C30,
                platform::read_u32(W97_EFFECT_OWNER_80429D60),
                0x2A6,
                second.as_ptr() as u32,
                mask_b,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80066EA0 - broadcast the chosen slot to the four cursor records
// ---------------------------------------------------------------------------

/// Applies the object's chosen player slot to the four 3-byte cursor records
/// held at `this`.
///
/// `+0x0D` is the "a slot is chosen" byte. When it is zero the sentinel `-1`
/// is broadcast instead, which deselects every cursor. Otherwise the signed
/// byte at `+0x0E` is sign-extended and used as the slot index. The broadcast
/// itself is [`FN_800DBE80_B`].
///
/// The original ends on `b 0x800DBE80`, i.e. a tail call that receives this
/// object in `r3` still unchanged, so the Rust body is a plain call.
///
/// # Original
/// - Ghidra: `FUN_80066EA0` at `0x80066EA0` (32 bytes)
/// - Symbol: `dActorMng_c::soroban_fuki_execute()`
/// - Evidence: `work/ghidra/main-gb/export/80066ea0_FUN_80066ea0.c`
///
/// # Arguments
/// - `this`: owner of the cursor records. `+0x0D` is the presence byte and
///   `+0x0E` the signed slot byte.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites all four 3-byte cursor records at `this`; `0x800DBE80` plays the
/// select/deselect sound of the matching and non-matching records.
///
/// # Safety
/// `this` must be a live object with 12 readable/writable bytes at its base and
/// readable bytes at `+0x0D`/`+0x0E`.
///
/// # Confidence
/// high - the `lbz` + `extsb.` zero test, the `extsb` of `+0x0E`, the `-1`
/// sentinel and the tail branch were all verified in
/// `0x80066EA0..0x80066EBC`.
pub unsafe fn d_actor_mng_soroban_fuki_execute(this: usize) {
    let slot: u32 = if DActorMng::at(this).unk_d() == 0 {
        0xFFFF_FFFF
    } else {
        (DActorMng::at(this).unk_e()) as i8 as i32 as u32
    };
    platform::call2(FN_800DBE80_B, this as u32, slot);
}

// ---------------------------------------------------------------------------
// 0x80066EC0 - sweep class 0x19B and the rest of class 2
// ---------------------------------------------------------------------------

/// Destroys every live actor of class `0x19B` and then every other class-`2`
/// actor, by walking the two registries and calling virtual slot `+0x5C`.
///
/// Both loops use the "iterate with the previous result" form: the walker takes
/// the class word and the previous object, and returns `0` at the end. An
/// object is destroyed only when its `+0x0B` byte is zero (not already being
/// torn down); the second loop additionally skips class `0x19B` because the
/// first pass already took those, comparing the `u16` class id at `+0x08`.
///
/// The vtable is read from `+0x60` each iteration and the destructor from
/// `vtable + 0x5C`, so the two passes run different code per object type.
///
/// # Original
/// - Ghidra: `FUN_80066EC0` at `0x80066EC0` (176 bytes)
/// - Symbol: `dActorMng_c::finalUpdate()`
/// - Evidence: `work/ghidra/main-gb/export/80066ec0_FUN_80066ec0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Destroys actors through their virtual destructors. `// inferred:` a scene
/// reset that drops the `0x19B` effect/actor class first and everything else of
/// class `2` afterwards.
///
/// # Safety
/// Every object the two registries yield must be live, with a readable `+0x60`
/// vtable pointer whose `+0x5C` slot is a one-argument destructor.
///
/// # Confidence
/// high - both loop shapes (`call, test, body`), the `+0x0B` guard, the
/// `u16 != 0x19B` filter and the `vtable + 0x5C` indirection were verified in
/// `0x80066EC0..0x80066F6C`. Only the registry roles are inferred, from the
/// documented shape of [`FN_80162D50_E`].
pub unsafe fn d_actor_mng_final_update() {
    let mut object = 0usize;
    loop {
        object = platform::call2(FN_80162D50_E, 0x019B, object as u32) as usize;
        if object == 0 {
            break;
        }
        if ActUnk80066ec0ObjectArr::at(object as usize).unk_b() == 0 {
            let vtable = platform::read_u32(object as usize + DActor::OFFSET_VPTR) as usize;
            let destroy = ActUnk80066ec0VtableView::at(vtable).unk_5c() as usize;
            platform::call1(destroy, object as u32);
        }
    }

    let mut object = 0usize;
    loop {
        object = platform::call2(FN_80162DB0_B, 2, object as u32) as usize;
        if object == 0 {
            break;
        }
        if FBase::at(object as usize).profile_name() != 0x019B
            && ActUnk80066ec0ObjectArr::at(object as usize).unk_b() == 0
        {
            let vtable = platform::read_u32(object as usize + DActor::OFFSET_VPTR) as usize;
            let destroy = ActUnk80066ec0VtableView::at(vtable).unk_5c() as usize;
            platform::call1(destroy, object as u32);
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80066F70 - selection tick
// ---------------------------------------------------------------------------

/// One frame of the slot-selection screen: run the selection driver, then push
/// its result into the four cursor records.
///
/// The object pointer survives the driver in `r31`, so the second call sees the
/// same `this` the caller passed.
///
/// # Original
/// - Ghidra: `FUN_80066F70` at `0x80066F70` (52 bytes)
/// - Symbol: `dActorMng_c::execute()`
/// - Evidence: `work/ghidra/main-gb/export/80066f70_FUN_80066f70.c`
///
/// # Arguments
/// - `this`: the selection object, forwarded to [`d_actor_mng_soroban_fuki_execute`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever [`FN_80066C60_B`] does (it rewrites `+0x0D`/`+0x0E`/`+0x34`/`+0x40`
/// and may play a sound), then the cursor rewrite of [`d_actor_mng_soroban_fuki_execute`].
///
/// # Safety
/// `this` must be the live selection object the driver expects.
///
/// # Confidence
/// high - two calls, the first with no arguments and the second with the saved
/// `this`.
pub unsafe fn d_actor_mng_execute(this: usize) {
    platform::call1(FN_80066C60_B, this as u32);
    d_actor_mng_soroban_fuki_execute(this);
}
