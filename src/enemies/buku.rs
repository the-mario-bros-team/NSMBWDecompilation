//! `daEnBuku_c`: 36 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Resets the `Swim` state: zero velocity, clip `0`, base turn rate, no turn.
///
/// # Original
/// - Ghidra: `FUN_80a04ca0` at `0x80A04CA0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04ca0_FUN_80a04ca0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, `+0x11C`, `+0x6DF` and rebinds the `+0x584`
/// animation holder through [`fn_80a045a0`].
///
/// # Safety
/// The actor must be a live `daEnBuku_c` object.
///
/// # Confidence
/// high - four stores, one clip bind and one flag clear are explicit.
pub unsafe fn fn_80a04ca0(actor: usize) {
    let zero = platform::read_u32(crate::platform::rel(DAT_80B2A994));
    platform::write_u32(actor + 0xE8, zero);
    platform::write_u32(actor + 0xEC, zero);
    platform::write_u32(actor + 0xF0, zero);
    platform::in_frame(crate::platform::rel(0x80A0_45A0u32), || fn_80a045a0(actor, 0));
    platform::write_u32(actor + 0x11C, platform::read_u32(crate::platform::rel(DAT_80B2A9B0)));
    platform::write_u8(actor + 0x6DF, 0);
}

/// Per-frame `AttackSwim` step: steers with `1.25`, ends when close enough.
///
/// The movement helper `0x80A04A90` receives the `1.25` constant and the
/// actor. When the turn flag `+0x6E0` is clear and the squared horizontal
/// delta `(+0x670, +0x674)` is at most `6400.0`, one contact query
/// `0x80064740` runs and the state switches to the
/// `daEnBuku_c::StateID_AttackSwim` object at `0x80B6E838`.
///
/// # Original
/// - Ghidra: `FUN_80a04ea0` at `0x80A04EA0` (196 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04ea0_FUN_80a04ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object in `AttackSwim`.
///
/// # Side effects
/// Moves the actor, may write the contact scratch block, switches state and
/// advances the `+0x544` holder.
///
/// # Safety
/// The actor, its vtable and the `+0x544` holder must be valid.
///
/// # Confidence
/// medium - the flow is explicit; the first callee and the contact query are
/// printed without their receiver argument, which is supplied here.
pub unsafe fn fn_80a04ea0(actor: usize) {
    call2_f64(
        crate::platform::rel(0x80A0_4A90),
        read_f32(crate::platform::rel(DAT_80B2A990)) as f64,
        actor as u32,
    );
    platform::in_frame(crate::platform::rel(0x80A0_48D0u32), || fn_80a048d0(actor));
    if platform::read_u8(actor + 0x6E0) == 0 {
        let dx = read_f32(actor + 0x670);
        let dy = read_f32(actor + 0x674);
        if dx.abs() * dx.abs() + dy.abs() * dy.abs() <= read_f32(crate::platform::rel(DAT_80B2AA2C)) {
            // observed: the scratch block at `auStack_18` is written by the
            // query and never read afterwards; 20 bytes reproduce its size.
            let mut scratch = crate::platform::GuestLocal::new( [0u32; 5]);
            call2(0x8006_4740, actor as u32, scratch.as_mut_ptr() as u32);
            let vtable = platform::read_u32(actor + 0x60) as usize;
            call2(
                platform::read_u32(vtable + 0xD4) as usize,
                actor as u32,
                crate::platform::rel(STATE_BUKU_ATTACK_SWIM) as u32,
            );
        }
    }
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(crate::platform::rel(0x80A0_3C30), actor as u32);
}

/// `AttackWait` state initialiser: clip `1`, hover speed, clear the grab slots.
///
/// # Original
/// - Ghidra: `FUN_80a04f70` at `0x80A04F70` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04f70_FUN_80a04f70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
///
/// # Side effects
/// Binds clip `1`, writes `+0xB4` (3000.0), `+0x6A4` (0.75), `+0x6DE`,
/// `+0x6B2`, `+0x6DC` and four slot bytes.
///
/// # Safety
/// The actor must be a live `daEnBuku_c` object.
///
/// # Confidence
/// high - the clip bind, two constants and eight stores are explicit.
pub unsafe fn fn_80a04f70(actor: usize) {
    platform::in_frame(crate::platform::rel(0x80A0_45A0u32), || fn_80a045a0(actor, 1));
    let hover_speed = platform::read_u32(crate::platform::rel(DAT_80B2AA34));
    platform::write_u32(actor + 0xB4, platform::read_u32(crate::platform::rel(DAT_80B2AA30)));
    platform::write_u32(actor + 0x6A4, hover_speed);
    platform::write_u8(actor + 0x6DE, 0);
    fn_80a03e70(actor);
    platform::write_u16(actor + 0x6B2, 0);
    platform::write_u8(actor + 0x6DC, 0);
    platform::write_u8(actor + 0x6D8, 0);
    platform::write_u8(actor + 0x6D9, 0);
    platform::write_u8(actor + 0x6DA, 0);
    platform::write_u8(actor + 0x6DB, 0);
}

/// Per-frame `SrcSwim` step: steer with the `+0x6A4` speed and return to
/// `SrcSwim` when the halfword at `+0x500` is zero.
///
/// # Original
/// - Ghidra: `FUN_80a05290` at `0x80A05290` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05290_FUN_80a05290.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object in `SrcSwim`.
///
/// # Side effects
/// Moves the actor, may switch to the `SrcSwim` state object, advances the
/// `+0x544` holder.
///
/// # Safety
/// The actor, its vtable and the `+0x544` holder must be valid.
///
/// # Confidence
/// medium - the flow is explicit; the `0x80A04BF0` call is printed with the
/// velocity argument only, so the actor is supplied as its receiver.
pub unsafe fn fn_80a05290(actor: usize) {
    call2_f64(
        crate::platform::rel(0x80A0_4BF0),
        read_f32(actor + 0x6A4) as f64,
        actor as u32,
    );
    platform::in_frame(crate::platform::rel(0x80A0_48D0u32), || fn_80a048d0(actor));
    if platform::read_u16(actor + 0x500) == 0 {
        let vtable = platform::read_u32(actor + 0x60) as usize;
        call2(
            platform::read_u32(vtable + 0xD4) as usize,
            actor as u32,
            crate::platform::rel(STATE_BUKU_SRC_SWIM) as u32,
        );
    }
    let holder = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(holder + 0x1C) as usize,
        (actor + 0x544) as u32,
    );
    call1(crate::platform::rel(0x80A0_3C30), actor as u32);
}

// --- 128c.9 `0x80A05000` `daEnBuku_c` release-marker frame step --------------

