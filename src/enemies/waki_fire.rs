//! `daWakiFire_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


use super::common_ag::*;
use crate::game::layouts::{DBase, DBaseActor, DaWakiFire, WakiFireMgr, WakiFirePoint};

/// Class vtable installed at +0x60 by da_waki_fire_c_class_init.
const CLASS_VT: usize = 0x8081_0DC8;

/// Drives the timer of the rectangle-gated spawner.
///
/// When the player mask at `+0x3D4` is non-zero and a masked player has left
/// the rectangle, the timer is reset to `0x1E` and the frame ends. Otherwise
/// the timer is decremented; when it reaches zero the spawn at
/// `0x80747B30` runs and its non-zero result rearms the timer.
///
/// # Original
/// - Ghidra: `FUN_80747c30` at `0x80747C30` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747c30_FUN_80747c30.c`
///
/// # Arguments
/// * `actor` - the owning object; mask `+0x3D4`, timer `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x80747AE0`, `0x80747AF0` and the spawn at `0x80747B30`.
///
/// # Safety
/// `actor` must be live and its rectangle populated.
///
/// # Confidence
/// medium - the guard, the decrement and both helpers are literal; the callee
/// `0x80747B30` is left untranslated (its export is a mangled paired-single
/// block), so only its consumed `r3` result is modelled here.
pub unsafe fn da_waki_fire_execute_state_waki(actor: usize) {
    let fire = DaWakiFire::at(actor);
    if (fire.player_slot() as i32) > 0 && platform::in_frame(crate::platform::rel(0x8074_79E0u32), || waki_fire_all_players_in_rect_807479e0(actor)) == 0 {
        set_wait_timer_80747ae0(actor);
        return;
    }

    let timer = fire.wait_timer() - 1;
    fire.set_wait_timer(timer);
    if timer < 1 {
        // unknown: 0x80747B30 builds the effect position and spawns type
        // 0x11A; see the coverage doc for why it has no body.
        if abi_call1!(crate::platform::rel(0x8074_7B30), actor) != 0 {
            waki_fire_reload_wait_timer_80747af0(actor);
        }
    }
}


/// Allocates and initialises the `0x3F0`-byte object with vtable `0x80810DC8`.
///
/// # Original
/// - Ghidra: `FUN_80747830` at `0x80747830` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747830_FUN_80747830.c`
///
/// # Arguments
/// None; the allocation size `0x3F0` is a literal in the export.
///
/// # Returns
/// The new object, or `0` when `0x801628C0` fails.
///
/// # Side effects
/// Takes `0x3F0` bytes from the game heap (`0x801628C0`), runs the base
/// constructor `0x80066FC0` and writes the vtable pointer at `+0x60`.
///
/// # Safety
/// The heap allocator must be initialised.
///
/// # Confidence
/// high - the size, the vtable store and the allocation call are literal;
/// `0x80066FC0` is printed without a receiver, so `platform::call0` keeps the
/// same shape as [`da_top_bg_for_castle_ludwig_da_top_bg_for_castle_ludwig_c`]'s base call.
pub unsafe fn da_waki_fire_c_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x3F0) as usize;
    let object_fbase = DBase::at(object as usize);
    if object != 0 {
        // unknown: 0x80066FC0 is the class base constructor; Ghidra drops the
        // receiver, which is the freshly allocated object.
        platform::call1(D_ACTOR_STATE_CT, object as u32);
        object_fbase.set_unk_60(crate::platform::rel(CLASS_VT as u32));
    }
    object
}

/// Refreshes the actor's screen-space rectangle from one player's view.
///
/// `0x8008E890` fills a four-float block (`x`, `y`, `width`, `height`); the
/// body writes `x` and `y` at `+0x3D8`/`+0x3DC`, the right edge `x + width` at
/// `+0x3E0` and the bottom edge `y - height` at `+0x3E4`. The player index is
/// the low byte of the word at `+0x3D4`, the same layout used by the
/// `0x8074A1B0` object in [`waki_kokoopa_fire_refresh_rect_80749510`].
///
/// # Original
/// - Ghidra: `FUN_80747940` at `0x80747940` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747940_FUN_80747940.c`
///
/// # Arguments
/// * `actor` - the owning object; rectangle at `+0x3D8..+0x3E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8008E890` once and writes four floats.
///
/// # Safety
/// The stage view must be live and the stack rectangle must be writable.
///
/// # Confidence
/// high - the call, the four stores and their arithmetic are literal.
pub unsafe fn waki_fire_refresh_rect_80747940(actor: usize) {
    let fire = DaWakiFire::at(actor);
    let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        0x8008_E890,
        stage_view(),
        fire.player_slot() & 0xFF,
        rect.as_mut_ptr() as u32
    );
    fire.set_rect_left(rect[0]);
    fire.set_rect_top(rect[1]);
    fire.set_rect_right(rect[0] + rect[2]);
    fire.set_rect_bottom(rect[1] - rect[3]);
}

