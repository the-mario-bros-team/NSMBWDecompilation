//! Yoshi actor, tongue interaction and state descriptors.
//!
//! # What lives here
//!
//! This is the semantic home for Yoshi-specific gameplay: the `daYoshi_c`
//! actor, its tongue interaction with the world map, and the per-state
//! descriptors registered by the actor initialiser.
//!
//! Seven helper bodies are translated here, all from the `daYoshi_c` band:
//!
//! | address | Rust function | role |
//! |---|---|---|
//! | `0x80152480` | [`da_yoshi_get_tongue_tip_mtx`] | copy the owner's 12-word interaction state block |
//! | `0x80152520` | [`da_yoshi_get_mouth_mtx`] | forward a 0x10-byte query to the owner's virtual `+0x50` slot |
//! | `0x801525A0` | [`da_yoshi_set_star`] | start/stop the secondary target animation and notify the primary target |
//! | `0x80152750` | [`da_yoshi_calc_star_count`] | forward a query to the secondary target's virtual `+0x3EC` slot |
//! | `0x80152880` | [`da_yoshi_set_tongue_hit_effect`] | spawn `Wm_mr_ystonguehit` once and play sound `0x159` |
//! | `0x80154550` | [`s_f_state_virtual_id_da_yoshi_super_id`] | five-level `+0x30` chain walk with tail recursion |
//! | `0x80154630` | [`s_f_state_id_da_yoshi_is_same_name`] | compare the last `':'`-separated name component |
//!
//! # Original address ranges
//!
//! | band | addresses | entries | what it contains |
//! |---|---|---|---|
//! | E | `0x80151320..0x80152CF0` | 20 (18 eligible) | Yoshi tongue interaction (`Wm_mr_ystonguehit`) and small geometry accessors |
//! | F | `0x801533A0..0x80154A70` | 21 (10 eligible) | `daYoshi_c`; the 3,832-byte initialiser `0x80153400` registers 19 `daYoshi_c::StateID_*` descriptors |
//!
//! Both bands belong to the address lane `0x80140000..0x80180000`, documented
//! in `docs/COVERAGE_r80140_80180.md`. The seven bodies below stay inside the
//! low band; the state-descriptor initialiser `0x80153400` is still
//! untranslated.
//!
//! # Why it exists
//!
//! Yoshi is not just another enemy: the tongue is a world-map interaction that
//! has to agree with the pick-up/release object in
//! [`crate::game::interaction`], and the 19 state descriptors are the actor's
//! animation/behaviour table. Grouping that evidence here keeps the actor
//! semantics out of the range-staging file.
//!
//! # Object layout used here
//!
//! Offsets are relative to the `daYoshi_c` object unless stated otherwise.
//!
//! | offset | width | meaning | confidence |
//! |---|---|---|---|
//! | `+0x030` | word | child link used by the chain walk | observed |
//! | `+0x060` | word | actor virtual base (vtable pointer) | observed |
//! | `+0x348` | byte | player/variant selector; `1` flips the tongue effect | observed |
//! | `+0x38C` | byte | "ready" state checked before a notification | inferred |
//! | `+0xDEC` | word | embedded sound/effect interface; slot `+0x24` plays a sound | observed |
//! | `+0x14D8` | word | owner/controller interface; slot `+0x50` fills a state buffer | observed |
//! | `+0x1520` | word | primary target handle used by the registry lookup | observed |
//! | `+0x1524` | word | secondary target handle used by the tongue path | observed |
//! | `+0x17BC` | word | "tongue effect already spawned" latch | observed |
//!
//! # Dependencies
//!
//! [`crate::platform`] for volatile loads/stores and indirect calls. The
//! registry lookup `0x80162D00` is the same function documented in
//! [`crate::game::interaction`]; the remaining callees are called by address
//! because their reconstructed homes are other lanes.
//!
//! # Start here
//!
//! [`da_yoshi_set_tongue_hit_effect`] is the visible tongue effect: one latch, one effect spawn
//! and one sound id. [`s_f_state_virtual_id_da_yoshi_super_id`] is the smallest complete control-flow
//! example of the `+0x30` chain family; compare it with `0x80040720` in
//! [`crate::runtime::cpp`].
//!
//! # Glossary
//!
//! * **actor** - a game object. Its first word is a vtable pointer; `+0x60` is
//!   the virtual base used by the actor system.
//! * **world map (Wm)** - the overworld/level-select map; evidence strings are
//!   prefixed `Wm_`.
//! * **state descriptor** - a small record that names one actor state and its
//!   callbacks; `daYoshi_c` registers 19 of them.
//! * **DOL** - the Wii executable container (`sys/main.dol`).
//!
//! # Confidence summary
//!
//! Six bodies are `high`; [`da_yoshi_set_star`] is `medium` because the owner's
//! virtual `+0x3E0` slot and the `+0x38C` byte are only described by their call
//! shape. All stores and calls are explicit in the evidence.