/// Runs the `daEnBuku_c` release marker: two SE cues, a weight ramp and latches.
///
/// The `+0x584` clip frame drives everything: frame `16.0` plays SE `473` and
/// frame `42.0` SE `474`; frame `33.0` arms the `16`-frame `+0x6B2` timer once;
/// `33.0..37.0` raises the `+0x6A4` weight by `0.5` to a ceiling of `2.0`, every
/// other frame lowers it by `1.0` to a floor of `0.5`; frames below `20.0` take
/// the `0x80A04A90` arm and the rest the `0x80A04BF0` arm. `18.0..44.0` walks
/// the four `+0x6D0` gates and latches the matching `+0x6CC` slot, which is what
/// arms the grab pull of `0x80A03FF0`.
///
/// # Original
/// - Ghidra: `FUN_80a05000` at `0x80A05000` (616 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05000_FUN_80a05000.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnBuku_c` actor; `+0x584` the clip holder, `+0x6A4` the
///   weight, `+0x6B2` the tail timer, `+0x6CC`/`+0x6D0` the slot tables,
///   `+0x6DC`/`+0x6DD`/`+0x6DE` the marker latches, `+0x544` the animation
///   holder.
///
/// # Side effects
/// May play two SEs, writes the weight, four latch bytes and up to four slot
/// bytes, and runs five helper calls.
///
/// # Safety
/// The `+0x544` holder and its vtable must be constructed.
///
/// # Confidence
/// high - all eight frame thresholds and both ramps are literal; this body is
/// the only caller of `0x80A03FF0` and proves its `frame` argument.
pub unsafe fn fn_80a05000(this: usize) {
    let frame = call1_ret_f32(FN_80168080, (this + 0x584) as u32);
    let sound = platform::read_u32(DAT_80429D5C);
    let mut point = crate::platform::GuestLocal::new( [0u32; 4]);

    if frame == read_f32(crate::platform::rel(W146_F32_80B2A998)) {
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
        call4(FN_80197F00, sound, 0x1D9, point.as_ptr() as u32, 0);
    }
    if frame == read_f32(crate::platform::rel(W146_F32_80B2A9B4)) {
        call2(FN_8006A4B0, point.as_mut_ptr() as u32, (this + 0xAC) as u32);
        call4(FN_80197F00, sound, 0x1DA, point.as_ptr() as u32, 0);
    }

    if frame == read_f32(crate::platform::rel(W146_F32_80B2AA38)) && platform::read_u8(this + 0x6DC) == 0 {
        platform::write_u16(this + 0x6B2, 0x10);
        platform::write_u8(this + 0x6DC, 1);
    }

    if frame < read_f32(crate::platform::rel(W146_F32_80B2AA38)) || read_f32(crate::platform::rel(W146_F32_80B2AA3C)) < frame {
        let value = read_f32(this + 0x6A4) - read_f32(crate::platform::rel(W146_F32_80B2A9A4));
        let floor = read_f32(crate::platform::rel(W146_F32_80B2A9FC));
        write_f32(this + 0x6A4, if value <= floor { floor } else { value });
    } else {
        let value = read_f32(this + 0x6A4) + read_f32(crate::platform::rel(W146_F32_80B2A9FC));
        let ceiling = read_f32(crate::platform::rel(W146_F32_80B2A9C0));
        write_f32(this + 0x6A4, if ceiling <= value { ceiling } else { value });
    }

    if frame >= read_f32(crate::platform::rel(W146_F32_80B2AA40)) {
        platform::in_frame(crate::platform::rel(0x80A0_4BF0u32), || fn_80a04bf0(this, read_f32(this + 0x6A4)));
    } else {
        w132_call_fu(crate::platform::rel(W146_FN_80A04A90), read_f32(this + 0x6A4), this as u32);
    }

    platform::in_frame(crate::platform::rel(0x80A0_48D0u32), || fn_80a048d0(this));

    if frame < read_f32(crate::platform::rel(W146_F32_80B2AA44)) || read_f32(crate::platform::rel(W146_F32_80B2A9B8)) < frame {
        platform::write_u8(this + 0x6DD, 0);
        platform::write_u8(this + 0x6DE, 0);
    } else {
        platform::write_u8(this + 0x6DD, 1);
        if platform::read_u8(this + 0x6D0) != 0 {
            platform::write_u8(this + 0x6CC, 0);
            platform::write_u8(this + 0x6DE, 1);
        }
        if platform::read_u8(this + 0x6D1) != 0 {
            platform::write_u8(this + 0x6CD, 1);
            platform::write_u8(this + 0x6DE, 1);
        }
        if platform::read_u8(this + 0x6D2) != 0 {
            platform::write_u8(this + 0x6CE, 2);
            platform::write_u8(this + 0x6DE, 1);
        }
        if platform::read_u8(this + 0x6D3) != 0 {
            platform::write_u8(this + 0x6CF, 3);
            platform::write_u8(this + 0x6DE, 1);
        }
    }

    platform::in_frame(crate::platform::rel(0x80A0_3FF0u32), || fn_80a03ff0(this, frame));

    if frame == read_f32(crate::platform::rel(W146_F32_80B2AA48)) {
        platform::in_frame(crate::platform::rel(0x80A0_3ED0u32), || fn_80a03ed0(this));
    }
    if platform::read_u16(this + 0x6B2) == 0 {
        w141_vcall0((this + 0x544) as u32, 0x1C);
    }
    call1(crate::platform::rel(W146_FN_80A03C30), this as u32);
}

// --- 132b.1 `0x80A04D10` `daEnBuku_c` contact latch to `SrcSwim` -------------

/// One `daEnBuku_c` per-state step: pitch wobble, landing rebind, swim latch.
///
/// [`fn_80a049d0`] runs first, then a landing reported by [`fn_80a048d0`]
/// re-applies the `0.5` clip rate to the `+0x584` holder. While the actor is not
/// mid-turn (`+0x6E0 == 0`) the predicted-position neighbour query
/// `0x80064740` supplies a second actor; when the velocity-adjusted x/y
/// separation is inside the `120^2` circle and that actor's `+0x3D4` predicate
/// reports "eligible", the class vtable slot `+0xD4` switches this actor to the
/// `SrcSwim` state object. The embedded owner at `+0x544` is stepped through its
/// own `+0x1C` slot and [`fn_80a03c30`] runs the 24-frame effect timer.
///
/// # Original
/// - Ghidra: `FUN_80a04d10` at `0x80A04D10` (360 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04d10_FUN_80a04d10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the Buku actor; `+0xAC..+0xB4` position, `+0xD0..+0xD8` velocity,
///   `+0x6E0` turn-in-progress byte, `+0x584` clip holder, `+0x544` owner.
///
/// # Side effects
/// Re-applies a clip rate, may dispatch `0x80B6E7F8` through the vtable, steps
/// the `+0x544` owner and runs the effect timer.
///
/// # Safety
/// `this`, its two holders and the vtable at `+0x60` must be live; the
/// neighbour query writes a scratch record the caller owns.
///
/// # Confidence
/// high - every constant, store and branch is literal in the export; the twelve
/// stack stores to `r1+0x10..0x3F` are dead scratch (no call reads them) and are
/// dropped.
pub unsafe fn fn_80a04d10(this: usize) {
    platform::in_frame(crate::platform::rel(0x80A0_49D0u32), || fn_80a049d0(this));
    if platform::in_frame(crate::platform::rel(0x80A0_48D0u32), || fn_80a048d0(this)) != 0 {
        call2_f64(FN_801680E0, read_f32(crate::platform::rel(0x80B2_A9FC)) as f64, (this + 0x584) as u32);
    }

    if platform::read_u8(this + 0x6E0) == 0 {
        let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
        // observed: the export types `0x80064740` void; the raw stream keeps the
        // matched actor in `r3`.
        let other = call2(FN_80064740, this as u32, scratch.as_mut_ptr() as u32) as usize;
        if other != 0 {
            let sx = (read_f32(other + 0xAC) - crate::game::layouts::DBaseActor::at(this as usize).pos().x()) + crate::game::layouts::DBaseActor::at(this as usize).center_offset().x();
            let sy = (read_f32(other + 0xB0) - crate::game::layouts::DBaseActor::at(this as usize).pos().y()) + crate::game::layouts::DBaseActor::at(this as usize).center_offset().y();
            // observed: the z term is built but never read by a call.
            let _sz = (read_f32(other + 0xB4) - crate::game::layouts::DBaseActor::at(this as usize).pos().z()) + crate::game::layouts::DBaseActor::at(this as usize).center_offset().z();
            if sx * sx + sy * sy <= read_f32(crate::platform::rel(0x80B2_AA28)) {
                let other_vtable = platform::read_u32(other + 0x60) as usize;
                if call1(
                    platform::read_u32(other_vtable + 0x3D4) as usize,
                    other as u32,
                ) == 0
                {
                    // `daEnBuku_c::StateID_SrcSwim` at 0x80B6E7F8 (BSS).
                    w130_state_call(this, crate::platform::rel(0x80B6_E7F8));
                }
            }
        }
    }

    let owner_vtable = platform::read_u32(this + 0x544) as usize;
    call1(platform::read_u32(owner_vtable + 0x1C) as usize, (this + 0x544) as u32);
    call1(crate::platform::rel(0x80A0_3C30), this as u32);
}


/// Registers the five `daEnBuku_c` states.
///
/// Visible names, in link order: `Swim`, `SrcSwim`, `AttackSwim`,
/// `AttackWait`, `DieFall`. The first four share state vtable `0x80B33AD4`
/// and callback [`CB_BUKU`]; `DieFall` uses `0x80B33AA0`, callback
/// [`CB_BUKU_DEATH`], and an extra word built by
/// [`EXTRA_BUKU_DIE_FALL`] (`0x80357BF4`).
///
/// # Original
/// - Ghidra: `FUN_80a05500` at `0x80A05500` (1,040 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05500_FUN_80a05500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Side effects
/// Creates five `fState` records and five link nodes, then pushes them onto
/// the global state list at [`STATE_LIST_HEAD`].
///
/// # Safety
/// Writable BSS/data; the nine-word parameter blocks must be readable.
///
/// # Confidence
/// high - five `daEnBuku_c::StateID_*` strings and explicit descriptor stores.
pub unsafe fn register_buku_states() {
    register_state(
        crate::platform::rel(0x80B6_E7A8),
        crate::platform::rel(0x80B6_E7B8),
        crate::platform::rel(0x80B3_3A0C),
        crate::platform::rel(0x80B3_3AD4),
        crate::platform::rel(0x80B3_3958),
        crate::platform::rel(CB_BUKU),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_E7E8),
        crate::platform::rel(0x80B6_E7F8),
        crate::platform::rel(0x80B3_3A28),
        crate::platform::rel(0x80B3_3AD4),
        crate::platform::rel(0x80B3_397C),
        crate::platform::rel(CB_BUKU),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_E828),
        crate::platform::rel(0x80B6_E838),
        crate::platform::rel(0x80B3_3A44),
        crate::platform::rel(0x80B3_3AD4),
        crate::platform::rel(0x80B3_39A0),
        crate::platform::rel(CB_BUKU),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_E868),
        crate::platform::rel(0x80B6_E878),
        crate::platform::rel(0x80B3_3A64),
        crate::platform::rel(0x80B3_3AD4),
        crate::platform::rel(0x80B3_39C4),
        crate::platform::rel(CB_BUKU),
        None,
    );
    register_state(
        crate::platform::rel(0x80B6_E8A8),
        crate::platform::rel(0x80B6_E8B4),
        crate::platform::rel(0x80B3_3A84),
        crate::platform::rel(0x80B3_3AA0),
        crate::platform::rel(0x80B3_39E8),
        crate::platform::rel(CB_BUKU_DEATH),
        Some(call0_ret_u32(crate::platform::rel(EXTRA_BUKU_DIE_FALL))),
    );
}

