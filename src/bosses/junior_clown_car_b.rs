//! `daJrClownB_c`: 50 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Rec80699a30Candidate, Rec80699fe0Component, Rec80699fe0State, Rec8069a370StateInterface, Rec8069a6e0Point, Rec8069d990Current, RecDaJrClownBExecuteStateAlignMoveCarried, RecJuniorClownCarBSlot2dc, RecJuniorClownCarBSlot3b4};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnJrClownBase, DaJrClownB};
use crate::bosses::boss::actor_method;
use crate::game::bases::*;


/// Initialises a `0xDE8`-byte object in place and installs `0x807F1450`.
///
/// # Original
/// `FUN_806992E0`, `0x806992e0`, 60 bytes,
/// `work/ghidra/rel-d_basesNP/export/806992e0_FUN_806992e0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - writable object storage allocated by [`da_jr_clown_b_c_class_init`].
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls the actor base constructor `0x800A2D20` and writes the vtable
/// `0x807F1450` at `+0x60`.
///
/// # Safety
/// `actor` must point to a whole writable object.
///
/// # Confidence
/// high - the body is one base call and one vtable store; the class name is
/// `// unknown:`.
pub unsafe fn da_jr_clown_b_da_jr_clown_b_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x800A2D20.
    abi_call1!(0x800A_2D20, actor);
    platform::write_u32(actor + DaJrClownB::OFFSET_VPTR, crate::platform::rel(0x807F_1450));
    actor
}

// ---------------------------------------------------------------------------
// Wave 119: `koopa_clown` actor state helpers (0x8069A140..0x8069A940)
// ---------------------------------------------------------------------------
//
// This group shares the `+0x60` class vtable, the `+0x544` model block, the
// `+0x540` resource container and the `+0x360` state word of the actor built by
// [`da_jr_clown_c_da_jr_clown_c_c`] (the `0xEB0`-byte `koopa_clown` object, vtable `0x807F1B38`).
// The vtable slots used here are `+0x2DC` / `+0x3B4` (return the player-like
// object that owns the interface at `+0x5F8`), `+0xD4` (enter a state
// descriptor) and `+0x378` (set the "something alive" switch).

/// Tests whether the actor has dropped below its configured height.
///
/// `+0x754` holds the reference height and `DAT_807CA0B8` is the allowed drop;
/// the actor's world Y is `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_8069a140` at `0x8069A140` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a140_FUN_8069a140.c`
///
/// # Arguments
/// * `actor` - live actor; Y at `+0xB0`, limit at `+0x754`.
///
/// # Returns
/// `true` when `+0xB0 < +0x754 - DAT_807CA0B8`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor + 0xB0` and `actor + 0x754` must be readable floats.
///
/// # Confidence
/// high - the comparison, both field offsets and the constant are literal.
pub unsafe fn is_pos_y_below_init_y_minus_807ca0b8_8069a140(actor: usize) -> bool {
    DBaseActor::at(actor as usize).pos().y()
        < DEnJrClownBase::at(actor).init_y() - platform::read_f32(crate::platform::rel(0x807C_A0B8))
}

/// Re-enters the state `0x8082B5F0` while the actor is outside its X window.
///
/// The gate is [`test_x_outside_range_80699f80`], which compares `+0xAC` with the two bound floats
/// at `+0xD98` and `+0xD94`. Only when the actor is outside them does the class
/// vtable slot `+0xD4` receive the state descriptor `0x8082B5F0`.
///
/// # Original
/// - Ghidra: `FUN_8069a230` at `0x8069A230` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a230_FUN_8069a230.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`.
///
/// # Returns
/// The gate answer: `true` when the actor left the window (the same value the
/// body returns after the possible transition).
///
/// # Side effects
/// One state transition through the virtual slot `+0xD4`.
///
/// # Safety
/// `actor` must be live and the vtable slot must hold a valid code pointer.
///
/// # Confidence
/// medium - the guard and the descriptor are literal; `FUN_80699f80` is printed
/// with an empty argument list, so passing the actor is inferred from the ABI
/// (its own export takes `param_1`).
pub unsafe fn reenter_state_outside_window_8069a230(actor: usize) -> bool {
    // inferred: `FUN_80699f80` compares `+0xAC` with `+0xD98` and `+0xD94`;
    // Ghidra prints no argument because the callee has no prototype.
    let outside = abi_call1!(crate::platform::rel(0x8069_9F80), actor) != 0;
    if outside {
        abi_call2!(
            actor_method(actor, 0xD4),
            actor,
            crate::platform::rel(0x8082_B5F0u32)
        );
    }
    outside
}

/// Selects one of two constant words from the interface query at `+0x14`.
///
/// The class slot `+0x3B4` returns the player-like object; its interface at
/// `+0x5F8` answers slot `+0x14`, and the answer picks `0x807F13E4` over the
/// default `0x807F13E0`. Both constants are small data words, not floats.
///
/// # Original
/// - Ghidra: `FUN_8069a290` at `0x8069A290` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a290_FUN_8069a290.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`.
///
/// # Returns
/// `DAT_807F13E4` when the query is non-zero, otherwise `DAT_807F13E0`.
///
/// # Side effects
/// Two virtual calls; no stores.
///
/// # Safety
/// The class slot and the returned object's `+0x5F8` interface must be valid.
///
/// # Confidence
/// medium - every slot and both constants are literal; the meaning of the
/// interface query and of the two words is `// unknown:`.
pub unsafe fn select_constant_word_8069a290(actor: usize) -> u32 {
    let vtable = platform::read_u32(actor + DaJrClownB::OFFSET_VPTR) as usize;
    // observed: the export prints no receiver for either call; `r3` carries the
    // actor into the first and the interface pointer into the second.
    let holder = abi_call1!(platform::read_u32(vtable + 0x3B4) as usize, actor) as usize;
    let interface = RecJuniorClownCarBSlot3b4::at(holder).unk_5f8() as usize;
    let answer = abi_call1!(object_method(interface, 0x14), interface);
    if answer != 0 {
        platform::read_u32(crate::platform::rel(0x807F_13E4))
    } else {
        platform::read_u32(crate::platform::rel(0x807F_13E0))
    }
}

/// Selects one of two constant floats from the interface query at `+0x14`.
///
/// The body mirrors [`select_constant_word_8069a290`], but the two constants `0x807F13F0` and
/// `0x807F13F4` are single-precision values and the Ghidra signature returns
/// `double` only because the prototype is missing.
///
/// # Original
/// - Ghidra: `FUN_8069a300` at `0x8069A300` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a300_FUN_8069a300.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`.
///
/// # Returns
/// `DAT_807F13F4` when the query is non-zero, otherwise `DAT_807F13F0`.
///
/// # Side effects
/// Two virtual calls; no stores.
///
/// # Safety
/// The class slot and the `+0x5F8` interface must be valid.
///
/// # Confidence
/// medium - the two loads and the branch are literal; the slot semantics are
/// `// unknown:`.
pub unsafe fn select_constant_float_8069a300(actor: usize) -> f32 {
    let holder = abi_call1!(actor_method(actor, 0x3B4), actor) as usize;
    let interface = RecJuniorClownCarBSlot3b4::at(holder).unk_5f8() as usize;
    let answer = abi_call1!(object_method(interface, 0x14), interface);
    if answer != 0 {
        platform::read_f32(crate::platform::rel(0x807F_13F4))
    } else {
        platform::read_f32(crate::platform::rel(0x807F_13F0))
    }
}

/// Latches a per-player value once and enters the state `0x8082B6B0`.
///
/// The one-shot word is `+0xDB8`: when zero, the body enters the state, picks
/// `DAT_807F13E8` or `DAT_807F13EC` from the player query, releases the
/// `+0x394` interface through its slot `+0x1C` and returns `1`. A non-zero
/// `+0xDB8` means "already done" and returns `0`.
///
/// # Original
/// - Ghidra: `FUN_8069a370` at `0x8069A370` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a370_FUN_8069a370.c`
///
/// # Arguments
/// * `actor` - live actor; latch `+0xDB8`, class vtable `+0x60`, interface
///   `+0x394`.
///
/// # Returns
/// `1` when the latch was empty and the state was entered, otherwise `0`.
///
/// # Side effects
/// Writes `+0xDB8`, enters a state and calls the interface slot `+0x1C`.
///
/// # Safety
/// Both vtables must be valid and `actor + 0xDB8` writable.
///
/// # Confidence
/// medium - the guard, the two constants and the calls are literal; the two
/// words' meaning and the interface's identity are `// unknown:`.
pub unsafe fn latch_player_value_8069a370(actor: usize) -> u32 {
    if DaJrClownB::at(actor).unk_db8() == 0 {
        let vtable = platform::read_u32(actor + DaJrClownB::OFFSET_VPTR) as usize;
        abi_call2!(
            platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
            actor,
            crate::platform::rel(0x8082_B6B0u32)
        );
        let holder = abi_call1!(platform::read_u32(vtable + 0x3B4) as usize, actor) as usize;
        let interface = RecJuniorClownCarBSlot3b4::at(holder).unk_5f8() as usize;
        let answer = abi_call1!(object_method(interface, 0x14), interface);
        if answer == 0 {
            DaJrClownB::at(actor).set_unk_db8(platform::read_u32(crate::platform::rel(0x807F_13E8)));
        } else {
            DaJrClownB::at(actor).set_unk_db8(platform::read_u32(crate::platform::rel(0x807F_13EC)));
        }
        let state_interface = platform::read_u32(actor + DActorMultiState::OFFSET_STATE_MGR) as usize;
        abi_call1!(
            Rec8069a370StateInterface::at(state_interface).unk_1c() as usize,
            actor + DActorMultiState::OFFSET_STATE_MGR
        );
        1
    } else {
        0
    }
}

/// Binds a named pane and writes the same count into two animation blocks.
///
/// `0x8023A200` looks the pane `0x807F142C` up in the container at `+0x540`; the
/// handle is stored at `+0x5E8` and bound to the clip block at `+0x5EC`, whose
/// frame is set to the count. The second block at `+0x61C` gets the same count
/// with a floor of one.
///
/// # Original
/// - Ghidra: `FUN_8069a430` at `0x8069A430` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a430_FUN_8069a430.c`
///
/// # Arguments
/// * `actor` - live actor; container `+0x540`, model `+0x544`, clip blocks
///   `+0x5EC` and `+0x61C`.
/// * `count` - number of frames/items written to both blocks.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores `+0x5E8`, binds the clip and sets two animation times.
///
/// # Safety
/// The container and both animation blocks must be initialised NW4R objects;
/// the pane name must exist in the container.
///
/// # Confidence
/// medium - every call, offset and constant is literal; the pane name itself and
/// the role of the second block are `// inferred:` from the identical sequence
/// in [`load_koopa_clown_model_8069dce0`].
pub unsafe fn bind_tex_pat_anim_8069a430(actor: usize, mut count: u32) {
    let pane = abi_call2!(0x8023_A200, actor + DEnJrClownBase::OFFSET_RES_FILE, crate::platform::rel(0x807F_142Cu32));
    DEnJrClownBase::at(actor).set_unk_5e8(pane);

    let mut binding = crate::platform::GuestLocal::new( [pane]);
    abi_call5!(
        0x8016_6BD0,
        actor + DEnJrClownBase::OFFSET_TEX_PAT_ANIM,
        actor + DEnJrClownBase::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        0,
        1
    );

    // observed: the CONCAT44(0x43300000, count ^ 0x80000000) block with the
    // bias `0x807CA0B0` is Ghidra's signed word-to-float widening.
    call_f32_u32x2(0x8016_6EF0, count as i32 as f32, (actor + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32, 0);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_A08C)),
        (actor + DEnJrClownBase::OFFSET_TEX_PAT_ANIM) as u32,
        0,
    );

    if count == 0 {
        count = 1;
    }
    call_f32_u32(
        0x8016_8FE0,
        count as i32 as f32,
        (actor + DEnJrClownBase::OFFSET_ANIM) as u32,
    );
    call_f32_u32(
        0x8016_80E0,
        platform::read_f32(crate::platform::rel(0x807C_A08C)),
        (actor + DEnJrClownBase::OFFSET_ANIM) as u32,
    );
}

