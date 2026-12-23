//! `daLiftZenShiroYogan_c`: 12 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DActorState, DaLiftZenShiroYogan, FBase};


/// Releases `+0x3FC` and then runs `0x806E6FE0(this)`.
///
/// # Original
/// - Ghidra: `FUN_806e7450` at `0x806E7450` (56 bytes)
/// - Symbol: `daLiftZenShiroYogan_c::executeState_MoveNormal()`
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7450_FUN_806e7450.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800D7820(this + 0x3FC)` then `0x806E6FE0(this)`.
///
/// # Safety
/// `this` must be live and the member valid.
///
/// # Confidence
/// high - the `+0x3FC` add, both direct calls and the `mr r3,r31` reload are
/// literal.
pub unsafe fn execute_state_move_normal_806e7450(this: usize) {
    abi_call1!(0x800D_7820, this + DaLiftZenShiroYogan::OFFSET_PLATFORM_STATE);
    abi_call1!(crate::platform::rel(0x806E_6FE0), this);
}


/// Registers the two `daLiftZenShiroYogan_c` states.
///
/// The names start `StateID_S...` and `StateID_M...`; both descriptors use the
/// state vtable `0x807FDA5C`, the destructor `0x806E76F0`, and parameter blocks
/// at `0x807FD9C0` and `0x807FD9E4`.
///
/// # Original
/// `FUN_806E7530`, `0x806E7530`, 448 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e7530_FUN_806e7530.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds two state descriptors at `0x8082E328`/`0x8082E368` and pushes their
/// nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - both truncated state names, parameter blocks and vtable are explicit.
pub unsafe fn register_lift_zen_shiro_yogan_states_806e7530() {
    register_state_desc(
        crate::platform::rel(0x8082_E328),
        crate::platform::rel(0x807F_DA08),
        crate::platform::rel(0x807F_DA5C),
        crate::platform::rel(0x807F_D9C0),
        crate::platform::rel(0x806E_76F0),
        crate::platform::rel(0x8082_E318),
    );
    register_state_desc(
        crate::platform::rel(0x8082_E368),
        crate::platform::rel(0x807F_DA30),
        crate::platform::rel(0x807F_DA5C),
        crate::platform::rel(0x807F_D9E4),
        crate::platform::rel(0x806E_76F0),
        crate::platform::rel(0x8082_E358),
    );
}

/// Destroys one registered `daLiftZenShiroYogan_c` state object.
///
/// # Original
/// `FUN_806E76F0`, `0x806E76F0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e76f0_FUN_806e76f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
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
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_lift_zen_shiro_yogan_state_806e76f0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Allocates `0x560` bytes and constructs the actor whose vtable is
/// `0x807FD7D0`.
///
/// # Original
/// `FUN_806E6C10`, `0x806E6C10`, 220 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e6c10_FUN_806e6c10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The allocated object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Calls `0x801628C0`, `0x80066FC0`, `0x80069020`, `0x8016A2F0`,
/// `0x8015FC90` and `0x8007F7A0`; writes the class/interface vtables.
///
/// # Safety
/// The allocator and base/NW4R constructors must be initialised.
///
/// # Confidence
/// high - allocation, guard and every store are explicit; the class identity
/// is `// unknown:`.
pub unsafe fn class_init_806e6c10() -> usize {
    // unknown: 0x801628C0 is the shared heap allocator used by this family.
    let object = abi_call1!(0x8016_28C0, 0x560) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + DBase::OFFSET_VPTR, crate::platform::rel(0x807F_D7D0));
        abi_call1!(0x8006_9020, object + 0x3D0);
        DaLiftZenShiroYogan::at(object).set_resource(0);
        abi_call1!(0x8016_A2F0, object + 0x3F0);
        DaLiftZenShiroYogan::at(object).set_platform_state(crate::platform::rel(0x807F_94D8));
        DaLiftZenShiroYogan::at(object).set_unk_400(crate::platform::rel(0x807D_1018));
        DaLiftZenShiroYogan::at(object).set_unk_404(crate::platform::rel(0x807F_9508));
        DaLiftZenShiroYogan::at(object).set_unk_408(crate::platform::rel(0x807F_9520));
        DaLiftZenShiroYogan::at(object).set_unk_40c((object + DaLiftZenShiroYogan::OFFSET_PLATFORM_STATE) as u32);
        DaLiftZenShiroYogan::at(object).set_unk_410(0);
        abi_call4!(
            0x8015_FC90,
            object + 0x414,
            object + DaLiftZenShiroYogan::OFFSET_UNK_400,
            object + DaLiftZenShiroYogan::OFFSET_UNK_404,
            0x8037_7A04
        );
        DaLiftZenShiroYogan::at(object).set_platform_state(crate::platform::rel(0x807F_94A8));
        abi_call1!(0x8007_F7A0, object + 0x474);
    }
    object
}

