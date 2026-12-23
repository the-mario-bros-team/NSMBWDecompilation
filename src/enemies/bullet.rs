//! `daBullet_c`: 17 functions.
//!
//! Moved from `src/game/actor.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::actor::*;


// ===========================================================================
// 7. Actor hit dispatch (0x8001E0B0, 0x8001E100)
// ===========================================================================

use crate::enemies::common_ag::*;
use crate::game::layouts::{BulletFirst, BulletHit, BulletObject, BulletOther, BulletSecond, DaBullet};

/// Accepts a hit when the hit record has kind `3` and the actor's virtual
/// slot `+0x158` reports success.
///
/// `param_2` is part of the original three-argument shape but is never read.
///
/// # Original
/// - Ghidra: `FUN_8001E0B0` at `0x8001E0B0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e0b0_FUN_8001e0b0.c`
///
/// # Arguments
/// * `this` - actor; its vtable is at `+0x60`.
/// * `_param_2` - unused by the original body.
/// * `hit` - hit record; byte `+0x2D` is its kind.
///
/// # Returns
/// `1` when the kind is `3` and the virtual call returns non-zero, else `0`.
///
/// # Side effects
/// One virtual call through `vtable + 0x158` with `(this, hit)`.
///
/// # Safety
/// `this + 0x60` and `hit + 0x2D` must be readable; the vtable slot must be a
/// valid function.
///
/// # Confidence
/// high for the dispatch; medium for the meaning of kind `3`.
pub unsafe fn da_bullet_check_player_damage(this: usize, _param_2: u32, hit: usize) -> u32 {
    let hit_obj = BulletHit::at(hit);
    // observed 0x8001E0C0..0x8001E0CC.
    if hit_obj.unk_2d() == 3 {
        let entry = vmethod(this, VPTR, 0x158);
        // observed: `bctrl` with r3 = this and r4 = hit.
        if call2(entry, this as u32, hit as u32) != 0 {
            return 1;
        }
    }
    0
}

/// Accepts a hit when the hit record has kind `3` and the actor's virtual
/// slot `+0x158` reports success.
///
/// Byte-identical to [`da_bullet_check_player_damage`]; the second copy belongs to a different
/// actor class translation unit.
///
/// # Original
/// - Ghidra: `FUN_8001E100` at `0x8001E100` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e100_FUN_8001e100.c`
///
/// # Arguments
/// * `this` - actor; its vtable is at `+0x60`.
/// * `_param_2` - unused by the original body.
/// * `hit` - hit record; byte `+0x2D` is its kind.
///
/// # Returns
/// `1` when the kind is `3` and the virtual call returns non-zero, else `0`.
///
/// # Side effects
/// One virtual call through `vtable + 0x158` with `(this, hit)`.
///
/// # Safety
/// `this + 0x60` and `hit + 0x2D` must be readable; the vtable slot must be a
/// valid function.
///
/// # Confidence
/// high for the dispatch; medium for the meaning of kind `3`.
pub unsafe fn da_bullet_check_yoshi_damage(this: usize, _param_2: u32, hit: usize) -> u32 {
    let hit_obj = BulletHit::at(hit);
    if hit_obj.unk_2d() == 3 {
        let entry = vmethod(this, VPTR, 0x158);
        if call2(entry, this as u32, hit as u32) != 0 {
            return 1;
        }
    }
    0
}