/// Reports whether every active masked player is inside the actor's rectangle.
///
/// Walks player indices `0..3`. Absent players and players whose bit is clear
/// in `0x80429CA8` are skipped; the body returns `0` as soon as a present,
/// masked player fails the rectangle test [`waki_fire_point_in_rect_80747a80`], and `1` when the
/// four indices are exhausted.
///
/// # Original
/// - Ghidra: `FUN_807479e0` at `0x807479E0` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807479e0_FUN_807479e0.c`
///
/// # Arguments
/// * `actor` - the owning object whose rectangle is tested.
///
/// # Returns
/// `1` when no active player is outside the rectangle, `0` otherwise.
///
/// # Side effects
/// None; `0x8005F900` is a pure player lookup.
///
/// # Safety
/// `actor` must be live and its rectangle populated.
///
/// # Confidence
/// high - the loop, the mask table and the two exit values are literal.
pub unsafe fn waki_fire_all_players_in_rect_807479e0(actor: usize) -> u32 {
    let mut index = 0u32;
    loop {
        let player = abi_call1!(0x8005_F900, index) as usize;
        // The original reads this mask with `lbz` (`0x80429CA8`), not a word.
        if player != 0
            && (platform::read_u8(0x8042_9CA8) as u32 & (1u32 << (index & 0x1F))) != 0
            && waki_fire_point_in_rect_80747a80(actor, player + 0xAC) == 0
        {
            return 0;
        }

        index += 1;
        if index > 3 {
            return 1;
        }
    }
}

/// Tests one point against the actor's closed rectangle.
///
/// The rectangle is `x` at `+0x3D8`, `y` at `+0x3DC`, right edge at `+0x3E0`
/// and bottom edge at `+0x3E4`. The final C expression is
/// `countLeadingZeros(y < bottom) >> 5`, which is `1` exactly when
/// `y >= bottom`.
///
/// # Original
/// - Ghidra: `FUN_80747a80` at `0x80747A80` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747a80_FUN_80747a80.c`
///
/// # Arguments
/// * `actor` - the owning object with the rectangle.
/// * `point` - pointer to two floats (`x`, `y`).
///
/// # Returns
/// `1` when the point is inside, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `point..point+8` must be readable and `actor` live.
///
/// # Confidence
/// high - the four comparisons and the `countLeadingZeros` shape are literal.
pub unsafe fn waki_fire_point_in_rect_80747a80(actor: usize, point: usize) -> u32 {
    let fire = DaWakiFire::at(actor);
    let pt = WakiFirePoint::at(point);
    let x = platform::read_f32(point);
    let y = pt.y();
    if x < fire.rect_left() {
        return 0;
    }
    if fire.rect_right() < x {
        return 0;
    }
    if fire.rect_top() < y {
        return 0;
    }

    // observed: `countLeadingZeros(y < bottom) >> 5` is 1 when `y >= bottom`.
    // observed 0x80747AC8..0x80747AD8: the result is `!(y < bottom)`, so a NaN gives 1.
    if y < fire.rect_bottom() {
        0
    } else {
        1
    }
}

/// Reloads the wait timer with the fixed 30-frame value.
///
/// # Original
/// - Ghidra: `FUN_80747ae0` at `0x80747AE0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747ae0_FUN_80747ae0.c`
///
/// # Arguments
/// * `actor` - the owning object; timer at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x1E` at `+0x3D0`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - a single literal store.
pub unsafe fn set_wait_timer_80747ae0(actor: usize) {
    let fire = DaWakiFire::at(actor);
    fire.set_wait_timer(0x1E);
}