/// Loads `g3d/lift_zen_shiro_yogan.brres` and its single pane.
///
/// # Original
/// `FUN_806E6F00`, `0x806E6F00`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806e6f00_FUN_806e6f00.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live lift actor; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `s_lift_zen_shiro_yogan_807fd7b4` from
/// `s_g3d_lift_zen_shiro_yogan_brres_807fd794` and binds the model with
/// priority `0x20`.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings and the bind sequence are explicit.
pub unsafe fn load_lift_zen_shiro_yogan_model_806e6f00(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_D7B4u32),
        crate::platform::rel(0x807F_D794u32)
    );
    DaLiftZenShiroYogan::at(actor).set_resource(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaLiftZenShiroYogan::OFFSET_RESOURCE, crate::platform::rel(0x807F_D7B4u32));
    let mut model_slot = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x3F0,
        model_slot.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x20,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Latches the current position float into the `+0x558` scratch slot.
///
/// # Original
/// - Ghidra: `FUN_806e6fb0` at `0x806E6FB0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6fb0_FUN_806e6fb0.c`
///
/// # Arguments
/// * `this` - object: selector byte `+0x471`, sources `+0xAC`/`+0xB0`,
///   destination `+0x558`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `this+0x558`.
///
/// # Safety
/// `this` must be a live object.
///
/// # Confidence
/// high - one byte test, one of two loads and one store; all offsets literal.
pub unsafe fn latch_lift_zen_shiro_yogan_axis_806e6fb0(this: usize) {
    // inferred: `+0x471` selects between the two candidate axes.
    let value = if DaLiftZenShiroYogan::at(this).axis_select() == 0 {
        DBaseActor::at(this).pos().x()
    } else {
        DBaseActor::at(this).pos().y()
    };
    DaLiftZenShiroYogan::at(this).set_latched_axis_pos(value);
}

/// Adds the `+0x458` delta to the `+0x558` latched value and stores the sum
/// into `+0xAC` (x) or `+0xB0` (y).
///
/// # Original
/// - Ghidra: `FUN_806e6fe0` at `0x806E6FE0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6fe0_FUN_806e6fe0.c`
///
/// # Arguments
/// * `this` - object: selector byte `+0x471`, delta `+0x458`, scratch
///   `+0x558`, destinations `+0xAC`/`+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes either `this+0xAC` or `this+0xB0`.
///
/// # Safety
/// `this` must be a live object.
///
/// # Confidence
/// high - one `fadds`, one byte test and one of two stores; literal offsets.
pub unsafe fn apply_lift_zen_shiro_yogan_axis_806e6fe0(this: usize) {
    // observed: `fadds f0,f0,f1` adds the `+0x458` delta to `+0x558` before
    // the branch, so both arms share the sum.
    let sum = DaLiftZenShiroYogan::at(this).latched_axis_pos() + DaLiftZenShiroYogan::at(this).axis_delta();
    if DaLiftZenShiroYogan::at(this).axis_select() == 0 {
        DBaseActor::at(this).pos().set_x(sum);
    } else {
        DBaseActor::at(this).pos().set_y(sum);
    }
}