// ===========================================================================
// 6.14 Record-chain and sampling helpers
//
// These eight functions sit in the 0x80A05... block, immediately after the
// daEnBuku_c table and constructor. They operate on a table of 0x14-byte
// records plus a four-byte age/selection area at +0xA00. The export has no
// class method symbols, so the functions keep fn_<address> names; the cluster
// placement is inferred, not proof of ownership.
// ===========================================================================

/// Walks a linked chain of objects up to five links, calling a virtual
/// predicate on each, and recurses if all five predicates return zero.
///
/// Observed for each link: read the object at `owner + 0x30`, load its vtable,
/// call the method at vtable `+0x0C` with the object as receiver. If that
/// method returns non-zero, the *current* object is returned unchanged.
/// Otherwise the walk advances to the object. After five zero results the
/// function recurses on `*(current + 0x30)`.
///
/// # Original
/// - Ghidra: `FUN_80a05ac0` at `0x80A05AC0` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05ac0_FUN_80a05ac0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` Ã¢-- owner whose `+0x30` word starts the chain.
///
/// # Returns
/// The last object whose predicate was non-zero, or the recursive result at
/// the end of the five-link window.
///
/// # Side effects
/// Calls virtual methods; no writes.
///
/// # Safety
/// Every `+0x30` link and its vtable must be readable; the recursion depth is
/// bounded only by the chain length.
///
/// # Confidence
/// medium - the unrolled five-link shape and recursion are explicit, but the
/// predicate's meaning and the chain's owner class are not.
pub unsafe fn fn_80a05ac0(mut object: usize) -> usize {
    // observed: five inlined predicate checks, then one tail recursion.
    for _ in 0..5 {
        let child = platform::read_u32(object + 0x30) as usize;
        let vtable = platform::read_u32(child) as usize;
        let predicate = platform::read_u32(vtable + 0x0C) as usize;
        if call1(predicate, child as u32) != 0 {
            return object;
        }
        object = child;
    }
    // observed 0x80A05B50..0x80A05B74: after four advances r31 = child4, the
    // fifth probe loads child5, and the recursion reloads `[r31+0x30]` = child5,
    // i.e. the probe target itself (the body advanced five times).
    platform::in_frame(crate::platform::rel(0x80A0_5AC0u32), || fn_80a05ac0(object))
}

/// Compares a suffix of one name against another name after a colon.
///
/// Observed:
///
/// 1. find `':'` in `name` (`0x802E1C40(..., 0x3A)`); if found, skip it;
/// 2. call virtual method `+0x20` on `object` to get a second string;
/// 3. find `':'` in that string and compare its suffix with the first suffix
///    using `0x802E1AB4`.
///
/// The callee names are not in this export; the colon handling and the
/// arithmetic match the usual `strchr`/`strcmp` pair and are marked inferred.
///
/// # Original
/// - Ghidra: `FUN_80a05ba0` at `0x80A05BA0` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05ba0_FUN_80a05ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `object` Ã¢-- object providing a name through virtual slot `+0x20`.
/// * `name` Ã¢-- C string that may contain a `:` prefix.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// Calls one virtual method and two string helpers.
///
/// # Safety
/// Both strings must be NUL-terminated; the object and its vtable must be
/// valid. If the second search finds no colon, the original still adds one to
/// the null result; this oddity is preserved.
///
/// # Confidence
/// medium - flow is explicit; the string helper identities are inferred from
/// their use.
pub unsafe fn fn_80a05ba0(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let first = call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if first != 0 {
        rhs = first + 1;
    }

    let vtable = platform::read_u32(object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let lhs = call1(get_name, object as u32) as usize;

    let second = call2(0x802E_1C40, lhs as u32, 0x3A) as usize;
    // observed: the original adds one even when the search returned null.
    call2(0x802E_1AB4, (second + 1) as u32, rhs as u32) == 0
}

/// `daEnBuku_c` state callback used by the `Swim`, `SrcSwim`, `AttackSwim` and
/// `AttackWait` records.
///
/// All four records installed by [`register_buku_states`] at `0x80A05500`
/// store this address; `DieFall` uses [`fn_80a05970`] instead.
///
/// # Original
/// - Ghidra: `FUN_80a05910` at `0x80A05910` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05910_FUN_80a05910.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the installer at `0x80A05500` names this address and the body is
/// the same guard/call shape as the other translated callbacks.
pub unsafe fn fn_80a05910(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// `daEnBuku_c::StateID_DieFall` state callback.
///
/// Installed by [`register_buku_states`] at `0x80A05500`; it is the only record
/// in that table that uses this callback.
///
/// # Original
/// - Ghidra: `FUN_80a05970` at `0x80A05970` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05970_FUN_80a05970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `state` - registered `fState` object; may be null.
/// * `mode` - positive values request the second engine call.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a valid state object.
///
/// # Confidence
/// high - the installer at `0x80A05500` names this address and the body is
/// the same guard/call shape as the other translated callbacks.
pub unsafe fn fn_80a05970(state: usize, mode: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

// --- The three Buku-block leftovers at `0x80A059D0..0x80A05C90`. ---

/// Returns the shared state-record word `0x80357BF4` for `daEnBuku_c`.
///
/// [`register_buku_states`] registers this producer as the extra word of the
/// `DieFall` record, which is why the same main.dol constant appears in this
/// otherwise unrelated part of the bucket. The record's fields are
/// `// unknown:`.
///
/// # Original
/// - Ghidra: `FUN_80a059d0` at `0x80A059D0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a059d0_FUN_80a059d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The constant `0x80357BF4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the returned constant is the whole body, and the call site is the
/// already-translated `DieFall` registration.
pub unsafe fn fn_80a059d0() -> u32 {
    EN83_WORD_80357BF4
}

/// 48-byte argument-swapping forwarder of the Buku block.
///
/// # Original
/// - Ghidra: `FUN_80a05c60` at `0x80A05C60` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05c60_FUN_80a05c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - only the literal argument reshuffle is certain; the hidden `r12`
/// this-adjust pointer is modelled by `interface_call`.
pub unsafe fn fn_80a05c60(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Second copy of the Buku block's 48-byte forwarder.
///
/// # Original
/// - Ghidra: `FUN_80a05c90` at `0x80A05C90` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a05c90_FUN_80a05c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first` - object whose embedded descriptor supplies the `r12` interface.
/// - `second` - the object pointer, passed first and second.
///
/// # Side effects
/// Calls `0x802DCBFC(second, second, first)`.
///
/// # Safety
/// Same requirements as the shared forwarder target.
///
/// # Confidence
/// low - identical to [`fn_80a05c60`]; only the address differs.
pub unsafe fn fn_80a05c90(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}


/// Runs the `+0x544` sub-object's vtable `+0x14` slot and reports success.
///
/// Same shape as [`fn_80a00690`] in the wave-11 base-enemy framework: the
/// virtual call is printed without arguments, so the receiver, the sub-object
/// itself, is passed in `r3` explicitly.
///
/// # Original
/// - Ghidra: `FUN_80a03850` at `0x80A03850` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03850_FUN_80a03850.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bakubaku`-model actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// One virtual call on `actor+0x544`.
///
/// # Safety
/// The `+0x544` holder must expose a valid vtable.
///
/// # Confidence
/// high - the slot and receiver are explicit; only the slot name is unknown.
pub unsafe fn fn_80a03850(actor: usize) -> u32 {
    let vtable = platform::read_u32(actor + 0x544) as usize;
    call1(
        platform::read_u32(vtable + 0x14) as usize,
        (actor + 0x544) as u32,
    );
    1
}

/// Updates the helper object at `actor+0x5BC` and reports success.
///
/// # Original
/// - Ghidra: `FUN_80a03880` at `0x80A03880` (40 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03880_FUN_80a03880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bakubaku`-model actor.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x8008C380(actor+0x5BC)`.
///
/// # Safety
/// The helper at `+0x5BC` must be initialised.
///
/// # Confidence
/// high - one call and one constant return.
pub unsafe fn fn_80a03880(actor: usize) -> u32 {
    call1(FN_8008C380, (actor + 0x5BC) as u32);
    1
}

/// Builds the actor matrix with two mirrored vertical scale steps, commits it
/// to the `+0x544` holder, then snapshots two holder matrices into
/// `+0x67C..+0x690`.
///
/// Observed order:
///
/// 1. position `+0xAC..+0xB4` rotated by the three angles `+0x100..+0x104`
///    through `0x80064AF0`;
/// 2. a translation matrix at `+0x7C` from `0x801C0BD0`, then the middle
///    angle through `0x8016EDD0`;
/// 3. a matrix with `+scale` on Y concatenated at `+0x7C`, the first angle
///    through `0x8016ECB0`;
/// 4. a matrix with `-scale` on Y concatenated, the third angle through
///    `0x8016EEF0`. The scale comes from `+0x6A8`;
/// 5. the matrix and the vector at `+0xDC` are committed to the `+0x544`
///    holder;
/// 6. matrix `0` is read back, shifted by `(0, 4, 0)`, and its translation
///    words (3, 7, 11) are copied to `+0x67C/+0x680/+0x684`; the same words of
///    matrix `3` go to `+0x688/+0x68C/+0x690`.
///
/// # Original
/// - Ghidra: `FUN_80a038b0` at `0x80A038B0` (428 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a038b0_FUN_80a038b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `bakubaku`-model actor.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, commits it, and writes six translation words.
///
/// # Safety
/// The actor, its angles and the `+0x544` holder must be valid. The 12-word
/// stack buffers model the original 3x4 matrices.
///
/// # Confidence
/// high - every call, argument and store is explicit; the "+-" scale pair is
/// reproduced as written rather than simplified.
pub unsafe fn fn_80a038b0(actor: usize) {
    // observed: +0xAC..+0xB4 is the position, +0x100..+0x104 the three angles.
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xAC),
        platform::read_u32(actor + 0xB0),
        platform::read_u32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);
    call3(
        FN_80064AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1,
    );

    call4_f64x3(
        FN_801C0BD0,
        f32::from_bits(position[0]) as f64,
        f32::from_bits(position[1]) as f64,
        f32::from_bits(position[2]) as f64,
        (actor + 0x7C) as u32,
    );

    // observed: the *middle* angle (index 1) goes in first.
    let mut middle_angle = crate::platform::GuestLocal::new( [angles[1]]);
    call2(
        FN_8016EDD0,
        (actor + 0x7C) as u32,
        middle_angle.as_mut_ptr() as u32,
    );

    let zero = read_f32(crate::platform::rel(DAT_80B2A994)) as f64;
    let scale = read_f32(actor + 0x6A8) as f64;

    let mut plus_scale = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        FN_801C0BD0,
        zero,
        scale,
        zero,
        plus_scale.as_mut_ptr() as u32,
    );
    call3(
        0x801C_0540,
        (actor + 0x7C) as u32,
        plus_scale.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    let mut first_angle = crate::platform::GuestLocal::new( [angles[0]]);
    call2(
        FN_8016ECB0,
        (actor + 0x7C) as u32,
        first_angle.as_mut_ptr() as u32,
    );

    let mut minus_scale = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        FN_801C0BD0,
        zero,
        -scale,
        zero,
        minus_scale.as_mut_ptr() as u32,
    );
    call3(
        0x801C_0540,
        (actor + 0x7C) as u32,
        minus_scale.as_ptr() as u32,
        (actor + 0x7C) as u32,
    );

    let mut third_angle = crate::platform::GuestLocal::new( [angles[2]]);
    call2(
        FN_8016EEF0,
        (actor + 0x7C) as u32,
        third_angle.as_mut_ptr() as u32,
    );

    call2(FN_8016A170, (actor + 0x544) as u32, (actor + 0x7C) as u32);
    call2(FN_8016A150, (actor + 0x544) as u32, (actor + 0xDC) as u32);
    call2(FN_8016A1A0, (actor + 0x544) as u32, 0);

    // observed: matrix 0 is read into a 12-word buffer, shifted by (0, 4, 0),
    // then words 3, 7 and 11 are the translation components.
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        0,
        matrix.as_mut_ptr() as u32,
    );
    let mut offset = crate::platform::GuestLocal::new( [0u32; 12]);
    call4_f64x3(
        FN_801C0BD0,
        zero,
        read_f32(crate::platform::rel(DAT_80B2A9A0)) as f64,
        zero,
        offset.as_mut_ptr() as u32,
    );
    call3(
        0x801C_0540,
        matrix.as_ptr() as u32,
        offset.as_ptr() as u32,
        matrix.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x67C, matrix[3]);
    platform::write_u32(actor + 0x680, matrix[7]);
    platform::write_u32(actor + 0x684, matrix[11]);

    call3(
        FN_80168180,
        (actor + 0x544) as u32,
        3,
        matrix.as_mut_ptr() as u32,
    );
    platform::write_u32(actor + 0x688, matrix[3]);
    platform::write_u32(actor + 0x68C, matrix[7]);
    platform::write_u32(actor + 0x690, matrix[11]);
}