/// Per-frame "Wm_en_hit" actor dispatch: swaps the two scene records when
/// they disagree, then drives the hit reaction.
///
/// # Original
/// - Ghidra: `FUN_8001DF60` at `0x8001DF60` (320 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001df60_FUN_8001df60.c`
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only); the pair is the incoming `r3`/`r4`.
///
/// # Arguments
/// * `param_1`: first scene record (`r3`), the higher half of the Ghidra pair.
/// * `param_2`: second scene record (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets bit 1 of the first record's `+0xA1` and calls vtable slots `+0x6C`,
/// `+0x164` and `+0x168`.
///
/// # Safety
/// Both scene records and their actor pointers must be valid.
///
/// # Confidence
/// medium - the record roles are inferred from field use; the marker/string
/// comparison follows the instruction stream.
pub unsafe fn da_bullet_revenge_callback(param_1: usize, param_2: usize) {
    let first = param_1;
    let first_obj = BulletFirst::at(first as usize);
    let second = param_2;
    let second_obj = BulletSecond::at(second as usize);

    // observed 0x8001DF74: `lwz r0, 0x34(r4); rlwinm 0,12,12; beq`.
    if (second_obj.unk_34() & 0x0008_0000) != 0 {
        let second_actor = second_obj.unk_4() as usize;
        let first_actor = first_obj.unk_4() as usize;
        let mut pending = true;

        // observed 0x8001DF94: `lbz 0x38C`; markers 1 and 2 share one body.
        let marker = DActor { addr: second_actor as u32 }.kind();
        if marker == 1 || marker == 2 {
            let second_name = vmethod(second_actor, VPTR, 0x6C);
            let second_char = call1(second_name, second_actor as u32);
            let second_char = platform::read_u8(second_char as usize);

            let first_name = vmethod(first_actor, VPTR, 0x6C);
            let first_char = call1(first_name, first_actor as u32);
            if platform::read_u8(first_char as usize) == second_char {
                pending = false;
            }
        } else if (DActor { addr: second_actor as u32 }.as_d_base_actor().flags_120() & 0x80) != 0 {
            pending = false;
        }

        if pending {
            // observed 0x8001E050: set bit 1 of the first record's +0xA1.
            first_obj.set_unk_a1(first_obj.unk_a1() | 2);

            let vtable = platform::read_u32(first_actor + VPTR) as usize;
            let accept = platform::read_u32(vtable + 0x164) as usize;
            let _ = call2(accept, first_actor as u32, second as u32);
            let finish = platform::read_u32(vtable + 0x168) as usize;
            let _ = call1(finish, first_actor as u32);
        }
    }
}

/// First hit-state entry: variant flag from the two `+0xAC` values, X scale
/// `(1.75 + 0.35*|height|) * ±1`, scale mode `0x1000`, next state `2`.
///
/// # Original
/// - Ghidra: `FUN_8001E1C0` at `0x8001E1C0` (288 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e1c0_FUN_8001e1c0.c`
///
/// # Arguments
/// * `this` - actor.
/// * `hit` - hit record; its `+0x04` word points at the other actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// See [`actor_hit_state_step`]; additionally compares `this + 0xAC` with the
/// other actor's `+0xAC`.
///
/// # Safety
/// `hit + 4` must point at a readable actor.
///
/// # Confidence
/// high - the comparison polarity is confirmed by the `fcmpo`/`cror 2,1,2`/
/// `bne` sequence: the branch is taken exactly when `this + 0xAC < other +
/// 0xAC`.
pub unsafe fn da_bullet_hit_proc_star(this: usize, hit: usize) -> u32 {
    let hit_obj = BulletHit::at(hit);
    let other = hit_obj.unk_4() as usize;
    // observed 0x8001E1E4..0x8001E1FC: less-than selects the `1` store.
    let this_pos = DActor { addr: this as u32 }.as_d_base_actor().pos();
    let other_pos = DActor { addr: other as u32 }.as_d_base_actor().pos();
    let flag = if this_pos.x() < other_pos.x() { 1 } else { 0 };
    actor_hit_state_step(
        this,
        other,
        flag,
        read_f32(SDA_ACTOR_SCALE_Y),
        0x1000,
        2,
    )
}

