//! `daEnEatCoin_c`: 7 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::{DBaseActor, DaEnEatCoin, DaEnEatCoinCurrent};


/// Compares an object's name with a reference string after the last `:`.
///
/// `0x802E1C40` is `strrchr`; both names are advanced past their last colon
/// separator and then compared with `0x802E1AB4` (`strcmp`). The object name
/// comes from vtable slot `+0x20`.
///
/// # Original
/// - Ghidra: `FUN_80110050` at `0x80110050` (136 bytes)
/// - Symbol: `sFStateID_c<daEnEatCoin_c>::isSameName( const char* ) const`
/// - Evidence: `work/ghidra/main-gb/export/80110050_FUN_80110050.c`
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name.
/// * `name` - reference C string.
///
/// # Returns
/// `true` when both names match after their last `:`.
///
/// # Side effects
/// One virtual call; no writes.
///
/// # Safety
/// Both strings must be NUL-terminated and readable.
///
/// # Confidence
/// high - the two `strrchr` calls, the `+1` adjustments and the `strcmp` are
/// literal, and the vtable slot is explicit.
pub unsafe fn state_id_is_same_name_80110050(object: usize, name: u32) -> bool {
    let mut other = name;
    let colon = platform::call2(FUN_802E1C40, name, 0x3A);
    if colon != 0 {
        other = colon + 1;
    }
    let own = vcall0(object, 0x20);
    let own = platform::call2(FUN_802E1C40, own, 0x3A);
    platform::call2(FUN_802E1AB4, own + 1, other) == 0
}

/// Wraps the value through the `0x802DCBFC` indirect-jump helper.
///
/// # Original
/// - Ghidra: `FUN_80110110` at `0x80110110` (48 bytes)
/// - Symbol: `sFStateID_c<daEnEatCoin_c>::executeState( daEnEatCoin_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80110110_FUN_80110110.c`
///
/// # Arguments
/// * `value` - value that becomes the third argument.
/// * `object` - receiver, passed twice.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the indirect target does.
///
/// # Safety
/// `0x802DCBFC` must resolve to a target for this call site.
///
/// # Confidence
/// high - the single three-argument call is literal.
pub unsafe fn state_id_execute_state_80110110(value: u32, object: u32) {
    // observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18`.
    let _ = interface_call3::<u32>(value as usize, object, 0x18, object, value);
}

/// Second, byte-identical copy of [`state_id_execute_state_80110110`].
///
/// # Original
/// - Ghidra: `FUN_80110140` at `0x80110140` (48 bytes)
/// - Symbol: `sFStateID_c<daEnEatCoin_c>::finalizeState( daEnEatCoin_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80110140_FUN_80110140.c`
///
/// # Arguments
/// * `value` - value that becomes the third argument.
/// * `object` - receiver, passed twice.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever the indirect target does.
///
/// # Safety
/// `0x802DCBFC` must resolve to a target for this call site.
///
/// # Confidence
/// high - the export is identical to `0x80110110`.
pub unsafe fn state_id_finalize_state_80110140(value: u32, object: u32) {
    // observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24`.
    let _ = interface_call3::<u32>(value as usize, object, 0x24, object, value);
}

/// Releases a map child and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_8010FE20` at `0x8010FE20` (92 bytes)
/// - Symbol: `sFStateVirtualID_c<daEnEatCoin_c>::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/8010fe20_FUN_8010fe20.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - when positive, `0x802B9280(object)` frees the storage.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(object, 0)` and optionally `0x802B9280(object)`.
///
/// # Safety
/// `object` must be null or a live map child.
///
/// # Confidence
/// high - both calls and the guards are literal.
pub unsafe fn state_virtual_id_destroy_8010fe20(object: usize, free: i32) -> usize {
    if object != 0 {
        platform::call2(W103_FUN_8015F800, object as u32, 0);
        if free > 0 {
            platform::call1(W103_FUN_802B9280, object as u32);
        }
    }
    object
}