/// Tests whether a player slot is active and answers "no" to query `0x4F`.
///
/// The global mask `0x80429CA8` holds one bit per active player slot. When the
/// bit is set, the player object from `0x8005F900` is asked the tag query
/// `0x80056CF0(player, 0x4F)`; the result is `1` only when that query returns
/// zero.
///
/// # Original
/// - Ghidra: `FUN_8069a680` at `0x8069A680` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a680_FUN_8069a680.c`
///
/// # Arguments
/// * `_owner` - unused by the body; kept because call sites pass it in `r3`.
/// * `player` - player slot index, masked to eight bits.
///
/// # Returns
/// `1` when the slot is active and the query is zero, otherwise `0`.
///
/// # Side effects
/// Two main.dol calls; no stores.
///
/// # Safety
/// The player table must be initialised; `0x80056CF0` must accept a null player.
///
/// # Confidence
/// medium - the mask, the shift and the query tag are literal; the meaning of
/// tag `0x4F` is `// unknown:`.
pub unsafe fn test_player_slot_active_8069a680(_owner: usize, player: u32) -> u32 {
    // observed 0x8069A694 `rlwinm r0,r4,0,24,31` then 0x8069A698 `slw r0,r3,r0`
    // with r3 = 1: the hardware masks the shift count to 5 bits.
    if (platform::read_u8(0x8042_9CA8) as u32 & (1u32 << ((player & 0xFF) & 31))) != 0 {
        let object = abi_call1!(0x8005_F900, player);
        let answer = abi_call2!(0x8005_6CF0, object, 0x4F);
        if answer == 0 {
            return 1;
        }
    }
    0
}

/// Picks a count from two player queries or from the remaining `+0xDDC` ratio.
///
/// Slot `+0xC` returning non-zero selects `DAT_807F13C8`; otherwise slot `+0x10`
/// returning non-zero selects `DAT_807F13CC`; otherwise the body blends the two
/// words `DAT_807F13D0` and `DAT_807F13D4` by
/// `(DAT_807CA0A4 - +0xDDC) / DAT_807CA0A4`, truncating to `int`.
///
/// # Original
/// - Ghidra: `FUN_8069a7d0` at `0x8069A7D0` (276 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a7d0_FUN_8069a7d0.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, countdown `+0xDDC`.
///
/// # Returns
/// One of the two literals, or the blended count.
///
/// # Side effects
/// Up to four virtual calls; no stores.
///
/// # Safety
/// The class slot and the `+0x5F8` interface must be valid.
///
/// # Confidence
/// medium - the branches, the bias arithmetic and the truncation are literal;
/// the three constants are `// unknown:` role-wise.
pub unsafe fn pick_count_from_queries_8069a7d0(actor: usize) -> i32 {
    let vtable = platform::read_u32(actor + DaJrClownB::OFFSET_VPTR) as usize;
    let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
    let interface = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    if abi_call1!(object_method(interface, 0x0C), interface) != 0 {
        return platform::read_i32(crate::platform::rel(0x807F_13C8));
    }

    let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
    let interface = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    if abi_call1!(object_method(interface, 0x10), interface) != 0 {
        return platform::read_i32(crate::platform::rel(0x807F_13CC));
    }

    // observed: the second `CONCAT44` block widens `(DAT_807F13D4 -
    // DAT_807F13D0)` as a signed word; the subtraction happens in 32 bits.
    let low = platform::read_i32(crate::platform::rel(0x807F_13D0)) as f32;
    let span = platform::read_i32(crate::platform::rel(0x807F_13D4))
        .wrapping_sub(platform::read_i32(crate::platform::rel(0x807F_13D0))) as f32;
    let scale = platform::read_f32(crate::platform::rel(0x807C_A0A4));
    let ratio = (scale - DaJrClownB::at(actor).remaining()) / scale;
    (low + ratio * span) as i32
}

/// Reports whether the word at `+0xDBC` is zero.
///
/// The C computes `(-value & !value) >> 31`, whose sign bit is set exactly when
/// `value` is zero.
///
/// # Original
/// - Ghidra: `FUN_8069a8f0` at `0x8069A8F0` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a8f0_FUN_8069a8f0.c`
///
/// # Arguments
/// * `actor` - live actor; word at `+0xDBC`.
///
/// # Returns
/// `1` when `+0xDBC == 0`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor + 0xDBC` must be readable.
///
/// # Confidence
/// high - the arithmetic is a literal zero test.
pub unsafe fn is_field_dbc_positive_8069a8f0(actor: usize) -> u32 {
    let value = DaJrClownB::at(actor).unk_dbc();
    (value.wrapping_neg() & !value) >> 31
}

/// Counts the `+0xDDC` field down to zero.
///
/// # Original
/// - Ghidra: `FUN_8069a910` at `0x8069A910` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a910_FUN_8069a910.c`
///
/// # Arguments
/// * `actor` - live actor; countdown at `+0xDDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xDDC`.
///
/// # Safety
/// `actor + 0xDDC` must be writable.
///
/// # Confidence
/// high - the subtraction, the floor and the store are literal.
pub unsafe fn count_down_remaining_8069a910(actor: usize) {
    let mut left = DaJrClownB::at(actor).remaining() - platform::read_f32(crate::platform::rel(0x807F_1400));
    if left < platform::read_f32(crate::platform::rel(0x807C_A08C)) {
        left = platform::read_f32(crate::platform::rel(0x807C_A08C));
    }
    DaJrClownB::at(actor).set_remaining(left);
}

/// Enters the state `0x80357E9C` and stores the player's character scaling.
///
/// The player index `slot` selects a signed byte from the main.dol character
/// table `0x8042C1A0`. That byte is stored (scaled by `DAT_807F1354`) into the
/// halfword `+0xD78` and, scaled by `DAT_807F1350`, into the float `+0xE8`.
///
/// # Original
/// - Ghidra: `FUN_8069a940` at `0x8069A940` (180 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a940_FUN_8069a940.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, outputs `+0xD78` and `+0xE8`.
/// * `slot` - index into the character table (a player slot).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One state transition, two scaling stores and one unknown main.dol call.
///
/// # Safety
/// `slot` must be a valid player index and the vtable slot must be a code
/// pointer.
///
/// # Confidence
/// medium - both stores and the table read are literal; the first call is
/// printed with no arguments and `0x80C30B10` is unresolved, so it is called as
/// a no-argument routine (`// unknown:`).
pub unsafe fn enter_state_set_directed_speed_8069a940(actor: usize, slot: usize) {
    let vtable = platform::read_u32(actor + DaJrClownB::OFFSET_VPTR) as usize;
    let returned = abi_call1!(platform::read_u32(vtable + 0x3B4) as usize, actor);
    // unknown: the export prints `func_0x80c30b10()` with no arguments; only
    // the address survives.
    platform::call1(crate::platform::rel(0x80C3_0B10), returned); // observed: r3 is the virtual call's result
    abi_call2!(
        platform::read_u32(vtable + vslot::D_ACTOR_HAND_OFF_TO_MEMBER) as usize,
        actor,
        0x8035_7E9C
    );

    let character = platform::read_u8(0x8042_C1A0 + slot) as i8;
    // observed 0x8069A9B0 `lha r0,0x14(r3)` (0x807F1354 = 0x10000078, so the
    // halfword is 0x1000), `0x8069A9BC mullw r0,r6,r0`, `sth r0,0xd78` - an
    // integer step, not a float product.
    let step = platform::read_u16(crate::platform::rel(0x807F_1354)) as i16 as i32;
    DaJrClownB::at(actor).set_unk_d78((character as i32).wrapping_mul(step) as u16);
    DBaseActor::at(actor).speed().set_x((character as f32) * platform::read_f32(crate::platform::rel(0x807F_1350)));
}

// ---------------------------------------------------------------------------
// Wave 119: `koopa_clown` per-frame transitions (0x8069B200..0x8069BCE0)
// ---------------------------------------------------------------------------

/// Refreshes the "alive" switch and the follow value, then arms state `1`.
///
/// The player query selects the argument of the class slot `+0x378`; the word
/// at `+0xD10` (when non-negative) is copied to the player object's `+0x7A4`;
/// the countdown `+0xDDC` is capped at `DAT_807CA0A4` while the player query is
/// non-zero. The body finishes by writing `+0x360 = 1`.
///
/// # Original
/// - Ghidra: `FUN_8069b200` at `0x8069B200` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069b200_FUN_8069b200.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, follow value `+0xD10`,
///   countdown `+0xDDC`, state `+0x360`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Four virtual calls, one player store and two actor stores.
///
/// # Safety
/// The class vtable and the player object's `+0x5F8` interface must be valid.
///
/// # Confidence
/// medium - the guards and stores are literal; `0x800A4D70` and the `+0x378`
/// slot's meaning are `// unknown:`.
pub unsafe fn da_jr_clown_b_initialize_state_move(actor: usize) {
    let vtable = platform::read_u32(actor + DaJrClownB::OFFSET_VPTR) as usize;
    let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
    let interface = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    let alive = abi_call1!(object_method(interface, 0x14), interface);
    if alive == 0 {
        abi_call2!(platform::read_u32(vtable + 0x378) as usize, actor, 0);
    } else {
        abi_call2!(platform::read_u32(vtable + 0x378) as usize, actor, 1);
    }

    // unknown: 0x800A4D70 is a main.dol actor helper with one argument.
    abi_call1!(0x800A_4D70, actor);

    let follow = DEnJrClownBase::at(actor).unk_d10();
    if follow >= 0 {
        let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
        RecJuniorClownCarBSlot2dc::at(holder).set_unk_7a4(follow);
    }

    let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
    let interface = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    if abi_call1!(object_method(interface, 0x14), interface) != 0
        && platform::read_f32(crate::platform::rel(0x807C_A0A4)) < DaJrClownB::at(actor).remaining()
    {
        DaJrClownB::at(actor).set_remaining(platform::read_f32(crate::platform::rel(0x807C_A0A4)));
    }

    DActor::at(actor).set_action_state(1);
}

/// Re-arms the "alive" switch, latches `+0xDB8` and reloads the `+0x500` timer.
///
/// This is the sibling of [`da_jr_clown_b_initialize_state_move`] used by the second spawn path: it sets
/// the class slot `+0x378` from the player query, stores `DAT_807F13E8` or
/// `DAT_807F13EC` at `+0xDB8`, copies [`select_constant_word_8069a290`] into the halfword
/// `+0x500` and writes `+0x360 = 1`.
///
/// # Original
/// - Ghidra: `FUN_8069b650` at `0x8069B650` (240 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069b650_FUN_8069b650.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, latch `+0xDB8`, timer `+0x500`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three virtual calls, the `select_constant_word_8069a290` timer query and three stores.
///
/// # Safety
/// The class vtable and the `+0x5F8` interface must be valid.
///
/// # Confidence
/// medium - the branches and stores are literal; the two state constants and
/// the `+0x378` slot are `// unknown:` role-wise.
pub unsafe fn da_jr_clown_b_initialize_state_align_move(actor: usize) {
    let vtable = platform::read_u32(actor + DaJrClownB::OFFSET_VPTR) as usize;
    let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
    let interface = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    let alive = abi_call1!(object_method(interface, 0x14), interface);
    if alive == 0 {
        abi_call2!(platform::read_u32(vtable + 0x378) as usize, actor, 0);
    } else {
        abi_call2!(platform::read_u32(vtable + 0x378) as usize, actor, 1);
    }

    let holder = abi_call1!(platform::read_u32(vtable + 0x3B4) as usize, actor) as usize;
    let interface = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    let answer = abi_call1!(object_method(interface, 0x14), interface);
    if answer == 0 {
        DaJrClownB::at(actor).set_unk_db8(platform::read_u32(crate::platform::rel(0x807F_13E8)));
    } else {
        DaJrClownB::at(actor).set_unk_db8(platform::read_u32(crate::platform::rel(0x807F_13EC)));
    }

    DEn::at(actor).set_timer_0(platform::in_frame(crate::platform::rel(0x8069_A290u32), || select_constant_word_8069a290(actor)) as u16);
    DActor::at(actor).set_action_state(1);
}