/// Second hit-state entry: variant flag from the other actor's height,
/// scale mode `0x1000`, next state `3`.
///
/// # Original
/// - Ghidra: `FUN_8001E2E0` at `0x8001E2E0` (288 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e2e0_FUN_8001e2e0.c`
///
/// # Arguments
/// * `this` - actor.
/// * `hit` - hit record; its `+0x04` word points at the other actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// See [`actor_hit_state_step`]; the flag is `1` when the other actor's
/// `+0xE8` height is negative.
///
/// # Safety
/// `hit + 4` must point at a readable actor.
///
/// # Confidence
/// high - the `fcmpo`/`cror`/`bne` sequence selects the `1` store exactly
/// when the height is less than zero.
pub unsafe fn da_bullet_hit_proc_shell(this: usize, hit: usize) -> u32 {
    let hit_obj = BulletHit::at(hit);
    let other = hit_obj.unk_4() as usize;
    let other_obj = BulletOther::at(other as usize);
    // observed 0x8001E30C: the branch is taken when height < 0.0.
    let flag = if other_obj.unk_e8() < 0.0 { 1 } else { 0 };
    actor_hit_state_step(
        this,
        other,
        flag,
        read_f32(SDA_ACTOR_SCALE_Y_ALT),
        0x1000,
        3,
    )
}

/// Third hit-state entry: same flag as [`da_bullet_hit_proc_shell`], scale mode `0xC00`,
/// next state `4`.
///
/// # Original
/// - Ghidra: `FUN_8001E400` at `0x8001E400` (288 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e400_FUN_8001e400.c`
///
/// # Arguments
/// * `this` - actor.
/// * `hit` - hit record; its `+0x04` word points at the other actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// See [`actor_hit_state_step`].
///
/// # Safety
/// `hit + 4` must point at a readable actor.
///
/// # Confidence
/// high - same comparison sequence as [`da_bullet_hit_proc_shell`].
pub unsafe fn da_bullet_hit_proc_yoshi_bullet(this: usize, hit: usize) -> u32 {
    let hit_obj = BulletHit::at(hit);
    let other = hit_obj.unk_4() as usize;
    let other_obj = BulletOther::at(other as usize);
    let flag = if other_obj.unk_e8() < 0.0 { 1 } else { 0 };
    actor_hit_state_step(
        this,
        other,
        flag,
        read_f32(SDA_ACTOR_SCALE_Y_ALT),
        0x0C00,
        4,
    )
}

/// Fourth hit-state entry: X scale `1.75 * ±1`, Y scale `2.75`, scale mode
/// `0x600`, next state `1`.
///
/// The selector is the inverse of the byte at `+0x348`: `flag = byte ^ 1`.
///
/// # Original
/// - Ghidra: `FUN_8001E520` at `0x8001E520` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e520_FUN_8001e520.c`
///
/// # Arguments
/// * `this` - actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes `+0x3F0` and `+0x3F4`; calls vtable slot `+0x150` with the 3-float
/// vector and `0x600`.
///
/// # Safety
/// `this + 0x60` must be a valid vtable.
///
/// # Confidence
/// high for the arithmetic and stores; medium for the meaning of `+0x348`.
pub unsafe fn da_bullet_hit_proc_reflect(this: usize) -> u32 {
    // observed 0x8001E548: `lbz +0x348; xori 1`.
    let flag = (crate::game::layouts::DActor::at(this as usize).facing() ^ 1) as u32;
    crate::game::layouts::DaBullet::at(this as usize).set_unk_3f0(flag);

    let mut scale = crate::platform::GuestLocal::new( [0.0f32; 3]);
    scale[0] = read_f32(SDA_ACTOR_SCALE_X) * crate::game::layouts::AgTblSdaSignTable::at(SDA_SIGN_TABLE).item_0_f32(flag as usize);
    scale[1] = read_f32(SDA_ACTOR_SCALE_Y_ALT);
    scale[2] = read_f32(SDA_ZERO_F32_B);

    let set_scale = vmethod(this, VPTR, 0x150);
    let _ = call3(set_scale, this as u32, scale.as_mut_ptr() as u32, 0x600);
    crate::game::layouts::DaBullet::at(this as usize).set_unk_3f4(1);
    1
}