/// Reloads the wait timer from a parameter byte, with jitter.
///
/// The byte is `(word at +4 >> 8) & 0xFF`; a non-zero value selects
/// `byte * 0x1E`. A zero byte falls back to `0x8C` plus a random `0..0x7F`
/// jitter from `0x8042A200`. The C emits two stores in the fallback branch;
/// both are kept.
///
/// # Original
/// - Ghidra: `FUN_80747af0` at `0x80747AF0` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747af0_FUN_80747af0.c`
///
/// # Arguments
/// * `actor` - the owning object; parameter word at `+4`, timer at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the timer; reads the RNG word `0x8042A200` in the fallback branch.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - every constant and the shift are literal.
pub unsafe fn waki_fire_reload_wait_timer_80747af0(actor: usize) {
    let fire = DaWakiFire::at(actor);
    let byte = (fire.unk_4() >> 8) & 0xFF;
    if byte != 0 {
        fire.set_wait_timer((byte * 0x1E) as i32);
        return;
    }

    fire.set_wait_timer(0x8C);
    // observed: the first store is overwritten immediately; both are kept
    // because the C emits both.
    fire.set_wait_timer(((platform::read_u32(0x8042_A200) & 0x7F) + 0x8C) as i32);
}

/// Second destructor twin of [`s_f_state_virtual_id_da_waki_ankoh_destruct`].
///
/// # Original
/// - Ghidra: `FUN_80747e20` at `0x80747E20` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747e20_FUN_80747e20.c`
///
/// # Arguments
/// * `state` - object pointer; may be null.
/// * `free` - positive when the storage must be released.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live object of the class owned by this slot.
///
/// # Confidence
/// high - identical to the first twin, every operation literal.
pub unsafe fn s_f_state_virtual_id_da_waki_fire_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Submits an effect-282 position built from the actor and the camera height.
///
/// Copies the actor position, computes `128.0 + 0.5 * manager[+0x40]`, reads the
/// camera height from `0x800B30C0`, adds `+/-1` times that bias to `x` using the
/// signed-byte table at `0x8042C1A0`, and spawns effect `282` with the table
/// index as variant.
///
/// # Original
/// - Ghidra: `FUN_80747b30` at `0x80747B30` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747b30_FUN_80747b30.c`
///
/// # Arguments
/// * `this` - actor: position `+0xAC..+0xB4`, flag word `+0x04`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One camera query and one five-argument effect spawn.
///
/// # Safety
/// The `0x80429E00` singleton must be live; the table is a shipped constant.
///
/// # Confidence
/// medium - the arithmetic, the table read and both calls are literal; the
/// spawn-variant argument and the deliberate `pos[0]` height override are
/// inferred from the instruction order.
pub unsafe fn waki_fire_spawn_actor_0x11a_80747b30(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let fire = DaWakiFire::at(this);
    let mut position = crate::platform::GuestLocal::at_frame(8, [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    // unknown: 0x80429E00 is a manager singleton with a step length at `+0x40`.
    let manager = platform::read_u32(0x8042_9E00) as usize;
    let mgr = WakiFireMgr::at(manager as usize);
    // observed: 0x807CE488 = 128.0, 0x807CE48C = 0.5.
    let bias = 128.0 + 0.5 * mgr.step_length();
    // unknown: 0x800B30C0 returns the current camera height in `f1`.
    let camera = call_f32_0(0x800B_30C0);

    let index = (fire.unk_4() >> 4) & 1;
    // observed: signed-byte table at 0x8042C1A0 = `01 FF 00 00`, i.e. {+1, -1}.
    let sign = platform::read_u8(0x8042_C1A0 + index as usize) as i8 as f32;
    // observed: `pos[0]` is deliberately overwritten with the biased height.
    position[0] = camera + bias * sign;

    // unknown: 0x80064610(effect=282, variant, &[f32; 3], 0, 0) spawns the
    // effect; the variant is the same bit-4 index, not the sign.
    abi_call5!(0x8006_4610, 0x11A, index, position.as_ptr(), 0, 0)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80747f40` at `0x80747F40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747f40_FUN_80747f40.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80747f40` at `0x80747F40` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747f40_FUN_80747f40.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn s_f_state_id_da_waki_fire_execute_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80747f70` at `0x80747F70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747f70_FUN_80747f70.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80747f70` at `0x80747F70` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80747f70_FUN_80747f70.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn s_f_state_id_da_waki_fire_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