/// Re-selects the action from the player state and reloads the `+0x500` timer.
///
/// The body stores `0x80699FE0`'s answer at `+0xDCC` (or `1` when the player
/// interface answers slot `+0xC`), then either copies [`pick_count_from_queries_8069a7d0`] into
/// `+0x500` or, when [`is_pos_y_below_init_y_minus_807ca0b8_8069a140`] fires, clears `+0xDCC` and loads the
/// constant `DAT_807F13DC`. A one-shot byte `+0xDD8` then forces the timer to
/// `0x14`.
///
/// # Original
/// - Ghidra: `FUN_8069bce0` at `0x8069BCE0` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069bce0_FUN_8069bce0.c`
///
/// # Arguments
/// * `actor` - live actor; class vtable `+0x60`, mode `+0xDCC`, timer `+0x500`,
///   one-shot byte `+0xDD8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three direct virtual calls, the `is_pos_y_below_init_y_minus_807ca0b8_8069a140`/`pick_count_from_queries_8069a7d0` helpers and four
/// stores.
///
/// # Safety
/// The class vtable and the `+0x5F8` interface must be valid; the one-shot byte
/// must be writable.
///
/// # Confidence
/// medium - the branches, calls and stores are literal; the mode word's meaning
/// is `// unknown:`.
pub unsafe fn da_jr_clown_b_initialize_state_escape_move(actor: usize) {
    let vtable = platform::read_u32(actor + DaJrClownB::OFFSET_VPTR) as usize;
    let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
    let interface = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    let alive = abi_call1!(object_method(interface, 0x14), interface);
    if alive == 0 {
        abi_call2!(platform::read_u32(vtable + 0x378) as usize, actor, 0);
    } else {
        abi_call2!(platform::read_u32(vtable + 0x378) as usize, actor, 1);
    }

    // unknown: 0x80699FE0 is the sibling spawn-delay calculator; it takes the
    // actor in `r3` and is not translated in this lane.
    DaJrClownB::at(actor).set_escape_mode((abi_call1!(crate::platform::rel(0x8069_9FE0), actor)) as i32);

    let holder = abi_call1!(platform::read_u32(vtable + 0x2DC) as usize, actor) as usize;
    let interface = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    if abi_call1!(object_method(interface, 0x0C), interface) != 0 {
        DaJrClownB::at(actor).set_escape_mode(1);
    }

    if !is_pos_y_below_init_y_minus_807ca0b8_8069a140(actor) {
        DEn::at(actor).set_timer_0(platform::in_frame(crate::platform::rel(0x8069_A7D0u32), || pick_count_from_queries_8069a7d0(actor)) as u16);
    } else {
        DaJrClownB::at(actor).set_escape_mode(0);
        DEn::at(actor).set_timer_0(platform::read_u32(crate::platform::rel(0x807F_13DC)) as u16);
    }

    if DaJrClownB::at(actor).unk_dd8() != 0 {
        DEn::at(actor).set_timer_0(0x14);
        DaJrClownB::at(actor).set_unk_dd8(0);
    }

    DActor::at(actor).set_action_state(1);
}

/// Two-state update for the carried-object actor.
///
/// # Original
/// - Ghidra: `FUN_8069B750` at `0x8069B750` (1424 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069b750_FUN_8069b750.c`
///
/// # Arguments
/// * `this` - the carrying actor: state at `+0x360`, carried object at `+0xDAC`,
///   action timer at `+0x500`, hit flags at `+0xD31..+0xD34`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns or re-arms the carried object through `0x80699A30`, copies the
/// character byte into the owner's `+0x7A4`, sets one of four direction bytes
/// from the height/scale probes, and runs the shared tail (three class slots,
/// `0x800A4E90`, `0x8006CD90`, `0x8006CDE0`, `0x800955F0`, two
/// `0x8015F470` transform writes, three clamps and `0x80699E30`/`0x800A4480`/
/// `0x8069A230`).
///
/// # Safety
/// `this` must be a live actor with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - every state store, message cell and virtual slot is literal; the
/// second `0x806A3D60` call has no printed argument, so the still-live return of
/// `0x80699A30` in `r3` is passed through.
pub unsafe fn da_jr_clown_b_execute_state_align_move(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A08C)); // 0.0

    vmethod0(this + DEnJrClownBase::OFFSET_MODEL, 0x1C);

    // observed: the export's `(double)` casts hide two float-returning slots.
    let owner = actor_method0(this, 0x2DC) as usize;
    let probe = RecJuniorClownCarBSlot2dc::at(owner).unk_5f8() as usize;
    let mut visible = vmethod0(probe, 0x0C) != 0;
    if !visible {
        let probe = RecJuniorClownCarBSlot2dc::at(owner).unk_5f8() as usize;
        visible = vmethod0(probe, 0x10) != 0;
    }
    if visible {
        actor_method0(this, 0x380);
    }

    let state = DActor::at(this as usize).action_state();
    if state == 1 {
        let carried = abi_call1!(crate::platform::rel(0x8069_9A30), this);
        DaJrClownB::at(this).set_unk_dac(carried);
        if carried == 0 {
            actor_method1(this, 0xD4, crate::platform::rel(0x8082_B5AC));
        } else {
            DActor::at(this).set_action_state(DActor::at(this).action_state().wrapping_add(1));
            // observed: +0x738 object, its +0x60 vtable, slot +0x6C returns the
            // character byte pointer.
            let reader =
                RecDaJrClownBExecuteStateAlignMoveCarried::at(carried as usize).unk_738() as usize;
            let byte_ptr = actor_method0(reader, 0x6C) as usize;
            let character = platform::read_u8(byte_ptr);
            let target = actor_method0(this, 0x2DC) as usize;
            RecJuniorClownCarBSlot2dc::at(target).set_unk_7a4(character as i8 as i32);
        }
    } else if state == 2 {
        let mut probe = true;
        if DEn::at(this as usize).timer_0() == 0 {
            let timer = abi_call1!(crate::platform::rel(0x8069_A290), this);
            DEn::at(this as usize).set_timer_0(timer as u16);
            let armed = abi_call2!(crate::platform::rel(0x8069_9940), this, DaJrClownB::at(this).unk_dac()) != 0
                && abi_call1!(crate::platform::rel(0x806A_3D60), DaJrClownB::at(this).unk_dac()) != 0;
            if armed {
                let owner = actor_method0(this, 0x2DC) as usize;
                let sub = RecJuniorClownCarBSlot2dc::at(owner).unk_5f8() as usize;
                if vmethod0(sub, 0x0C) == 0 {
                    abi_call1!(crate::platform::rel(0x8069_A370), this);
                } else {
                    actor_method1(this, 0xD4, crate::platform::rel(0x8082_B6F0));
                }
                // observed: both arms reconverge on LAB_8069bb5c below.
                probe = false;
            } else {
                let retry = abi_call1!(crate::platform::rel(0x8069_9A30), this);
                DaJrClownB::at(this).set_unk_dac(retry);
                let ok = retry != 0 && abi_call1!(crate::platform::rel(0x806A_3D60), retry) != 0;
                if ok {
                    let carried = DaJrClownB::at(this).unk_dac() as usize;
                    let reader = ptr_at(carried + 0x738);
                    let byte_ptr = actor_method0(reader, 0x6C) as usize;
                    let character = platform::read_u8(byte_ptr);
                    let target = actor_method0(this, 0x2DC) as usize;
                    RecJuniorClownCarBSlot2dc::at(target).set_unk_7a4(character as i8 as i32);
                } else {
                    actor_method1(this, 0xD4, crate::platform::rel(0x8082_B5AC));
                    probe = false;
                }
            }
        }

        if probe {
            // observed: the height probe and the four direction bytes run after
            // the timer block whenever the state stays 2.
            let carried = DaJrClownB::at(this).unk_dac() as usize;
            let target_y = RecDaJrClownBExecuteStateAlignMoveCarried::at(carried).unk_b0();
            let self_y = DBaseActor::at(this as usize).pos().y();
            let delta_x = RecDaJrClownBExecuteStateAlignMoveCarried::at(carried).unk_ac() - DBaseActor::at(this as usize).pos().x();
            let reach = actor_method0_f32(this, 0x314);
            let mut side = -1i32;
            if abi_call1!(crate::platform::rel(0x8069_A8F0), this) == 0 {
                let mut span = delta_x;
                if !(span > zero) {
                    span = -span;
                }
                if !(span < reach)
                    || !(DaJrClownB::at(this).mid_min() < DBaseActor::at(this as usize).pos().x())
                    || !(DBaseActor::at(this as usize).pos().x() < DaJrClownB::at(this).mid_max())
                {
                    let mut magnitude = delta_x;
                    if !(delta_x > zero) {
                        magnitude = -delta_x;
                    }
                    if platform::read_f32(crate::platform::rel(0x807F_1390)) < magnitude {
                        side = if delta_x < zero { 1 } else { 0 };
                    }
                } else if !(delta_x < zero) {
                    side = 1;
                } else {
                    side = 0;
                }
            } else if !(DaJrClownB::at(this).saved_speed_x() < zero) {
                side = 1;
            } else {
                side = 0;
            }
            if side == 1 {
                DaJrClownB::at(this).set_unk_d31(1);
            } else if side == 0 {
                DaJrClownB::at(this).set_unk_d32(1);
            }

            if !(target_y - self_y < zero) {
                DaJrClownB::at(this).set_unk_d33(1);
            } else {
                DaJrClownB::at(this).set_unk_d34(1);
            }

            if actor_method0(this, 0x3A0) != 0 {
                DActor::at(this as usize).set_action_state(1);
            }
        }
    }

    // LAB_8069bb5c: shared tail.
    abi_call1!(0x800A_4E90, this);
    actor_method0(this, 0x33C);
    actor_method0(this, 0x340);
    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    let first = actor_method0_f32(this, 0x350);
    let second = actor_method0_f32(this, 0x34C);
    call_f32x2_u32(0x8015_F470, second, first, (this + DBaseActor::OFFSET_GRAVITY) as u32);
    let third = actor_method0_f32(this, 0x358);
    let fourth = actor_method0_f32(this, 0x354);
    call_f32x2_u32(0x8015_F470, fourth, third, (this + DBaseActor::OFFSET_ACCEL) as u32);
    actor_method0(this, 0x344);

    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0
        && DBaseActor::at(this as usize).speed().y() < zero
    {
        DBaseActor::at(this as usize).speed().set_y(zero);
    }
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0) != 0
        && zero < DBaseActor::at(this as usize).speed().y()
    {
        DBaseActor::at(this as usize).speed().set_y(zero);
    }
    abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);

    abi_call1!(crate::platform::rel(0x8069_9E30), this);
    let angle = actor_method0(this, 0x374) as u16 as i16;
    abi_call2!(0x800A_4480, this, angle as i32);
    abi_call1!(crate::platform::rel(0x8069_A230), this);
}

/// Converts a 2D launch velocity into per-axis rates and raises two events.
///
/// The body divides the two velocity lanes by the `+0x35C` virtual twice,
/// derives the magnitude through `0x802BE470`, queries the `+0x2DC` object's
/// `+0x5F8` probe (two slots), optionally runs the `+0x37C` virtual, and then
/// raises the `0x4EA` effect above 5.0 and arms the `+0xDBC` record above 2.5.
///
/// # Original
/// - Ghidra: `FUN_8069ab00` at `0x8069AB00` (408 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069ab00_FUN_8069ab00.c`
///
/// # Arguments
/// * `this` - actor: class vtable `+0x60`, rates `+0xE8`/`+0xEC`,
///   `+0xDBC` record, armed byte `+0xD28`.
/// * `velocity` - two-float launch velocity.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two rate lanes, may write the `0x3C`-word record at `+0xDBC`, and
/// always sets `+0xD28 = 1`.
///
/// # Safety
/// `this` must be a live actor with the `+0x60` vtable and `+0x2DC` object
/// installed; `velocity` must be readable for eight bytes.
///
/// # Confidence
/// high - both thresholds, all five virtual slots and every store are literal,
/// and `0x807F1404` is verified `.data` holding `0x0000003C`.
pub unsafe fn convert_launch_velocity_8069ab00(this: usize, velocity: *const f32) {
    let vx = platform::read_f32(velocity as usize);
    let vy = platform::read_f32(velocity as usize + 4);

    let speed_a = call_f32_1(actor_method(this, 0x35C), this as u32);
    DBaseActor::at(this as usize).speed().set_x(vx / speed_a);
    let speed_b = call_f32_1(actor_method(this, 0x35C), this as u32);
    DBaseActor::at(this as usize).speed().set_y(vy / speed_b);

    let magnitude = f32_of_f32(0x802B_E470, vx * vx + vy * vy);

    let probe_owner = abi_call1!(actor_method(this, 0x2DC), this) as usize;
    let probe = ptr_at(probe_owner + 0x5F8) as usize;
    let mut live = vmethod0(probe, 0x0C) != 0;
    if !live {
        live = vmethod0(probe, 0x10) != 0;
    }
    if live {
        abi_call1!(actor_method(this, 0x37C), this);
    }

    abi_call1!(0x800A_4740, this);

    if DBaseActor::at(this as usize).speed().x() > platform::read_f32(crate::platform::rel(0x807C_A0C4)) {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, position.as_mut_ptr() as usize, this + DBaseActor::OFFSET_POS);
        abi_call4!(
            0x8019_7F00,
            platform::read_u32(0x8042_9D5C),
            0x4EA,
            position.as_ptr() as usize,
            0
        );
    }
    if magnitude > platform::read_f32(crate::platform::rel(0x807C_A0EC)) {
        DaJrClownB::at(this).set_unk_dbc(platform::read_u32(crate::platform::rel(0x807F_1404))); // 0x3C
        DaJrClownB::at(this).set_saved_speed_x(DBaseActor::at(this as usize).speed().x());
        DaJrClownB::at(this).set_saved_speed_y(DBaseActor::at(this as usize).speed().y());
        DaJrClownB::at(this).set_saved_speed_z(DBaseActor::at(this as usize).speed().z());
    }
    DEnJrClownBase::at(this).set_unk_d28(1);
}

