//! `daLudwigFire_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase, Rec806eeca0This, Rec806ef4a0Current};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DBaseActor, DaLudwigFire};
use crate::game::bases::*;


/// In-place constructor for one node of the `daLineTrain_c` family.
///
/// Runs `0x80064110`, installs vtable `0x807FE7E0` and clears the eleven words
/// `+0x394..+0x3BC`.
///
/// # Original
/// - Ghidra: `FUN_806eebc0` at `0x806eebc0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eebc0_FUN_806eebc0.c`
///
/// # Arguments
/// * `this` - writable object.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Writes the vtable and the cleared word range.
///
/// # Safety
/// `this` must be at least 0x3C0 bytes and the base constructor callable.
///
/// # Confidence
/// medium - the vtable and the cleared range are literal; the class identity is
/// `// inferred:` from the adjacent `daLineTrain_c` bodies.
pub unsafe fn da_ludwig_fire_da_ludwig_fire_c(this: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x80064110.
    abi_call1!(0x8006_4110, this);
    platform::write_u32(this + DActor::OFFSET_VPTR, crate::platform::rel(0x807F_E7E0));
    let mut offset = 0x394;
    while offset <= 0x3BC {
        platform::write_u32(this + offset, 0);
        offset += 4;
    }
    this
}


/// Releases one registered state object.
///
/// # Original
/// - Ghidra: `FUN_806ef350` at `0x806ef350` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef350_FUN_806ef350.c`
///
/// # Arguments
/// * `state` - registered state object, or 0.
/// * `free` - only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - the standard registered-state destructor shape is literal.
pub unsafe fn destroy_state_object_806ef350(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Returns the shared default state descriptor `0x8082CB44`.
///
/// # Original
/// - Ghidra: `FUN_806ef3b0` at `0x806ef3b0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef3b0_FUN_806ef3b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x8082CB44` (the shared idle/`<null>` state descriptor used by
/// many actors).
///
/// # Side effects
/// None.
///
/// # Safety
/// The returned descriptor must still be initialised by the caller.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn get_static_8082cb44_806ef3b0() -> usize {
    crate::platform::rel(0x8082_CB44)
}

/// Descends a `+0x30` parent chain until one node's child reports active.
///
/// Each node tests the object at `node + 0x30` through its vtable `+0xC`. After
/// four failed descents it recurses once more on the next child, mirroring the
/// five nested `if` blocks in the export.
///
/// # Original
/// - Ghidra: `FUN_806ef4a0` at `0x806ef4a0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef4a0_FUN_806ef4a0.c`
///
/// # Arguments
/// * `this` - head of the chain.
///
/// # Returns
/// The first node whose child reports active, or the recursion result.
///
/// # Side effects
/// Calls the child virtual `+0xC`.
///
/// # Safety
/// Every `+0x30` link must point to a live object with a valid vtable.
///
/// # Confidence
/// medium - the five checks and the recursion are literal; the `+0xC` return
/// meaning is `// inferred:` from the surrounding state helpers.
pub unsafe fn find_active_parent_806ef4a0(this: usize) -> usize {
    let mut current = this;
    let mut descents = 0u32;
    loop {
        let owner = Rec806ef4a0Current::at(current).unk_30() as usize;
        if abi_call1!(object_method(owner, 0xC), owner) != 0 {
            return current;
        }
        if descents == 4 {
            return platform::in_frame(crate::platform::rel(0x806E_F4A0u32), || find_active_parent_806ef4a0(Rec806ef4a0Current::at(current).unk_30() as usize));
        }
        current = Rec806ef4a0Current::at(current).unk_30() as usize;
        descents += 1;
    }
}

