//! World-map interaction object: pick up, carry and release another actor.
//!
//! # What lives here
//!
//! Seventeen functions of the world-map object that owns an attached actor. The
//! object keeps the attached actor's handle at `+0x1520`; "attached" means the
//! actor's `+0x36C` byte is non-zero and its `+0x368` word points back at the
//! owner. This module is the complete selection cycle:
//!
//! | address | Rust function | role |
//! |---|---|---|
//! | `0x8014E700` | [`da_yoshi_finalize_state_cloud`] | reset the substate and release the secondary target |
//! | `0x8014E760` | [`da_yoshi_set_cloud_state_move`] | enter interaction mode 1 |
//! | `0x8014E9B0` | [`wm_secondary_target`] | resolve the secondary target handle |
//! | `0x8014E9D0` | [`da_yoshi_check_ride_off_able`] | readiness predicate for a new selection |
//! | `0x8014ED00` | [`wm_reset_attachment_phase`] | clear the phase word and notify the state interface |
//! | `0x8014ED50` | [`da_yoshi_execute_state_eat_none`] | re-enable bit `0xB2` when the secondary path is active |
//! | `0x8014ED90` | [`wm_attach_target`] | attach a new actor, detaching the previous one |
//! | `0x8014EEF0` | [`wm_confirm_if_target`] | confirm an actor only if it is the current target |
//! | `0x8014EFB0` | [`wm_commit_target`] | validate, consume and release the attached actor |
//! | `0x8014F160` | [`wm_settle_after_attach`] | post-attach cleanup and retry clamp |
//! | `0x80150020` | [`wm_play_select_sound`] | play the target-dependent selection sound |
//! | `0x80150150` | [`wm_detach_target`] | clear the target and the owner status word |
//! | `0x801501D0` | [`wm_consider_candidate`] | keep the nearest idle candidate within X distance |
//! | `0x801503E0` | [`wm_select_candidate`] | select an explicit candidate when idle |
//! | `0x80150650` | [`wm_retry_exhausted`] | retry/timer exhaustion query |
//! | `0x801506A0` | [`wm_notify_attached`] | notify a target with the `+0x1544` guard |
//! | `0x801507C0` | [`wm_target_accept`] | virtual accept callback used by the commit path |
//!
//! # Original address range
//!
//! `0x8014E4E0..0x80150AB0` (coverage band D, 2,016 bytes of translated
//! functions). Promoted from `src/subsystems/r80140_80180.rs`, which still
//! keeps the lane inventory and the untranslated neighbours.
//!
//! # Why it exists
//!
//! The world map lets the player pick up a nearby actor, carry it, and put it
//! down again. The original object owns that small state machine; splitting it
//! into a semantic module makes the flow readable in one file instead of
//! hiding it among unrelated range translations.
//!
//! ```text
//! wm_consider_candidate ──> wm_select_candidate ──> wm_commit_target
//!                                                       │
//!                                                       v
//!                                                 wm_detach_target
//! wm_attach_target ──> wm_notify_attached          wm_settle_after_attach
//!          │
//!          └──> wm_reset_attachment_phase <── wm_confirm_if_target
//! ```
//!
//! # Object layout used here
//!
//! Offsets are relative to the interaction object unless stated otherwise.
//!
//! | offset | width | meaning | confidence |
//! |---|---|---|---|
//! | `+0x14D8` | word | owner/controller object that receives the `+0x294` status word | inferred |
//! | `+0x14E0` | word | embedded interface; vtable slots `+0x28` and `+0x18` | observed |
//! | `+0x151C` | word | attachment phase/result word | observed |
//! | `+0x1520` | word | attached actor handle (the actor's first word) | observed |
//! | `+0x153C` | byte | mode/state byte; selection is only legal at `0` | inferred |
//! | `+0x1541` | byte | colour/variant byte; `0xFF` means "none" | inferred |
//! | `+0x1544` | word | re-entrancy guard used while notifying | observed |
//! | `+0x1558` | word | best candidate wrapper | observed |
//! | `+0x155C` | float | best candidate X distance | observed |
//! | `+0x1560` | word | candidate sub-kind tag (`0`/`1`) | inferred |
//! | `+0x1564` | word | retry counter | observed |
//! | `+0x1568` | word | secondary retry/timer word | observed |
//!
//! The attached actor uses `+0x36C` as its state byte (`0` idle, `1` attached,
//! `3` consumed) and `+0x368` as the owner back-pointer.
//!
//! # Dependencies
//!
//! [`crate::platform`] - big-endian volatile loads/stores and indirect calls.
//! The Wm actor animation helpers that operate on the same object live in
//! [`crate::game::worldmap`]; this module does not call them directly.
//!
//! # Start here
//!
//! [`wm_consider_candidate`] scores a nearby actor, [`wm_select_candidate`]
//! locks it in, [`wm_commit_target`] consumes it, and [`wm_detach_target`]
//! releases it. [`wm_attach_target`] is the lower-level attach path used by the
//! not-yet-translated caller `0x801502E0`.
//!
//! # Glossary
//!
//! * **actor** - a game object. Its first word is a vtable pointer; `+0x60` is
//!   the virtual base used by the actor system.
//! * **world map (Wm)** - the overworld/level-select map; evidence strings are
//!   prefixed `Wm_`.
//! * **DOL** - the Wii executable container (`sys/main.dol`).
//! * **handle** - here, the actor's first word, which is also its registry key.
//!
//! # Confidence summary
//!
//! Nine bodies are `high`; [`wm_reset_attachment_phase`] is `medium` because
//! Ghidra lost the arguments of its indirect call. The event operand is
//! inferred from both call sites.