/// Tests whether any live player is within 128 units of `point` (2-D).
///
/// Walks players `0..4`, skips the slots rejected by [`test_player_slot_active_8069a680`], and
/// compares `dx*dx + dy*dy` against the image constant `16384.0` (`128^2`).
///
/// # Original
/// - Ghidra: `FUN_8069a6e0` at `0x8069A6E0` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a6e0_FUN_8069a6e0.c`
///
/// # Arguments
/// * `this` - actor passed to the player filter.
/// * `point` - position at `+0xAC`/`+0xB0`.
///
/// # Returns
/// `1` on the first hit, `0` otherwise.
///
/// # Side effects
/// Two calls per live player slot; no writes.
///
/// # Safety
/// `point` must be readable for two floats and the player table must be live.
///
/// # Confidence
/// medium - the mask test, the four-player bound and both position reads are
/// literal; the three PS words are folded to `dx*dx + dy*dy` as Ghidra prints.
pub unsafe fn test_player_within_radius_8069a6e0(this: usize, point: usize) -> u32 {
    // observed: 0x807CA0E8 = 16384.0, 0x807CA08C = 0.0.
    let limit = platform::read_f32(crate::platform::rel(0x807C_A0E8));

    let mut i = 0u32;
    while i < 4 {
        if platform::in_frame(crate::platform::rel(0x8069_A680u32), || test_player_slot_active_8069a680(this, i)) != 0 {
            // unknown: 0x8005F900(player_index) returns the player actor.
            let player = abi_call1!(0x8005_F900, i) as usize;
            let dy = DBaseActor::at(player).pos().y() - Rec8069a6e0Point::at(point).unk_b0();
            let dx = DBaseActor::at(player).pos().x() - Rec8069a6e0Point::at(point).unk_ac();
            // unknown: PS lane fold (0x10000032 `ps_muls1`, 0x103E07BA
            // `ps_merge01`, 0x10210014 `ps_add`); Ghidra resolves the pair to
            // `0.0*0.0 + dx*dx + dy*dy`.
            if dx * dx + dy * dy < limit {
                return 1;
            }
        }
        i += 1;
    }
    0
}

/// Classifies the target direction into one of three angular sectors.
///
/// Builds the XZ difference `(target - source)` from the two position pairs,
/// normalises it in place, then returns `1` when the Y component is inside the
/// `±pi/8` band, `0` when it is at or above zero, and `2` when it is below.
///
/// # Original
/// - Ghidra: `FUN_8069a170` at `0x8069A170` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069a170_FUN_8069a170.c`
///
/// # Arguments
/// * `this` - actor: target `+0x768`/`+0x76C`, source `+0xAC`/`+0xB0`.
///
/// # Returns
/// Sector id `0`, `1` or `2` in `r3`.
///
/// # Side effects
/// One in-place normalise of a three-float stack vector and two angular probes.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// medium - every branch, both subtraction pairs and the three returns are
/// literal; the only inference is that `0x802BE4A0` is `sinf`, which the body
/// does not rely on (it calls the helper and compares).
pub unsafe fn classify_direction_sector_8069a170(this: usize) -> u32 {
    // observed: [0] = +0x768 - +0xAC, [1] = +0x76C - +0xB0, [2] = 0.0.
    let mut vec = crate::platform::GuestLocal::new( [
        DaJrClownB::at(this).source_x() - DBaseActor::at(this as usize).pos().x(),
        DEnJrClownBase::at(this).target_y() - DBaseActor::at(this as usize).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_A08C)), // observed: 0.0
    ]);
    // unknown: 0x80170980(&vec3) normalises the vector in place.
    abi_call1!(0x8017_0980, vec.as_mut_ptr() as u32);

    // inferred: 0x802BE4A0(f32) -> f32 is `sinf`; the pair is ±pi/8.
    let upper = call_f32_f32(0x802B_E4A0, 0.392_699_09);
    let lower = call_f32_f32(0x802B_E4A0, -0.392_699_09);
    let dy = vec[1];

    // observed 0x8069A1D8..E4 and 0x8069A1F8..FC: both `bc 4,0` branch on
    // LT==0, so the band is the strict `lower < dy && dy < upper`, and the
    // fall-through returns 0 unless dy is strictly negative; unordered lands
    // in the 0 arm.
    if lower < dy && dy < upper {
        1
    } else if dy < 0.0 {
        2
    } else {
        0
    }
}

/// Stamps a signed halfword id and forwards to the `+0xD4` virtual slot.
///
/// Reads the signed halfword at `0x807F1360` (the `+0x20` word of the table at
/// `0x807F1340`), stores it at `this+0xD84`, then tail-dispatches slot `0xD4`
/// of the vtable at `this+0x60` with `r3 = this` and `r4 = 0x8082B5AC`.
///
/// # Original
/// - Ghidra: `FUN_8069aca0` at `0x8069ACA0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069aca0_FUN_8069aca0.c`
///
/// # Arguments
/// * `this` - actor: id output `+0xD84`, vtable `+0x60`.
///
/// # Returns
/// Whatever the dispatched slot leaves in `r3`; the `bcctr` at `0x8069ACC4` is
/// a tail call, so the callee returns straight to this function's caller.
///
/// # Side effects
/// Writes `this+0xD84` and enters the callee without a new frame.
///
/// # Safety
/// `this` must be a live object whose `+0x60` vtable has a `0xD4` entry.
///
/// # Confidence
/// high - the halfword load, the store, the slot and both arguments are
/// literal. The callee is not in this REL, and `0x8082B5AC` lies in the
/// zero-fill segment, so its contents are runtime-initialised.
pub unsafe fn stamp_id_forward_slot_d4_8069aca0(this: usize) -> u32 {
    // observed: `lha r0,0x20(r5)` with r5 = 0x807F1340 reads 0x807F1360 and
    // sign-extends the halfword.
    let id = platform::read_u16(crate::platform::rel(0x807F_1360)) as i16 as i32;
    DaJrClownB::at(this).set_unk_d84(id as u32);

    // unknown: 0x8082B5AC is a zero-initialised buffer in this REL's BSS.
    abi_call2!(
        actor_method(this, 0xD4),
        this,
        crate::platform::rel(0x8082_B5ACu32)
    )
}

/// Initialises the moving-collision actor: mode, offset transform, collision and
/// hitbox block.
///
/// Selects a mode from two character predicates plus bit `0x10` of the
/// `0x80429F80` flags, writes the two mode setters, offsets the transform
/// (`+176`, `-72`, scale `1.25`), publishes two global timing floats, installs the
/// collision descriptor and three 12.20 motion records, and fills the large
/// hitbox/state block at `+0xD4C..+0xDDC`.
///
/// # Original
/// - Ghidra: `FUN_80699380` at `0x80699380` (868 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699380_FUN_80699380.c`
///
/// # Arguments
/// * `this` - actor; position `+0xAC..+0xB4`, saved pose `+0x750..+0x758`,
///   collision area `+0x148`, record container `+0x1EC`, callback set `+0x654`.
///
/// # Returns
/// `1`. The export's `void` is the `_savegpr_27` artefact.
///
/// # Side effects
/// Calls virtual slots `+0x360`/`+0x364` and `+0x314` four times, writes
/// `0x807F1410`/`0x807F1414`, installs the `0x807F1408` descriptor, registers the
/// frame callback and hands three motion records to `0x8006D090`.
///
/// # Safety
/// `this` must be a live actor with a vtable at `+0x60`; the `main.dol` BSS
/// cells `0x80429F80` and `0x8042C1A0` must be mapped.
///
/// # Confidence
/// medium - every store and fixed-point mask is an immediate; `0x800A3430` and
/// `0x800FAE40` live outside this REL and the `0x8042C1A0` table cannot be
/// checked here. The export also copies `+0x750..+0x758` to `+0x768..+0x770`,
/// which the wave-146 prose omitted.
pub unsafe fn init_moving_collision_actor_80699380(this: usize) -> u32 {
    platform::call1(0x800A_3430, this as u32);
    let mut flag = 0u32;
    if abi_call2!(0x800F_AE40, 3u32, 0x25u32) != 0
        || abi_call2!(0x800F_AE40, 5u32, 0x25u32) != 0
    {
        flag = 1;
    }
    // observed: the flag read is unconditional (it follows the join label).
    if (platform::read_u32(0x8042_9F80) & 0x10) != 0 {
        flag = 1;
    }
    actor_method1(this, 0x360, flag);
    actor_method1(this, 0x364, 0);

    // observed: 0x807CA084 = 176.0, 0x807CA088 = -72.0, 0x807CA080 = 112.0.
    let x = DBaseActor::at(this as usize).pos().x();
    let y = DBaseActor::at(this as usize).pos().y();
    let z = DBaseActor::at(this as usize).pos().z();
    DEnJrClownBase::at(this).set_init_x(x);
    DEnJrClownBase::at(this).set_init_y(y);
    DaJrClownB::at(this).set_init_z(z);
    DaJrClownB::at(this).set_unk_d50(y - 112.0);
    DBaseActor::at(this as usize).pos().set_x(x + 176.0);
    DBaseActor::at(this as usize).pos().set_y(y - 72.0);
    let scale = platform::read_f32(crate::platform::rel(0x807F_1344)); // 1.25
    DBaseActor::at(this as usize).scale().set_x(scale);
    DBaseActor::at(this as usize).scale().set_y(scale);
    DBaseActor::at(this as usize).scale().set_z(scale);

    // observed: two slot `+0x314` results become the published timing floats.
    platform::write_f32(crate::platform::rel(0x807F_1410), actor_method0_f32(this, 0x314));
    platform::write_f32(crate::platform::rel(0x807F_1414), actor_method0_f32(this, 0x314));

    abi_call3!(0x8008_C3E0, this + DActor::OFFSET_CC, this, crate::platform::rel(0x807F_1408u32));
    DActor::at(this as usize).cc().set_unk_9e(1);
    abi_call1!(0x8008_C330, this + DActor::OFFSET_CC);

    // observed: 0x807CA090 = 0.85, 0x807CA08C = 0.0.
    let rate = platform::read_f32(crate::platform::rel(0x807C_A090)) * actor_method0_f32(this, 0x314);
    call_f32x3_u32x7(
        0x8007_FB80,
        platform::read_f32(crate::platform::rel(0x807C_A08C)),
        platform::read_f32(crate::platform::rel(0x807C_A08C)),
        rate,
        (this + DEnJrClownBase::OFFSET_BG_COLLISION) as u32,
        this as u32,
        0u32,
        0u32,
        0u32,
        1u32,
        DActor::at(this as usize).layer() as u32,
    );
    abi_call1!(0x8007_F900, this + DEnJrClownBase::OFFSET_BG_COLLISION);

    // observed: three 12.20 records; `fctiwz` truncates, `<<12` drops the
    // fractional bits exactly like the `& 0xFFFFF000` masks.
    DaJrClownB::at(this).set_unk_d54(0);
    DaJrClownB::at(this).set_unk_d58(0);
    let v1 = actor_method0_f32(this, 0x314) as i32;
    DaJrClownB::at(this).set_unk_d60(0);
    DaJrClownB::at(this).set_unk_d64(0);
    DaJrClownB::at(this).set_unk_d5c((v1 << 12) as u32);
    let v2 = actor_method0_f32(this, 0x314) as i32;
    DaJrClownB::at(this).set_unk_d6c(0);
    DaJrClownB::at(this).set_unk_d68((v2 * -0x1000) as u32);
    let v3 = actor_method0_f32(this, 0x314) as i32;
    DaJrClownB::at(this).set_unk_d74(0);
    DaJrClownB::at(this).set_unk_d70((v3 << 12) as u32);
    abi_call5!(
        0x8006_D090,
        this + DActor::OFFSET_BC,
        this,
        this + DaJrClownB::OFFSET_UNK_D60,
        this + DaJrClownB::OFFSET_UNK_D54,
        this + DaJrClownB::OFFSET_UNK_D6C
    );

    // observed: 0x807CA094 = 16.0; 0x807F1364/68/6C/70 = 8.0/4.0/6.0/-7.0.
    let unit = platform::read_f32(crate::platform::rel(0x807C_A094));
    let wide = unit * platform::read_f32(crate::platform::rel(0x807F_1364));
    let mid = unit * platform::read_f32(crate::platform::rel(0x807F_1368));
    let narrow = unit * platform::read_f32(crate::platform::rel(0x807F_136C));
    let down = unit * platform::read_f32(crate::platform::rel(0x807F_1370));
    let saved_x = DEnJrClownBase::at(this).init_x();
    DaJrClownB::at(this).set_source_x(saved_x);
    DEnJrClownBase::at(this).set_target_y(DEnJrClownBase::at(this).init_y());
    DaJrClownB::at(this).set_source_z(DaJrClownB::at(this).init_z());
    DaJrClownB::at(this).set_wide_min(saved_x - wide);
    DaJrClownB::at(this).set_wide_max(saved_x + wide);
    DaJrClownB::at(this).set_mid_min(saved_x - mid);
    DaJrClownB::at(this).set_mid_max(saved_x + mid);
    DaJrClownB::at(this).set_unk_da8(saved_x - narrow);
    DaJrClownB::at(this).set_unk_da4(saved_x + narrow);
    DaJrClownB::at(this).set_unk_d90(DEnJrClownBase::at(this).init_y() + down);

    DaJrClownB::at(this).set_unk_d7c(120);
    DaJrClownB::at(this).set_unk_d80(40);
    DaJrClownB::at(this).set_unk_d84(0);
    DaJrClownB::at(this).set_unk_748(0);
    // observed: 0x8042C1A0 is a `main.dol` BSS byte table; 0x807F1354 = 4096.
    let index = DActor::at(this as usize).facing() as usize;
    let angle = (platform::read_u8(0x8042_C1A0 + index) as i8 as i32) * 4096;
    DaJrClownB::at(this).set_unk_d78(angle as u16);
    DaJrClownB::at(this).set_unk_d8c(0);
    DaJrClownB::at(this).set_unk_d88(0);
    DaJrClownB::at(this).set_unk_dac(0);
    DaJrClownB::at(this).set_timer(0);
    DaJrClownB::at(this).set_unk_db4(0);
    DaJrClownB::at(this).set_unk_db8(0);
    DaJrClownB::at(this).set_unk_d4c(0);
    DaJrClownB::at(this).set_unk_dbc(0);
    let zero = platform::read_f32(crate::platform::rel(0x807C_A08C));
    DaJrClownB::at(this).set_saved_speed_z(zero);
    DaJrClownB::at(this).set_saved_speed_y(zero);
    DaJrClownB::at(this).set_saved_speed_x(zero);
    DaJrClownB::at(this).set_remaining(platform::read_f32(crate::platform::rel(0x807C_A098))); // 1.0
    DaJrClownB::at(this).set_escape_mode(1);
    DaJrClownB::at(this).set_unk_dd0(0xFFFF_FFFF);
    DaJrClownB::at(this).set_unk_dd4(0);
    DaJrClownB::at(this).set_unk_dd8(1);
    1
}