/// Dispatches a state through the interface at `+0x394`, first releasing the
/// model at `+0x3FC` when the flag nibble is set.
///
/// # Original
/// - Ghidra: `FUN_806e7010` at `0x806E7010` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7010_FUN_806e7010.c`
///
/// # Arguments
/// * `this` - object: interface `+0x394`, model `+0x3FC`.
/// * `flags` - word whose bits 12-15 select the arm; zero takes the simple
///   path.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches virtual slot `0x18` of the `+0x394` interface with one of two
/// data addresses, and on the non-zero path first calls `0x800D7880` on the
/// existing model.
///
/// # Safety
/// `this` must be live and `*(this+0x394)` must be a vtable with a `0x18` slot.
///
/// # Confidence
/// medium - the mask, both call sites and both vtable reads are literal; the
/// two data cells lie in this REL's zero-fill segment, so their contents are
/// runtime-initialised and their role is unnamed.
pub unsafe fn dispatch_lift_zen_shiro_yogan_state_806e7010(this: usize, flags: u32) {
    // observed: `rlwinm r0,r4,20,28,31.` is `(flags >> 12) & 0xF`.
    if (flags >> 12) & 0xF == 0 {
        // unknown: 0x8082E328 is a zero-fill cell used as the slot argument.
        let vtable = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
        abi_call2!(
            platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize,
            this + DActorState::OFFSET_STATE_MGR,
            crate::platform::rel(0x8082_E328u32)
        );
    } else {
        // unknown: 0x800D7880 releases the current model at this+0x3FC.
        abi_call1!(0x800D_7880, this + DaLiftZenShiroYogan::OFFSET_PLATFORM_STATE);
        // unknown: 0x8082E368 is the second zero-fill slot argument.
        let vtable = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
        abi_call2!(
            platform::read_u32(vtable + crate::game::vslot::S_STATE_MGR_ACQUIRE_DESCRIPTOR) as usize,
            this + DActorState::OFFSET_STATE_MGR,
            crate::platform::rel(0x8082_E368u32)
        );
    }
}

/// Completes the spawn of the `lift_zen_shiro_yogan` elevator.
///
/// Slices the flag word at `+0x004` five ways, initialises the platform state at
/// `+0x3FC`, then selects a spawn offset pair from the two-bit quadrant
/// `(flags >> 24) & 3` and the four-bit step `(flags >> 12) & 0xF`. It stores the
/// offsets at `+0x318..+0x324`, fixes the display offsets at `+0xD0..+0xD8`,
/// builds the path element at `+0x474` with three callbacks and publishes the
/// post-element callbacks and state word.
///
/// # Original
/// - Ghidra: `FUN_806e7080` at `0x806E7080` (616 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7080_FUN_806e7080.c`
///
/// # Arguments
/// * `this` - the elevator actor; flags `+0x004`, platform state `+0x3FC`,
///   path element `+0x474`.
///
/// # Returns
/// `1` - create success.
///
/// # Safety
/// `this` must be live; `0x8007FA40` and the three element callbacks must be
/// valid code.
///
/// # Confidence
/// medium - every field and constant is literal; three of the element-builder
/// callbacks stay address-only. The bit slices are
/// `(>>12)&0xF`, `(>>24)&3`, `(>>16)&0xF`, `(>>20)&0xF`, `(>>8)&3`, not the
/// `>>8`/`>>22`/`>>6` map the spec prose gave.
pub unsafe fn create_lift_zen_shiro_yogan_806e7080(this: usize) -> u32 {
    let flags = FBase::at(this).params();
    let step_bits = (flags >> 12) & 0xF;
    let quadrant = (flags >> 24) & 0x3;
    abi_call6!(
        0x800D_77D0,
        this + DaLiftZenShiroYogan::OFFSET_PLATFORM_STATE,
        step_bits,
        quadrant,
        (flags >> 16) & 0xF,
        (flags >> 20) & 0xF,
        (flags >> 8) & 0x3,
    );
    latch_lift_zen_shiro_yogan_axis_806e6fb0(this);

    let s = step_bits as f32;
    let base_x = platform::read_f32(crate::platform::rel(0x807C_BD68)); // 656.0
    let base_z = platform::read_f32(crate::platform::rel(0x807C_BD70)); // 560.0
    let off_x = platform::read_f32(crate::platform::rel(0x807C_BD5C)); // 72.0
    let off_z = platform::read_f32(crate::platform::rel(0x807C_BD64)); // -24.0
    let step_8 = platform::read_f32(crate::platform::rel(0x807C_BD60)); // 8.0
    let step_16 = platform::read_f32(crate::platform::rel(0x807C_BD6C)); // 16.0

    let (x1, z1, x2, z2) = match quadrant {
        0 => (base_x + step_16 * s, base_z, off_x - step_8 * s, off_z),
        1 => (base_x + step_16 * s, base_z, off_x + step_8 * s, off_z),
        2 => (base_x, base_z + step_16 * s, off_x, off_z - step_8 * s),
        _ => (base_x, base_z + step_16 * s, off_x, off_z + step_8 * s),
    };
    DActor::at(this).visible_size().set_x(x1);
    DActor::at(this).visible_size().set_y(z1);
    DActor::at(this).visible_offset().set_x(x2);
    DActor::at(this).visible_offset().set_y(z2);
    DBaseActor::at(this).center_offset().set_x(off_x);
    DBaseActor::at(this).center_offset().set_y(off_z);
    DBaseActor::at(this).center_offset().set_z(platform::read_f32(crate::platform::rel(0x807C_BD58))); // 0.0

    crate::platform::in_frame(crate::platform::rel(0x806E_6F00u32), || load_lift_zen_shiro_yogan_model_806e6f00(this));

    // 0x8007FA40(element, owner, f1..f4, cb1, cb2, cb3, 3, 0, 0).
    call_f32x4_u32x8(
        0x8007_FA40,
        0.0,
        0.0,
        platform::read_f32(crate::platform::rel(0x807C_BD74)), // 144.0
        platform::read_f32(crate::platform::rel(0x807C_BD78)), // -48.0
        (this + 0x474) as u32,
        this as u32,
        crate::platform::rel(0x806E_6CF0),
        crate::platform::rel(0x806E_6D50),
        crate::platform::rel(0x806E_6DB0),
        3,
        0,
        0,
    );
    DaLiftZenShiroYogan::at(this).set_post_element_cb_0(crate::platform::rel(0x806E_6E40));
    DaLiftZenShiroYogan::at(this).set_post_element_cb_1(crate::platform::rel(0x806E_6E70));
    DaLiftZenShiroYogan::at(this).set_post_element_cb_2(crate::platform::rel(0x806E_6EA0));
    DaLiftZenShiroYogan::at(this).set_spawn_done(1);
    abi_call1!(0x8007_F900, this + 0x474);
    crate::platform::in_frame(crate::platform::rel(0x806E_7010u32), || dispatch_lift_zen_shiro_yogan_state_806e7010(this, flags));
    apply_lift_zen_shiro_yogan_axis_806e6fe0(this);
    1
}