/// Binds the `g3d/bakubaku.brres` model and its `swim` clip to the actor.
///
/// Observed sequence: reset the `+0x524` sub-object through `0x800690C0`
/// (size `0x20`, alignment `-1`, heap word from `0x80377C48`), load the
/// archive through `0x800DF180`, store the result at `+0x540`, look up the
/// `bakubaku` model through `0x80239E30`, bind it to the `+0x544` holder with
/// `0x80169D90` (id `0x23`, flag `1`), finish with `0x80064BD0`, look up the
/// `swim` clip through `0x8023A0B0`, bind the `(model, clip)` pair to `+0x584`
/// with `0x801650D0`, attach the clip with `0x801651F0`, apply the blend
/// through `0x80169F80` and close the `+0x524` sub-object with `0x800690E0`.
///
/// # Original
/// - Ghidra: `FUN_80a03b10` at `0x80A03B10` (276 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03b10_FUN_80a03b10.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - actor that owns the model loader at `+0x524` and the holders
///   at `+0x540`/`+0x544`/`+0x584`.
///
/// # Side effects
/// Allocates the model, writes `+0x540`, and binds three holder objects.
///
/// # Safety
/// The actor must have its `+0x524` loader and the two holders initialised by
/// its constructor; the archive name must resolve on the target's file system.
///
/// # Confidence
/// high - the two asset strings and every call argument are explicit; the
/// `_DAT_` globals are read from their synthetic addresses.
pub unsafe fn fn_80a03b10(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48),
        0,
        0x20,
    );

    let model = call3(
        FN_800DF180,
        platform::read_u32(DAT_8042A038) + 4,
        crate::platform::rel(STR_G3D_BAKUBAKU) as u32,
        crate::platform::rel(STR_BAKUBAKU) as u32,
    );
    platform::write_u32(actor + 0x540, model);

    let animation = crate::platform::GuestLocal::new( call2(FN_80239E30, (actor + 0x540) as u32, crate::platform::rel(STR_BAKUBAKU) as u32));
    call6(
        FN_80169D90,
        (actor + 0x544) as u32,
        ((animation.as_ptr() as *const u32)) as u32,
        (actor + 0x524) as u32,
        0x23,
        1,
        0,
    );
    call1(FN_80064BD0, (actor + 0x544) as u32);

    let mut clip = call2(FN_8023A0B0, (actor + 0x540) as u32, crate::platform::rel(STR_SWIM) as u32);
    // observed: 0x801650D0 receives one pointer per word, so the pair is
    // materialised as two adjacent words and passed as `&pair[0]`, `&pair[1]`.
    let pair = crate::platform::GuestLocal::new( [*animation, clip]);
    call5(
        FN_801650D0,
        (actor + 0x584) as u32,
        pair.as_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        (actor + 0x524) as u32,
        0,
    );

    let attach = crate::platform::GuestLocal::new( [clip]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        attach.as_ptr() as u32,
        0,
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2A9A4)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call1(FN_800690E0, (actor + 0x524) as u32);
}

// ---------------------------------------------------------------------------
// 14b. `daEnBuku_c` grab-slot bookkeeping.
//
// Each of the four slots has three parallel fields:
//   +0x6C4  byte - the player index used when the grab resolves
//   +0x6CC  byte - the pending player index (0xFF = none)
//   +0x6D4  byte - "grab attached" flag
// and two halfword timers at +0x6B4 and +0x6BC (stride two per slot).
// ---------------------------------------------------------------------------

/// Clears the four `(pending colour, flag)` byte pairs at `+0x6C8..+0x6D3`.
///
/// # Original
/// - Ghidra: `FUN_80a03e70` at `0x80A03E70` (44 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03e70_FUN_80a03e70.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
///
/// # Side effects
/// Writes `0xFF` to `+0x6C8..+0x6CB` and `0` to `+0x6D0..+0x6D3`, in the
/// original interleaved order.
///
/// # Safety
/// The actor must be writable.
///
/// # Confidence
/// high - eight explicit byte stores.
pub unsafe fn fn_80a03e70(actor: usize) {
    platform::write_u8(actor + 0x6C8, 0xFF);
    platform::write_u8(actor + 0x6D0, 0);
    platform::write_u8(actor + 0x6C9, 0xFF);
    platform::write_u8(actor + 0x6D1, 0);
    platform::write_u8(actor + 0x6CA, 0xFF);
    platform::write_u8(actor + 0x6D2, 0);
    platform::write_u8(actor + 0x6CB, 0xFF);
    platform::write_u8(actor + 0x6D3, 0);
}

/// Releases the grab effect belonging to one player index.
///
/// The original keeps `param_1` unused; the player index is the sign-extended
/// byte that [`fn_80a042c0`] reads out of `+0x6C4`.
///
/// # Original
/// - Ghidra: `FUN_80a03ea0` at `0x80A03EA0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03ea0_FUN_80a03ea0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `_actor` - `daEnBuku_c` object; ignored by the original body.
/// * `player_index` - signed byte player slot, looked up through `0x8005F900`.
///
/// # Side effects
/// Calls `0x8013E6C0()` when the player object exists.
///
/// # Safety
/// The player table behind `0x8005F900` must be valid.
///
/// # Confidence
/// high - the lookup, null test and call are explicit; only the callee's
/// arguments are dropped by the export, as in the wave-11 loops.
pub unsafe fn fn_80a03ea0(_actor: usize, player_index: i8) {
    let player = call1(FN_8005F900, player_index as i32 as u32) as usize;
    if player != 0 {
        call1(FN_8013E6C0, player as u32);
    }
}

