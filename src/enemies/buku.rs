//! `daEnBuku_c`: 14 functions.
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
    platform::in_frame(crate::platform::rel(0x80A0_5AC0u32), || fn_80a05ac0(platform::read_u32(object + 0x30) as usize))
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
    interface_call(first as usize, second, 0x18);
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
    interface_call(first as usize, second, 0x24);
}
