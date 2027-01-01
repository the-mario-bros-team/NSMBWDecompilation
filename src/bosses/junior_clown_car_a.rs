//! `daJrClownA_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806990b0Object, RecJuniorClownCarASlot2dc};
use crate::game::layouts::{DActor, DBaseActor, DEnJrClownBase, DaJrClownA};
use crate::game::bases::*;


/// Runs the base constructor and installs the `0x807F_0E18` vtable at
/// `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_80697840` at `0x80697840` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80697840_FUN_80697840.c`
///
/// # Arguments
/// * `this` - object under construction.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800A_2D20(this)` and stores `0x807F_0E18` at `+0x60`.
///
/// # Safety
/// `this` must be a live object with room for the vtable word.
///
/// # Confidence
/// high - the base call, the `lis`/`addi` vtable address and the `stw` are
/// literal.
pub unsafe fn da_jr_clown_a_da_jr_clown_a_c(this: usize) -> usize {
    abi_call1!(0x800A_2D20, this);
    platform::write_u32(this + DActor::OFFSET_VPTR, crate::platform::rel(0x807F_0E18));
    this
}


/// Releases a destroyed object of the `0x80698EE0` class.
///
/// # Original
/// - Ghidra: `FUN_80698ee0` at `0x80698EE0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80698ee0_FUN_80698ee0.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and optionally `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - same two-call wrapper as [`sand_pillar_release_object`].
pub unsafe fn release_destroyed_object_80698ee0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Releases a destroyed object of the `0x80698F40` class.
///
/// # Original
/// - Ghidra: `FUN_80698f40` at `0x80698F40` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80698f40_FUN_80698f40.c`
///
/// # Arguments
/// * `object` - candidate object; ignored when zero.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800` and optionally `0x802B9280`.
///
/// # Safety
/// `object` must be null or a live object of the matching class.
///
/// # Confidence
/// high - same two-call wrapper as [`sand_pillar_release_object`].
pub unsafe fn release_destroyed_object_80698f40(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Returns the constant name/type pointer `0x80357E5C`.
///
/// # Original
/// - Ghidra: `FUN_80698fa0` at `0x80698FA0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80698fa0_FUN_80698fa0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80357E5C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the address is a constant.
///
/// # Confidence
/// high - the `lis`/`ori` pair returns one literal word.
pub unsafe fn return_data_80357e5c_80698fa0() -> usize {
    0x8035_7E5C
}

/// Returns the constant name/type pointer `0x80357E1C`.
///
/// # Original
/// - Ghidra: `FUN_80698fb0` at `0x80698FB0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80698fb0_FUN_80698fb0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80357E1C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the address is a constant.
///
/// # Confidence
/// high - the `lis`/`ori` pair returns one literal word.
pub unsafe fn return_data_80357e1c_80698fb0() -> usize {
    0x8035_7E1C
}

/// Returns the constant name/type pointer `0x80357DDC`.
///
/// # Original
/// - Ghidra: `FUN_80698fc0` at `0x80698FC0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80698fc0_FUN_80698fc0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80357DDC`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the address is a constant.
///
/// # Confidence
/// high - the `lis`/`ori` pair returns one literal word.
pub unsafe fn return_data_80357ddc_80698fc0() -> usize {
    0x8035_7DDC
}

/// Tests a point against the actor's padded collision box.
///
/// # Original
/// - Ghidra: `FUN_80697dc0` at `0x80697DC0` (328 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80697dc0_FUN_80697dc0.c`
///
/// # Arguments
/// * `this` - actor with centre `+0xE8`/`+0xEC` and half extents `+0xAC`/`+0xB0`.
/// * `point` - two-float point `[x, y]`.
/// * `offset` - two-float offset subtracted from the actor centre.
///
/// # Returns
/// `1` when the point lies inside the padded box, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `point` and `offset` must each point at two readable floats.
///
/// # Confidence
/// high - the `20.0`, `16.0`, `36.0`, `24.0`, `0.5` and `0.0` constants map to
/// `0x807CA004..0x807CA050`, and the four inclusive comparisons are literal.
pub unsafe fn test_point_padded_box_80697dc0(this: usize, point: usize, offset: usize) -> u32 {
    let dy = DBaseActor::at(this).speed().y() - platform::read_f32(offset + 4);
    let dx = DBaseActor::at(this).speed().x() - platform::read_f32(offset);
    let scaled_dy = dy * 20.0;
    let dy_min = if 0.0 < scaled_dy { 0.0 } else { scaled_dy };
    let scaled_dy_again = dy * 20.0;
    let dy_max = if 0.0 < scaled_dy_again { scaled_dy_again } else { 0.0 };
    let scaled_dx = dx * 20.0;
    let dx_min = if 0.0 < scaled_dx { 0.0 } else { scaled_dx };
    let scaled_dx_again = dx * 20.0;
    let dx_max = if 0.0 < scaled_dx_again { scaled_dx_again } else { 0.0 };

    let py = platform::read_f32(point + 4);
    let px = platform::read_f32(point);
    let centre_y = DBaseActor::at(this).pos().y();
    let centre_x = DBaseActor::at(this).pos().x();
    u32::from(
        centre_y + 16.0 + dy_min < py
            && py < centre_y + 36.0 + dy_max
            && (centre_x - 24.0 * 0.5) + dx_min < px
            && px < centre_x + 24.0 * 0.5 + dx_max,
    )
}

/// Ticks the `+0xD7C` gate and toggles the `0xD4` callback between the two
/// state descriptors.
///
/// # Original
/// - Ghidra: `FUN_80697f10` at `0x80697F10` (324 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80697f10_FUN_80697f10.c`
///
/// # Arguments
/// * `this` - actor with the `+0x60` vtable and the `+0xD7C` counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0xD7C`, may dispatch `0x803578F4` or `0x80357A74` through the
/// `+0x60 + 0xD4` slot.
///
/// # Safety
/// The `0x80697D00` gate and the actor's `+0x394` state must be live.
///
/// # Confidence
/// high - the two descriptors, the counter reload and the `+0x394 + 0x28` /
/// `+0x14` chain are literal.
pub unsafe fn toggle_companion_state_80697f10(this: usize) {
    if platform::in_frame(crate::platform::rel(0x8069_7D00u32), || gate_scan_actors_80697d00(this)) == 0 {
        let counter = DaJrClownA::at(this).unk_d7c() as i32 - 1;
        DaJrClownA::at(this).set_unk_d7c(counter as u32);
        if counter < 0 {
            let actor = actor_method0(this, 0x2DC) as usize;
            let state = vmethod0(actor + 0x394, 0x28) as usize;
            let value = vmethod1(state, 0x14, 0x8035_7A74);
            if value != 0 {
                let actor = actor_method0(this, 0x2DC) as usize;
                actor_method1(actor, 0xD4, 0x8035_78F4);
            }
        }
        return;
    }

    let actor = actor_method0(this, 0x2DC) as usize;
    let state = vmethod0(actor + 0x394, 0x28) as usize;
    let value = vmethod1(state, 0x14, 0x8035_7A74);
    if value == 0 {
        let actor = actor_method0(this, 0x2DC) as usize;
        actor_method1(actor, 0xD4, 0x8035_7A74);
    }
    DaJrClownA::at(this).set_unk_d7c(0x14);
}

/// Scales the class virtual `+0x36C` answer by a per-character signed byte.
///
/// # Original
/// - Ghidra: `FUN_80698a20` at `0x80698A20` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80698a20_FUN_80698a20.c`
///
/// # Arguments
/// * `this` - actor; class vtable `+0x60`, character index byte `+0x348`.
///
/// # Returns
/// The low halfword of `table[+0x348] * vcall(+0x36C)`, sign-extended to
/// `int`.
///
/// # Side effects
/// One class virtual call; reads the byte table at `0x8042C1A0`.
///
/// # Safety
/// `this` must be live with a constructed vtable; the table at `0x8042C1A0`
/// must be loaded.
///
/// # Confidence
/// high - `lwz r12,0x60(r3); lwz r12,0x36C(r12)`, `lbzx` into `0x8042C1A0`
/// followed by `extsb`, `mullw` and the closing `extsh r3,r0` are all read from
/// the raw words.
pub unsafe fn sign_virtual_by_facing_80698a20(this: usize) -> i32 {
    let raw = actor_method0(this, 0x36C) as i32;
    let index = DActor::at(this).facing() as usize;
    let scale = platform::read_u8(0x8042_C1A0 + index) as i8 as i32;
    raw.wrapping_mul(scale) as i16 as i32
}

/// Gate: scans every `0x12B` actor for one whose raised position lies inside
/// the query box.
///
/// # Original
/// - Ghidra: `FUN_80697d00` at `0x80697D00` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80697d00_FUN_80697d00.c`
///
/// # Arguments
/// * `this` - query object passed through to `0x80697DC0`; it reads its own
///   position at `+0xE8`/`+0xEC`/`+0xF0`.
///
/// # Returns
/// `1` on the first match, `0` when the `0x12B` chain is exhausted.
///
/// # Side effects
/// Walks the `0x80162D50` chain 299 (`0x12B`). Per candidate it reads
/// `+0xAC`/`+0xB0`/`+0xB4`, subtracts the candidate's own `+0x314` radius from
/// the y component and calls `0x80697DC0(this, point, candidate + 0xE8)`.
///
/// # Safety
/// The actor list must be initialised and every candidate live.
///
/// # Confidence
/// medium - the list id, the offsets, the radius subtraction and the call are
/// literal and copied from [`scan_overlap_actor_lists_806a4110`], which has the same shape;
/// `0x80697DC0` has no Rust body yet, so it is called by address.
pub unsafe fn gate_scan_actors_80697d00(this: usize) -> u32 {
    let mut actor = abi_call2!(0x8016_2D50, 299, 0) as usize;
    while actor != 0 {
        // observed 0x80697D2C..0x80697D44: all three position words are read
        // and stored before the `+0x314` virtual call; only y is re-read and
        // reduced by the returned radius afterwards.
        let x = DBaseActor::at(actor).pos().x();
        let y = DBaseActor::at(actor).pos().y();
        let z = DBaseActor::at(actor).pos().z();
        let radius = actor_method0_f32(actor, 0x314);
        let point = crate::platform::GuestLocal::new( [x, y - radius, z]);
        if abi_call3!(crate::platform::rel(0x8069_7DC0), this, point.as_ptr() as usize, actor + DBaseActor::OFFSET_SPEED) != 0 {
            return 1;
        }
        actor = abi_call2!(0x8016_2D50, 299, actor) as usize;
    }
    0
}

/// Compares the part of two names after the first `:` separator.
///
/// # Original
/// - Ghidra: `FUN_80699190` at `0x80699190` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699190_FUN_80699190.c`
///
/// # Arguments
/// * `object` - object whose virtual `+0x20` returns a name string.
/// * `name` - second name string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// Reads the two strings through `0x802E1C40` (find `':'`) and `0x802E1AB4`
/// (compare).
///
/// # Safety
/// Both strings must be NUL-terminated; the `+0x20` virtual must return a
/// readable string.
///
/// # Confidence
/// high - byte-identical to the already translated [`compare_name_suffix_806b6cc0`]; the `0x3A`
/// separator and both helper calls are literal, including the missing null
/// check on the object-name lookup.
pub unsafe fn compare_name_suffix_80699190(object: usize, name: usize) -> bool {
    let separator = abi_call2!(0x802E_1C40, name, 0x3A);
    let tail = if separator != 0 {
        (separator as usize) + 1
    } else {
        name
    };

    let object_name = vmethod0(object, 0x20);
    let object_separator = abi_call2!(0x802E_1C40, object_name, 0x3A);
    // observed: the C does not null-check this second lookup; it always adds
    // one to the returned address.
    abi_call2!(0x802E_1AB4, (object_separator as usize) + 1, tail) == 0
}

/// Clamps `+0x768` to the `+0x77C`/`+0x778` window (or to the table entry
/// selected by `+0x348`), then propagates the "at or past the target" flag to
/// `+0x348` on both this object and the object returned by actor slot `+0x2DC`.
///
/// # Original
/// - Ghidra: `FUN_80697c30` at `0x8069_7C30` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80697c30_FUN_80697c30.c`
///
/// # Arguments
/// * `this` - object with the tracked position `+0xAC`, window `+0x778`
///   (array) and `+0x77C`, output `+0x768`, companion word `+0x76C`, selector
///   byte `+0x348`, and the actor vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x768` (and sometimes `+0x76C`), then `+0x348` on `this` and on
/// `actor_method0(this, 0x2DC)`. The slot `+0x2DC` call is made in all paths.
///
/// # Safety
/// `this` and the `+0x2DC` result must be live; `*(this + 0x348)` must index
/// the `+0x778` array.
///
/// # Confidence
/// high - the two window comparisons (`blt`/`bge`), the `+0x348 * 4` table
/// index, and the `2.0`-style flag selection from `0.0`, `1.0` and `-1.0` are
/// literal; the `fcmpu` against `1.0` yields `diff <= 0.0`, reproduced as the
/// literal `-1.0`/`1.0` selection so the unordered case also matches.
pub unsafe fn update_target_x_and_facing_80697c30(this: usize) {
    let x = DBaseActor::at(this).pos().x();
    let low = DaJrClownA::at(this).unk_77c();
    let high = DaJrClownA::at(this).unk_778();

    if x < low {
        DaJrClownA::at(this).set_unk_768(high);
    } else if high < x {
        DaJrClownA::at(this).set_unk_768(low);
    } else {
        let index = DActor::at(this).facing() as usize;
        DaJrClownA::at(this).set_unk_768(DaJrClownA::at(this).unk_778_list(index));
        DEnJrClownBase::at(this).set_target_y(DEnJrClownBase::at(this).init_y());
    }

    // observed: fVar1 = (0 < target - x) ? 1.0 : -1.0; the flag is fVar1 != 1.0.
    let delta = DaJrClownA::at(this).unk_768() - DBaseActor::at(this).pos().x();
    let chosen = if delta > platform::read_f32(crate::platform::rel(0x807C_A038)) {
        platform::read_f32(crate::platform::rel(0x807C_A048))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_A04C))
    };
    let flag = platform::read_f32(crate::platform::rel(0x807C_A048)) != chosen;
    DActor::at(this).set_facing(flag as u8);

    let companion = actor_method0(this, 0x2DC) as usize;
    RecJuniorClownCarASlot2dc::at(companion).set_unk_348(flag as u8);
}