/// Releases the grab effect of every slot whose `+0x6D8` byte is non-zero.
///
/// # Original
/// - Ghidra: `FUN_80a03ed0` at `0x80A03ED0` (100 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03ed0_FUN_80a03ed0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
///
/// # Side effects
/// Calls `0x8013E7C0()` for up to four live players.
///
/// # Safety
/// The actor's `+0x6D8` slot bytes and the player table must be valid.
///
/// # Confidence
/// high - the four-iteration loop, null test and call are explicit.
pub unsafe fn fn_80a03ed0(actor: usize) {
    let mut index = 0usize;
    while index < 4 {
        if platform::read_u8(actor + index + 0x6D8) != 0 {
            let player = call1(FN_8005F900, index as u32) as usize;
            if player != 0 {
                call1(FN_8013E7C0, player as u32);
            }
        }
        index += 1;
    }
}

/// Finishes every pending grab: starts its effect, arms the `0x3D` timer and
/// clears the slot.
///
/// The slot bytes are indexed by one (`+0x6C4`, `+0x6CC`, `+0x6D4`) while the
/// two timers at `+0x6B4`/`+0x6BC` are indexed by two, exactly as the export
/// strides them. The return value is `1` when at least one slot was finished;
/// `mr r3,r26` before `_restgpr_24` publishes it.
///
/// # Original
/// - Ghidra: `FUN_80a03f40` at `0x80A03F40` (168 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03f40_FUN_80a03f40.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCDB4` exit call; it is `_restgpr_24` and its
///   argument was the `r3` return value.
///
/// # Arguments
/// * `actor` - the live `daEnBuku_c` object, the incoming `r3` (`mr r24,r3`
///   right after the `0x802DCD68` save).
///
/// # Side effects
/// Starts up to four effects and rewrites four slot records.
///
/// # Safety
/// `actor` must be the live `daEnBuku_c` object and the player table must be
/// valid.
///
/// # Confidence
/// medium - the flow is explicit and the receiver is now an argument; the
/// player lookup's argument is still inferred from the loop index.
pub unsafe fn fn_80a03f40(actor: usize) -> u32 {
    let mut any = 0u32;
    let mut index = 0usize;
    while index < 4 {
        let slot = actor + index;
        if platform::read_u8(slot + 0x6D4) != 0 && platform::read_u8(slot + 0x6CC) != 0xFF {
            // observed 0x80A03F80: `lbz r0,0x6CC(r27)` / `extsb r3,r0` / `cmpi
            // r3,-1` / `bl 0x8005F900` -- the lookup takes the stored slot byte,
            // never the loop index.
            let player = call1(
                FN_8005F900,
                platform::read_u8(slot + 0x6CC) as i8 as i32 as u32,
            ) as usize;
            if player != 0 {
                call1(FN_8013E630, player as u32);
                platform::write_u16(actor + index * 2 + 0x6B4, 0x3D);
                any = 1;
                platform::write_u8(slot + 0x6C4, platform::read_u8(slot + 0x6CC));
                platform::write_u8(slot + 0x6D4, 0);
                platform::write_u8(slot + 0x6CC, 0xFF);
                platform::write_u16(actor + index * 2 + 0x6BC, 0);
            }
        }
        index += 1;
    }
    any
}