pub(crate) use crate::platform;

// ---------------------------------------------------------------------------
// Shared memory and ABI helpers
// ---------------------------------------------------------------------------

/// Reads the 32-bit word at `base + offset`.
#[inline]
pub(crate) unsafe fn read_word(base: usize, offset: usize) -> u32 {
    platform::read_u32(base + offset)
}

/// Writes the 32-bit word `value` at `base + offset`.
#[inline]
pub(crate) unsafe fn write_word(base: usize, offset: usize, value: u32) {
    platform::write_u32(base + offset, value);
}

/// Reads the byte at `base + offset`.
#[inline]
pub(crate) unsafe fn read_byte(base: usize, offset: usize) -> u8 {
    platform::read_u8(base + offset)
}

/// Writes the byte `value` at `base + offset`.
#[inline]
pub(crate) unsafe fn write_byte(base: usize, offset: usize, value: u8) {
    platform::write_u8(base + offset, value);
}

/// Reads a big-endian IEEE-754 single at `base + offset`.
#[inline]
pub(crate) unsafe fn read_f32(base: usize, offset: usize) -> f32 {
    f32::from_bits(platform::read_u32(base + offset))
}

/// Writes a big-endian IEEE-754 single at `base + offset`.
#[inline]
pub(crate) unsafe fn write_f32(base: usize, offset: usize, value: f32) {
    platform::write_u32(base + offset, value.to_bits());
}

/// Calls virtual slot `slot` (a byte offset) with `this = this_arg`.
///
/// `this_arg` starts with the vtable pointer, matching the PowerPC C++ ABI
/// where an object's first word is its vtable.
#[inline]
pub(crate) unsafe fn vcall0(this_arg: usize, slot: usize) -> u32 {
    let vtable = read_word(this_arg, 0) as usize;
    let entry = read_word(vtable, slot) as usize;
    platform::call1(entry, this_arg as u32)
}

/// [`vcall0`] with one integer argument (r4).
#[inline]
pub(crate) unsafe fn vcall1(this_arg: usize, slot: usize, arg: u32) -> u32 {
    let vtable = read_word(this_arg, 0) as usize;
    let entry = read_word(vtable, slot) as usize;
    platform::call2(entry, this_arg as u32, arg)
}

/// Calls a virtual slot of an object whose vtable pointer is a *member* at
/// `object + vtable_field` rather than at offset 0. `this` is still `object`.
///
/// Used for actors: `+0x60` holds the actor virtual base (observed at every
/// `(**(code **)(*(int *)(param_1 + 0x60) + ...))` call site below).
#[inline]
pub(crate) unsafe fn member_vcall0(object: usize, vtable_field: usize, slot: usize) -> u32 {
    let vtable = read_word(object, vtable_field) as usize;
    let entry = read_word(vtable, slot) as usize;
    platform::call1(entry, object as u32)
}

/// [`member_vcall0`] with one integer argument.
#[inline]
pub(crate) unsafe fn member_vcall1(object: usize, vtable_field: usize, slot: usize, a0: u32) -> u32 {
    let vtable = read_word(object, vtable_field) as usize;
    let entry = read_word(vtable, slot) as usize;
    platform::call2(entry, object as u32, a0)
}

// ---------------------------------------------------------------------------
// Field offsets, table addresses and event operands
// ---------------------------------------------------------------------------

