//! `daFireBall_Base_c`: 10 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{FBase};
use crate::game::player::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaFireBallBaseNode};


// ---------------------------------------------------------------------------
// 0x800418C0 - release a state descriptor, then the object
// ---------------------------------------------------------------------------

/// Releases the state descriptor held by `this` through `0x8015F800` and then,
/// when `destroy` is positive, frees `this` itself.
///
/// # Original
/// - Ghidra: `FUN_800418C0` at `0x800418C0` (92 bytes)
/// - Symbol: `sFStateVirtualID_c<daFireBall_Base_c>::__dt( void )`
/// - Evidence: `work/ghidra/main-gb/export/800418c0_FUN_800418c0.c`
///
/// # Arguments
/// - `this`: object to tear down, or `0`.
/// - `destroy`: free the object only when greater than zero.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` whenever `this` is non-null, then may call
/// `0x802B9280(this)`. The descriptor release runs even when `destroy` is zero.
///
/// # Safety
/// `this` must be a live object accepted by both callees.
///
/// # Confidence
/// high - the comma-expression in the guard shows the release runs on every
/// non-null call, and both call shapes are visible.
pub unsafe fn state_virtual_id_destroy_800418c0(this: usize, destroy: i32) -> usize {
    if this != 0 {
        platform::call2(W72_RELEASE_8015F800, this as u32, 0);
        if destroy > 0 {
            platform::call1(DEALLOC_802B9280, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80041A00 - walk a `+0x30` child chain looking for a failed probe
// ---------------------------------------------------------------------------

/// Walks up to five `+0x30` children, stopping at the first one whose virtual
/// slot `+0x0C` reports success, and recurses one level when all five report
/// failure.
///
/// The export is five unrolled `if` blocks; the first four are folded into the
/// loop below. `node` is always the parent of the child that was probed, which
/// is exactly the value the original returns.
///
/// # Original
/// - Ghidra: `FUN_80041A00` at `0x80041A00` (224 bytes)
/// - Symbol: `sFStateVirtualID_c<daFireBall_Base_c>::superID( void ) const`
/// - Evidence: `work/ghidra/main-gb/export/80041a00_FUN_80041a00.c`
///
/// # Arguments
/// - `this`: head of the chain.
///
/// # Returns
/// The node whose child probe succeeded, or the value the recursive call
/// returns from the deeper level.
///
/// # Side effects
/// Calls vtable slot `+0x0C` once per probed child. No memory is written.
///
/// # Safety
/// Every reachable node must be readable at `+0x30`, and each child must hold a
/// vtable pointer in its first word whose `+0x0C` entry is callable with the
/// child as its only argument.
///
/// # Confidence
/// medium - the five probes and the recursion are literal; the export prints
/// the virtual calls with no argument, so the receiver is inferred from the
/// standard `lwz r3, 0x30(rN); lwz r12, 0(r3)` call sequence.
pub unsafe fn state_virtual_id_super_id_80041a00(this: usize) -> usize {
    let mut node = this;
    let mut probe = 0;
    // observed: four unrolled probes, each advancing to the child it tested.
    while probe < 4 {
        let child = DaFireBallBaseNode::at(node as usize).unk_30() as usize;
        let vtable = platform::read_u32(child) as usize;
        let method = platform::read_u32(vtable + 0xC) as usize;
        if platform::call1(method, child as u32) != 0 {
            return node;
        }
        // 0x80041A30: `+0x30` is loaded again after the probe.
        node = DaFireBallBaseNode::at(node as usize).unk_30() as usize;
        probe += 1;
    }
    // observed: the fifth probe decides between returning `node` and recursing
    // on the child it just tested.
    let child = DaFireBallBaseNode::at(node as usize).unk_30() as usize;
    let vtable = platform::read_u32(child) as usize;
    let method = platform::read_u32(vtable + 0xC) as usize;
    if platform::call1(method, child as u32) != 0 {
        return node;
    }
    // 0x80041AB4: `+0x30` is loaded again after the probe.
    let next = DaFireBallBaseNode::at(node as usize).unk_30() as usize;
    crate::platform::in_frame(0x8004_1A00, || state_virtual_id_super_id_80041a00(next))
}

// ---------------------------------------------------------------------------
// 0x80041AE0 - compare the object's name with a path, ignoring the prefix
// ---------------------------------------------------------------------------

/// Compares the text after the last `:` of the object's own name with the text
/// after the last `:` of `path`.
///
/// The name is fetched through virtual slot `+0x20`.
///
/// # Original
/// - Ghidra: `FUN_80041AE0` at `0x80041AE0` (136 bytes)
/// - Symbol: `sFStateID_c<daFireBall_Base_c>::isSameName( const char* ) const`
/// - Evidence: `work/ghidra/main-gb/export/80041ae0_FUN_80041ae0.c`
///
/// # Arguments
/// - `this`: object whose first word is a vtable pointer.
/// - `path`: NUL-terminated `prefix:suffix` string.
///
/// # Returns
/// `true` when both suffixes are byte-identical.
///
/// # Side effects
/// One virtual call; nothing is written.
///
/// # Safety
/// `this` must be a live object whose slot `+0x20` returns a NUL-terminated
/// name. Both strings must contain a `:`: the original adds one to the
/// `strrchr` result without testing it, so a colon-free string would compare
/// from address `1`.
///
/// # Confidence
/// high - the two `strrchr` calls, the `+1` and the `strcmp == 0` test are
/// literal; the callees are the already-translated
/// [`crate::engine::main_loop::strrchr`] and
/// [`crate::engine::main_loop::strcmp_802e1ab4`].
pub unsafe fn state_id_is_same_name_80041ae0(this: usize, path: usize) -> bool {
    let mut other = path;
    let colon = crate::engine::main_loop::strrchr(other, 0x3A);
    if colon != 0 {
        other = colon + 1;
    }
    let vtable = platform::read_u32(this) as usize;
    let method = platform::read_u32(vtable + vslot::SF_STATE_IDC_DA_FIRE_BALL_BASE_C_GET_NAME) as usize;
    let name = platform::call1(method, this as u32) as usize;
    let name_colon = crate::engine::main_loop::strrchr(name, 0x3A);
    crate::engine::main_loop::strcmp_802e1ab4(name_colon + 1, other) == 0
}

// ---------------------------------------------------------------------------
// 0x80040DE0 - two-stage hit test against a four-word box
// ---------------------------------------------------------------------------

/// Builds the four-word box `{a, a, b, b}` from the SDA and runs both hit
/// tests on the actor's `+0xAC` position; reports success when either is
/// non-zero.
///
/// The second test runs only when the first returns zero, exactly as the
/// original's `&&` comma expression does.
///
/// # Original
/// - Ghidra: `FUN_80040DE0` at `0x80040DE0` (144 bytes)
/// - Symbol: `daFireBall_Base_c::cullCheck( void )`
/// - Evidence: `work/ghidra/main-gb/export/80040de0_FUN_80040de0.c`
///
/// # Arguments
/// - `this`: the fireball actor. `+0xAC` is its position, `+0x349` the owner
///   byte both tests take as their fourth argument.
///
/// # Returns
/// `1` when either test hit, `0` when both returned zero.
///
/// # Side effects
/// Calls `0x800B56E0` and possibly `0x80064DA0`. Nothing is written.
///
/// # Safety
/// `this + 0xAC` must be a readable three-float position and `this + 0x349`
/// readable; `0x802EE868` must stay a valid descriptor.
///
/// # Confidence
/// medium - the guards and both calls are literal; the two callees and the box
/// descriptor are known only by address, so their roles stay inferred.
pub unsafe fn cull_check(this: usize) -> u32 {
    // observed: the box is {a, a, b, b} - two SDA words replicated in pairs.
    let a = platform::read_u32(W92_HIT_BOX_WORD_A_8042B734);
    let b = platform::read_u32(W92_HIT_BOX_WORD_B_8042B738);
    let mut hit_box = crate::platform::GuestLocal::new( [0u32; 4]);
    let box_addr = hit_box.as_mut_ptr() as usize;
    platform::write_u32(box_addr, a);
    platform::write_u32(box_addr + 4, a);
    platform::write_u32(box_addr + 8, b);
    platform::write_u32(box_addr + 12, b);

    let owner = crate::game::layouts::DActor::at(this as usize).unk_349() as u32;
    let first = platform::call4(
        W92_HIT_TEST_800B56E0,
        (this + DBaseActor::OFFSET_POS) as u32,
        W92_HIT_DESC_802EE868 as u32,
        box_addr as u32,
        owner,
    );
    if first != 0 {
        return 1;
    }
    let second = platform::call4(
        W92_HIT_VERIFY_80064DA0,
        this as u32,
        (this + DBaseActor::OFFSET_POS) as u32,
        W92_HIT_DESC_802EE868 as u32,
        owner,
    );
    if second != 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80040E70 - bind the animation controller and the `+0x2DC` workspace
// ---------------------------------------------------------------------------

/// Binds the animation controller at `+0x1EC` to the actor and points the
/// working record at `+0x23C` to the scratch block at `+0x2DC`.
///
/// # Original
/// - Ghidra: `FUN_80040E70` at `0x80040E70` (80 bytes)
/// - Symbol: `daFireBall_Base_c::setBc( void )`
/// - Evidence: `work/ghidra/main-gb/export/80040e70_FUN_80040e70.c`
///
/// # Arguments
/// - `this`: the fireball actor being initialised.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8006D090(this + 0x1EC, this, a, b, c)` and the `+0x23C` self-pointer.
///
/// # Safety
/// `this` must be writable through `+0x23C` and the controller at `+0x1EC`
/// must be the freshly constructed one.
///
/// # Confidence
/// medium - the five-argument bind and the self-pointer store are literal; the
/// three descriptors are known only by address.
pub unsafe fn set_bc(this: usize) {
    platform::call5(
        W92_ANIM_BIND_8006D090,
        (this + DActor::OFFSET_BC) as u32,
        this as u32,
        W92_ANIM_DESC_802EE840 as u32,
        W92_ANIM_DESC_802EE84C as u32,
        W92_ANIM_DESC_802EE858 as u32,
    );
    crate::game::layouts::DActor::at(this as usize).bc().set_unk_50((this + DActor::OFFSET_RC) as u32);
}

// ---------------------------------------------------------------------------
// 0x80040EC0 - spawn the fireball's own hit effect
// ---------------------------------------------------------------------------

/// Spawns `Wm_mr_fireball_hit` at the actor position and raises the `+0x408`
/// "effect live" word.
///
/// # Original
/// - Ghidra: `FUN_80040EC0` at `0x80040EC0` (76 bytes)
/// - Symbol: `daFireBall_Base_c::kill( void )`
/// - Evidence: `work/ghidra/main-gb/export/80040ec0_FUN_80040ec0.c`
///
/// # Arguments
/// - `this`: the fireball actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x8008F9F0("Wm_mr_fireball_hit", 0, this + 0xAC, 0, 0)` and `+0x408 = 1`.
///
/// # Safety
/// `this + 0xAC` must be a readable position and `+0x408` writable.
///
/// # Confidence
/// high - the string address, the five arguments and the store are literal.
pub unsafe fn kill(this: usize) {
    platform::call5(
        W92_EFFECT_SPAWN_8008F9F0,
        W92_HIT_EFFECT_NAME_80306A08 as u32,
        0,
        (this + DBaseActor::OFFSET_POS) as u32,
        0,
        0,
    );
    crate::game::layouts::DaFireBallBase::at(this as usize).set_unk_408(1);
}

// ---------------------------------------------------------------------------
// 0x80040F70 - snapshot the position and hand it to the `+0x3EC` interface
// ---------------------------------------------------------------------------

/// Copies the three position floats into `+0x3F0..+0x3F8`, stores the angle
/// returned by class slot `+0x134` at `+0x3FC`, then notifies the interface at
/// `+0x3EC` through its slot `+0x0C`.
///
/// # Original
/// - Ghidra: `FUN_80040F70` at `0x80040F70` (128 bytes)
/// - Symbol: `daFireBall_Base_c::lightProc( void )`
/// - Evidence: `work/ghidra/main-gb/export/80040f70_FUN_80040f70.c`
///
/// # Arguments
/// - `this`: the fireball actor. `+0xAC..+0xB4` is the position, `+0x60` the
///   class vtable, `+0x3EC` the interface object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Six stores at `+0x3F0..+0x3FF` and two virtual calls.
///
/// # Safety
/// Both vtables must be live; slot `+0x134` must return a double in `f1` and
/// slot `+0x0C` must accept the interface pointer as its only argument.
///
/// # Confidence
/// medium - the stores and the two indirect calls are literal, but the export
/// prints both calls with no argument list, so the receivers are inferred from
/// the standard `lwz r12, ... ; mtctr` sequence.
pub unsafe fn light_proc(this: usize) {
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits();
    let z = crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits();

    // observed: slot +0x134 of the class vtable, r3 = this (`mr r31,r3`).
    let class_vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let angle_slot = DActor::at(class_vtable).unk_134() as usize;
    let angle: f64 = crate::platform::guest_fn!(angle_slot, fn(u32) -> f64)(this as u32);

    crate::game::layouts::DaFireBallBase::at(this as usize).set_unk_3f0(x);
    crate::game::layouts::DaFireBallBase::at(this as usize).set_unk_3f4(y);
    crate::game::layouts::DaFireBallBase::at(this as usize).set_unk_3f8(z);
    crate::game::layouts::DaFireBallBase::at(this as usize).set_unk_3fc(angle as f32);

    // observed: slot +0x0C of the interface vtable, receiver `this + 0x3EC`.
    let interface = this + 0x3EC;
    let interface_vtable = FBase::at(interface).id() as usize;
    let notify = platform::read_u32(interface_vtable + FBase::OFFSET_UPDATE_REQUEST) as usize;
    platform::call1(notify, interface as u32);
}

// ---------------------------------------------------------------------------
// 0x800410F0 - post the `0x284` effect and play its sound
// ---------------------------------------------------------------------------

/// Copies the `+0xAC` position into a two-word block, binds that block to the
/// `0x284` descriptor, posts a seven-word effect record built from the
/// `0x8042B748` word, plays the `0x12` sound at the same position and raises
/// the `+0x408` "effect live" word.
///
/// The export carries a `GQR0` guard at entry and at exit; both only cover the
/// `(float)` conversion of `value`, which the two dead stack words below would
/// have received, so nothing live depends on them.
///
/// # Original
/// - Ghidra: `FUN_800410F0` at `0x800410F0` (212 bytes)
/// - Symbol: `daFireBall_Base_c::beginYoganSplash( float )`
/// - Evidence: `work/ghidra/main-gb/export/800410f0_FUN_800410f0.c`
///
/// # Arguments
/// - `value`: `f64` in `f1`; the original converts it to `f32` and stores it in
///   a stack word that nothing reads. Kept for ABI fidelity only.
/// - `this`: the actor. `+0xAC`/`+0xB0` is its position, `+0x38F` the owner
///   byte and `+0x408` the effect-live word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two eight-byte stack blocks, one five-argument post, one sound call and
/// `+0x408 = 1`.
///
/// # Safety
/// `this + 0xAC` must be a readable position, `+0x38F`/`+0x408` readable and
/// writable, and the `0x80429D60` owner plus the `0x80429EE8` manager must be
/// live.
///
/// # Confidence
/// medium - every call, argument and store is literal; the seven-word record's
/// role and the two manager globals are inferred, and the two dead stack words
/// (`0x8042B740` and the `value` conversion) are omitted with that noted.
pub unsafe fn begin_yogan_splash(value: f64, this: usize) {
    let position = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let position_addr = position.as_mut_ptr() as usize;
    let owner = platform::read_u32(W97_EFFECT_OWNER_80429D60);
    platform::call2(
        W97_POSITION_COPY_8006A4B0,
        position_addr as u32,
        (this + DBaseActor::OFFSET_POS) as u32,
    );
    platform::call4(
        W97_DESCRIPTOR_BIND_80198C30,
        owner,
        0x284,
        position_addr as u32,
        0,
    );

    // observed 0x80041144..0x80041184: two stacked structures - six words of
    // `0.6` at `r1 + 0x10` and `{x, (f32)value, 5500.0}` at `r1 + 0x28`.
    // `0x800929F0` takes the three-word one in `r4` and the six-word one in `r7`.
    let mut record = crate::platform::GuestLocal::at_frame(0x10, [0u32; 9]);
    let shared = platform::read_u32(W97_EFFECT_SHARED_8042B748);
    for slot in 0..6 {
        record[slot] = shared;
    }
    record[6] = crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits();
    // stfs f31 stores the incoming register without an arithmetic rounding step.
    #[cfg(feature = "guest-memory")]
    let bits = guest_cpu::fp::double_to_single(value.to_bits());
    #[cfg(not(feature = "guest-memory"))]
    let bits = (value as f32).to_bits();
    record[7] = bits;
    record[8] = platform::read_u32(0x8042_B740);
    let record_addr = record.as_mut_ptr() as usize;
    platform::call5(
        W97_EFFECT_POST_800929F0,
        platform::read_u32(W97_EFFECT_MANAGER_80429EE8),
        (record_addr + 0x18) as u32,
        ((crate::game::layouts::DActor::at(this as usize).layer() as u32) << 16) | 4,
        0xFFFF_FFFF,
        record_addr as u32,
    );

    let sound = platform::guest_fn!(W97_EFFECT_SOUND_80078410, fn(f32, f32, u32, u32));
    sound(
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        platform::read_u32(W97_EFFECT_POS_80429DD0),
        0x12,
    );
    crate::game::layouts::DaFireBallBase::at(this as usize).set_unk_408(1);
}

// ---------------------------------------------------------------------------
// 0x80041BA0 - pointer-to-member forwarder
// ---------------------------------------------------------------------------

/// Pointer-to-member forwarder, byte-identical to [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Original
/// - Ghidra: `FUN_80041BA0` at `0x80041BA0` (48 bytes)
/// - Symbol: `sFStateID_c<daFireBall_Base_c>::executeState( daFireBall_Base_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80041ba0_FUN_80041ba0.c`
///
/// # Arguments
/// Same as [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same as [`s_f_state_id_da_en_togezo_base_finalize_state`]; the hidden `r12` descriptor is not modelled.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `first` and forwards `second` as the receiver.
pub unsafe fn state_id_execute_state_80041ba0(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

// ---------------------------------------------------------------------------
// 0x80041BD0 - pointer-to-member forwarder
// ---------------------------------------------------------------------------

/// Pointer-to-member forwarder, byte-identical to [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Original
/// - Ghidra: `FUN_80041BD0` at `0x80041BD0` (48 bytes)
/// - Symbol: `sFStateID_c<daFireBall_Base_c>::finalizeState( daFireBall_Base_c& ) const`
/// - Evidence: `work/ghidra/main-gb/export/80041bd0_FUN_80041bd0.c`
///
/// # Arguments
/// Same as [`s_f_state_id_da_en_togezo_base_finalize_state`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same as [`s_f_state_id_da_en_togezo_base_finalize_state`]; the hidden `r12` descriptor is not modelled.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `first` and forwards `second` as the receiver.
pub unsafe fn state_id_finalize_state_80041bd0(first: u32, second: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}