/// Runs the carried-object's per-frame body (sibling of `0x8069B750`).
///
/// Ticks the `+0x544` rider sub-object, reads the model's two clip-idle
/// predicates, publishes the four sector/direction flags `+0xD30..+0xD34`, runs
/// the two-state `+0x360` launcher timer, then the orientation/collision tail.
///
/// # Original
/// - Ghidra: `FUN_8069c2c0` at `0x8069C2C0` (852 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069c2c0_FUN_8069c2c0.c`
///
/// # Arguments
/// * `this` - carried object; vtable `+0x60`, position `+0xAC..+0xB4`, vertical
///   speed `+0xEC`, orientation holders `+0x114`/`+0x11C`, collision `+0x1EC`,
///   launch state `+0x360`, timer `+0x500`, rider `+0x544`, model `+0x5F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four flag bytes, the timer and the two orientation holders; calls
/// the twelve-slot tail set and the two `0x8069A...` helpers.
///
/// # Safety
/// `this` must be a live actor with a vtable at `+0x60`; the model object at
/// `+0x5F8` must be live when the clip predicates run.
///
/// # Confidence
/// high - the tail order matches the raw words, and the only `unaff_GQR0` is the
/// single `psq_st f31,qr0,0` prologue spill.
pub unsafe fn da_jr_clown_b_execute_state_thrust(this: usize) {
    // observed: the rider sub-object is embedded at `this + 0x544`; its vtable
    // pointer is the first word of that sub-object.
    vmethod0(this + DEnJrClownBase::OFFSET_MODEL, 0x1C);

    let model = actor_method0(this, 0x2DC) as usize;
    let clip = RecJuniorClownCarBSlot2dc::at(model).unk_5f8() as usize;
    let mut both = true;
    if vmethod0(clip, 0x0C) == 0 && vmethod0(clip, 0x10) == 0 {
        both = false;
    }
    if both {
        actor_method0(this, 0x380);
    }

    // observed: `+0x348` is stored before the branch, so it always lands.
    let negative = DaJrClownB::at(this).source_x() - DBaseActor::at(this as usize).pos().x() < 0.0;
    DActor::at(this as usize).set_facing(negative as u8);
    if negative {
        DaJrClownB::at(this).set_unk_d31(1);
    } else {
        DaJrClownB::at(this).set_unk_d32(1);
    }

    let sector = abi_call1!(crate::platform::rel(0x8069_A170), this);
    if sector == 0 {
        DaJrClownB::at(this).set_unk_d33(1);
    } else if sector == 2 {
        DaJrClownB::at(this).set_unk_d34(1);
    }

    match DActor::at(this as usize).action_state() {
        1 => {
            let model = actor_method0(this, 0x2DC) as usize;
            let clip = RecJuniorClownCarBSlot2dc::at(model).unk_5f8() as usize;
            if vmethod0(clip, 0x0C) == 0 {
                DaJrClownB::at(this).set_unk_d30(1);
            }
            DEn::at(this as usize).set_timer_0(30);
            DActor::at(this as usize).set_action_state(2);
        }
        2 => {
            if DEn::at(this as usize).timer_0() == 0 {
                abi_call1!(crate::platform::rel(0x8069_ACA0), this);
            }
        }
        _ => {}
    }

    // observed: the shared per-frame tail; the `+0x374` selector is sign
    // extended before `0x800A4480`.
    abi_call1!(0x800A_4E90, this);
    actor_method0(this, 0x33C);
    actor_method0(this, 0x340);
    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);

    let first_a = actor_method0_f64(this, 0x350);
    let first_b = actor_method0_f64(this, 0x34C);
    call_f64x2_u32(0x8015_F470, first_b, first_a, (this + DBaseActor::OFFSET_GRAVITY) as u32);
    let second_a = actor_method0_f64(this, 0x358);
    let second_b = actor_method0_f64(this, 0x354);
    call_f64x2_u32(0x8015_F470, second_b, second_a, (this + DBaseActor::OFFSET_ACCEL) as u32);

    actor_method0(this, 0x344);
    let selector = actor_method0(this, 0x374) as i16;
    abi_call2!(0x800A_4480, this, selector as i32);

    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0
        && DBaseActor::at(this as usize).speed().y() < 0.0
    {
        DBaseActor::at(this as usize).speed().set_y(0.0);
    }
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0u32) != 0
        && 0.0 < DBaseActor::at(this as usize).speed().y()
    {
        DBaseActor::at(this as usize).speed().set_y(0.0);
    }
    abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0u32);
    abi_call1!(crate::platform::rel(0x8069_9E30), this);
    abi_call1!(crate::platform::rel(0x8069_A230), this);
}

// ---------------------------------------------------------------------------
// Wave 148: the eight "ready" rows of docs/SPEC_WAVE147_BASES.md
// (0x8069BE20..0x807B84C0) and eight small 0x8079-bucket bodies
// ---------------------------------------------------------------------------

/// Per-frame update of the `+0x544`-rider actor (sibling of [`da_jr_clown_b_execute_state_thrust`]).
///
/// Ticks the rider sub-object, samples the player-like object behind class slot
/// `+0x2DC` through its `+0x5F8` clip interface, latches the five one-shot mode
/// bytes `+0xD30..+0xD34` from the geometry and the `+0xDCC` mode, runs the
/// two-state `+0x360` gate, then the shared orientation/animation tail.
///
/// # Original
/// - Ghidra: `FUN_8069be20` at `0x8069BE20` (844 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069be20_FUN_8069be20.c`
///
/// # Arguments
/// * `this` - actor; vtable `+0x60`, position `+0xAC..+0xB4`, vertical speed
///   `+0xEC`, orientation holders `+0x114`/`+0x11C`, motion object `+0x1EC`,
///   geometry latch `+0x348`, gate state `+0x360`, timer `+0x500`, rider
///   `+0x544`, clip interface `+0x5F8`, threshold `+0x750`, message gate `+0x788`.
///
/// # Returns
/// Nothing; the epilogue restores `r29-r31`, `f31`, LR without touching `r3`.
///
/// # Side effects
/// Writes the five flag bytes, the `+0x348` latch, the `+0x500` timer and the
/// `+0x360` state; calls the twelve-slot per-frame tail and `0x80699E30`.
///
/// # Safety
/// `this` must be a live actor with a vtable at `+0x60`; the object returned by
/// slot `+0x2DC` and its `+0x5F8` interface must be live.
///
/// # Confidence
/// high - the shared tail matches the transcribed `0x8069B750`/`0x8069C2C0`
/// sequence call for call, and the only `qr0` use is the `f31` prologue spill.
pub unsafe fn da_jr_clown_b_execute_state_escape_move(this: usize) {
    // observed: 0x8069BE44 - tick the embedded rider sub-object.
    vmethod0(this + DEnJrClownBase::OFFSET_MODEL, 0x1C);

    let model = actor_method0(this, 0x2DC) as usize;
    let clip = RecJuniorClownCarBSlot2dc::at(model).unk_5f8() as usize;
    // observed: `lwz r12,0xC(vt); bcctr` only runs the `+0x10` predicate when
    // the first one returned zero.
    let both = vmethod0(clip, 0x0C) != 0 || vmethod0(clip, 0x10) != 0;
    if both {
        actor_method0(this, 0x380);
    }

    // observed: 0x8069BECC - `fcmpo [+0xAC],[+0x750]` then `bge` sets the byte.
    let above = !(DBaseActor::at(this as usize).pos().x() < DEnJrClownBase::at(this).init_x());
    DActor::at(this as usize).set_facing(above as u8);
    if above {
        DaJrClownB::at(this).set_unk_d31(1);
    } else {
        DaJrClownB::at(this).set_unk_d32(1);
    }

    match DaJrClownB::at(this).escape_mode() {
        0 => DaJrClownB::at(this).set_unk_d33(1),
        2 => DaJrClownB::at(this).set_unk_d34(1),
        _ => {}
    }

    match DActor::at(this as usize).action_state() as i32 {
        1 => {
            if DEn::at(this as usize).timer_0() == 0
                && abi_call1!(0x800A_4C10, this) != 0
            {
                DaJrClownB::at(this).set_unk_d30(1);
                // observed: `lwz r4,[0x807F13D8]; sth r4,0x500` = 0x50.
                DEn::at(this as usize).set_timer_0(platform::read_u32(crate::platform::rel(0x807F_13D8)) as u16);
                DActor::at(this as usize).set_action_state(2);
            }
        }
        2 => {
            if actor_method0(this, 0x3A0) != 0 {
                DActor::at(this as usize).set_action_state(1);
            }
        }
        _ => {}
    }

    // observed: the shared per-frame tail, in raw order.
    abi_call1!(0x800A_4E90, this);
    actor_method0(this, 0x33C);
    actor_method0(this, 0x340);
    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);

    let first_a = actor_method0_f64(this, 0x350);
    let first_b = actor_method0_f64(this, 0x34C);
    call_f64x2_u32(0x8015_F470, first_b, first_a, (this + DBaseActor::OFFSET_GRAVITY) as u32);
    let second_a = actor_method0_f64(this, 0x358);
    let second_b = actor_method0_f64(this, 0x354);
    call_f64x2_u32(0x8015_F470, second_b, second_a, (this + DBaseActor::OFFSET_ACCEL) as u32);

    actor_method0(this, 0x344);
    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0
        && DBaseActor::at(this as usize).speed().y() < 0.0
    {
        DBaseActor::at(this as usize).speed().set_y(0.0);
    }
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0u32) != 0
        && 0.0 < DBaseActor::at(this as usize).speed().y()
    {
        DBaseActor::at(this as usize).speed().set_y(0.0);
    }
    abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0u32);
    abi_call1!(crate::platform::rel(0x8069_9E30), this);

    let selector = actor_method0(this, 0x374) as i16;
    abi_call2!(0x800A_4480, this, selector as i32);

    // observed: 0x8069C110 - the one-shot `+0xD4` message; the vtable pointer is
    // read from `this + 0x60` (actor layout, not the zero-offset vmethod helper)
    // and the second argument is the REL BSS message cell 0x8082B5AC.
    if abi_call1!(crate::platform::rel(0x8069_9FB0), this) != 0 && DEnJrClownBase::at(this).unk_788() == 0 {
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_B5AC));
    }
}