/// Forwards one value to the actor's virtual slot `+0x3F4` with a zero third
/// argument.
///
/// Ghidra could not recover the jump table at `0x8001E86C` and treated the
/// tail branch as an indirect call; the instruction stream loads the slot
/// from the actor vtable and branches through it with
/// `(actor, value, 0)`.
///
/// # Original
/// - Ghidra: `FUN_8001E850` at `0x8001E850` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e850_FUN_8001e850.c`
///
/// # Arguments
/// * `value` - forwarded as the second argument (`r4`).
/// * `actor` - object whose vtable slot `+0x3F4` is invoked (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call through `actor`'s vtable.
///
/// # Safety
/// `actor + 0x60` must point at a valid vtable.
///
/// # Confidence
/// medium - the slot is exact, the callee's identity is not recovered.
pub unsafe fn da_bullet_set_damage_player(value: u32, actor: usize) {
    let entry = vmethod(actor, VPTR, 0x3F4);
    // observed 0x8001E850: r3 = actor, r4 = value, r5 = 0.
    let _ = call3(entry, actor as u32, value, 0);
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::ui::hud::*;
    use crate::enemies::common_ag::*;
    use crate::game::layouts::{BulletObject, DaBullet};


/// Clears the transition buffer and detaches it.
///
/// Clears `this + 0x3D0` through `0x800690C0`, calls virtual slot `+0x140` of the
/// `+0x60` object, then releases the buffer through `0x8016A8E0`.
///
/// # Original
/// - Ghidra: `FUN_8001db30` at `0x8001DB30` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001db30_FUN_8001db30.c`
///
/// # Arguments
/// - `this`: transition scene with a buffer at `+0x3D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the buffer, invokes one virtual method and detaches the buffer.
///
/// # Safety
/// `+0x60` must be a live object and `+0x3D0` a buffer accepted by both callees.
///
/// # Confidence
/// medium - all calls and operands are literal; the buffer's role and the
/// `DAT_80377C48` argument are unnamed.
pub unsafe fn da_bullet_allocate(this: usize) {
    let bullet = DaBullet::at(this);
    platform::call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        p32(bullet.unk_3d0_addr() as usize),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );
    let detach = vtable_method(this, 0x60, 0x140);
    platform::call1(detach, p32(this));
    platform::call1(THUNK_8016A8E0, p32(bullet.unk_3d0_addr() as usize));
}

/// Notifies the scene's `+0x394` member object.
///
/// The `+0x60` object's virtual slot `+0x98` is called first, then the `+0x394`
/// member receives the descriptor `0x80352774` through its slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_8001e5a0` at `0x8001E5A0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e5a0_FUN_8001e5a0.c`
///
/// # Arguments
/// - `this`: scene with the objects at `+0x60` and `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls; the second one receives a descriptor.
///
/// # Safety
/// Both offsets must hold live objects with the cited vtable slots.
///
/// # Confidence
/// medium - the two virtual calls are literal, but Ghidra prints the first one
/// with no operands (the receiver is dropped).
pub unsafe fn da_bullet_set_eat_tongue(this: usize) {
    let reset = vtable_method(this, 0x60, 0x98);
    // observed: r3 = this at the `bctrl`.
    platform::call1(reset, p32(this));
    let notify = vtable_method(this, 0x394, 0x18);
    platform::call2(notify, p32(this + crate::enemies::common_ag::STATE_MGR), DAT_80352774);
}

/// Second release body, byte-identical to [`s_f_state_virtual_id_da_boss_demo_destruct`].
///
/// # Original
/// - Ghidra: `FUN_8001f380` at `0x8001F380` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001f380_FUN_8001f380.c`
///
/// # Arguments
/// - `this`: record to release; may be null.
/// - `flag`: `> 0` also frees the storage.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)` and may free `this`.
///
/// # Safety
/// A non-null `this` must be a live record.
///
/// # Confidence
/// high - the body is byte-identical to the already translated `0x8001D710`.
pub unsafe fn s_f_state_virtual_id_da_bullet_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if flag > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Second five-deep `+0x30` animation-chain walk.
///
/// # Original
/// - Ghidra: `FUN_8001f4c0` at `0x8001F4C0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001f4c0_FUN_8001f4c0.c`
///
/// # Arguments
/// - `this`: head of the animation chain.
///
/// # Returns
/// The first parent whose child answered non-zero, or the recursive result.
///
/// # Side effects
/// Up to five virtual slot `+0xC` calls per level.
///
/// # Safety
/// Every reachable `+0x30` must be a live object.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_virtual_id_da_boss_demo_super_id`].
pub unsafe fn s_f_state_virtual_id_da_bullet_super_id(this: usize) -> usize {
    let mut object = this;
    let mut probes = 5;
    while probes != 0 {
        let child = BulletObject::at(object as usize).unk_30() as usize;
        let test = vtable_method(object, 0x30, 0xC);
        // observed: r3 = the child (`lwz r3,0x30(r3)`) at the `bctrl`.
        if platform::call1(test, p32(child)) != 0 {
            return object;
        }
        object = child;
        probes -= 1;
    }
    platform::in_frame(0x8001_F4C0u32, || s_f_state_virtual_id_da_bullet_super_id(BulletObject::at(object as usize).unk_30() as usize))
}

