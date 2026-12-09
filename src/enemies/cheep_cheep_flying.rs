//! `daEnTobiPuku_c`: 9 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Seeds the `met_toge` run speed, flips it by side and arms `+0x5F4`.
///
/// `0x800B2EE0(3)` yields an index into the three-entry table at
/// `0x80B31F98`; the chosen speed is negated when the `+0x348` side byte is
/// `1`. The body then writes the vertical speed, the turn rate and the three
/// speed words from `0x80B31FA4`/`0x80B31FA8`/`0x80B31F80`/`0x80B31FAC`.
///
/// # Original
/// - Ghidra: `FUN_80b0f760` at `0x80B0F760` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0f760_FUN_80b0f760.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `met_toge` actor.
///
/// # Side effects
/// Writes `+0xE8`, `+0xEC`, `+0xF4`, `+0xF8`, `+0xFC`, `+0x114` and `+0x5F4`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the table index, the side test and the six stores are literal.
pub unsafe fn fn_80b0f760(this: usize) {
    let index = call1(FN_800B2EE0, 3) as usize;
    let speed = read_f32(crate::platform::rel(EN115_DAT_80B31F98) + index * 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    if crate::game::layouts::DActor::at(this as usize).facing() == 1 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(-speed);
    }
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(EN115_DAT_80B31FA4)));
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(EN115_DAT_80B31FA8)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_x(read_f32(crate::platform::rel(EN115_DAT_80B31F80)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(crate::platform::rel(EN115_DAT_80B31FAC)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_z(read_f32(crate::platform::rel(EN115_DAT_80B31F80)));
    crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f4(1);
}

/// Water-wave timered state machine.
///
/// # Original
/// - Ghidra: `FUN_80b0f800` at `0x80B0F800` (560 bytes)
/// - Evidence: `work/ghidra/rel_d_enemiesNP/export/80b0f800_FUN_80b0f800.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the water-wave actor; `+0x5EC` is the two-state selector,
///   `+0x5F0` the re-arm countdown, `+0x5F8..+0x600` the effect record and
///   `+0x604` the effect-slot vtable owner.
///
/// # Side effects
/// Decrements `+0x5F0`, refreshes `+0x5FC` from the stage surface height, runs
/// the two shared base steps, advances the state machine, and on a transition
/// writes the whole effect record, requests `0x1DB`/`0x1DC` on the sound
/// manager and `6`/`7` on the water helper.
///
/// # Safety
/// The actor, its `+0x604` vtable owner, the stage pointer at `0x80429DD0`
/// and the sound manager at `0x80429D5C` must be live.
///
/// # Confidence
/// high - the two states, the surface field and every call argument are
/// literal; the float at the `+0xB0` call is the raw stage field, not the
/// `+0x5FC` sum (the `fadds` writes `f0`, and only `f0` is stored).
pub unsafe fn fn_80b0f800(this: usize) {
    let stage = platform::read_u32(W130_PTR_80429DD0) as usize;

    if crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5f0() != 0 {
        // 0x80B0F828: tick the countdown and keep the slot glued to the surface.
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f0(crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5f0() - 1);
        let surface = read_f32(stage + 0x8FEC4);
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5fc(read_f32(crate::platform::rel(W130_DAT_80B31FB0)) + surface);
        let vtable = crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_604() as usize;
        // observed: `lwzu r12,0x604(r3)`: r3 = this + 0x604, then r4 = this +
        // 0x5F8, r5 = r6 = 0 and f1 = surface.
        let slot_b0 = crate::platform::guest_fn!(
            platform::read_u32(vtable + 0xB0) as usize,
            fn(u32, f64, u32, u32, u32) -> u32
        );
        let _ = slot_b0((this + 0x604) as u32, surface as f64, (this + 0x5F8) as u32, 0, 0);
    }

    call1(W130_FN_8006CDE0, this as u32);
    call1(W130_FN_800955F0, this as u32);

    // 0x80B0F884: the two-state selector at `+0x5EC`.
    let mut event = 0u32;
    let state = crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5ec() as i32;
    if state == 0 {
        if read_f32(crate::platform::rel(W130_DAT_80B31FB4)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y() <= read_f32(stage + 0x8FEC4) {
            crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5ec(1);
            event = 1;
        }
    } else if state == 1
        && crate::game::layouts::DBaseActor::at(this as usize).speed().y() < read_f32(crate::platform::rel(W130_DAT_80B31F80))
        && read_f32(crate::platform::rel(W130_DAT_80B31FB8)) + crate::game::layouts::DBaseActor::at(this as usize).pos().y() < read_f32(stage + 0x8FEC4)
    {
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5ec(2);
        event = 2;
    }

    if event != 0 {
        // 0x80B0F914: arm the effect record and pick the sound/water arm.
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f0(0x50);
        let surface = read_f32(stage + 0x8FEC4);
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f8(f32::from_bits(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits()));
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5fc(read_f32(crate::platform::rel(W130_DAT_80B31FB0)) + surface);
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_600(platform::read_u32(crate::platform::rel(W130_DAT_80B31FBC)));
        let vtable = crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_604() as usize;
        let _ = call6(
            platform::read_u32(vtable + 0xA0) as usize,
            (this + 0x604) as u32,
            crate::platform::rel(W130_STR_WM_EN_WATERWAVE_IN),
            0,
            (this + 0x5F8) as u32,
            0,
            0,
        );

        let sound = platform::read_u32(W130_PTR_80429D5C);
        let (slot, id, mode) = if event == 1 { (0, 0x1DB, 7) } else { (1, 0x1DC, 6) };
        crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5f4(slot);
        let mut record = crate::platform::GuestLocal::new( [0u32; 2]);
        call2(W130_FN_8006A4B0, record.as_mut_ptr() as u32, (this + 0x5F8) as u32);
        call4(W130_FN_80197F00, sound, id, record.as_ptr() as u32, 0);
        let _ = call2_f64_2u32(
            W130_FN_80078410,
            crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5f8() as f64,
            crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5fc() as f64,
            stage as u32,
            mode,
        );
    }
}


/// Allocates and constructs the `0x718`-byte sibling of the `larry` actor.
///
/// The class vtable is `0x80B687E8`. On top of the shared `+0x524`/`+0x540`/
/// `+0x544`/`+0x584` chain the body clears `+0x5BC`, builds the `+0x5CC`
/// animation holder under vtable `0x803295D8` and replaces that word by
/// `0x80329548` afterwards, clears `+0x5E8` and constructs the `+0x604`
/// member with vtable `0x80B4C310`.
///
/// # Original
/// - Ghidra: `FUN_80b0eef0` at `0x80B0EEF0` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0eef0_FUN_80b0eef0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new actor, or `0` when the allocator failed.
///
/// # Side effects
/// Allocates `0x718` bytes and writes eight members.
///
/// # Safety
/// The allocator, the three holder constructors and `0x802D7AA0` must be
/// callable.
///
/// # Confidence
/// high - the size, both vtables, the four clears and every call are literal.
pub unsafe fn fn_80b0eef0() -> usize {
    let object = call1(FN_801628C0, 0x718) as usize;
    if object != 0 {
        call1(FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(EN115_VT_80B687E8));
        call1(FN_80069020, (object + 0x524) as u32);
        platform::write_u32(object + 0x540, 0);
        call1(FN_80169CD0, (object + 0x544) as u32);
        call1(FN_80168D10, (object + 0x584) as u32);
        platform::write_u32(object + 0x584, crate::platform::rel(EN115_VT_80B330E0));
        platform::write_u32(object + 0x5BC, 0);
        platform::write_u32(object + 0x5C0, EN115_VT_803295D8);
        platform::write_u32(object + 0x5C4, 0);
        platform::write_u32(object + 0x5C8, 0);
        call1(FN_8016A5E0, (object + 0x5CC) as u32);
        platform::write_u32(object + 0x5C0, EN115_VT_80329548);
        platform::write_u32(object + 0x5E8, 0);
        call1(FN_802D7AA0, (object + 0x604) as u32);
        platform::write_u32(object + 0x604, crate::platform::rel(EN115_VT_80B4C310));
    }
    object
}

/// Rebuilds the `met_toge` matrix and seeds the reference transform.
///
/// The body normalises the position/facing triple with `0x80064AF0`, builds
/// the translation matrix with `0x801C0BD0`, applies the three facing words
/// and copies the result into the model holder at `+0x544` and the `+0x464`
/// offset vector.
///
/// # Original
/// - Ghidra: `FUN_80b0f4a0` at `0x80B0F4A0` (244 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0f4a0_FUN_80b0f4a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `met_toge` actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C` and both holder transforms.
///
/// # Safety
/// `this` must be live with `+0x544` bound.
///
/// # Confidence
/// high - every call, offset and component is literal.
pub unsafe fn fn_80b0f4a0(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut facing = crate::platform::GuestLocal::new( [
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        facing.as_mut_ptr() as u32,
        1,
    );
    call4_f64_f64_f64(
        FN_801C0BD0,
        position[0] as f64,
        position[1] as f64,
        position[2] as f64,
        (this + 0x7C) as u32,
    );
    let mut yaw = crate::platform::GuestLocal::new( [facing[1]]);
    call2(FN_8016EDD0, (this + 0x7C) as u32, yaw.as_mut_ptr() as u32);
    let mut pitch = crate::platform::GuestLocal::new( [facing[0]]);
    call2(FN_8016ECB0, (this + 0x7C) as u32, pitch.as_mut_ptr() as u32);
    let mut roll = crate::platform::GuestLocal::new( [facing[2]]);
    call2(FN_8016EEF0, (this + 0x7C) as u32, roll.as_mut_ptr() as u32);
    call2(FN_8016A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let mut offset = crate::platform::GuestLocal::new( [
        crate::game::layouts::DEn::at(this as usize).boyo_scale().x().to_bits(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().y().to_bits(),
        crate::game::layouts::DEn::at(this as usize).boyo_scale().z().to_bits(),
    ]);
    call2(
        FN_8016A150,
        (this + 0x544) as u32,
        offset.as_mut_ptr() as u32,
    );
    call2(FN_8016A1A0, (this + 0x544) as u32, 0);
}

/// Destructor of the `0x7F8`-byte `met_toge` actor.
///
/// The body releases the `+0x604` member, the `+0x5C0` holder, the `+0x584`
/// animation holder, the `+0x544` model holder and the `+0x524` base, then runs
/// the free `0x80162920` when `mode` is positive.
///
/// # Original
/// - Ghidra: `FUN_80b0fa30` at `0x80B0FA30` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fa30_FUN_80b0fa30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor being destroyed.
/// - `mode`: positive to also free the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Five holder releases and the conditional free.
///
/// # Safety
/// `this` must be a live object with all five holders constructed.
///
/// # Confidence
/// high - every release and the two guards are literal.
pub unsafe fn fn_80b0fa30(this: usize, mode: i32) -> usize {
    if this != 0 {
        if this + 0x604 != 0 {
            call2(FN_802D7B20, (this + 0x604) as u32, 0);
        }
        call2(FN_80166A70, (this + 0x5C0) as u32, 0xFFFF_FFFF);
        if this + 0x584 != 0 {
            call2(FN_80168D80, (this + 0x584) as u32, 0);
        }
        call2(FN_80169D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(EN115_FN_80069060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(FN_80095130, this as u32, 0);
        if mode > 0 {
            call1(FN_80162920, this as u32);
        }
    }
    this
}

/// Clears a chain node and optionally frees its storage (third copy).
///
/// Identical to [`fn_80b0e310`].
///
/// # Original
/// - Ghidra: `FUN_80b0fbf0` at `0x80B0FBF0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fbf0_FUN_80b0fbf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `node`: the chain node.
/// - `count`: positive to also free the node.
///
/// # Returns
/// `node`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(node, 0)` and conditionally `0x802B9280(node)`.
///
/// # Safety
/// `node` must be a live chain node when non-null.
///
/// # Confidence
/// high - identical to the literal body of [`fn_80b0e310`].
pub unsafe fn fn_80b0fbf0(node: usize, count: i32) -> usize {
    if node != 0 {
        call2(FN_8015F800, node as u32, 0);
        if count > 0 {
            call1(FN_802B9280, node as u32);
        }
    }
    node
}

/// First 48-byte state-destructor forwarder of the `met_toge` block.
///
/// # Original
/// - Ghidra: `FUN_80b0fd10` at `0x80B0FD10` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fd10_FUN_80b0fd10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b0fd10(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second 48-byte state-destructor forwarder of the `met_toge` block.
///
/// Byte-for-byte the same body as [`fn_80b0fd10`].
///
/// # Original
/// - Ghidra: `FUN_80b0fd40` at `0x80B0FD40` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0fd40_FUN_80b0fd40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: node base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls the indirect jump stub `0x802DCBFC`.
///
/// # Safety
/// Same modelled `r12` convention as [`fn_80b0fd10`].
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80b0fd40(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Binds the `pukupuku` model, its `fly` clip pair and its damage animation.
///
/// # Original
/// - Ghidra: `FUN_80b0f5a0` at `0x80B0F5A0` (440 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b0f5a0_FUN_80b0f5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524`/`+0x544` are the model and node holders,
///   `+0x540` the model record, `+0x584` the clip pair and `+0x5BC`/`+0x5C0`
///   the damage handle and holder.
///
/// # Side effects
/// Resets and finishes `+0x524`, loads `g3d/pukupuku.brres`, binds the node and
/// the `fly` clip pair, blends both animations at `1.0`, binds the damage
/// record through the `+0x544` slot `+0x18` and clears both damage rates.
///
/// # Safety
/// The archive manager at `0x8042A038`, the animator argument at `0x80377C48`
/// and every holder must be live.
///
/// # Confidence
/// high - every call argument is literal; the `r1+0x08..0x20` duplicates are
/// reproduced as the exact stack slots the four pointer calls read.
pub unsafe fn fn_80b0f5a0(this: usize) {
    call5(
        W131_FN_800690C0,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W131_WORD_80377C48),
        0,
        0x20,
    );

    let model_record = call3(
        W131_FN_800DF180,
        platform::read_u32(W131_PTR_8042A038) + 4,
        crate::platform::rel(W131_STR_PUKUPUKU),
        crate::platform::rel(W131_STR_G3D_PUKUPUKU),
    );
    crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_540(model_record);

    let model = call2(W131_FN_80239E30, (this + 0x540) as u32, crate::platform::rel(W131_STR_PUKUPUKU));
    let mut node = crate::platform::GuestLocal::new( [model]);
    call6(
        W131_FN_80169D90,
        (this + 0x544) as u32,
        node.as_ptr() as u32,
        (this + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(W131_FN_80064BD0, (this + 0x544) as u32);

    let anim = call2(W131_FN_8023A0B0, (this + 0x540) as u32, crate::platform::rel(W131_STR_FLY));
    let mut model_pair = crate::platform::GuestLocal::new( [model]);
    let mut anim_pair = crate::platform::GuestLocal::new( [anim]);
    call5(
        W131_FN_801650D0,
        (this + 0x584) as u32,
        model_pair.as_ptr() as u32,
        anim_pair.as_ptr() as u32,
        (this + 0x524) as u32,
        0,
    );
    let mut anim_attach = crate::platform::GuestLocal::new( [anim]);
    call4(
        W131_FN_801651F0,
        (this + 0x584) as u32,
        (this + 0x544) as u32,
        anim_attach.as_ptr() as u32,
        0,
    );
    call3_f64(
        W131_FN_80169F80,
        read_f32(crate::platform::rel(W131_DAT_80B31F94)) as f64,
        (this + 0x544) as u32,
        (this + 0x584) as u32,
    );
    call2_f64(
        W131_FN_801680E0,
        read_f32(crate::platform::rel(W131_DAT_80B31F94)) as f64,
        (this + 0x584) as u32,
    );

    let damage = call2(W131_FN_8023A200, (this + 0x540) as u32, crate::platform::rel(W131_STR_PUKUPUKU));
    crate::game::layouts::DaEnTobiPuku::at(this as usize).set_unk_5bc(damage);

    let mut damage_model = crate::platform::GuestLocal::new( [model]);
    let mut damage_handle = crate::platform::GuestLocal::new( [damage]);
    call6(
        W131_FN_80166830,
        (this + 0x5C0) as u32,
        damage_model.as_ptr() as u32,
        damage_handle.as_ptr() as u32,
        (this + 0x524) as u32,
        0,
        1,
    );
    let mut damage_attach = crate::platform::GuestLocal::new( [crate::game::layouts::DaEnTobiPuku::at(this as usize).unk_5bc()]);
    call5(
        W131_FN_80166BD0,
        (this + 0x5C0) as u32,
        (this + 0x544) as u32,
        damage_attach.as_ptr() as u32,
        0,
        1,
    );

    // 0x80B0F708: the node holder's slot `+0x18` takes the damage holder.
    w131_vt1(this + 0x544, 0x18, (this + 0x5C0) as u32);

    call3_f64(
        W131_FN_80166EF0,
        read_f32(crate::platform::rel(W131_DAT_80B31F80)) as f64,
        (this + 0x5C0) as u32,
        0,
    );
    call3_f64(
        W131_FN_80166F10,
        read_f32(crate::platform::rel(W131_DAT_80B31F80)) as f64,
        (this + 0x5C0) as u32,
        0,
    );
    call1(W131_FN_800690E0, (this + 0x524) as u32);
}