/// Runs the `daJrClownB_c` per-frame body of the no-timer variant.
///
/// This is the carried-object / clown-car per-frame tail without the `+0x360`
/// launcher machine of [`da_jr_clown_b_execute_state_thrust`]: it ticks the `+0x544` rider, publishes
/// the clip-idle reaction, writes the signed-x byte `+0x348` and one of the two
/// side bytes `+0xD31`/`+0xD32`, sets `+0xD33`/`+0xD34` from the sector test,
/// re-fires `0x8069ACA0` whenever `+0x500` is zero, and then runs the shared
/// animation/collision tail.
///
/// # Original
/// - Ghidra: `FUN_8069c780` at `0x8069C780` (740 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069c780_FUN_8069c780.c`
///
/// # Arguments
/// * `this` - `daJrClownB_c` actor; class vtable `+0x60`, position
///   `+0xAC..+0xB4`, vertical speed `+0xEC`, orientation holders `+0x114`/
///   `+0x11C`, collision block `+0x1EC`, flags `+0x348`/`+0xD31..+0xD34`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes five flag bytes, may zero `+0xEC`, runs two transform writes, and
/// calls `0x8069ACA0`/`0x80699E30`/`0x8069A230`.
///
/// # Safety
/// `this` must be a live actor with a valid class vtable at `+0x60`.
///
/// # Confidence
/// high - the tail call order, every slot offset and every flag byte match the
/// already-transcribed wave-128/146 siblings; the three `+0x768` deltas are
/// literal and the two non-x ones are dead stores in the binary.
pub unsafe fn da_jr_clown_b_execute_state_thrust_on_no_dmg(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A08C)); // 0.0

    vmethod0(this + DEnJrClownBase::OFFSET_MODEL, 0x1C);

    let owner = actor_method0(this, 0x2DC) as usize;
    let probe = RecJuniorClownCarBSlot2dc::at(owner).unk_5f8() as usize;
    let mut visible = vmethod0(probe, 0x0C) != 0;
    if !visible {
        visible = vmethod0(probe, 0x10) != 0;
    }
    if visible {
        actor_method0(this, 0x380);
    }

    let dx = DaJrClownB::at(this).source_x() - DBaseActor::at(this as usize).pos().x();
    // observed: `+0x76C` and `+0x770` are subtracted too, but their stack
    // slots are never read again in this variant.
    let _dy = DEnJrClownBase::at(this).target_y() - DBaseActor::at(this as usize).pos().y();
    let _dz = DaJrClownB::at(this).source_z() - DBaseActor::at(this as usize).pos().z();
    let negative = dx < zero;
    DActor::at(this as usize).set_facing(if negative { 1 } else { 0 });
    if negative {
        DaJrClownB::at(this).set_unk_d31(1);
    } else {
        DaJrClownB::at(this).set_unk_d32(1);
    }

    let sector = abi_call1!(crate::platform::rel(0x8069_A170), this);
    if sector == 0 {
        DaJrClownB::at(this).set_unk_d33(1);
    } else if sector == 2 {
        DaJrClownB::at(this).set_unk_d34(1);
    }

    if DEn::at(this as usize).timer_0() == 0 {
        abi_call1!(crate::platform::rel(0x8069_ACA0), this);
    }

    // Shared tail, identical to the wave-146 sibling.
    abi_call1!(0x800A_4E90, this);
    actor_method0(this, 0x33C);
    actor_method0(this, 0x340);
    abi_call1!(0x8006_CD90, this);
    abi_call1!(0x8006_CDE0, this);
    abi_call1!(0x8009_55F0, this);
    let first = actor_method0_f32(this, 0x350);
    let second = actor_method0_f32(this, 0x34C);
    call_f32x2_u32(0x8015_F470, second, first, (this + DBaseActor::OFFSET_GRAVITY) as u32);
    let third = actor_method0_f32(this, 0x358);
    let fourth = actor_method0_f32(this, 0x354);
    call_f32x2_u32(0x8015_F470, fourth, third, (this + DBaseActor::OFFSET_ACCEL) as u32);
    actor_method0(this, 0x344);
    let angle = actor_method0(this, 0x374) as u16 as i16;
    abi_call2!(0x800A_4480, this, angle as i32);

    if abi_call1!(0x8007_2BC0, this + DActor::OFFSET_BC) != 0
        && DBaseActor::at(this as usize).speed().y() < zero
    {
        DBaseActor::at(this as usize).speed().set_y(zero);
    }
    if abi_call2!(0x8006_EF40, this + DActor::OFFSET_BC, 0) != 0
        && zero < DBaseActor::at(this as usize).speed().y()
    {
        DBaseActor::at(this as usize).speed().set_y(zero);
    }
    abi_call2!(0x8006_FA40, this + DActor::OFFSET_BC, 0);

    abi_call1!(crate::platform::rel(0x8069_9E30), this);
    abi_call1!(crate::platform::rel(0x8069_A230), this);
}

/// Tests whether the `+0xAC` height lies outside the `+0xD94`/`+0xD98` band.
///
/// # Original
/// - Ghidra: `FUN_80699f80` at `0x80699F80` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699f80_FUN_80699f80.c`
///
/// # Arguments
/// * `this` - object with the height at `+0xAC` and the band at
///   `+0xD94`/`+0xD98`.
///
/// # Returns
/// `0` when `+0xD98 <= height <= +0xD94`, otherwise `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The object and its `+0xD98` fields must be live.
///
/// # Confidence
/// high - two `fcmpo` compares and the two return paths are literal.
pub unsafe fn test_x_outside_range_80699f80(this: usize) -> u32 {
    let height = DBaseActor::at(this as usize).pos().x();
    let car = DaJrClownB::at(this);
    let outside = height < car.wide_min() || car.wide_max() < height;
    u32::from(outside)
}

/// Tests whether the `+0xAC` height lies inside the `+0xD9C`/`+0xDA0` band.
///
/// # Original
/// - Ghidra: `FUN_80699fb0` at `0x80699FB0` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699fb0_FUN_80699fb0.c`
///
/// # Arguments
/// * `this` - object with the height at `+0xAC` and the band at
///   `+0xD9C`/`+0xDA0`.
///
/// # Returns
/// `1` when `+0xDA0 <= height <= +0xD9C`, otherwise `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The object and its `+0xDA0` fields must be live.
///
/// # Confidence
/// high - the mirrored compare of `0x80699F80` with the return values swapped.
pub unsafe fn test_x_inside_range_80699fb0(this: usize) -> u32 {
    let height = DBaseActor::at(this as usize).pos().x();
    let car = DaJrClownB::at(this);
    let outside = height < car.mid_min() || car.mid_max() < height;
    u32::from(!outside)
}

/// Chooses the state transition from the `+0xDDC` timer and the `+0xB0` height.
///
/// # Original
/// - Ghidra: `FUN_80699fe0` at `0x80699FE0` (344 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699fe0_FUN_80699fe0.c`
///
/// # Arguments
/// * `this` - object with the `+0x60` vtable, timer `+0xDDC` and height
///   `+0xB0`.
///
/// # Returns
/// `1` for the default/blocked path, `0` or `2` for the height-split result.
///
/// # Side effects
/// Calls `0x80699A30`, the `+0x60` slot `+0x3B4`, the returned object's
/// `+0x5F8` slot `+0x14`, `0x800B2EE0(100)` and `0x80699940`.
///
/// # Safety
/// The `+0x60` component chain and the object returned by `0x80699A30` must be
/// live whenever they are non-null.
///
/// # Confidence
/// medium - the magic-constant float-to-int conversion is reproduced as a
/// truncating cast clamped to `0x807CA0A8`; all control flow is literal.
pub unsafe fn choose_state_transition_80699fe0(this: usize) -> u32 {
    let state = abi_call1!(crate::platform::rel(0x8069_9A30), this);
    if state == 0 {
        return 1;
    }
    let component = platform::call1(
        actor_method(this, 0x3B4),
        this as u32,
    );
    let holder = Rec80699fe0Component::at(component as usize).unk_5f8() as usize;
    let flag = vmethod0(holder, 0x14);
    let mut limit = platform::read_u32(crate::platform::rel(0x807F_13F8));
    if flag != 0 {
        // observed 0x8069A060: `xoris 0x8000` + the 2^52+2^31 bias, i.e. a signed
        // int -> float conversion (the shipped word is 100, so inert today).
        let scale = (platform::read_u32(crate::platform::rel(0x807F_13FC)) as i32) as f32;
        let mut count = (DaJrClownB::at(this).remaining() * scale) as i32;
        let minimum = platform::read_f32(crate::platform::rel(0x807C_A0A8));
        if (count as f32) < minimum {
            count = minimum as i32;
        }
        limit = count as u32;
    }
    let roll = platform::call1(0x800B_2EE0, 100);
    if roll < limit && abi_call2!(crate::platform::rel(0x8069_9940), this, state) != 0 {
        // observed 0x8069A100/0x8069A104: `bc 4,0` sends LT==0 (and unordered)
        // to the 0 arm, so the test is `!(rise < 0.0)`, not `0.0 <= rise`.
        let rise = DBaseActor::at(this as usize).pos().y()
            - Rec80699fe0State::at(state as usize).unk_b0();
        if !(rise < platform::read_f32(crate::platform::rel(0x807C_A08C))) {
            return 0;
        }
        return 2;
    }
    1
}

/// Arms the `+0xDD0` timer with a value and a 180-frame limit.
///
/// # Original
/// - Ghidra: `FUN_8069acd0` at `0x8069ACD0` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069acd0_FUN_8069acd0.c`
///
/// # Arguments
/// * `this` - object with the timer pair at `+0xDD0`/`+0xDD4`.
/// * `value` - stored at `+0xDD0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xDD0 = value` and `+0xDD4 = 0xB4`.
///
/// # Safety
/// `this` must point to the live object.
///
/// # Confidence
/// high - two stores with the literal `0xB4`.
pub unsafe fn arm_timer_8069acd0(this: usize, value: u32) {
    DaJrClownB::at(this).set_unk_dd0(value);
    DaJrClownB::at(this).set_unk_dd4(0xB4);
}

/// Runs the `0x800A55C0` reset and clears the `+0x102` angle.
///
/// # Original
/// - Ghidra: `FUN_8069ace0` at `0x8069ACE0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069ace0_FUN_8069ace0.c`
///
/// # Arguments
/// * `this` - object with the `i16` angle at `+0x102`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800A55C0(this)` and zeroes `+0x102`.
///
/// # Safety
/// `this` must be live and accepted by `0x800A55C0`.
///
/// # Confidence
/// high - the call, the zero store and the frame save/restore are literal.
pub unsafe fn da_jr_clown_b_initialize_state_demo_wait(this: usize) {
    abi_call1!(0x800A_55C0, this);
    DBaseActor::at(this as usize).angle().set_y((0) as i16);
}

/// Runs `0x800A3D00` and reports success.
///
/// # Original
/// - Ghidra: `FUN_806998d0` at `0x806998D0` (36 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806998d0_FUN_806998d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `0x800A3D00`.
///
/// # Safety
/// The callee must be initialised.
///
/// # Confidence
/// high - the call, `li r3,1` and the frame restore are literal.
pub unsafe fn forward_to_actor_defeat_step_tick_motion_subobject_806998d0(this: u32) -> u32 {
    platform::call1(0x800A_3D00, this);
    1
}

/// Re-seeds the actor from the `+0xDAC` source and selects the mode from its
/// `+0x738` child.
///
/// # Original
/// - Ghidra: `FUN_8069c170` at `0x8069C170` (320 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069c170_FUN_8069c170.c`
///
/// # Arguments
/// * `this` - actor with the `+0xDAC` source, the `+0x60` vtable and the
///   `+0x348`/`+0x360` state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C`, `+0x768..+0x770`, `+0x348`, `+0x360`, and calls
/// `0x8069ACD0`.
///
/// # Safety
/// The `+0x60` vtable and the `+0xDAC` source must be live.
///
/// # Confidence
/// high - the `0x2DC`/`0x378`/`0x14`/`0x6C` slots, the `0.0`/`1.0`/`-1.0`
/// constants and the `-1` fallback mode are literal.
pub unsafe fn da_jr_clown_b_initialize_state_thrust(this: usize) {
    DBaseActor::at(this as usize).set_accel(0.0);
    let holder = actor_method0(this, 0x2DC) as usize;
    let object = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    let selected = vmethod0(object, 0x14);
    actor_method1(this, 0x378, u32::from(selected != 0));

    let source = DaJrClownB::at(this).unk_dac() as usize;
    let source_x = DBaseActor::at(source).pos().x();
    DaJrClownB::at(this).set_source_x(source_x);
    DEnJrClownBase::at(this).set_target_y(f32::from_bits(DBaseActor::at(source).pos().y().to_bits()));
    DaJrClownB::at(this).set_source_z(f32::from_bits(DBaseActor::at(source).pos().z().to_bits()));
    let direction = if 0.0 < source_x - DBaseActor::at(this as usize).pos().x() {
        1.0f32
    } else {
        -1.0f32
    };
    DActor::at(this as usize).set_facing(u32::from(direction != 1.0) as u8);

    let child = DBaseActor::at(source).unk_738();
    if child == 0 {
        arm_timer_8069acd0(this, 0xFFFF_FFFF);
    } else {
        let mode = actor_method0(child as usize, 0x6C) as usize;
        arm_timer_8069acd0(this, platform::read_u8(mode) as i8 as i32 as u32);
    }
    DActor::at(this as usize).set_action_state(1);
}