/// Second name/animation comparison.
///
/// # Original
/// - Ghidra: `FUN_8001f5a0` at `0x8001F5A0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001f5a0_FUN_8001f5a0.c`
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the current name.
/// - `name`: name to compare.
///
/// # Returns
/// `true` when the two tails compare equal.
///
/// # Side effects
/// One virtual call; no writes.
///
/// # Safety
/// Both names must be readable strings.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_da_boss_demo_is_same_name`]; the string-helper identities
/// remain inferred.
pub unsafe fn s_f_state_id_da_bullet_is_same_name(this: usize, name: usize) -> bool {
    let mut key = name;
    let hit = platform::call2(STRRCHR, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(STRRCHR, current, 0x3A);
    platform::call2(STRCMP, tail.wrapping_add(1), key as u32) == 0
}

/// Third copy of the `0x802DCBFC` forwarding thunk.
///
/// # Original
/// - Ghidra: `FUN_8001f660` at `0x8001F660` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001f660_FUN_8001f660.c`
///
/// # Arguments
/// - `a`: first source operand.
/// - `b`: second source operand.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_da_boss_demo_execute_state`].
pub unsafe fn s_f_state_id_da_bullet_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Fourth copy of the `0x802DCBFC` forwarding thunk.
///
/// # Original
/// - Ghidra: `FUN_8001f690` at `0x8001F690` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001f690_FUN_8001f690.c`
///
/// # Arguments
/// - `a`: first source operand.
/// - `b`: second source operand.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// `a` must be a live object whose embedded descriptor is valid.
///
/// # Confidence
/// medium - byte-identical to [`s_f_state_id_da_boss_demo_execute_state`].
pub unsafe fn s_f_state_id_da_bullet_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}

/// Queries a position and, on a hit, forwards a vector to virtual slot `+0xC8`.
///
/// `0x80075270` is asked with the scene's `+0xAC` and the `+0xB0` height plus
/// the `SDA2_BASE - 0x7E34` offset; its byte argument is the scene flag at
/// `+0x38F`. A result of `1` or `2` counts as a hit. The hit path builds the
/// three-float vector `[+0xAC, query result, SDA2_BASE - 0x7E30]` and passes it
/// to the scene's virtual slot `+0xC8` together with the scalar
/// `SDA2_BASE - 0x7E2C`.
///
/// # Original
/// - Ghidra: `FUN_8001e6f0` at `0x8001E6F0` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e6f0_FUN_8001e6f0.c`
///
/// # Arguments
/// - `this`: scene with the query inputs at `+0xAC`/`+0xB0`, the flag at
///   `+0x38F` and the target vtable at `+0x60`.
///
/// # Returns
/// `true` when `0x80075270` answered `1` or `2`.
///
/// # Side effects
/// One query call and, on a hit, one virtual call; both may write the vector
/// that is handed to them.
///
/// # Safety
/// `this + 0x60` must hold a live vtable whose `+0xC8` slot accepts
/// `(f32, scene, f32*)`.
///
/// # Confidence
/// medium - the guard, the field reads and the two call shapes are literal; the
/// `SDA2_BASE - 0x7E30`/`-0x7E2C` constants and the slot's role are inferred
/// from the matching signature of [`da_bullet_water_splash_effect`], which is that slot's body.
pub unsafe fn da_bullet_splash_proc(this: usize) -> bool {
    // observed: the output word starts from the SDA2 constant, not from zero.
    let mut probe = crate::platform::GuestLocal::new(platform::read_f32(F32_SDA2_7E54));
    let probe_ptr = probe.as_mut_ptr() as usize;
    let state = call_2f_u8_u32(
        D_BC_CHECK_WATER,
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        platform::read_f32(F32_SDA2_7E34) + crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DActor::at(this as usize).layer(),
        p32(probe_ptr),
    );
    let hit = state.wrapping_sub(1) < 2;
    if hit {
        // observed: `local_14 = +0xAC`, `local_10 = local_18` (the query
        // result), `local_c = SDA2_BASE - 0x7E30`.
        let mut vector = crate::platform::GuestLocal::new([
            crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
            *probe,
            platform::read_f32(F32_SDA2_7E30),
        ]);
        let method = vtable_method(this, 0x60, 0xC8);
        call_f32_2u(
            method,
            platform::read_f32(F32_SDA2_7E2C),
            p32(this),
            p32(vector.as_mut_ptr() as usize),
        );
    }
    hit
}