/// Rebuilds the `+0x7C` matrix and re-binds the model - twin of
/// [`rebuild_lift_zen_kaihei_matrix_806e5580`].
///
/// # Original
/// - Ghidra: `FUN_806e7350` at `0x806E7350` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7350_FUN_806e7350.c`
///
/// # Arguments
/// * `actor` - live lift actor; matrix `+0x7C`, model `+0x3F0`, parent
///   transform `+0xDC`.
///
/// # Returns
/// `1`, the constant `li r3,1` result.
///
/// # Side effects
/// Identical to [`rebuild_lift_zen_kaihei_matrix_806e5580`]: `0x8006CED0`, `0x801C0BD0`, `0x8016A170`,
/// `0x8016A150` and model virtual `+0x14`.
///
/// # Safety
/// `actor` must be live and `+0x3F0` must hold an initialised model object.
///
/// # Confidence
/// high - the body is byte-for-byte identical to [`rebuild_lift_zen_kaihei_matrix_806e5580`]; the two
/// addresses are separate entries in `functions.tsv` (two actor classes share
/// the code shape).
pub unsafe fn rebuild_lift_zen_shiro_yogan_matrix_806e7350(actor: usize) -> u32 {
    let mut position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call2!(0x8006_CED0, position.as_mut_ptr() as u32, actor);
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + DBaseActor::OFFSET_MATRIX) as u32,
    );
    abi_call2!(0x8016_A170, actor + 0x3F0, actor + DBaseActor::OFFSET_MATRIX);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + DBaseActor::OFFSET_SCALE);
    vmethod0(actor + 0x3F0, 0x14);
    1
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806e7810` at `0x806E7810` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7810_FUN_806e7810.c`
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
pub unsafe fn call_interface_slot_18_806e7810(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806e7840` at `0x806E7840` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e7840_FUN_806e7840.c`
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
pub unsafe fn call_interface_slot_24_806e7840(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