/// Compares the portion of `name` after its last `:` with this object's own
/// name.
///
/// # Original
/// - Ghidra: `FUN_806ef580` at `0x806ef580` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef580_FUN_806ef580.c`
///
/// # Arguments
/// * `this` - live object with a `+0x20` virtual name getter.
/// * `name` - candidate name string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// Calls `0x802E1C40` (strrchr) twice and `0x802E1AB4` (strcmp) once.
///
/// # Safety
/// Both strings must be NUL-terminated and the `+0x20` virtual callable.
///
/// # Confidence
/// medium - the string helpers are `// inferred:` from their prototypes; the
/// export uses `iVar1 + 1` even when the second search returns 0, which is
/// preserved literally.
pub unsafe fn compare_object_name_806ef580(this: usize, name: usize) -> bool {
    let mut other = name;
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    if colon != 0 {
        other = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_colon + 1, other) == 0
}

/// Copies one source position into every live rider of the owner and into the
/// owner itself.
///
/// The owner and the source pointer are the routine's two incoming arguments,
/// `r3` and `r4`.
///
/// # Original
/// - Ghidra: `FUN_806eee20` at `0x806EEE20` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806eee20_FUN_806eee20.c`
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`). The prologue `bl` returns no
///   value; `mr r26,r3` / `mr r27,r4` right after it are the owner and the
///   source, and the epilogue `bl` passes nothing (`void` routine). The former
///   `call_u64` split (high = owner, low = source) is replaced by the two
///   parameters; the resulting values are unchanged.
///
/// # Arguments
/// - `owner`: the actor whose riders are moved, incoming `r3`.
/// - `source`: the three-word position, incoming `r4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC`/`+0xB0`/`+0xB4` on the owner and on every handle that
/// resolves through `0x80162D00` and reports state `0x8082CB04`.
///
/// # Safety
/// `owner` and `source` must be live; the handle array at `owner + 0x398` must
/// hold `owner + 0x394` readable entries and every resolved rider must be
/// readable.
///
/// # Confidence
/// medium - the loop, the three stores and the state test are literal; the
/// identity of `0x8082CB04` is `// inferred:` from the sibling usage in this
/// module.
pub unsafe fn copy_position_to_children_806eee20(owner: usize, source: usize) {
    let position = [
        platform::read_u32(source),
        platform::read_u32(source + 4),
        platform::read_u32(source + 8),
    ];

    let count = DaLudwigFire::at(owner).unk_394();
    let mut handles = owner + DaLudwigFire::OFFSET_UNK_398;
    let mut index = 0;
    while index < count {
        let rider = abi_call1!(0x8016_2D00, platform::read_u32(handles)) as usize;
        if rider != 0 && actor_state_is(rider, crate::platform::rel(0x8082_CB04)) {
            DBaseActor::at(rider).pos().set_x(f32::from_bits(position[0]));
            DBaseActor::at(rider).pos().set_y(f32::from_bits(position[1]));
            DBaseActor::at(rider).pos().set_z(f32::from_bits(position[2]));
        }
        handles += 4;
        index += 1;
    }
    DBaseActor::at(owner).pos().set_x(f32::from_bits(position[0]));
    DBaseActor::at(owner).pos().set_y(f32::from_bits(position[1]));
    DBaseActor::at(owner).pos().set_z(f32::from_bits(position[2]));
}