/// `0x80162D00`: registry lookup from a 32-bit key to a registered object.
///
/// Bucket `key & 7` of the table at `0x80377A70` (8 bytes per bucket, linked
/// list at `+0`/`+4`) is searched by `0x80162C30`, which compares the key with
/// the first word of the object stored at `entry + 8`. The lookup returns that
/// object, or null. `// observed:` bodies of `80162d00_FUN_80162d00.c` and
/// `80162c30_FUN_80162c30.c`.
pub(crate) const ACTOR_LOOKUP: usize = 0x8016_2D00;

/// Object field `+0x14D8`: pointer to the world-map owner/controller object
/// that receives the `+0x294` status word.
pub(crate) const OWNER: usize = 0x14D8;

/// Object field `+0x14E0`: embedded interface whose vtable is queried with
/// slot `+0x28` (returns an object) and `+0x18` (state-changed event).
pub(crate) const STATE_IFACE: usize = 0x14E0;

/// Object field `+0x1520`: handle of the currently attached actor - the
/// actor's first word, which is also the registry key (`0` = none).
pub(crate) const TARGET_KEY: usize = 0x1520;

/// Object field `+0x1544`: re-entrancy guard set while an attached actor is
/// being notified. It is `0` for all normal work and `1` inside the callback.
pub(crate) const NOTIFY_GUARD: usize = 0x1544;

/// Object field `+0x151C`: attachment phase/result word.
pub(crate) const PHASE: usize = 0x151C;

/// Interface name handed to vtable slot `+0x10` when the caller must be the
/// "current player" variant. `// observed:` `&DAT_80376e88` at the call sites.
pub(crate) const IFACE_NAME_PLAYER: u32 = 0x8037_6E88;

/// Event operand passed to [`wm_reset_attachment_phase`] after a successful
/// commit. `// observed:` `&DAT_80376f08`.
pub(crate) const EVENT_COMMIT: u32 = 0x8037_6F08;

/// Event operand passed after an explicit selection. `// observed:`
/// `&DAT_80376f48` in `FUN_801503e0`.
pub(crate) const EVENT_SELECT: u32 = 0x8037_6F48;

/// `0x8014F630`: refreshes the attachment phase animation after the target key
/// changes. Called by [`wm_attach_target`] with `phase = 0`; the body is
/// float- and `r2`-heavy and is not translated here.
pub(crate) const ATTACH_PHASE_REFRESH: usize = 0x8014_F630;

/// `0x801507C0`: asks the attached actor to accept the owner. Returns non-zero
/// on success, with the same `+0x1544` guard used by [`wm_notify_attached`].
pub(crate) const TARGET_ACCEPT: usize = 0x8015_07C0;

/// `0x80150700`: asks the attached actor to release the owner (no result).
pub(crate) const TARGET_RELEASE: usize = 0x8015_0700;

/// `0x80150020`: plays the pick-up/selected sound, choosing `0x15D` when the
/// target's type id (`+8`) is `0x13`, otherwise `0xC0`.
pub(crate) const PLAY_SELECT_SOUND: usize = 0x8015_0020;

/// Object field `+0x1524`: handle of the secondary target (used by the Yoshi
/// tongue path). `0` means none.
pub(crate) const SECONDARY_TARGET: usize = 0x1524;

/// `0x8004A8C0`: resets the interaction/attachment substate `(this)`; clears
/// the halfword at `+0x100`, status bits `0x4E`/`0x51`, and bit 2 of `+0x30C`.
pub(crate) const FN_8004A8C0: usize = 0x8004_A8C0;

/// `0x80056CB0`: clears one status bit of an actor (`actor`, `bit`).
pub(crate) const FN_80056CB0: usize = 0x8005_6CB0;

/// `0x80056CF0`: tests one status bit of an actor (`actor`, `bit`).
pub(crate) const FN_80056CF0: usize = 0x8005_6CF0;

/// `0x80147250`: sets the mode byte `+0x153C`, forcing `1` when the actor's
/// virtual `+0xE0` predicate returns non-zero.
pub(crate) const FN_80147250: usize = 0x8014_7250;

/// `0x80151C20`: sets status bit `0x7C` on an actor.
pub(crate) const FN_80151C20: usize = 0x8015_1C20;

/// `0x80057E70`: plays a sound by id through the object at `+0xDEC`.
pub(crate) const FN_80057E70: usize = 0x8005_7E70;

/// Candidate wrapper field `+0x4`: the candidate actor object.
pub(crate) const CANDIDATE_ACTOR: usize = 0x4;

// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::player::yoshi::yoshi::*;