/// Pushes the actor's position, rotation and scale into a GX transform record
/// and submits it.
///
/// # Original
/// - Ghidra: `FUN_8010F980` at `0x8010F980` (240 bytes)
/// - Symbol: `daEnEatCoin_c::draw( void )`
/// - Evidence: `work/ghidra/main-gb/export/8010f980_FUN_8010f980.c`
///
/// # Arguments
/// * `object` - actor with position `+0xAC..+0xB4`, rotation `+0xDC..+0xE4`,
///   rotation halfwords `+0x100..+0x104`, transform record `+0x584` and packet
///   `+0x544`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Builds a six-word position block, sets the three transform axes, copies the
/// block into the packet and invokes the packet's slot `0x14`.
///
/// # Safety
/// `object` must be live and both sub-objects must expose the expected vtables.
///
/// # Confidence
/// medium - every store and call is literal; the axis order (`+0x102`, `+0x100`,
/// `+0x104`) is preserved and the roles are inferred from the three setters.
pub unsafe fn draw_8010f980(object: usize) -> u32 {
    let mut block = crate::platform::GuestLocal::new( [0u32; 6]);
    block[0] = crate::game::layouts::DBaseActor::at(object as usize).scale().x().to_bits();
    block[1] = crate::game::layouts::DBaseActor::at(object as usize).scale().y().to_bits();
    block[2] = crate::game::layouts::DBaseActor::at(object as usize).scale().z().to_bits();
    block[3] = crate::game::layouts::DBaseActor::at(object as usize).pos().x().to_bits();
    block[4] = crate::game::layouts::DBaseActor::at(object as usize).pos().y().to_bits();
    block[5] = crate::game::layouts::DBaseActor::at(object as usize).pos().z().to_bits();
    let axis_100 = crate::game::layouts::DBaseActor::at(object as usize).angle().x() as u16;
    let axis_102 = crate::game::layouts::DBaseActor::at(object as usize).angle().y() as u16;
    let axis_104 = crate::game::layouts::DBaseActor::at(object as usize).angle().z() as u16;
    // observed: f1..f3 = the object's position (+0xAC/+0xB0/+0xB4).
    crate::platform::guest_fn!(W103_FUN_801C0BD0, fn(u32, f32, f32, f32))(
        (object + 0x584) as u32,
        DBaseActor::at(object).pos().x(),
        DBaseActor::at(object).pos().y(),
        DBaseActor::at(object).pos().z(),
    );
    let mut half = crate::platform::GuestLocal::new( [axis_102, 0u16]);
    platform::call2(
        W103_FUN_8016EDD0,
        (object + 0x584) as u32,
        half.as_ptr() as u32,
    );
    half[0] = axis_100;
    platform::call2(
        W103_FUN_8016ECB0,
        (object + 0x584) as u32,
        half.as_ptr() as u32,
    );
    half[0] = axis_104;
    platform::call2(
        W103_FUN_8016EEF0,
        (object + 0x584) as u32,
        half.as_ptr() as u32,
    );
    platform::call2(
        W103_FUN_8016A170,
        (object + 0x544) as u32,
        (object + 0x584) as u32,
    );
    platform::call2(
        W103_FUN_8016A150,
        (object + 0x544) as u32,
        block.as_ptr() as u32,
    );
    platform::call2(W103_FUN_8016A1A0, (object + 0x544) as u32, 0);
    vcall0(object + 0x544, 0x14);
    1
}

/// Loads and binds the coin model, then submits the coin packet.
///
/// # Original
/// - Ghidra: `FUN_8010FB50` at `0x8010FB50` (180 bytes)
/// - Symbol: `daEnEatCoin_c::model_set( void )`
/// - Evidence: `work/ghidra/main-gb/export/8010fb50_FUN_8010fb50.c`
///
/// # Arguments
/// * `object` - coin object with the packet at `+0x524`, the model at `+0x540`,
///   the display range at `+0x544` and the style index at `+0x5B4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates a `0x20`-byte GX range, loads `obj_coin.brres`, resolves the model,
/// initialises the packet and releases the range.
///
/// # Safety
/// `object` must be live and `0x800DF180` must accept the three literals.
///
/// # Confidence
/// medium - the loader, the table lookup and the packet calls are literal; the
/// archive-manager role of `r13-0x5648` is inferred.
pub unsafe fn model_set_8010fb50(object: usize) {
    platform::call5(
        W103_FUN_800690C0,
        (object + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20,
    );
    let model = platform::call3(
        W103_FUN_800DF180,
        platform::read_u32(W103_SDA_5648) + 4,
        0x8032_2F98,
        0x8032_2F84,
    );
    DaEnEatCoin::at(object).set_unk_540(model);
    let style = DaEnEatCoin::at(object).unk_5b4() as usize;
    let model_ptr = platform::read_u32(0x8032_2F78 + style * 4);
    let mut record = crate::platform::GuestLocal::new( [0u32; 1]);
    record[0] = platform::call2(W103_FUN_80239E30, (object + DaEnEatCoin::OFFSET_UNK_540) as u32, model_ptr);
    platform::call6(
        W103_FUN_80169D90,
        (object + 0x544) as u32,
        record.as_ptr() as u32,
        (object + 0x524) as u32,
        0x20,
        1,
        0,
    );
    platform::call1(W103_FUN_80064BF0, (object + 0x544) as u32);
    platform::call1(0x8006_90E0, (object + 0x524) as u32);
}

/// Walks at most five `+0x30` child links and returns the first owner whose
/// child reports ready through vtable slot `0x0C`.
///
/// # Original
/// - Ghidra: `FUN_8010FF70` at `0x8010FF70` (224 bytes)
/// - Symbol: `sFStateVirtualID_c<daEnEatCoin_c>::superID( void ) const`
/// - Evidence: `work/ghidra/main-gb/export/8010ff70_FUN_8010ff70.c`
///
/// # Arguments
/// * `object` - first owner in the `+0x30` chain.
///
/// # Returns
/// The owner whose child's slot `0x0C` returned non-zero; recursion continues
/// on the fifth child when all five checks miss.
///
/// # Side effects
/// Up to five indirect calls per level.
///
/// # Safety
/// Every `+0x30` link must be readable and every child must expose a vtable at
/// `+0` with a callable slot `0x0C`.
///
/// # Confidence
/// low - the five-link walk and the recursion are literal, but the export prints
/// the virtual calls with no argument list, so passing the child in `r3` is
/// inferred from every other vtable call in this module.
pub unsafe fn state_virtual_id_super_id_8010ff70(object: usize) -> usize {
    let mut current = object;
    // observed 0x8010FF94..0x80110014: exactly five indirect probe pairs, then
    // the miss path recurses on the fifth child (`lwz r3,0x30(r31)`).
    for _ in 0..5 {
        let child = DaEnEatCoinCurrent::at(current as usize).unk_30() as usize;
        if vcall0(child, 0xC) != 0 {
            return current;
        }
        current = DaEnEatCoinCurrent::at(current as usize).unk_30() as usize;
    }
    crate::platform::in_frame(0x8010_FF70, || state_virtual_id_super_id_8010ff70(current))
}
