//! `daLiftZenShiro_c`: 5 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Follows the captured actor and switches to the `Vanish` descriptor when it
/// enters `0x80B76B68`.
///
/// # Original
/// - Ghidra: `FUN_806e6530` at `0x806E6530` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6530_FUN_806e6530.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_806e5ac0`]; the capture handle is `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves `+0x468` through `0x80162D00`; when it is gone, retires the actor via
/// `0x80064D10(this, 1)`. Otherwise it may advance the model slot `+0x1C`,
/// copies the capture's `+0x524` height into `+0xAC` or `+0xB0` (side `+0x593`),
/// copies `+0x528` into `+0x57C`, dispatches `0x8082E2D0` when the capture is in
/// `0x80B76B68`, and refreshes the range at `+0x46C`.
///
/// # Safety
/// `this` must be live; `0x8082E2D0` is `daLiftZenShiro_c`'s third state
/// descriptor, registered by [`fn_806e6810`].
///
/// # Confidence
/// medium - every branch, offset and call is literal; the state id is named from
/// the registration table rather than from the local class, which is
/// `// unknown:`.
pub unsafe fn fn_806e6530(this: usize) {
    let captured = abi_call1!(0x8016_2D00, crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_468()) as usize;
    if captured == 0 {
        abi_call2!(0x8006_4D10, this, 1);
        return;
    }

    if platform::read_u32(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_580() as usize + 0x0C) != 0 {
        vmethod0(this + 0x3F0, 0x1C);
    }
    let lift = platform::read_f32(captured + 0x524);
    if crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_593() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_560() + lift);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_564() + lift);
    }
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_57c(platform::read_u32(captured + 0x528));

    if actor_state_is(captured, crate::platform::rel(0x80B7_6B68)) {
        set_actor_state(this, crate::platform::rel(0x8082_E2D0));
    }
    abi_call1!(0x8007_FDA0, this + 0x46C);
}

/// Installs the second `0x598`-byte lift state callback triple.
///
/// # Original
/// - Ghidra: `FUN_806e6640` at `0x806E6640` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6640_FUN_806e6640.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_806e5ac0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Recomputes the range at `+0x46C` and writes `+0x584`/`+0x588`/`+0x58C` from
/// `0x807FD570`/`0x807FD574`/`0x807FD578`.
///
/// # Safety
/// `this` must be live.
///
/// # Confidence
/// high - the activation call and the three data words are literal.
pub unsafe fn fn_806e6640(this: usize) {
    abi_call1!(0x8007_F950, this + 0x46C);
    let first = platform::read_u32(crate::platform::rel(0x807F_D570));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_588(platform::read_u32(crate::platform::rel(0x807F_D574)));
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_584(first);
    // observed: Ghidra names the third word `PTR_LAB_807fd578`, i.e. the
    // relocated pointer *stored at* that address, not the address itself.
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_58c(platform::read_u32(crate::platform::rel(0x807F_D578)));
}

/// Follows the captured actor and returns to the `Move` descriptor while it is
/// *not* in `0x80B76B68`.
///
/// # Original
/// - Ghidra: `FUN_806e66a0` at `0x806E66A0` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e66a0_FUN_806e66a0.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_806e5ac0`]; the capture handle is `+0x468`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mirrors [`fn_806e6530`] but writes `0x8082E290` when the capture's state query
/// returns zero, and retires the actor when the capture is gone.
///
/// # Safety
/// `this` must be live; `0x8082E290` is `daLiftZenShiro_c`'s second state
/// descriptor, registered by [`fn_806e6810`].
///
/// # Confidence
/// medium - every branch and offset is literal; the state id is named from the
/// registration table rather than from the local class, which is `// unknown:`.
pub unsafe fn fn_806e66a0(this: usize) {
    let captured = abi_call1!(0x8016_2D00, crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_468()) as usize;
    if captured == 0 {
        abi_call2!(0x8006_4D10, this, 1);
        return;
    }

    let lift = platform::read_f32(captured + 0x524);
    if crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_593() == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_560() + lift);
    } else {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_564() + lift);
    }
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_57c(platform::read_u32(captured + 0x528));

    if !actor_state_is(captured, crate::platform::rel(0x80B7_6B68)) {
        set_actor_state(this, crate::platform::rel(0x8082_E290));
    }
    abi_call1!(0x8007_FDA0, this + 0x46C);
}