/// Ticks the `+0xDB0` gate and toggles the `0xD4` callback between the two
/// state descriptors.
///
/// # Original
/// - Ghidra: `FUN_80699e30` at `0x80699E30` (332 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699e30_FUN_80699e30.c`
///
/// # Arguments
/// * `this` - actor with the `+0x60` vtable and the `+0xDB0` counter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0xDB0`, may dispatch `0x803578F4` or `0x80357A74` through the
/// `+0x60 + 0xD4` slot, and reloads the counter from `0x807F13B8`.
///
/// # Safety
/// The `0x80699C00` gate and the actor's `+0x394` state must be live.
///
/// # Confidence
/// high - the two descriptors, the `0x14` reload and the `+0x394 + 0x28` /
/// `+0x14` chain are literal; this is the `0x80697F10` twin with a different
/// counter field.
pub unsafe fn toggle_companion_state_80699e30(this: usize) {
    if platform::in_frame(crate::platform::rel(0x8069_9C00u32), || any_list299_actor_hits_box_80699c00(this)) == 0 {
        let counter = DaJrClownB::at(this).timer() as i32 - 1;
        DaJrClownB::at(this).set_timer(counter as u32);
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
    DaJrClownB::at(this).set_timer(platform::read_u32(crate::platform::rel(0x807F_13B8)));
}

/// Re-seeds the `+0xDAC` source, selects the `+0x378` mode from its `+0x738`
/// child and latches the `+0x500` seat timer.
///
/// # Original
/// - Ghidra: `FUN_8069c620` at `0x8069C620` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8069c620_FUN_8069c620.c`
///
/// # Arguments
/// * `this` - actor with the `+0xDAC` source, the `+0x60` vtable and the
///   `+0x348`/`+0x360`/`+0x500` state.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x11C`, `+0x768..+0x770`, `+0x348`, `+0x360`, `+0x500 = 100` and
/// calls `0x8069ACD0` with either `-1` or the child's first byte.
///
/// # Safety
/// The `+0x60` vtable and the `+0xDAC` source must be live.
///
/// # Confidence
/// high - twin of `da_jr_clown_b_initialize_state_thrust`; every offset was re-read, the trailing
/// `+0x500 = 100` short store comes from `0x807F13C4`, and the `extsb` before
/// `0x8069ACD0` is preserved as a sign extension.
pub unsafe fn da_jr_clown_b_initialize_state_thrust_on_no_dmg(this: usize) {
    DBaseActor::at(this as usize).set_accel(platform::read_f32(crate::platform::rel(0x807C_A08C)));
    let holder = actor_method0(this, 0x2DC) as usize;
    let object = RecJuniorClownCarBSlot2dc::at(holder).unk_5f8() as usize;
    let selected = vmethod0(object, 0x14);
    actor_method1(this, 0x378, u32::from(selected != 0));

    let source = DaJrClownB::at(this).unk_dac() as usize;
    let source_x = DBaseActor::at(source).pos().x();
    DaJrClownB::at(this).set_source_x(source_x);
    DEnJrClownBase::at(this).set_target_y(f32::from_bits(DBaseActor::at(source).pos().y().to_bits()));
    DaJrClownB::at(this).set_source_z(f32::from_bits(DBaseActor::at(source).pos().z().to_bits()));
    let direction = if platform::read_f32(crate::platform::rel(0x807C_A08C)) < source_x - DBaseActor::at(this as usize).pos().x()
    {
        platform::read_f32(crate::platform::rel(0x807C_A098))
    } else {
        platform::read_f32(crate::platform::rel(0x807C_A0FC))
    };
    DActor::at(this as usize).set_facing(u32::from(direction != platform::read_f32(crate::platform::rel(0x807C_A098))) as u8);

    let child = DBaseActor::at(source).unk_738();
    if child == 0 {
        arm_timer_8069acd0(this, 0xFFFF_FFFF);
    } else {
        let mode = actor_method0(child as usize, 0x6C) as usize;
        arm_timer_8069acd0(this, platform::read_u8(mode) as i8 as i32 as u32);
    }
    DActor::at(this as usize).set_action_state(1);
    DEn::at(this as usize).set_timer_0(platform::read_u32(crate::platform::rel(0x807F_13C4)) as u16);
}

/// Swept-box hit test from an actor's previous position to its current one.
///
/// `+0xE8`/`+0xEC` are the current X/Y (the same pair the rest of the file calls
/// the actor position) and `previous` holds the pre-move X/Y in its first two
/// floats. The `20.0` scale turns the delta into a sweep length; the shipped
/// code clamps it to `min(delta*20, 0)` for the low edge and `max(0, delta*20)`
/// for the high edge, so the box only ever grows in the direction of travel.
///
/// # Original
/// - Ghidra: `FUN_80699cc0` at `0x80699CC0` (364 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d-basesNP/export/80699cc0_FUN_80699cc0.c`
///
/// # Arguments
/// * `this` - live actor; current X at `+0xAC`/`+0xE8`, current Y at
///   `+0xB0`/`+0xEC` (`+0xAC`/`+0xB0` centre the test, `+0xE8`/`+0xEC` hold the
///   pre-move position the delta is measured from).
/// * `point` - two floats: `[0]` = X, `[1]` = Y to test.
/// * `previous` - two floats: `[0]` = old X, `[1]` = old Y.
///
/// # Returns
/// `1` when `point` is strictly inside both swept windows, otherwise `0`.
///
/// # Side effects
/// None. The `this + 0xF0 - previous[2]` subtraction at `0x80699CF8` is stored
/// to the dead `r1+0x10` slot and never read; it is not reproduced.
///
/// # Safety
/// `this`, `point` and `previous` must be readable for the offsets above.
///
/// # Confidence
/// high - the four `fcmpo`/`cror`/`bc` clamps, the `0x10`/`0x0`/`0x24`/`0x14`
/// constant slots (`36.0`, `0.0`, `24.0`, `20.0` at `0x807F13A8..0x807F13B4`),
/// the `0.5` at `0x807CA0A4` and the strict `<` on both sides of both windows
/// decode literally. `0x807C_A08C` is the `0.0` clamp floor.
pub unsafe fn swept_box_hit_test_80699cc0(this: usize, point: usize, previous: usize) -> u32 {
    let scale = platform::read_f32(crate::platform::rel(0x807F_13B4)); // 20.0
    let reach = platform::read_f32(crate::platform::rel(0x807F_13B0)); // 24.0
    let half = platform::read_f32(crate::platform::rel(0x807C_A0A4)); // 0.5
    let zero = platform::read_f32(crate::platform::rel(0x807C_A08C)); // 0.0

    let dy = DBaseActor::at(this as usize).speed().y() - platform::read_f32(previous + 4);
    let dx = DBaseActor::at(this as usize).speed().x() - platform::read_f32(previous);

    // observed: `fcmpo` + `bc 4,1` around `fmr f6,f0` is `min(delta*scale, 0)`.
    let mut low_y = dy * scale;
    if zero < low_y {
        low_y = zero;
    }
    // observed: the mirrored pair around `fmr f4,f0` is `max(0, delta*scale)`.
    let mut high_y = dy * scale;
    if !(zero < high_y) {
        high_y = zero;
    }
    let mut low_x = dx * scale;
    if zero < low_x {
        low_x = zero;
    }
    let mut high_x = dx * scale;
    if !(zero < high_x) {
        high_x = zero;
    }

    let low_y = DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807F_13AC)) + low_y;
    let high_y = DBaseActor::at(this as usize).pos().y() + platform::read_f32(crate::platform::rel(0x807F_13A8)) + high_y;
    let low_x = (DBaseActor::at(this as usize).pos().x() - reach * half) + low_x;
    let high_x = DBaseActor::at(this as usize).pos().x() + reach * half + high_x;

    if low_y < platform::read_f32(point + 4)
        && platform::read_f32(point + 4) < high_y
        && low_x < platform::read_f32(point)
        && platform::read_f32(point) < high_x
    {
        1
    } else {
        0
    }
}

/// Deleting destructor through the `0x800A2F40` teardown.
///
/// # Original
/// - Ghidra: `FUN_80699320` at `0x80699320` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699320_FUN_80699320.c`
///
/// # Arguments
/// * `this` - object with the `0x800A2F40` base, or `0`.
/// * `free` - positive when the storage should be released.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x800A2F40(this, 0)` and, for `free > 0`, `0x80162920(this)`.
///
/// # Safety
/// `this` must be null or a live object of the matching class.
///
/// # Confidence
/// high - the null guard, the `free > 0` branch (`bc 4,1`, signed) and both
/// call targets are literal; this is the same wrapper as `destroy_state_id_806944c0` with a
/// different teardown/free pair.
pub unsafe fn da_jr_clown_b_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x800A_2F40, this, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}

/// Gate: succeeds when a `0x12B` actor is near the point and satisfies the
/// rider mount test.
///
/// # Original
/// - Ghidra: `FUN_80699b60` at `0x80699B60` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699b60_FUN_80699b60.c`
///
/// # Arguments
/// * `this` - query object forwarded to [`test_player_within_radius_8069a6e0`].
///
/// # Returns
/// `1` when a candidate passes both tests, `0` at the end of the chain.
///
/// # Side effects
/// Walks the `0x80162D50` chain 299 (`0x12B`); [`test_player_within_radius_8069a6e0`] is the 128-unit
/// player proximity test and [`check_rider_and_timer_ready_806a3d60`] the mount/flag test.
///
/// # Safety
/// The actor list must be initialised and every candidate live.
///
/// # Confidence
/// high - the list id, both callees and the two-arm loop shape are literal; the
/// C's nested `while` collapses to one `while` with an `&&` because a non-zero
/// `test_player_within_radius_8069a6e0` answer only advances the cursor.
pub unsafe fn find_knockable_rider_away_from_players_80699b60(this: usize) -> u32 {
    let mut actor = abi_call2!(0x8016_2D50, 299, 0) as usize;
    while actor != 0 {
        if platform::in_frame(crate::platform::rel(0x8069_A6E0u32), || test_player_within_radius_8069a6e0(this, actor)) == 0 && platform::in_frame(crate::platform::rel(0x806A_3D60u32), || check_rider_and_timer_ready_806a3d60(actor)) != 0 {
            return 1;
        }
        actor = abi_call2!(0x8016_2D50, 299, actor) as usize;
    }
    0
}

/// Gate: the `truck` twin of [`gate_scan_actors_80697d00`], testing against `0x80699CC0`.
///
/// # Original
/// - Ghidra: `FUN_80699c00` at `0x80699C00` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699c00_FUN_80699c00.c`
///
/// # Arguments
/// * `this` - query object passed through to `0x80699CC0`; it reads its own
///   position at `+0xE8`/`+0xEC`/`+0xF0`.
///
/// # Returns
/// `1` on the first match, `0` when the `0x12B` chain is exhausted.
///
/// # Side effects
/// Walks the `0x80162D50` chain 299 (`0x12B`). Per candidate it reads
/// `+0xAC`/`+0xB0`/`+0xB4`, subtracts the candidate's own `+0x314` radius from
/// the y component and calls `0x80699CC0(this, point, candidate + 0xE8)`.
///
/// # Safety
/// The actor list must be initialised and every candidate live.
///
/// # Confidence
/// medium - byte-identical to [`gate_scan_actors_80697d00`] except for the `0x80699CC0`
/// target; the argument shape of that target is confirmed by its export
/// prototype `(int, float *, float *)`.
pub unsafe fn any_list299_actor_hits_box_80699c00(this: usize) -> u32 {
    let mut actor = abi_call2!(0x8016_2D50, 299, 0) as usize;
    while actor != 0 {
        // 0x80699C2C: the position is read before the call.
        let x = DBaseActor::at(actor).pos().x();
        let y = DBaseActor::at(actor).pos().y();
        let z = DBaseActor::at(actor).pos().z();
        let radius = actor_method0_f32(actor, 0x314);
        let point = crate::platform::GuestLocal::new( [
            x,
            y - radius,
            z,
        ]);
        if abi_call3!(crate::platform::rel(0x8069_9CC0), this, point.as_ptr() as usize, actor + DBaseActor::OFFSET_SPEED) != 0 {
            return 1;
        }
        actor = abi_call2!(0x8016_2D50, 299, actor) as usize;
    }
    0
}