/// Builds the `daLineTrain_c` cart chain from a spawn descriptor.
///
/// # Original
/// - Ghidra: `FUN_806eeca0` at `0x806E_ECA0` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806eeca0_FUN_806eeca0.c`
///
/// # Arguments
/// * `this` - live descriptor: `+0x00..+0x08` spawn position, `+0x0C`/`+0x10`
///   two payload words, `+0x14`/`+0x16` the spacing span and child count,
///   `+0x18`/`+0x1C`/`+0x1E`/`+0x20`/`+0x24` the remaining record fields and
///   `+0x28` the owner forwarded to `0x80064680`.
///
/// # Returns
/// The first word of the allocated chain object. Ghidra prints `void`, but the
/// tail loads `*object` into `r3` before the `_restgpr` helper.
///
/// # Side effects
/// Allocates one `0x116` object plus `count` `0x115` children, copies the
/// spawn position into `+0xAC..+0xB4`, stores the count at `+0x394` and each
/// child's first word at `+0x398 + i*4`.
///
/// # Safety
/// `this` must be readable for `0x2C` bytes and the resource system live.
///
/// # Confidence
/// high - both `0x80064680` argument sets, every offset and the `0x806ee8f0`
/// record layout are literal. The `psq_st`/`ldexpf` block is the GQR0 guard
/// (`0x807C_BFCC` = 0.0, `0x807C_BFD0` = 4.0 are staged into `f30`/`f31` but
/// their only stores are overwritten before the call), so it is dropped. The
/// spacing step is the low half of `divw` then `extsh`; `checked_div` keeps the
/// zero-divisor case from panicking even though the loop would not run.
pub unsafe fn build_cart_chain_806eeca0(this: usize) -> u32 {
    let span = Rec806eeca0This::at(this).unk_14() as i16 as i32;
    let count = Rec806eeca0This::at(this).unk_16() as i16 as i32;
    let step = span.checked_div(count).unwrap_or(0) as i16 as i32;
    // observed 0x806EED54..0x806EED6C: `lha` sign-extends the span, then
    // `rlwinm r0,r5,1,31,31` / `add` / `srawi 1` divide it by two toward zero.
    let half = span / 2;

    let object = abi_call6!(0x8006_4680, 0x116, Rec806eeca0This::at(this).unk_28(), 0, 0, 0, 0) as usize;
    DBaseActor::at(object).set_unk_394((count as u32) as i32);
    DBaseActor::at(object).pos().set_x(Rec806eeca0This::at(this).unk_0());
    DBaseActor::at(object).pos().set_y(Rec806eeca0This::at(this).unk_4());
    DBaseActor::at(object).pos().set_z(Rec806eeca0This::at(this).unk_8());

    let mut offset = 0i32;
    let mut index = 0i32;
    // observed: the bound is re-read from `+0x394` each iteration.
    while index < DBaseActor::at(object).unk_394() {
        let child = abi_call6!(0x8006_4680, 0x115, Rec806eeca0This::at(this).unk_28(), 0x400, this, 0, 0) as usize;
        // observed: `[u8; 0x20]` written with the big-endian helpers so the
        // reader `0x806ee8f0` sees the same byte order on any host.
        let mut record = crate::platform::GuestLocal::new( [0u8; 0x20]);
        let rec = record.as_mut_ptr() as usize;
        platform::write_u32(rec, index as u32);
        platform::write_u32(rec + 0x04, Rec806eeca0This::at(this).unk_c());
        platform::write_u32(rec + 0x08, Rec806eeca0This::at(this).unk_10());
        platform::write_u16(rec + 0x0C, (offset - half) as u16);
        platform::write_u32(rec + 0x10, Rec806eeca0This::at(this).unk_18());
        platform::write_u16(rec + 0x14, Rec806eeca0This::at(this).unk_1c());
        platform::write_u16(rec + 0x16, Rec806eeca0This::at(this).unk_1e());
        platform::write_u32(rec + 0x18, Rec806eeca0This::at(this).unk_20());
        platform::write_u32(rec + 0x1C, Rec806eeca0This::at(this).unk_24());
        copy_spawn_record_806ee8f0(child, rec);
        offset += step;
        platform::write_u32(
            object + DBaseActor::OFFSET_UNK_398 + index as usize * 4,
            platform::read_u32(child),
        );
        index += 1;
    }
    FBase::at(object).id()
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806ef640` at `0x806EF640` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef640_FUN_806ef640.c`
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
/// - Ghidra: `FUN_806ef640` at `0x806EF640` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef640_FUN_806ef640.c`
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
pub unsafe fn call_interface_slot_18_806ef640(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806ef670` at `0x806EF670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef670_FUN_806ef670.c`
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
/// - Ghidra: `FUN_806ef670` at `0x806EF670` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ef670_FUN_806ef670.c`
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
pub unsafe fn call_interface_slot_24_806ef670(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
