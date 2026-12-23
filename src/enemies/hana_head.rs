//! dHanaHead_c: the hana (flower) head enemy, unit src/enemies/hana_head.rs; its code lives in main.dol (main.elf), not in d_enemiesNP.
//! Its base is dHanaBodyBase_c (632 bytes, 0x278): the destructor ends with the base vtable 0x803158D8, and the fields below 0x278 are the base's.
//! The head owns one fanm animation holder at +0x278 and one interface object at +0x2B0.
//! It has three functions: d_hana_head_nose_breath rebinds the nose model to the capture block, d_hana_head_move_proc places the head each frame, and d_hana_head_destruct tears it down.
//! Start with d_hana_head_move_proc for the per-frame path and d_hana_head_destruct for teardown.

#![allow(unused_imports)]

use crate::game::layouts::{DHanaHead};
use crate::platform::GuestLocal;
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B6DF0
// ---------------------------------------------------------------------------

/// Rebinds the nose model to the current capture block: it reads a 20-byte block for the actor's
/// capture record and hands it, with the model name, the target vector and the owner, to the
/// interface's binder.
///
/// # Original
/// - Ghidra: `FUN_800b6df0` at `0x800B6DF0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b6df0_FUN_800b6df0.c`
/// - observed: `FUN_8016f130(param_1 + 0x248, auStack_18);` and
///   `(**(code **)(*(int *)(param_1 + 0x2b0) + 0xa0))(param_1 + 0x2b0,
///   s_Wm_en_hanasnort_80315680, 0, auStack_18, param_1 + 0x8c, 0);`.
///
/// # Arguments
/// - `this`: model owner.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Reads 20 bytes and runs one virtual binder.
///
/// # Safety
/// `this + 0x248` and `this + 0x2B0` must be live; the vtable slot must exist.
///
/// # Confidence
/// high - the offsets, the name pointer and all six arguments are literal.
pub unsafe fn d_hana_head_nose_breath(this: usize) {
    let mut block = GuestLocal::new([0u32;
 5]);
    platform::call2(
        W88_BLOCK_READ,
        (this + 0x248) as u32,
        block.as_mut_ptr() as u32,
    );
    let vtable = crate::game::layouts::DActor::at(this as usize).bc().unk_c4() as usize;
    platform::call6(
        read_u32(vtable + 0xa0) as usize,
        (this + 0x2b0) as u32,
        W88_STR_HANASNORT as u32,
        0,
        block.as_ptr() as u32,
        (this + 0x8c) as u32,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800B7DB0
// ---------------------------------------------------------------------------

/// Tears down the head: it resets and releases the interface object, destroys the animation holder,
/// clears the base vtable, releases the two collision holders and the node, and frees the object
/// when the count is positive. Returns the object.
///
/// # Original
/// - Ghidra: `FUN_800b7db0` at `0x800B7DB0` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b7db0_FUN_800b7db0.c`
/// - observed: `puVar1 = param_1 + 0xac;`, `*puVar1 = &DAT_80329958;`,
///   `FUN_8016d4b0(puVar1);`, `FUN_802d7b20(puVar1, 0);`,
///   `FUN_80168d80(param_1 + 0x9e, 0);` and the `0x803158d8` tail.
///
/// # Arguments
/// - `this`: object to tear down (`0` is accepted).
/// - `count`: when positive, the object is also freed.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Eight teardown calls, three vtable/parent stores and one optional free.
///
/// # Safety
/// A non-zero `this` must be a live object of this layout.
///
/// # Confidence
/// high - every offset and call is literal; the word offsets are multiplied by
/// four in the Rust body.
pub unsafe fn d_hana_head_destruct(this: usize, count: i32) -> usize {
    if this != 0 {
        let sub = this + 0x2b0;
        if sub != 0 {
            write_u32(sub, W88_VT_80329958 as u32);
            platform::call1(W88_SUB_2B0_RELEASE, sub as u32);
            if sub != 0 {
                platform::call2(W88_SUB_2B0_DELETE, sub as u32, 0);
            }
        }
        if this + 0x278 != 0 {
            platform::call2(W88_INTERFACE_DETACH, (this + 0x278) as u32, 0);
        }
        write_u32(this, W88_VT_803158D8 as u32);
        platform::call1(W88_SUB_DESTROY, (this + 0xc4) as u32);
        platform::call1(W88_SUB_DESTROY, (this + 0x168) as u32);
        platform::call2(W88_SUB_RELEASE, (this + 0x168) as u32, 0xffff_ffff);
        platform::call2(W88_SUB_RELEASE, (this + 0xc4) as u32, 0xffff_ffff);
        if this + 0x48 != 0 {
            platform::call2(W88_INTERFACE_DETACH, (this + 0x48) as u32, 0);
        }
        platform::call2(W88_NODE_CLEAR, (this + 8) as u32, 0xffff_ffff);
        if count > 0 {
            platform::call1(W88_OPERATOR_DELETE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800B6E50
// ---------------------------------------------------------------------------

/// Ticks the first interface, then places the head: it reads the position and the three angles of
/// the source record, halves the middle angle, and passes them with the scale to the shared body
/// placement routine.
///
/// # Original
/// - Ghidra: `FUN_800b6e50` at `0x800B6E50` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b6e50_FUN_800b6e50.c`
/// - observed: `(**(code **)(*(int *)(param_2 + 8) + 0x1c))(param_2 + 8);`,
///   `iVar1 = *(int *)(param_2 + 0x224);`, the `+0xAC..+0xB4` and
///   `+0x100..+0x104` copies, `local_36 = *(short *)(iVar1 + 0x102) >> 1;`
///   and `FUN_800b6830(param_1,param_2,&local_30,&local_38);`.
///
/// # Arguments
/// - `scale`: height multiplier forwarded to [`d_hana_body_base_set_pos_angle`].
/// - `this`: lift object; `+8` is the interface, `+0x224` the source record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual tick plus everything [`d_hana_body_base_set_pos_angle`] writes.
///
/// # Safety
/// `this + 8` must be a live interface and `this + 0x224` a readable record.
///
/// # Confidence
/// medium - the layout and the call are literal; `scale` is printed as
/// `undefined8` because of the paired-single ABI.
pub unsafe fn d_hana_head_move_proc(scale: f64, this: usize) {
    let head = DHanaHead::at(this);
    let vtable = head.node() as usize;
    platform::call1(read_u32(vtable + 0x1C) as usize, (this + 8) as u32);
    let source = crate::game::layouts::DActor::at(this as usize).bc().unk_38().to_bits() as usize;
    let mut position = GuestLocal::new([
        read_u32(source + 0xAC),
        read_u32(source + 0xB0),
        read_u32(source + 0xB4),
    ]);
    let mut angles = GuestLocal::new([
        read_u16(source + 0x100),
        ((read_u16(source + 0x102) as i16) >> 1) as u16,
        read_u16(source + 0x104),
    ]);
    platform::in_frame(0x800B_6830u32, || d_hana_body_base_set_pos_angle(
        scale,
        this,
        position.as_mut_ptr() as usize,
        angles.as_mut_ptr() as usize,
    ));
}