pub(crate) use crate::game::interaction::wm_secondary_target;
pub(crate) use crate::platform;
pub(crate) use crate::platform::{call1, call2, call3, call5};

// ---------------------------------------------------------------------------
// Cross-lane callees (opaque here)
// ---------------------------------------------------------------------------

/// `0x80162D00`: registry lookup from a 32-bit handle to a live actor.
///
/// The same entry is used as `ACTOR_LOOKUP` in [`crate::game::interaction`].
pub(crate) const ACTOR_LOOKUP: usize = 0x8016_2D00;

/// `0x80145BD0`: changes the actor's long animation: `(actor, mode, anim_id)`.
///
/// `mode == 0` stops the animation; a non-zero `anim_id` selects a new one.
pub(crate) const FN_80145BD0: usize = 0x8014_5BD0;

/// `0x8016C890`: spawns a named effect at a position:
/// `(name, a, b, position, c)`.
pub(crate) const FN_8016C890: usize = 0x8016_C890;

/// `0x800FF680`: asks the owner interface for its 12-word state block:
/// `(out, owner)`.
pub(crate) const FN_800FF680: usize = 0x800F_F680;

/// `0x802E1C40`: C `strrchr` - last occurrence of a byte in a C string.
pub(crate) const FN_802E1C40: usize = 0x802E_1C40;

/// `0x802E1AB4`: C `strcmp` - 0 when two C strings are equal.
pub(crate) const FN_802E1AB4: usize = 0x802E_1AB4;

/// `0x80326780`: the observed string `"Wm_mr_ystonguehit"`.
pub(crate) const S_WM_MR_YSTONGUEHIT: usize = 0x8032_6780;

// ---------------------------------------------------------------------------
// Shared memory and ABI helpers
// ---------------------------------------------------------------------------

/// Reads the big-endian word at `base + offset`.
#[inline]
pub(crate) unsafe fn read_word(base: usize, offset: usize) -> u32 {
    platform::read_u32(base + offset)
}

/// Writes the big-endian word `value` at `base + offset`.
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

/// Calls virtual slot `slot` of an object whose vtable pointer is its first
/// word.
#[inline]
pub(crate) unsafe fn vcall0(this_arg: usize, slot: usize) -> u32 {
    let vtable = read_word(this_arg, 0) as usize;
    let entry = read_word(vtable, slot) as usize;
    call1(entry, this_arg as u32)
}

/// [`vcall0`] with one integer argument.
#[inline]
pub(crate) unsafe fn vcall1(this_arg: usize, slot: usize, arg: u32) -> u32 {
    let vtable = read_word(this_arg, 0) as usize;
    let entry = read_word(vtable, slot) as usize;
    call2(entry, this_arg as u32, arg)
}

/// Calls virtual slot `slot` of the actor virtual base stored at
/// `object + field`, with one integer argument.
#[inline]
pub(crate) unsafe fn member_vcall1(object: usize, field: usize, slot: usize, arg: u32) -> u32 {
    let vtable = read_word(object, field) as usize;
    let entry = read_word(vtable, slot) as usize;
    call2(entry, object as u32, arg)
}

// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::player::yoshi::yoshi::*;