/// Tests whether a candidate lies inside the aim window of `this`.
///
/// The horizontal offset is gated to `|dx| <= 160.0`, then the unit vector
/// towards the candidate is formed, normalised in place, and its height
/// component must fall inside `sinf(-angle) .. sinf(angle)`, where `angle` is
/// the value [`select_constant_float_8069a300`] picks for `this`. `choose_state_transition_80699fe0` uses the answer to
/// choose between touching and falling.
///
/// # Original
/// - Ghidra: `FUN_80699940` at `0x8069_9940` (236 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80699940_FUN_80699940.c`
///
/// # Arguments
/// * `this` - reference object; position `+0xAC`, plus the `+0x60` class
///   vtable queried by `select_constant_float_8069a300`.
/// * `other` - candidate object; position `+0xAC`.
///
/// # Returns
/// `1` when the candidate is inside the window, `0` otherwise.
///
/// # Side effects
/// Normalises a three-float stack vector through `0x80170980` and evaluates
/// `0x802BE4A0` twice. No stores to either object.
///
/// # Safety
/// Both objects must be live; the `+0x60` class vtable and the `+0x5F8`
/// interface reached by `select_constant_float_8069a300` must be valid.
///
/// # Confidence
/// medium - the gate, the vector, the normaliser and both branches are literal
/// raw words; `0x802BE4A0` is used as `sinf` here exactly as in the translated
/// `0x807890xx` window body (`// inferred:`), and the strictness of the two
/// window comparisons follows the export (`dy <= low || high <= dy`).
pub unsafe fn test_candidate_in_aim_window_80699940(this: usize, other: usize) -> u32 {
    let mut dx = DBaseActor::at(this as usize).pos().x() - DBaseActor::at(other).pos().x();
    // observed: `fcmpu` against `0x807CA08C` (0.0) then `fneg`, i.e. fabs.
    if dx <= platform::read_f32(crate::platform::rel(0x807C_A08C)) {
        dx = -dx;
    }
    if dx > platform::read_f32(crate::platform::rel(0x807F_1390)) {
        return 0;
    }

    let mut vector = crate::platform::GuestLocal::new( [
        DBaseActor::at(other).pos().x() - DBaseActor::at(this as usize).pos().x(),
        DBaseActor::at(other).pos().y() - DBaseActor::at(this as usize).pos().y(),
        platform::read_f32(crate::platform::rel(0x807C_A08C)),
    ]);
    // unknown: 0x80170980 normalises a three-float vector in place.
    abi_call1!(0x8017_0980, vector.as_mut_ptr() as u32);
    // observed: the height component is re-read after the normalisation.
    let dy = vector[1];

    let upper = call_f32_f32(0x802B_E4A0, platform::in_frame(crate::platform::rel(0x8069_A300u32), || select_constant_float_8069a300(this)));
    let lower = call_f32_f32(0x802B_E4A0, -platform::in_frame(crate::platform::rel(0x8069_A300u32), || select_constant_float_8069a300(this)));
    // observed 0x806999F4/0x80699A00: both `bc 4,0` branch on LT==0, so the band is
    // the strict `lower < dy && dy < upper` and unordered lands in the 0 arm.
    if !(lower < dy) || !(dy < upper) {
        0
    } else {
        1
    }
}

/// Finds the nearest live object of list `299` to `this`.
///
/// Walks `0x80162D50(299, cursor)`, ignoring entries that `0x8069A6E0`
/// rejects, that have no `+0x738` handle, or that `0x806A3D60` rejects. For the
/// rest it compares squared 3-D distances and keeps the smallest.
///
/// # Original
/// - Ghidra: `FUN_80699a30` at `0x80699a30` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80699a30_FUN_80699a30.c`
///
/// # Arguments
/// * `this` - reference actor; position `+0xAC..+0xB4`.
///
/// # Returns
/// The nearest accepted object word, or `0` when none is found.
///
/// # Side effects
/// One `0x80162D50` walk, one `0x8069A6E0` and one `0x806A3D60` per candidate.
///
/// # Safety
/// `this` must be live, the list must be traversable and every returned
/// candidate readable through `+0x738`.
///
/// # Confidence
/// high - the list id `299`, the `FLT_MAX` seed `0x807CA0A0`, the three
/// position reads and the `distance < best` fold are literal. The paired-single
/// block folds to `dx^2 + dy^2 + dz^2` (Ghidra's `dVar8*dVar8 +
/// dVar9*dVar9 + dVar11*dVar11`), and the loop is one `0x80162D50` per
/// iteration.
pub unsafe fn find_nearest_list299_actor_80699a30(this: usize) -> u32 {
    let mut best = 0u32;
    let mut best_distance = platform::read_f32(crate::platform::rel(0x807C_A0A0));
    let mut current = abi_call2!(0x8016_2D50, 299, 0);
    while current != 0 {
        let candidate = current as usize;
        if abi_call2!(crate::platform::rel(0x8069_A6E0), this, current) == 0
            && Rec80699a30Candidate::at(candidate).unk_738() != 0
            && abi_call1!(crate::platform::rel(0x806A_3D60), current) != 0
        {
            let dx = Rec80699a30Candidate::at(candidate).unk_ac() - DBaseActor::at(this as usize).pos().x();
            let dy = Rec80699a30Candidate::at(candidate).unk_b0() - DBaseActor::at(this as usize).pos().y();
            let dz = Rec80699a30Candidate::at(candidate).unk_b4() - DBaseActor::at(this as usize).pos().z();
            let distance = dx * dx + dy * dy + dz * dz;
            if distance < best_distance {
                best = current;
                best_distance = distance;
            }
        }
        current = abi_call2!(0x8016_2D50, 299, current);
    }
    best
}


/// Allocates `0xDE8` bytes and forwards to the in-place constructor
/// [`da_jr_clown_b_da_jr_clown_b_c`].
///
/// # Original
/// `FUN_806992B0`, `0x806992b0`, 48 bytes,
/// `work/ghidra/rel-d_basesNP/export/806992b0_FUN_806992b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The allocated object, or zero when `0x801628C0` fails. The C prototype is
/// `void`; the pointer is returned so the factory chain remains visible.
///
/// # Side effects
/// Calls [`da_jr_clown_b_da_jr_clown_b_c`] with the freshly allocated object.
///
/// # Safety
/// The allocator and [`da_jr_clown_b_da_jr_clown_b_c`]'s dependencies must be ready.
///
/// # Confidence
/// high - the allocation size and the single forwarded call are explicit.
pub unsafe fn da_jr_clown_b_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0xDE8) as usize;
    if actor != 0 {
        platform::in_frame(crate::platform::rel(0x8069_92E0u32), || da_jr_clown_b_da_jr_clown_b_c(actor));
    }
    actor
}

/// Releases a destroyed object of the `0x8069D7B0` class.
///
/// # Original
/// - Ghidra: `FUN_8069d7b0` at `0x8069D7B0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069d7b0_FUN_8069d7b0.c`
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
pub unsafe fn release_destroyed_object_8069d7b0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Releases a destroyed object of the `0x8069D810` class.
///
/// # Original
/// - Ghidra: `FUN_8069d810` at `0x8069D810` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069d810_FUN_8069d810.c`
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
pub unsafe fn release_destroyed_object_8069d810(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Returns the constant name/type pointer `0x80357E9C`.
///
/// # Original
/// - Ghidra: `FUN_8069d870` at `0x8069D870` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069d870_FUN_8069d870.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `0x80357E9C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the address is a constant.
///
/// # Confidence
/// high - the `lis`/`ori` pair returns one literal word.
pub unsafe fn return_data_80357e9c_8069d870() -> usize {
    0x8035_7E9C
}

/// Returns the constant name/type pointer `0x80357E5C` (twin of
/// [`return_data_80357e5c_80698fa0`]).
///
/// # Original
/// - Ghidra: `FUN_8069d880` at `0x8069D880` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069d880_FUN_8069d880.c`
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
/// high - the literal matches [`return_data_80357e5c_80698fa0`].
pub unsafe fn return_data_80357e5c_8069d880() -> usize {
    0x8035_7E5C
}

/// Returns the constant name/type pointer `0x80357E1C` (twin of
/// [`return_data_80357e1c_80698fb0`]).
///
/// # Original
/// - Ghidra: `FUN_8069d890` at `0x8069D890` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069d890_FUN_8069d890.c`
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
/// high - the literal matches [`return_data_80357e1c_80698fb0`].
pub unsafe fn return_data_80357e1c_8069d890() -> usize {
    0x8035_7E1C
}

/// Returns the constant name/type pointer `0x80357DDC` (twin of
/// [`return_data_80357ddc_80698fc0`]).
///
/// # Original
/// - Ghidra: `FUN_8069d8a0` at `0x8069D8A0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069d8a0_FUN_8069d8a0.c`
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
/// high - the literal matches [`return_data_80357ddc_80698fc0`].
pub unsafe fn return_data_80357ddc_8069d8a0() -> usize {
    0x8035_7DDC
}

// ---------------------------------------------------------------------------
// Wave 119: `koopa_clown` teardown and child-name helpers
// (0x8069D990..0x8069DC70)
// ---------------------------------------------------------------------------

/// Walks at most five `+0x30` links and returns the last node that failed the
/// child probe.
///
/// Each level asks the child (`*(node + 0x30)`) through its vtable slot `+0xC`;
/// a non-zero answer stops the walk. After five failed probes the walk recurses
/// on the next child. The body is a third copy of [`find_chain_node_806be930`]
/// (and of [`find_ancestor_with_child_80672e20`]) at another address.
///
/// # Original
/// - Ghidra: `FUN_8069d990` at `0x8069D990` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069d990_FUN_8069d990.c`
///
/// # Arguments
/// * `node` - head of the `+0x30` chain.
///
/// # Returns
/// The node whose child answered non-zero, the deepest node when the probe never
/// fires, or the recursive result.
///
/// # Side effects
/// Five or more virtual calls; no stores.
///
/// # Safety
/// Every node must be live and its first word a valid vtable pointer.
///
/// # Confidence
/// medium - the unrolling and the recursion are literal; the `+0xC` receiver is
/// implied by the ABI and the probe's meaning is `// unknown:`.
pub unsafe fn find_ancestor_with_child_8069d990(node: usize) -> usize {
    let mut current = node;
    for _ in 0..5 {
        let child = Rec8069d990Current::at(current).unk_30() as usize;
        // observed: Ghidra prints `(**(code **)(*child + 0xc))()` with no
        // arguments; the receiver is the child itself.
        if abi_call1!(object_method(child, 0x0C), child) != 0 {
            return current;
        }
        current = Rec8069d990Current::at(current).unk_30() as usize;
    }
    platform::in_frame(crate::platform::rel(0x8069_D990u32), || find_ancestor_with_child_8069d990(current))
}

/// Compares the actor's name with `name` after trimming both at the first `:`.
///
/// The argument is advanced past its `:`; the actor name comes from vtable slot
/// `+0x20` and is trimmed the same way before `0x802E1AB4` compares the two
/// strings. Identical to [`compare_actor_name_806bea10`] apart from the address.
///
/// # Original
/// - Ghidra: `FUN_8069da70` at `0x8069DA70` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069da70_FUN_8069da70.c`
///
/// # Arguments
/// * `this` - object whose vtable slot `+0x20` returns its class/instance name.
/// * `name` - `"Class:Name"` C string; the comparison uses the part after `:`.
///
/// # Returns
/// `true` when the trimmed strings are equal.
///
/// # Side effects
/// One virtual call, two `strchr` scans and one `strcmp`.
///
/// # Safety
/// `this` and `name` must be live; the slot must return a C string.
///
/// # Confidence
/// medium - the two library helpers are identified by argument shape only, and
/// the export adds one to a null `strchr` result, which is kept literally.
pub unsafe fn compare_name_suffix_8069da70(this: usize, mut name: u32) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A);
    if colon != 0 {
        name = colon + 1;
    }
    let own = abi_call1!(object_method(this, 0x20), this);
    let own_colon = abi_call2!(0x802E_1C40, own, 0x3A);
    abi_call2!(0x802E_1AB4, own_colon.wrapping_add(1), name) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8069db30` at `0x8069DB30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069db30_FUN_8069db30.c`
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
/// - Ghidra: `FUN_8069db30` at `0x8069DB30` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069db30_FUN_8069db30.c`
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
pub unsafe fn call_interface_slot_18_8069db30(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8069db60` at `0x8069DB60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069db60_FUN_8069db60.c`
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
/// - Ghidra: `FUN_8069db60` at `0x8069DB60` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8069db60_FUN_8069db60.c`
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
pub unsafe fn call_interface_slot_24_8069db60(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