/// Ticks the four halfword timers and resolves the slots that reach `1`.
///
/// Each non-zero timer at `+0x6B4` is decremented; when the result is exactly
/// `1` the slot's effect is released through [`fn_80a03ea0`], the timer and
/// the `+0x6B4`/`+0x6BC` pair are cleared, and the `+0x6C4`/`+0x6CC`/`+0x6D4`
/// bytes are reset.
///
/// # Original
/// - Ghidra: `FUN_80a042c0` at `0x80A042C0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a042c0_FUN_80a042c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD70` entry call and the `0x802DCDBC` exit
///   call; they are the `_savegpr_26`/`_restgpr_26` pair.
///
/// # Arguments
/// * `actor` - the live `daEnBuku_c` object, the incoming `r3` (`mr r26,r3`
///   right after the `0x802DCD70` save).
///
/// # Side effects
/// Writes up to four timers and slot records and releases effects.
///
/// # Safety
/// `actor` must be the live `daEnBuku_c` object.
///
/// # Confidence
/// medium - the loop is explicit; the `1` comparison is a signed-short test in
/// the export.
pub unsafe fn fn_80a042c0(actor: usize) {
    let mut index = 0usize;
    while index < 4 {
        let timers = actor + index * 2;
        if platform::read_u16(timers + 0x6B4) != 0 {
            // observed: `short sVar1 = timer - 1; timer = sVar1; sVar1 == 1`.
            let next = (platform::read_u16(timers + 0x6B4) as i16) - 1;
            platform::write_u16(timers + 0x6B4, next as u16);
            if next == 1 {
                let slot = actor + index;
                platform::in_frame(crate::platform::rel(0x80A0_3EA0u32), || fn_80a03ea0(actor, platform::read_u8(slot + 0x6C4) as i8));
                platform::write_u16(timers + 0x6B4, 0);
                platform::write_u8(slot + 0x6C4, 0xFF);
                platform::write_u8(slot + 0x6CC, 0xFF);
                platform::write_u8(slot + 0x6D4, 0);
                platform::write_u16(timers + 0x6BC, 0);
            }
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 14c. `daEnBuku_c` per-state handlers.
// ---------------------------------------------------------------------------

/// Hit/collision wrapper: spawns the small effect, then forwards the three
/// arguments to `0x8009F840` and reports success.
///
/// The effect helper `0x80A04640` is printed without arguments; the actor is
/// the only receiver in scope, so it is passed explicitly. `0x8009F840` is one
/// word before the wave-12 code block and is not named in this export; the
/// wrapper is presumably the actor's override of a base-class method and the
/// callee its base implementation.
///
/// # Original
/// - Ghidra: `FUN_80a04540` at `0x80A04540` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04540_FUN_80a04540.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
/// * `first`, `second` - two words forwarded unchanged; their meaning is not
///   recoverable from the export.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs [`fn_80a04640`] and one engine callback.
///
/// # Safety
/// The actor must be valid; `0x8009F840` must accept the forwarded words.
///
/// # Confidence
/// medium - the two calls and the constant return are explicit; the first
/// callee's receiver is inferred because the export omits it.
pub unsafe fn fn_80a04540(actor: usize, first: u32, second: u32) -> u32 {
    platform::in_frame(crate::platform::rel(0x80A0_4640u32), || fn_80a04640(actor));
    call3(FN_8009F840, actor as u32, first, second);
    1
}

/// Selects one clip from the animation-name table and binds it to `+0x584`.
///
/// The name comes from `(&PTR_TABLE_80B336B4)[index]`; the blend/frame word
/// comes from `(&DAT_80B2A9E8)[index]`. The selected clip is bound through
/// `0x801651F0` with the `+0x544` holder, the blend is applied through
/// `0x80169F80`/`0x801680E0`, and the index is stored at `+0x698`.
///
/// # Original
/// - Ghidra: `FUN_80a045a0` at `0x80A045A0` (152 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a045a0_FUN_80a045a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
/// * `animation_index` - zero-based entry in the name/blend tables.
///
/// # Side effects
/// Rebinds the `+0x584` animation holder and writes `+0x698`.
///
/// # Safety
/// The actor, the model at `+0x540` and the two tables must be valid.
///
/// # Confidence
/// high - the table indirections, call arguments and store are explicit.
pub unsafe fn fn_80a045a0(actor: usize, animation_index: i32) {
    let name = platform::read_u32(crate::platform::rel(PTR_TABLE_80B336B4) + animation_index as usize * 4);
    let mut clip = crate::platform::GuestLocal::new( [call2(FN_8023A0B0, (actor + 0x540) as u32, name)]);
    call4(
        FN_801651F0,
        (actor + 0x584) as u32,
        (actor + 0x544) as u32,
        clip.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(DAT_80B2A9E8) + animation_index as usize * 4),
    );
    call3_f64(
        FN_80169F80,
        read_f32(crate::platform::rel(DAT_80B2A9A4)) as f64,
        (actor + 0x544) as u32,
        (actor + 0x584) as u32,
    );
    call2_f64(
        FN_801680E0,
        read_f32(crate::platform::rel(DAT_80B2A9A4)) as f64,
        (actor + 0x584) as u32,
    );
    platform::write_u32(actor + 0x698, animation_index as u32);
}

/// Spawns a four-word `7` effect at the actor position.
///
/// The stack record is four `7` words (`local_18..local_c`). The call passes
/// the effect manager (`_DAT_80429F10`), the position `+0xAC`, the record, the
/// mask `0x0B000000`, count `3`, two zero words and the byte at `+0x38F`.
///
/// # Original
/// - Ghidra: `FUN_80a04640` at `0x80A04640` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04640_FUN_80a04640.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
///
/// # Side effects
/// Spawns one effect through `0x800A77A0`; writes no actor fields.
///
/// # Safety
/// The effect manager word at `0x80429F10` and the actor position must be
/// valid; the 8-argument adapter matches the Ghidra call order.
///
/// # Confidence
/// high - the eight arguments and the four-word record are explicit.
pub unsafe fn fn_80a04640(actor: usize) {
    let record = crate::platform::GuestLocal::new( [7u32; 4]);
    call8_u32(
        FN_800A77A0,
        platform::read_u32(DAT_80429F10),
        (actor + 0xAC) as u32,
        record.as_ptr() as u32,
        0x0B00_0000,
        3,
        0,
        0,
        platform::read_u8(actor + 0x38F) as u32,
    );
}

/// Copies the horizontal chase delta into the two velocity vectors.
///
/// The delta is `(+0x67C, +0x680) - (+0xAC, +0xB0)`: it is stored at
/// `+0x660`/`+0x664` and then at `+0x164`/`+0x168`. The words at
/// `+0x16C`/`+0x170` copy `+0x668`/`+0x66C` unchanged.
///
/// # Original
/// - Ghidra: `FUN_80a04750` at `0x80A04750` (60 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04750_FUN_80a04750.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
///
/// # Side effects
/// Writes six words of the actor's velocity block.
///
/// # Safety
/// The actor must be readable and the velocity block writable.
///
/// # Confidence
/// high - the arithmetic and six stores are explicit.
pub unsafe fn fn_80a04750(actor: usize) {
    let delta_x = read_f32(actor + 0x67C) - read_f32(actor + 0xAC);
    let delta_y = read_f32(actor + 0x680) - read_f32(actor + 0xB0);
    write_f32(actor + 0x660, delta_x);
    write_f32(actor + 0x664, delta_y);
    write_f32(actor + 0x164, delta_x);
    write_f32(actor + 0x168, delta_y);
    platform::write_u32(actor + 0x16C, platform::read_u32(actor + 0x668));
    platform::write_u32(actor + 0x170, platform::read_u32(actor + 0x66C));
}

/// Chooses the facing/turn behaviour for the frame and reports whether the
/// actor turned around.
///
/// The decision compares the actor's X (`+0xAC`) with the target X at
/// `+0x6A0`, biased by `f32` 96.0. The facing byte `+0x6E1` flips the
/// comparison's direction:
///
/// * `+0x6E1 == 0`: moving right of the target selects `1` (keep facing),
///   otherwise `2` (turn);
/// * `+0x6E1 != 0`: moving left of the target selects `2`, otherwise `1`.
///
/// Facing `1` clears `+0x6DF`, writes `0.03125` to `+0x11C` and the per-facing
/// `0.5` word from `0x80B2AA00` to `+0xF4`. Facing `2` first starts the turn
/// once (sets `+0x6E0`, flips `+0x348`, blends `1.5` through `0x801680E0`),
/// then writes `0.015625` and `0.0`; if the X velocity `+0xE8` was exactly
/// zero it flips `+0x6E1` and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80a04790` at `0x80A04790` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04790_FUN_80a04790.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
///
/// # Returns
/// `1` when the actor completed a turn, otherwise `0`.
///
/// # Side effects
/// Writes `+0x11C`, `+0xF4`, `+0x6DF`, and on a turn `+0x6E0`, `+0x348`,
/// `+0x6E1`; may start an animation blend.
///
/// # Safety
/// The actor and its `+0x584` animation holder must be valid.
///
/// # Confidence
/// high - every branch, table index and store is explicit.
pub unsafe fn fn_80a04790(actor: usize) -> u32 {
    let turn_speed = platform::read_u32(crate::platform::rel(DAT_80B2AA0C));
    let facing = platform::read_u8(actor + 0x6E1);
    let direction = if facing == 0 {
        if read_f32(crate::platform::rel(DAT_80B2AA08)) + read_f32(actor + 0x6A0) <= read_f32(actor + 0xAC) {
            2
        } else {
            1
        }
    } else if read_f32(actor + 0xAC) <= read_f32(actor + 0x6A0) - read_f32(crate::platform::rel(DAT_80B2AA08)) {
        2
    } else {
        1
    };

    if direction == 1 {
        platform::write_u8(actor + 0x6DF, 0);
        let per_facing = platform::read_u32(crate::platform::rel(DAT_80B2AA00) + facing as usize * 4);
        platform::write_u32(actor + 0x11C, turn_speed);
        platform::write_u32(actor + 0xF4, per_facing);
    } else if direction == 2 {
        if platform::read_u8(actor + 0x6DF) == 0 && platform::read_u8(actor + 0x6E0) == 0 {
            platform::write_u8(actor + 0x6E0, 1);
            let blend = read_f32(crate::platform::rel(DAT_80B2AA10)) as f64;
            platform::write_u8(actor + 0x348, platform::read_u8(actor + 0x348) ^ 1);
            platform::write_u8(actor + 0x6DF, 1);
            call2_f64(FN_801680E0, blend, (actor + 0x584) as u32);
        }
        // observed: the X velocity test is taken *before* the two writes.
        let stopped = read_f32(actor + 0xE8) == read_f32(crate::platform::rel(DAT_80B2A994));
        platform::write_u32(actor + 0x11C, platform::read_u32(crate::platform::rel(DAT_80B2AA14)));
        write_f32(actor + 0xF4, read_f32(crate::platform::rel(DAT_80B2A994)));
        if stopped {
            platform::write_u8(actor + 0x6E1, platform::read_u8(actor + 0x6E1) ^ 1);
            return 1;
        }
    }
    0
}

/// Probes the ground once per turn and reports whether the actor landed.
///
/// The body only runs while the `+0x6E0` turn flag is set. `0x80097B30` is
/// passed the actor, the `f32` margin at `0x80B2A924` and the packed mask at
/// `0x80B2A928`; a non-zero result clears `+0x6E0`. The function returns `1`
/// when the flag ended up clear (this frame or earlier), else `0`.
///
/// # Original
/// - Ghidra: `FUN_80a048d0` at `0x80A048D0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a048d0_FUN_80a048d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
///
/// # Returns
/// `1` when no turn is pending, otherwise `0`.
///
/// # Side effects
/// May clear `+0x6E0`.
///
/// # Safety
/// The actor and the ground probe's data pointers must be valid.
///
/// # Confidence
/// high - the guard, call, flag update and double test are explicit.
pub unsafe fn fn_80a048d0(actor: usize) -> u32 {
    if platform::read_u8(actor + 0x6E0) != 0 {
        let landed = call3(
            FN_80097B30,
            actor as u32,
            crate::platform::rel(0x80B2_A924), // f32 2.011719, probe margin
            crate::platform::rel(0x80B2_A928), // packed mask 0x02 0x00 0xFE 0x00
        );
        if landed != 0 {
            platform::write_u8(actor + 0x6E0, 0);
        }
        if platform::read_u8(actor + 0x6E0) == 0 {
            return 1;
        }
    }
    0
}

/// Rotates the actor's yaw (`+0x100`) toward a direction vector.
///
/// The target angle comes from `0x801611C0(x, y)`, then `-0x4000` is applied
/// when the facing byte `+0x348` is `0`, or `+0x4000` with the Y component
/// negated otherwise. The delta is applied to the current yaw through
/// `0x8015F4F0(angle, delta, mode)`.
///
/// # Original
/// - Ghidra: `FUN_80a04940` at `0x80A04940` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04940_FUN_80a04940.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object.
/// * `direction` - address of two `f32` words (X, Y) to face.
/// * `mode` - third word forwarded to `0x8015F4F0` (`0x40` or `0x200` at the
///   call sites).
///
/// # Side effects
/// Writes the yaw halfword at `+0x100`.
///
/// # Safety
/// `direction` must point at two readable `f32` words; the actor must be
/// writable.
///
/// # Confidence
/// high - the facing inversion, the two constants and the read-modify-write
/// of `+0x100` are explicit.
pub unsafe fn fn_80a04940(actor: usize, direction: usize, mode: u32) {
    let x = read_f32(direction);
    let y = read_f32(direction + 4);
    let delta = if platform::read_u8(actor + 0x348) == 0 {
        let angle = call2_f64_f64(0x8016_11C0, x as f64, y as f64) as i16;
        angle - 0x4000
    } else {
        let angle = call2_f64_f64(0x8016_11C0, x as f64, -(y as f64)) as i16;
        angle + 0x4000
    };

    let mut yaw = crate::platform::GuestLocal::new( [platform::read_u16(actor + 0x100)]);
    call3(
        0x8015_F4F0,
        yaw.as_mut_ptr() as u32,
        delta as i32 as u32,
        mode,
    );
    platform::write_u16(actor + 0x100, yaw[0]);
}

/// Per-frame `Swim` step: wobbles the pitch, turns, steers and moves.
///
/// Every eighth frame (`_DAT_8042A200 & 7 == 0`) the pitch rate at `+0xEC`
/// takes one step from the two-entry table `[-0.0625, +0.0625]` and stops at
/// the matching limit table `[-0.25, +0.25]`; the index byte at `+0x6E2`
/// advances when the limit is reached. The direction vector
/// `(+0xE8, +0xEC, 0.0)` is normalised through `0x80170A00`, the yaw is turned
/// toward it with mode `0x40`, [`fn_80a04790`] runs the facing logic, and the
/// two movement helpers `0x8006CD90`/`0x8006CD40` close the step.
///
/// # Original
/// - Ghidra: `FUN_80a049d0` at `0x80A049D0` (188 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a049d0_FUN_80a049d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `actor` - `daEnBuku_c` object in `Swim`.
///
/// # Side effects
/// Writes `+0xEC`, `+0x6E2`, `+0x100`, the facing fields and the velocity
/// block; runs two movement helpers.
///
/// # Safety
/// The actor must be a live `daEnBuku_c` object.
///
/// # Confidence
/// high - the frame gate, both tables, the index byte and every call are
/// explicit.
pub unsafe fn fn_80a049d0(actor: usize) {
    if platform::read_u32(0x8042_A200) & 7 == 0 {
        let index = (platform::read_u8(actor + 0x6E2) & 1) as usize * 4;
        let limit = read_f32(crate::platform::rel(DAT_80B2AA20) + index);
        let value = read_f32(actor + 0xEC) + read_f32(crate::platform::rel(DAT_80B2AA18) + index);
        write_f32(actor + 0xEC, value);
        if value == limit {
            platform::write_u8(actor + 0x6E2, platform::read_u8(actor + 0x6E2) + 1);
        }
    }

    let mut direction = crate::platform::GuestLocal::new( [
        platform::read_u32(actor + 0xE8),
        platform::read_u32(actor + 0xEC),
        platform::read_u32(crate::platform::rel(DAT_80B2A994)),
    ]);
    call1(0x8017_0A00, direction.as_mut_ptr() as u32);
    platform::in_frame(crate::platform::rel(0x80A0_4940u32), || fn_80a04940(actor, direction.as_ptr() as usize, 0x40));
    platform::in_frame(crate::platform::rel(0x80A0_4790u32), || fn_80a04790(actor));
    call1(0x8006_CD90, actor as u32);
    call1(0x8006_CD40, actor as u32);
}

// --- 126a. `0x80A00000` planner-bucket rows ---------------------------------

// --- 126a.1 `0x80A03C90` heading/pitch half-extent pair ----------------------

/// Publishes `16*cos(+0x100) * sin(+0x102)` and `-(16*sin(+0x100))`.
///
/// The three trig reads are the actor's two `s16` angles: `+0x100` feeds both
/// the cosine and the sine term, `+0x102` only the third read. The first two
/// results carry a `16.0` amplitude, the third is a bare sine, so the two
/// stores are not a rotation of one vector.
///
/// # Original
/// - Ghidra: `FUN_80a03c90` at `0x80A03C90` (212 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03c90_FUN_80a03c90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x100` `s16` heading, `+0x102` `s16` pitch.
///
/// # Side effects
/// Writes `+0x5D8` and `+0x5DC`; calls `0x80237C40` (cos) once and
/// `0x80237BD0` (sin) twice.
///
/// # Safety
/// None beyond the `this` pointer: the body touches only its own fields and the
/// two global trig helpers.
///
/// # Confidence
/// medium - the three `qr3` widenings, the `16.0` amplitude, the `fneg` and both
/// store offsets are literal; the roles of `+0x5D8`/`+0x5DC` are not
/// established, so the pair is described by its arithmetic only.
pub unsafe fn fn_80a03c90(this: usize) {
    let pre_scale = read_f32(crate::platform::rel(W144_F32_80B2A9B0));
    let heading = (read_i16(this + 0x100) as u16) as f32 * pre_scale;
    let cos_term = read_f32(crate::platform::rel(W144_F32_80B2A998)) * w141_cos16(heading);
    let sin_term = read_f32(crate::platform::rel(W144_F32_80B2A998)) * w141_sin16(heading);
    let pitch = (read_i16(this + 0x102) as u16) as f32 * pre_scale;

    // observed: the third sine is *not* scaled by `16.0` before the product.
    write_f32(this + 0x5D8, cos_term * w141_sin16(pitch));
    write_f32(this + 0x5DC, -sin_term);
}

// --- 126a.2 `0x80A04BF0` direction rescale ----------------------------------

/// Turns the `+0x670` planar pair by the actor's heading, normalises it and
/// rescales it by `weight` into `+0xE8/+0xEC/+0xF0`.
///
/// `fn_80a04940(this, &v, 0x200)` writes the shared direction vector,
/// `0x80170A00(&v)` normalises it in place, and each component is multiplied by
/// the `f32` in `f1`. The scaled x and y reach `+0xE8`/`+0xEC`; `+0xF0` is
/// written from the `0.0` constant, not from the scaled z. `0x8006CD40(this)`
/// then runs the shared actor update.
///
/// # Original
/// - Ghidra: `FUN_80a04bf0` at `0x80A04BF0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04bf0_FUN_80a04bf0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x670`/`+0x674` the source pair.
/// - `weight`: `f1`, the scalar applied to all three components.
///
/// # Side effects
/// Writes the three direction words, `+0xE8`, `+0xEC`, `+0xF0`, then runs
/// `0x8006CD40`.
///
/// # Safety
/// The actor and its `+0x670` block must be live; `0x8006CD40` walks the same
/// object.
///
/// # Confidence
/// medium - the turn, the in-place normalise, the three multiplies and the two
/// stores are literal; the roles of `+0x670` (source pair) and `+0xE8..0xF0`
/// (scaled direction) are inferred from their use as a vector triple.
pub unsafe fn fn_80a04bf0(this: usize, weight: f32) {
    let mut direction = crate::platform::GuestLocal::new( [
        read_f32(this + 0x670),
        read_f32(this + 0x674),
        read_f32(crate::platform::rel(W144_F32_80B2A994)),
    ]);
    platform::in_frame(crate::platform::rel(0x80A0_4940u32), || fn_80a04940(this, direction.as_mut_ptr() as usize, 0x200));
    call1(0x8017_0A00, direction.as_mut_ptr() as u32);

    write_f32(this + 0xE8, direction[0] * weight);
    write_f32(this + 0xEC, direction[1] * weight);
    // observed: `+0xF0` reloads the `0.0` word instead of using the scaled z.
    write_f32(this + 0xF0, read_f32(crate::platform::rel(W144_F32_80B2A994)));
    call1(FN_8006CD40, this as u32);
}

// --- 128c.4 `0x80A03FF0` `daEnBuku_c` slot latch and anchor pull -------------

/// Latches a player slot and pulls the player two units toward the actor.
///
/// The four `+0x6C8` slots are probed through the player's `+0x3D4`/`+0x3F4`
/// vtable pair when `+0x6DE` is set. With the clip frame in `42.0..44.0` the body
/// raises `+0xB4` to `1500.0` and switches to `0x80B7E7B8` when
/// `0x80A03F40` reports a finished grab; otherwise it walks the `+0x6CC` slots,
/// arms the `0x3D` timers, normalises the `(anchor - player)` offset and moves the
/// player by `2.0` units. From frame `64.0` on it switches to `0x80B7E7B8` or
/// `0x80B7E878` depending on the same report.
///
/// # Original
/// - Ghidra: `FUN_80a03ff0` at `0x80A03FF0` (708 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03ff0_FUN_80a03ff0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnBuku_c` actor; `+0x6C8`/`+0x6CC` the `i8` slot tables,
///   `+0x6B4`/`+0x6BC` the `u16` timers, `+0x6C4`/`+0x6D4`/`+0x6D8` the `u8`
///   latches, `+0x67C`/`+0x680` the cached anchor, `+0x6E1` the saved facing,
///   `+0x348` the facing byte, `+0x6DE` the pull latch.
/// - `frame`: the actor's `+0x584` clip frame, passed unchanged by rank 11.
///
/// # Side effects
/// Walks four player objects, moves a latched player, writes `+0xB4` and up to
/// four slot records, and may switch state twice.
///
/// # Safety
/// `this` and every stored player slot must be live; the player vtable must be
/// callable.
///
/// # Confidence
/// high - every constant, table index and call is literal. The `42.0..44.0`
/// block sits inside the `+0x6DE` latch in the export, so the second slot loop
/// only runs while that latch is set.
pub unsafe fn fn_80a03ff0(this: usize, frame: f32) {
    if platform::read_u8(this + 0x6DE) != 0 {
        let mut index = 0usize;
        while index < 4 {
            let slot = platform::read_u8(this + index + 0x6C8) as i8;
            if slot != -1 && platform::read_u8(this + index + 0x6D4) == 0 {
                let player = call1(FN_8005F900, slot as i32 as u32) as usize;
                let vtable = platform::read_u32(player + 0x60) as usize;
                let busy = call1(platform::read_u32(vtable + 0x3D4) as usize, player as u32);
                if busy == 0 {
                    let hit = call3(
                        platform::read_u32(vtable + 0x3F4) as usize,
                        player as u32,
                        this as u32,
                        12,
                    );
                    if hit != 0 {
                        platform::write_u8(this + index + 0x6D4, 1);
                    }
                }
            }
            index += 1;
        }

        if frame < read_f32(crate::platform::rel(W146_F32_80B2A9B4)) || read_f32(crate::platform::rel(W146_F32_80B2A9B8)) < frame {
            let zero = read_f32(crate::platform::rel(W146_F32_80B2A994));
            let pull = read_f32(crate::platform::rel(W146_F32_80B2A9C0));
            let mut index = 0usize;
            while index < 4 {
                let slot = platform::read_u8(this + index + 0x6CC) as i8;
                if slot != -1 {
                    let player = call1(FN_8005F900, slot as i32 as u32) as usize;
                    if platform::read_u16(this + index * 2 + 0x6BC) == 0
                        && platform::read_u8(this + index + 0x6D4) != 0
                    {
                        let px = read_f32(player + 0xAC);
                        let py = read_f32(player + 0xB0);
                        let pz = platform::read_u32(player + 0xB4);
                        let mut offset = crate::platform::GuestLocal::new( [
                            read_f32(this + 0x67C) - px,
                            read_f32(this + 0x680) - py,
                            zero,
                        ]);
                        call1(FN_8013E630, player as u32);
                        platform::write_u16(this + index * 2 + 0x6BC, 1);
                        platform::write_u16(this + index * 2 + 0x6B4, 0x3D);
                        platform::write_u8(
                            this + index + 0x6C4,
                            platform::read_u8(this + index + 0x6CC),
                        );
                        platform::write_u8(this + index + 0x6D8, 1);
                        call1(W146_FN_80170A00, offset.as_mut_ptr() as u32);
                        write_f32(player + 0xAC, px + offset[0] * pull);
                        write_f32(player + 0xB0, py + offset[1] * pull);
                        platform::write_u32(player + 0xB4, pz);
                    }
                    // observed: the four clears sit after the merge point, so
                    // they run for every live `+0x6CC` slot.
                    write_f32(player + 0x10C, zero);
                    write_f32(player + 0xE8, zero);
                    write_f32(player + 0xEC, zero);
                    write_f32(player + 0xF0, zero);
                }
                index += 1;
            }
        } else {
            write_f32(this + 0xB4, read_f32(crate::platform::rel(W146_F32_80B2A9BC)));
            if platform::in_frame(crate::platform::rel(0x80A0_3F40u32), || fn_80a03f40(this)) != 0 {
                platform::write_u8(this + 0x6E1, platform::read_u8(this + 0x348));
                switch_state(this, W146_STATE_80B7E7B8);
                return;
            }
        }
    }

    if frame >= read_f32(crate::platform::rel(W146_F32_80B2A9C4)) {
        if platform::in_frame(crate::platform::rel(0x80A0_3F40u32), || fn_80a03f40(this)) != 0 {
            platform::write_u8(this + 0x6E1, platform::read_u8(this + 0x348));
            switch_state(this, W146_STATE_80B7E7B8);
        } else {
            switch_state(this, W146_STATE_80B7E878);
        }
    }
}

// --- 133b.2 `0x80A04A90` predicted-position query into a speed triple -------

/// Turns the predicted neighbour delta into a normalised speed triple.
///
/// `0x80064740(this, &scratch)` selects the predicted-position neighbour; when
/// it returns `0`, the body does nothing. Otherwise the neighbour-minus-actor
/// delta is biased by the actor's own `+0xD0..0xD8` velocity, stored raw at
/// `+0x670..+0x678`, and the facing byte from `0x80096240` is compared with
/// `+0x348`. A changed facing is latched (`+0x348`, `+0x6E0 = 1`); an unchanged
/// one forwards the raw triple to the sibling `0x80A04940` with `512`. The
/// triple is then normalised and written as `(x, y) * scale` into
/// `+0xE8`/`+0xEC` with a literal `0.0` z, and `0x8006CD40(this)` integrates.
///
/// # Original
/// - Ghidra: `FUN_80a04a90` at `0x80A04A90` (348 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a04a90_FUN_80a04a90.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0xAC..0xB4` position, `+0xD0..0xD8` velocity,
///   `+0x670..0x678` the published delta, `+0x348` the facing byte and
///   `+0x6E0` the "variant dirty" flag.
/// - `scale`: multiplier applied to the normalised direction.
///
/// # Side effects
/// Writes `+0x670..0x678`, possibly `+0x348`/`+0x6E0`, then `+0xE8..0xF0`; calls
/// the neighbour query, the facing query, `0x80A04940`, `0x80170A00` and the
/// integrator `0x8006CD40`.
///
/// # Safety
/// `this` must be a live actor and the neighbour query must be able to write its
/// 8-byte scratch record on the caller's stack.
///
/// # Confidence
/// medium - every load, store and call is literal; the role of `0x80A04940`
/// (a 140-byte untranslated sibling) and the `512` mode word are `// inferred:`
/// from their single call site.
pub unsafe fn fn_80a04a90(this: usize, scale: f32) {
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 2]);
    let target = call2(FN_80064740, this as u32, scratch.as_mut_ptr() as u32) as usize;
    if target == 0 {
        return;
    }

    let mut delta = crate::platform::GuestLocal::new( [
        read_f32(target + 0xAC) - read_f32(this + 0xAC) + read_f32(this + 0xD0),
        read_f32(target + 0xB0) - read_f32(this + 0xB0) + read_f32(this + 0xD4),
        read_f32(target + 0xB4) - read_f32(this + 0xB4) + read_f32(this + 0xD8),
    ]);
    platform::write_u32(this + 0x670, delta[0].to_bits());
    platform::write_u32(this + 0x674, delta[1].to_bits());
    platform::write_u32(this + 0x678, delta[2].to_bits());
    // observed 0x80A04B0C / 0x80A04B50: after `+0x678` has been published from
    // the stack shadow at `r1+0x1C`, the shadow's third word is overwritten
    // with the `0.0` constant (`lfs f0,0xffffa994(r5)` -> `stfs f0,0x24(r1)`).
    // `0x80A04940` and `0x80170A00` therefore only ever see the planar pair,
    // and the integrated `+0xE8`/`+0xEC` are planar too.
    delta[2] = read_f32(crate::platform::rel(0x80B2_A994));

    let face = call2(FN_80096240, this as u32, (this + 0xAC) as u32) as u8;
    if platform::read_u8(this + 0x348) == face {
        // inferred: the sibling consumes the raw triple and a 512 mode word.
        call3(crate::platform::rel(0x80A0_4940), this as u32, delta.as_mut_ptr() as u32, 0x200);
    } else {
        platform::write_u8(this + 0x348, face);
        platform::write_u8(this + 0x6E0, 1);
    }

    call1(0x8017_0A00, delta.as_mut_ptr() as u32);
    write_f32(this + 0xE8, delta[0] * scale);
    write_f32(this + 0xEC, delta[1] * scale);
    write_f32(this + 0xF0, read_f32(crate::platform::rel(0x80B2_A994)));
    call1(FN_8006CD40, this as u32);
}