/// Rescales the `+0xE8`/`+0xEC` velocity pair by the actor's virtual scale and
/// re-arms the state machine.
///
/// Slot `+0x35C` returns the divisor; the body divides the two input floats by
/// it, then asks slot `+0x2DC` for the owner, queries the owner's `+0x5F8`
/// interface slots `+0xC` and `+0x10`, calls this object's slot `+0x37C` when
/// either reports non-zero, and finally sets byte `+0xD28` to `1`.
///
/// # Original
/// - Ghidra: `FUN_80698090` at `0x8069_8090` (244 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80698090_FUN_80698090.c`
///
/// # Arguments
/// * `this` - actor with the `+0x60` vtable, velocity `+0xE8`/`+0xEC` and the
///   `+0xD28` flag.
/// * `target` - pointer to two `f32` values (read at `+0` and `+4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two `fdivs`, two `f32` stores, up to four virtual calls and the `+0xD28`
/// byte store.
///
/// # Safety
/// `this`, the `+0x2DC` result, and `*(owner + 0x5F8)` must be live; `target`
/// must be readable for eight bytes.
///
/// # Confidence
/// high - `lfs`/`fdivs`/`stfs` prove the two `f32` divisions are single
/// precision; the slot offsets `0x35C`, `0x2DC`, `0x37C`, `0x5F8`, `0xC` and
/// `0x10` and the `bne` short-circuit are literal.
pub unsafe fn rescale_velocity_rearm_80698090(this: usize, target: usize) {
    let scale = actor_method0_f32(this, 0x35C);
    DBaseActor::at(this).speed().set_x(platform::read_f32(target) / scale);

    let scale = actor_method0_f32(this, 0x35C);
    DBaseActor::at(this).speed().set_y(platform::read_f32(target + 4) / scale);

    let owner = actor_method0(this, 0x2DC) as usize;
    let mut active = true;
    let interface = RecJuniorClownCarASlot2dc::at(owner).unk_5f8() as usize;
    if vmethod0(interface, 0xC) == 0
        && vmethod0(RecJuniorClownCarASlot2dc::at(owner).unk_5f8() as usize, 0x10) == 0
    {
        active = false;
    }
    if active {
        actor_method0(this, 0x37C);
    }

    DEnJrClownBase::at(this).set_unk_d28(1);
}