/// Emits the nine-float stack record and triggers the hit effect.
///
/// The record is six copies of the `f32` scale followed by the three floats at
/// `position`. `0x800929f0` receives the matrix at offset `+0x00` and the same
/// three-float vector at `+0x18`, the flags word `(scene[+0x38F] << 16) | 1` and
/// `-1`. Afterwards the vector is copied into an eight-byte record for
/// `0x80198c30` (id `0x282`), and `0x80078410` plays the effect at the vector's
/// first two components.
///
/// # Original
/// - Ghidra: `FUN_8001e790` at `0x8001E790` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001e790_FUN_8001e790.c`
///
/// # Arguments
/// - `scale`: `f32` repeated through the stack record; arrives in `f1` (Ghidra
///   types it `double`).
/// - `this`: scene owning the `+0x38F` flags byte.
/// - `position`: pointer to the three `f32` components.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates an effect record through `0x800929f0`, copies eight bytes with
/// `0x8006a4b0`, triggers `0x80198c30` and calls `0x80078410`.
///
/// # Safety
/// `this` must be a live scene and `position` readable for twelve bytes; the
/// two SDA handles must be initialised.
///
/// # Confidence
/// medium - every store and call operand is literal, including the six repeated
/// scale words; the record layout and the effect ids are unknown.
pub unsafe fn da_bullet_water_splash_effect(scale: f32, this: usize, position: usize) {
    // observed: `local_30..local_1c` are all the scale, `local_18..local_10`
    // are the three source floats; the block is contiguous on the stack.
    let mut matrix = crate::platform::GuestLocal::new([scale; 9]);
    matrix[6] = platform::read_f32(position);
    matrix[7] = platform::read_f32(position + 4);
    matrix[8] = platform::read_f32(position + 8);
    let base = matrix.as_mut_ptr() as usize;
    call5(
        D_EFF_ACTOR_MNG_CREATE_WATER_SPLASH_EFF,
        platform::read_u32(SDA_BASE - 0x5798),
        p32(base + 0x18),
        (crate::game::layouts::DActor::at(this as usize).layer() as u32) << 0x10 | 1,
        0xFFFF_FFFF,
        p32(base),
    );

    let mut record = crate::platform::GuestLocal::new([0u32; 2]);
    let record_ptr = record.as_mut_ptr() as usize;
    platform::call2(D_AUDIO_CVT_SND_OBJCT_POS, p32(record_ptr), p32(position));
    platform::call4(
        SND_OBJCT_CMN_MAP_START_SOUND,
        platform::read_u32(SDA_BASE - 0x5920),
        0x282,
        p32(record_ptr),
        0,
    );
    call_2f_2u(
        D_BG_SET_WATER_IN_WAVE,
        platform::read_f32(position),
        platform::read_f32(position + 4),
        platform::read_u32(SDA_BASE - 0x58B0),
        6,
    );
}
}