/// Landing-smoke update: copies the peer state, seeds the effect and resets it.
///
/// # Original
/// - Ghidra: `FUN_806e6450` at `0x806E6450` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e6450_FUN_806e6450.c`
///
/// # Arguments
/// * `this` - actor: source record `+0x580`, interface `+0x394`, effect
///   `+0x46C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x806E5D60` answers non-zero it copies the record through
/// `0x806E5DC0`, calls `0x806E5FE0` with two floats and two words, dispatches
/// virtual slot `0x18` of the `+0x394` interface and resets `+0x46C`.
///
/// # Safety
/// `this` must be a live actor; `*(this+0x580)` must point at two readable
/// floats and `*(this+0x394)` at a vtable with a `0x18` slot.
///
/// # Confidence
/// medium - all three call sites, the stack out-parameter and both virtual
/// words are literal; `0x806E5D60`'s export takes no argument (it never reads
/// `r3`), and `0x8082E290` is a zero-fill cell.
pub unsafe fn fn_806e6450(this: usize) {
    // unknown: 0x806E5D60 returns the peer/sub-object pointer or 0. The callee
    // never reads r3, so the register still holds `this` here.
    let peer = abi_call1!(crate::platform::rel(0x806E_5D60), this) as usize;
    if peer != 0 {
        // observed: 0x806E5DC0 writes its third argument's target, so the
        // word is passed as a stack out-parameter.
        let mut state = crate::platform::GuestLocal::<u32>::new( 0u32);
        abi_call3!(crate::platform::rel(0x806E_5DC0), this, peer, (state.as_mut_ptr() as *mut u32));

        // observed: `lwz r5,1408(r31)` then `lfs f1,0(r5)` / `lfs f2,4(r5)`.
        let source = crate::game::layouts::DaLiftZenShiro::at(this as usize).unk_580() as usize;
        call_f32x2_u32x2(
            crate::platform::rel(0x806E_5FE0),
            platform::read_f32(source),
            platform::read_f32(source + 4),
            this as u32,
            *state,
        );

        // unknown: 0x8082E290 is a zero-fill cell passed to the interface.
        let vtable = platform::read_u32(this + 0x394) as usize;
        abi_call2!(
            platform::read_u32(vtable + 0x18) as usize,
            this + 0x394,
            crate::platform::rel(0x8082_E290u32)
        );

        // unknown: 0x8007FDA0 resets the effect block at this+0x46C.
        abi_call1!(0x8007_FDA0, this + 0x46C);
    }
}

/// Runs the lift's collision-range registration and installs the motion record
/// at `+0x584`.
///
/// [`fn_806e60d0`] registers the three-phase range block and the three
/// callbacks; this body then copies the three-word constant record at
/// `0x807FD564` into `+0x584..+0x58C`. That record is `{ 0, -1, 0x806E5F30 }`,
/// the per-frame matrix writer of the same `0x598`-byte actor.
///
/// # Original
/// - Ghidra: `FUN_806e64d0` at `0x806E64D0` (72 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806e64d0_FUN_806e64d0.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_806e5ac0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806e60d0`], then writes `0` to `+0x584`, `-1` to `+0x588` and
/// the matrix writer `0x806E5F30` to `+0x58C`.
///
/// # Safety
/// `this` must be live and the range callbacks of [`fn_806e60d0`] must be
/// valid entry points.
///
/// # Confidence
/// high - the three loaded words were re-read from the REL
/// (`0x807FD564 = 0`, `0x807FD568 = -1`, `0x807FD56C = 0x806E5F30`) and the
/// stores are unswapped (`+0x584` gets the first word, `+0x588` the second).
pub unsafe fn fn_806e64d0(this: usize) {
    fn_806e60d0(this);

    // observed: `lwzu r3,-0xd564(r4)` / `lwz r0,4(r4)` / `lwz r0,8(r4)`.
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_584(0);
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_588(0xFFFF_FFFF);
    crate::game::layouts::DaLiftZenShiro::at(this as usize).set_unk_58c(crate::platform::rel(0x806E_5F30));
}