// --- 137c.1 `0x80A03C30` `daEnBuku_c` 24-frame stage-effect timer -----------

/// Counts `+0x69C` down and, on the frame it reaches zero, fires one stage
/// effect `32.0` units to the side of the `+0x688`/`+0x68C` anchor and reloads
/// the timer with `24`.
///
/// The countdown is the usual two-load shape: the store only happens while the
/// word is non-zero, and the guard re-reads it, so a wrap cannot skip the body.
/// The side byte `+0x348` indexes the `{32.0f, -32.0f}` table at
/// `0x80B2A9A8`, so the request x is `anchor_x +- 32.0` and y is the raw
/// `+0x68C`. `r6` still holds the literal `24` at the tail branch, so the
/// request carries the same value in its sixth register.
///
/// # Original
/// - Ghidra: `FUN_80a03c30` at `0x80A03C30` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a03c30_FUN_80a03c30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the `daEnBuku_c` actor; `+0x69C` is the timer, `+0x688`/`+0x68C`
///   the effect anchor and `+0x348` the side index.
///
/// # Side effects
/// Writes `+0x69C` and tail-branches to `0x80078470` with
/// `(x, y, *(u32*)0x80429DD0, 3, 1, 24)`.
///
/// # Safety
/// The actor and the pointer at `0x80429DD0` must be live.
///
/// # Confidence
/// high - every operand, both table entries and the six staged registers are
/// literal in the ELF words; the export's `halt_baddata` is only the tail `b`.
pub unsafe fn fn_80a03c30(this: usize) {
    let timer = platform::read_u32(this + 0x69C) as i32;
    if timer != 0 {
        // observed: `addi r4,r4,-1` / `stw r4,0x69C(r3)`.
        platform::write_u32(this + 0x69C, timer.wrapping_sub(1) as u32);
    }
    // observed: the second `lwz`/`cmpwi` pair is a fresh load.
    if platform::read_u32(this + 0x69C) != 0 {
        return;
    }

    let side = platform::read_u8(this + 0x348) as usize;
    let x = read_f32(this + 0x688) + read_f32(crate::platform::rel(W155_F32_80B2A9A8) + side * 4);
    let y = read_f32(this + 0x68C);
    // observed: `stw r6,0x69C(r3)` with `r6 = 0x18`.
    platform::write_u32(this + 0x69C, 24);
    let manager = platform::read_u32(W155_PTR_80429DD0);
    let _ = w155_call_ffuuuu(FN_80078470, x, y, manager, 3, 1, 24);
}