/// Walks the `+0x30` child chain until a child answers vtable slot `+0xC`.
///
/// The body is five unrolled levels followed by a self-recursive tail on the
/// advanced node, which is the same walk the translated [`follow_links_until_slot_c_80659260`] and
/// [`find_chain_node_806535e0`] bodies perform.
///
/// # Original
/// - Ghidra: `FUN_806990b0` at `0x8069_90B0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806990b0_FUN_806990b0.c`
///
/// # Arguments
/// * `object` - head of the `+0x30` chain; every node carries a vtable at
///   `+0x00`.
///
/// # Returns
/// The node whose child answered non-zero, or the last node when the recursive
/// remainder of the chain keeps answering zero.
///
/// # Side effects
/// One virtual call per visited child; no stores.
///
/// # Safety
/// Every node must be a live object with a vtable at `+0x00`, and the chain
/// must terminate.
///
/// # Confidence
/// high - the raw words load the child into `r3` (`lwz r3,0x30(r31)`) before
/// every `bcctr`, so the receiver is explicit: slot `+0xC` of the *child*, and
/// the returned value is the parent of the matching child.
pub unsafe fn find_ancestor_with_child_806990b0(mut object: usize) -> usize {
    let mut level = 0;
    while level < 5 {
        let child = Rec806990b0Object::at(object).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return object;
        }
        object = Rec806990b0Object::at(object).unk_30() as usize;
        level += 1;
    }
    platform::in_frame(crate::platform::rel(0x8069_90B0u32), || find_ancestor_with_child_806990b0(object))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80699250` at `0x80699250` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699250_FUN_80699250.c`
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
/// - Ghidra: `FUN_80699250` at `0x80699250` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699250_FUN_80699250.c`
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
pub unsafe fn call_interface_slot_18_80699250(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80699280` at `0x80699280` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699280_FUN_80699280.c`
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
/// - Ghidra: `FUN_80699280` at `0x80699280` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699280_FUN_80699280.c`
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
pub unsafe fn call_interface_slot_24_80699280(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
