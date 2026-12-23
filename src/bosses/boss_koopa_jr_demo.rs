//! `daBossKoopaJrDemo_c`: 26 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Rec80665240Current, RecBossKoopaJrDemoSlot3f0, RecDaBossKoopaJrDemoSortPlayersCurrent, RecDaBossKoopaJrDemoSortPlayersCursor, RecDaBossKoopaJrDemoSortPlayersNext, RecDaBossKoopaJrDemoUnk420, RecDaBossKoopaJrDemoUnk424, RecDaBossKoopaJrDemoUnk470, RecGlobal80429d48, RecGlobal80429dd0, RecGlobal80429f10, RecGlobal8042a1c8, RecGlobal8042a328, RecResultOf80162d00BossKoopaJrDemo};
use crate::game::layouts::{DaPlBase};
use crate::bosses::boss::object_method;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DActor, DActorState, DaBossKoopaJrDemo};
use crate::game::bases::*;


/// Gathers the active players into the four slots and sorts them by `x`.
///
/// # Original
/// - Ghidra: `FUN_80662d30` at `0x80662D30` (220 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80662d30_FUN_80662d30.c`
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`) that
///   closed the body. It is the ordinary register-restore stub, not a GQR
///   bracket; the prologue `_savegpr_27` (`0x802DCD74`) was already unmodelled
///   and `r3` is the incoming `actor`.
///
/// # Arguments
/// * `actor` - live `0x490`-byte placement actor, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four actor pointers at `+0x408..+0x414` (zero for slots whose
/// mask bit is clear) and bubble-sorts them by the `x` coordinate at `+0xAC`
/// from largest to smallest.
///
/// # Safety
/// The main.dol player table and the four player actors must be live.
///
/// # Confidence
/// medium - the mask test, the four stores, the comparison and the swap are
/// literal; `0x8005F900` is the player fetch already modelled by
/// [`player_actor`].
pub unsafe fn da_boss_koopa_jr_demo_sort_players(actor: usize) {
    let mut packed = 0usize;
    for slot in 0..4usize {
        if da_boss_koopa_jr_demo_is_player_entry(actor, slot as u32) == 0 {
            platform::write_u32(actor + DaBossKoopaJrDemo::OFFSET_UNK_408 + slot * 4, 0);
        } else {
            let player = platform::call1(0x8005_F900, slot as u32) as usize;
            platform::write_u32(actor + DaBossKoopaJrDemo::OFFSET_UNK_408 + packed * 4, player as u32);
            packed += 1;
        }
    }

    // observed: six comparisons in a bubble sort; the swap keeps the larger
    // `+0xAC` first, so the slots end up in descending x order.
    for start in 0..3usize {
        let mut cursor = actor;
        for _ in 0..(3 - start) {
            let next = RecDaBossKoopaJrDemoSortPlayersCursor::at(cursor).unk_40c() as usize;
            let current = RecDaBossKoopaJrDemoSortPlayersCursor::at(cursor).unk_408() as usize;
            if next != 0
                && current != 0
                && RecDaBossKoopaJrDemoSortPlayersNext::at(next).unk_ac() < RecDaBossKoopaJrDemoSortPlayersCurrent::at(current).unk_ac()
            {
                RecDaBossKoopaJrDemoSortPlayersCursor::at(cursor).set_unk_408(next as u32);
                RecDaBossKoopaJrDemoSortPlayersCursor::at(cursor).set_unk_40c(current as u32);
            }
            cursor += 4;
        }
    }
}

/// Tests whether the chosen actor is close to the placement actor on `x`.
///
/// # Original
/// - Ghidra: `FUN_80663000` at `0x80663000` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80663000_FUN_80663000.c`
///
/// # Arguments
/// * `actor` - placement actor; `+0x3EC` caches the approach coordinate and
///   `+0x470` holds the chosen actor.
///
/// # Returns
/// `true` when the absolute difference is below the threshold at `0x807C8BC4`.
///
/// # Safety
/// The chosen actor at `+0x470` must be live.
///
/// # Confidence
/// high - the subtraction, the compiler's `fabs` idiom and one comparison are
/// all literal.
pub unsafe fn check_chosen_actor_near_x_80663000(actor: usize) -> bool {
    let chosen = DaBossKoopaJrDemo::at(actor).unk_470() as usize;
    let delta = DaBossKoopaJrDemo::at(actor).unk_3ec() - RecDaBossKoopaJrDemoUnk470::at(chosen).unk_ac();
    // observed: `if (fVar1 <= 0.0) fVar1 = -fVar1;` is the fabs idiom.
    let distance = if delta <= platform::read_f32(crate::platform::rel(0x807C_8BEC)) {
        -delta
    } else {
        delta
    };
    distance < platform::read_f32(crate::platform::rel(0x807C_8BC4))
}

/// Reports whether a player slot is enabled in the global player mask.
///
/// # Original
/// - Ghidra: `FUN_80663180` at `0x80663180` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80663180_FUN_80663180.c`
///
/// # Arguments
/// * `_actor` - unused by the C; the mask is global.
/// * `slot` - player index, `0..3` at every observed call site.
///
/// # Returns
/// `1` when bit `slot` of `0x80429CA8` is set, `0` otherwise. The C reaches
/// this by arithmetically shifting a negated masked word by 31.
///
/// # Safety
/// None; the global is always readable.
///
/// # Confidence
/// high - the shift/negate pair is the standard "nonzero to 1" idiom and the
/// mask global is explicit.
pub unsafe fn da_boss_koopa_jr_demo_is_player_entry(_actor: usize, slot: u32) -> u32 {
    let mask = platform::read_u8(0x8042_9CA8) as u32;
    let bit = 1u32 << (slot & 0x1F);
    ((mask & bit) != 0) as u32
}

/// Decides whether the placement actor may start its selection sequence.
///
/// # Original
/// - Ghidra: `FUN_80663210` at `0x80663210` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80663210_FUN_80663210.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `true` when the current character is unavailable or the debug bit `0x10`
/// is set; `false` when a live character exists and the bit is clear.
///
/// # Side effects
/// Calls the player query `0x800FBFB0` and the character test `0x800FAE40`.
///
/// # Safety
/// The main.dol player manager at `0x8042A1C8` must be initialised.
///
/// # Confidence
/// medium - the three-way guard is literal; the meaning of the character code
/// `0x25` and of the flag word `0x80429F80` is `// inferred:`.
pub unsafe fn check_query_and_flag_gate_80663210() -> bool {
    let manager = platform::read_u32(0x8042_A1C8) as usize;
    let character = RecGlobal8042a1c8::at(manager).unk_120c();
    if call0_ret(0x800F_BFB0) != 0
        && abi_call2!(0x800F_AE40, character as u32, 0x25) == 0
        && (platform::read_u32(0x8042_9F80) & 0x10) == 0
    {
        return false;
    }
    true
}

/// Returns the pending flag word when a global handle is still null.
///
/// # Original
/// - Ghidra: `FUN_80663290` at `0x80663290` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80663290_FUN_80663290.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte at `0x8042A180` while `0x80315B98` is zero, otherwise `0`.
///
/// # Safety
/// Both globals must be readable.
///
/// # Confidence
/// medium - `cntlzw` + `rlwinm 27,31,31` extracts bit 5 of `clz(v)`, which is 1
/// exactly for `v == 0`; the roles of the two globals are `// unknown:`.
pub unsafe fn da_boss_koopa_jr_demo_check_restart() -> u32 {
    // observed 0x806632A4..0x806632B0: `cntlzw`, `rlwinm 27,31,31`, `neg`,
    // `and` - the byte is returned only when the word is zero.
    if platform::read_u32(0x8031_5B98) == 0 {
        // observed: `lbz r0,-0x5E80(r3)` - a byte, zero-extended.
        platform::read_u8(0x8042_A180) as u32
    } else {
        0
    }
}

/// Republishes each player slot's approach coordinate as a 32-unit spread.
///
/// # Original
/// - Ghidra: `FUN_80662f40` at `0x80662F40` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80662f40_FUN_80662f40.c`
///
/// # Arguments
/// * `this` - placement actor; per-slot approach coordinates `+0x3EC + 4i` and
///   per-slot actor pointers `+0x408 + 4k`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to four `0x80052080(actor, &spread, 2.0)` publishes, one per enabled slot.
///
/// # Safety
/// `this` must be live, `[0x80429CA0]` must hold the player count, and every
/// non-null `+0x408` entry must be a live object.
///
/// # Confidence
/// high - the loop bound of four, the signed `i < count` guard, the reversed
/// `+0x408` index (`count - (i + 1)`) and the `32.0`/`2.0` constants are
/// literal. The export's opening `0x43300000`/`xoris` block and the
/// `0x802DCD74`/`0x802DCDC0` calls are the `_savegpr`/`_restgpr` frame around a
/// removed unreachable block, not arithmetic.
pub unsafe fn republish_approach_coords_80662f40(this: usize) {
    let count = platform::read_u32(0x8042_9CA0);
    let lift = platform::read_f32(crate::platform::rel(0x807C_8C08)); // 32.0

    let mut slot = 0usize;
    while slot < 4 {
        if (slot as i32) < count as i32 {
            let value = crate::platform::GuestLocal::new( lift + platform::read_f32(this + DaBossKoopaJrDemo::OFFSET_UNK_3EC + slot * 4));
            let index = count.wrapping_sub(slot as u32 + 1).wrapping_mul(4) as usize;
            let entry = platform::read_u32(this + DaBossKoopaJrDemo::OFFSET_UNK_408 + index);

            // observed: 0x80052080(actor, &spread, &2.0) publishes one ordered
            // entry; its contract is not visible in this REL.
            abi_call3!(
                0x8005_2080,
                entry,
                (value.as_ptr() as *const f32) as u32,
                crate::platform::rel(0x807C_8BD8u32)
            );
        }
        slot += 1;
    }
}

/// Rebuilds the four-entry player distance ladder under the actor.
///
/// The step is `(16.0 * 6.0) / (1 + count)` and entry `i` is
/// `+0x3E8 - step * i`, pushed to the player slot `+0x408[count - i - 1]`
/// through `0x80052080` with the `2.4` constant. Slots past the live count
/// reuse `+0x3E4`, and `+0x470` remembers the last player's word.
///
/// # Original
/// - Ghidra: `FUN_80662e10` at `0x80662E10` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80662e10_FUN_80662e10.c`
///
/// # Arguments
/// * `this` - live ladder object; span `+0x3E8`, floor `+0x3E4`, four levels
///   `+0x3EC`, four player words `+0x408`, latch `+0x470`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the four levels and `+0x470`, and calls `0x80052080` per live slot.
///
/// # Safety
/// `this` must be live; the four `+0x408` words must be players or null.
///
/// # Confidence
/// high - `count` is the main.dol word `0x80429CA0`, `0x807C8BE4`/`8B84`/`8BF0`
/// are `16.0`/`6.0`/`1.0`, and `0x807C8B88` is `2.4`. The prologue's
/// `_savegpr` at `0x802DCD6C` is the compiler helper named in the brief, so the
/// missing `this` argument comes back from `r3`.
pub unsafe fn da_boss_koopa_jr_demo_calc_player_walk_pos(this: usize) {
    let count = platform::read_i32(0x8042_9CA0);
    let step = (platform::read_f32(crate::platform::rel(0x807C_8BE4)) * platform::read_f32(crate::platform::rel(0x807C_8B84)))
        / (platform::read_f32(crate::platform::rel(0x807C_8BF0)) + count as f32);

    for index in 0..4i32 {
        if index < count {
            let level = DaBossKoopaJrDemo::at(this as usize).unk_3e8() - step * index as f32;
            platform::write_f32(this + DaBossKoopaJrDemo::OFFSET_UNK_3EC + index as usize * 4, level);
            let slot = this + DaBossKoopaJrDemo::OFFSET_UNK_408 + ((count - (index + 1)) as u32).wrapping_mul(4) as usize;
            let player = platform::read_u32(slot) as usize;
            abi_call3!(
                0x8005_2080,
                player,
                this + DaBossKoopaJrDemo::OFFSET_UNK_3EC + index as usize * 4,
                crate::platform::rel(0x807C_8B88u32)
            );
        } else {
            platform::write_f32(
                this + DaBossKoopaJrDemo::OFFSET_UNK_3EC + index as usize * 4,
                DaBossKoopaJrDemo::at(this as usize).unk_3e4(),
            );
        }
    }

    let last = this + DaBossKoopaJrDemo::OFFSET_UNK_408 + ((count - 1) as u32).wrapping_mul(4) as usize;
    DaBossKoopaJrDemo::at(this as usize).set_unk_470(platform::read_u32(last));
}

/// Scores each player's x offset against the ladder and reports the verdict.
///
/// For every live player slot it takes the level `+0x3EC` minus the player's
/// `+0xAC`, folds the delta to its absolute value, scales it by `2.4 / 64.0`,
/// clamps it up to `1.0`, and hands it to `0x80052080` alongside the level.
/// The routine returns `1` only when every published value stayed `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80663050` at `0x80663050` (296 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80663050_FUN_80663050.c`
///
/// # Arguments
/// * `this` - live ladder object; levels `+0x3EC`, player words `+0x408`.
///
/// # Returns
/// `1` when no published ratio differed from `1.0`, `0` otherwise. The export
/// prints `void`; the raw `mr r3,r28` before `_restgpr` at `0x80663140` carries
/// the `r28` verdict out.
///
/// # Side effects
/// Calls `0x80052080` once per live slot, which may rewrite the ratio.
///
/// # Safety
/// `this` must be live and the four `+0x408` words must be players or null.
///
/// # Confidence
/// high - `0x807C8B88`/`8B90`/`8BC4`/`8BEC` are `2.4`/`1.0`/`64.0`/`0.0`, the
/// `fcmpo`/`fneg` absolute-value fold and the post-call re-read of the stack
/// ratio are literal, and the loop bound is the same `0x80429CA0` count as
/// [`da_boss_koopa_jr_demo_calc_player_walk_pos`].
pub unsafe fn call_player_x_targets_80663050(this: usize) -> u32 {
    let count = platform::read_i32(0x8042_9CA0);
    let mut result = 1u32;

    for index in 0..4i32 {
        if index < count {
            let level = this + DaBossKoopaJrDemo::OFFSET_UNK_3EC + index as usize * 4;
            let slot = this + DaBossKoopaJrDemo::OFFSET_UNK_408 + ((count - (index + 1)) as u32).wrapping_mul(4) as usize;
            let player = platform::read_u32(slot) as usize;

            let mut value = crate::platform::GuestLocal::new( platform::read_f32(level) - DBaseActor::at(player).pos().x());
            if *value <= 0.0 {
                *value = -*value;
            }
            *value = platform::read_f32(crate::platform::rel(0x807C_8B88)) * (*value / platform::read_f32(crate::platform::rel(0x807C_8BC4)));
            if *value < platform::read_f32(crate::platform::rel(0x807C_8B90)) {
                *value = platform::read_f32(crate::platform::rel(0x807C_8B90));
            }

            abi_call3!(
                0x8005_2080,
                player,
                level,
                (value.as_mut_ptr() as *mut f32) as u32
            );
            if *value != platform::read_f32(crate::platform::rel(0x807C_8B90)) {
                result = 0;
            }
        }
    }

    result
}


// ---------------------------------------------------------------------------
// Wave 10: Koopa boss props, lift props, line train and mini-game gun actors
//
// Each cluster is anchored by its `StateID` registration table: the
// `s_da<Class>_c__StateID_*` strings name the class, and the callback passed
// to `push_registry_node_80600160` is the destructor used by that table. Constructors carry no
// class string, so their class attribution is `// inferred:` from the adjacent
// table and the vtable cluster.
// ---------------------------------------------------------------------------

/// Registers the five `daBossKoopaJrDemo_c` states and their tuning block.
///
/// The function first copies four words from `main.dol` constants into the
/// class configuration area at `0x807E78C4..0x807E78D8`, pushes a class-name
/// node with the unexported callback `0x80665040`, and copies one more word to
/// `0x80828EE4`. It then builds five descriptor/parameter pairs. The first four
/// share the state vtable `0x807E7C68`, use the destructor `0x806650C0`, and
/// store a handler object returned by a small constant getter at `desc + 0x30`.
/// The fifth uses vtable `0x807E7C9C` and destructor `0x80665060`.
///
/// # Original
/// `FUN_80664BA0`, `0x80664BA0`, 1180 bytes,
/// `work/ghidra/rel-d_basesNP/export/80664ba0_FUN_80664ba0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the class configuration words, builds five 0x30-byte state
/// descriptors plus their `desc - 0x10` link nodes, and pushes six nodes onto
/// the global registry through [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every name, parameter block, vtable and getter call is explicit; only
/// the role of `0x80665040` is unknown.
pub unsafe fn register_koopa_jr_demo_states_80664ba0() {
    platform::write_u32(crate::platform::rel(0x807E_78C4), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x807E_78D0), platform::read_u32(crate::platform::rel(0x807C_8C24)));
    platform::write_u32(crate::platform::rel(0x807E_78D4), platform::read_u32(crate::platform::rel(0x807C_8C28)));
    platform::write_u32(crate::platform::rel(0x807E_78D8), platform::read_u32(crate::platform::rel(0x807C_8C2C)));

    // unknown: 0x80665040 has no exported function body; it is stored as the
    // callback of the class-name node and receives `(0, 0xFFFFFFFF)` on teardown.
    push_registry_node_80600160(0, crate::platform::rel(0x8066_5040), crate::platform::rel(0x8082_8ED8));
    platform::write_u32(crate::platform::rel(0x8082_8EE4), platform::read_u32(0x8042_CF84));

    register_state_desc(
        crate::platform::rel(0x8082_8EF4),
        crate::platform::rel(0x807E_7B94),
        crate::platform::rel(0x807E_7C68),
        crate::platform::rel(0x807E_7AE0),
        crate::platform::rel(0x8066_50C0),
        crate::platform::rel(0x8082_8EE8),
    );
    // observed: 0x80665150 is a 12-byte getter that returns 0x80352670.
    platform::write_u32(crate::platform::rel(0x8082_8EF4) + 0x30, call0_ret(crate::platform::rel(0x8066_5150)));

    register_state_desc(
        crate::platform::rel(0x8082_8F34),
        crate::platform::rel(0x807E_7BB8),
        crate::platform::rel(0x807E_7C68),
        crate::platform::rel(0x807E_7B04),
        crate::platform::rel(0x8066_50C0),
        crate::platform::rel(0x8082_8F28),
    );
    // observed: 0x80665140 returns the constant handler 0x803526B0.
    platform::write_u32(crate::platform::rel(0x8082_8F34) + 0x30, call0_ret(crate::platform::rel(0x8066_5140)));

    register_state_desc(
        crate::platform::rel(0x8082_8F74),
        crate::platform::rel(0x807E_7BE4),
        crate::platform::rel(0x807E_7C68),
        crate::platform::rel(0x807E_7B28),
        crate::platform::rel(0x8066_50C0),
        crate::platform::rel(0x8082_8F68),
    );
    // observed: 0x80665130 returns the constant handler 0x803526F0.
    platform::write_u32(crate::platform::rel(0x8082_8F74) + 0x30, call0_ret(crate::platform::rel(0x8066_5130)));

    register_state_desc(
        crate::platform::rel(0x8082_8FB4),
        crate::platform::rel(0x807E_7C0C),
        crate::platform::rel(0x807E_7C68),
        crate::platform::rel(0x807E_7B4C),
        crate::platform::rel(0x8066_50C0),
        crate::platform::rel(0x8082_8FA8),
    );
    // observed: 0x80665120 returns the constant handler 0x80352730.
    platform::write_u32(crate::platform::rel(0x8082_8FB4) + 0x30, call0_ret(crate::platform::rel(0x8066_5120)));

    // The demo state has no extra handler word in the C body.
    register_state_desc(
        crate::platform::rel(0x8082_8FF8),
        crate::platform::rel(0x807E_7C38),
        crate::platform::rel(0x807E_7C9C),
        crate::platform::rel(0x807E_7B70),
        crate::platform::rel(0x8066_5060),
        crate::platform::rel(0x8082_8FE8),
    );
}

/// Destroys one registered `daBossKoopaJrDemo_c` demo-state object.
///
/// # Original
/// `FUN_80665060`, `0x80665060`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80665060_FUN_80665060.c`.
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
pub unsafe fn destroy_demo_state_80665060(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Destroys one of the four shared `daBossKoopaJrDemo_c` battle-state objects.
///
/// # Original
/// `FUN_806650C0`, `0x806650C0`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/806650c0_FUN_806650c0.c`.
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
/// high - the four battle-state registrations all name this callback.
pub unsafe fn destroy_state_object_806650c0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

// ---------------------------------------------------------------------------
// Wave 96: the `0x8066` bucket's player-placement actor, the `lift_zen_kaiten`
// variant and four contiguous actor tails
// ---------------------------------------------------------------------------
//
// Six clusters inside the `0x8066` bucket.
//
// The first is the `0x490`-byte four-player placement actor built by
// [`da_boss_koopa_jr_demo_c_class_init`]. It owns the player mask `+0x408..+0x414`, the four player
// slots it gathers in [`da_boss_koopa_jr_demo_sort_players`], the timer `+0x3D0`, the state word
// `+0x360`, the two chosen actors `+0x420`/`+0x424` and the collision block
// `+0x1EC`. Its start-up [`da_boss_koopa_jr_demo_initialize_state_demo_after_jr_c_battle`] clears the mask and sorts the slots.
//
// The second is the `0x530`-byte transform actor built by [`da_boss_koopa_rubble_c_class_init`]
// (vtable `0x807E7DA8`, transform `+0x3F0`, matrix `+0x7C`), whose writer is
// [`rebuild_rubble_transform_80665750`].
//
// The third is the `0x528`-byte sibling built by [`da_boss_koopa_scaffold_c_class_init`] (vtable
// `0x807E8108`, transform `+0x3F0`, timer `+0x430`), with its offset writer
// [`rebuild_scaffold_transform_80666d00`] and timer start [`forward_to_d_bg_ctr_release_80666e40`].
//
// The fourth is the actor at `0x80667D00..0x80668300`: a ground probe
// (`+0x1EC`/`+0x274`/`+0x2DC`), a point emitter, an interface reset, a frame
// driver and a destructor.
//
// The fifth is the `lift_zen_kaiten` elevator built by [`class_init_80668480`]: the
// variant initialiser [`init_cage_block_variant_806687a0`] indexes the three parallel 12-byte
// tables at `0x807C8D40`/`0x807C8D44`/`0x807C8D48` and reuses the BRRES
// loader [`load_lift_zen_kaiten_80668670`]; the six-element `0xE4`-stride array at `+0x418` is
// built and torn down here.
//
// The sixth is the contiguous `0x80669230..0x80669530` run: the rider slot
// query [`find_cannon_pipe_player_80669230`], the contact gate [`gate_cannon_pipe_contact_806692b0`], the slot claim
// [`claim_cannon_pipe_slot_806693d0`] and the two-pass `0x60`-byte element array
// (`+0x69C..+0x75C`) with its per-variant pointer table.

/// Allocates and constructs the `0x490`-byte four-player placement actor.
///
/// # Original
/// - Ghidra: `FUN_806629f0` at `0x806629F0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806629f0_FUN_806629f0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the allocator refuses.
///
/// # Side effects
/// Installs vtable `0x807E79A4` at `+0x60`, clears the timer word `+0x3D8`
/// and constructs the embedded object at `+0x43C`.
///
/// # Safety
/// Must run on the target allocator with `0x800E7BA0` available.
///
/// # Confidence
/// high - the allocation size, vtable and the two embedded stores are literal.
pub unsafe fn da_boss_koopa_jr_demo_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x490) as usize;
    if actor != 0 {
        // observed: Ghidra drops 0x80066FC0's `this`; every sibling
        // constructor in this file passes the new object.
        abi_call1!(0x8006_6FC0, actor);
        DaBossKoopaJrDemo::at(actor).set_base_id(0);
        platform::write_u32(actor + DaBossKoopaJrDemo::OFFSET_VPTR, crate::platform::rel(0x807E_79A4));
        // unknown: 0x800E7BA0 constructs the embedded object at +0x43C.
        abi_call1!(0x800E_7BA0, actor + DaBossKoopaJrDemo::OFFSET_DISP);
    }
    actor
}

/// Starts the placement sequence: cues a sound and sets the mode word.
///
/// # Original
/// - Ghidra: `FUN_806632d0` at `0x806632D0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806632d0_FUN_806632d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `1`, the C's constant.
///
/// # Side effects
/// Calls `0x8005C930` with the handle from `0x80429C94` and writes `1` to
/// `0x80429F10 + 0x15C`.
///
/// # Safety
/// Both globals must hold initialised objects.
///
/// # Confidence
/// medium - the call and the store are literal; what `+0x15C` gates is
/// `// unknown:`.
pub unsafe fn start_player_demo_control_806632d0() -> u32 {
    abi_call1!(0x8005_C930, platform::read_u32(0x8042_9C94));
    let manager = platform::read_u32(0x8042_9F10) as usize;
    RecGlobal80429f10::at(manager).set_unk_15c(1);
    1
}

/// Clears the placement mode word.
///
/// # Original
/// - Ghidra: `FUN_80664050` at `0x80664050` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80664050_FUN_80664050.c`
///
/// # Arguments
/// * `r3`..`r10`, `f1`..`f8` - the caller's argument registers. The original
///   sets none of them before its `bl 0x8001D090` (0x8066405C), so the callee
///   gets the caller's: it reads `r3` (`mr r31,r3`, the object whose `+0x3D8`
///   and `+0x3D4` it uses) and, further down, more of them.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8001D090` and writes `0` to `0x80429F10 + 0x15C`.
///
/// # Safety
/// The manager at `0x80429F10` must be live; `r3` must be what `0x8001D090`
/// expects.
///
/// # Confidence
/// medium - the call and the store are literal; `0x8001D090` has no export.
#[allow(clippy::too_many_arguments)]
pub unsafe fn da_boss_koopa_jr_demo_initialize_state_battle_in(
    r3: u32,
    r4: u32,
    r5: u32,
    r6: u32,
    r7: u32,
    r8: u32,
    r9: u32,
    r10: u32,
    f1: f64,
    f2: f64,
    f3: f64,
    f4: f64,
    f5: f64,
    f6: f64,
    f7: f64,
    f8: f64,
) {
    // observed: every argument register goes through unchanged (0x8066405C).
    let callee = crate::platform::guest_fn!(
        0x8001_D090usize,
        fn(u32, u32, u32, u32, u32, u32, u32, u32, f64, f64, f64, f64, f64, f64, f64, f64)
    );
    callee(r3, r4, r5, r6, r7, r8, r9, r10, f1, f2, f3, f4, f5, f6, f7, f8);
    let manager = platform::read_u32(0x8042_9F10) as usize;
    RecGlobal80429f10::at(manager).set_unk_15c(0);
}

/// Starts the placement actor and enters its first state.
///
/// # Original
/// - Ghidra: `FUN_80664580` at `0x80664580` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80664580_FUN_80664580.c`
///
/// # Arguments
/// * `actor` - live `0x490`-byte placement actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the byte at `0x80429D48 + 0xBCA`, clears `0x8042A328 + 0x452`, calls
/// the camera/effect helper `0x800E3910(0x8042A070, 400)`, gathers the players
/// with [`da_boss_koopa_jr_demo_sort_players`], then clears `+0x3D0` and sets state `+0x360 = 1`.
///
/// # Safety
/// The three globals and the player table must be initialised.
///
/// # Confidence
/// medium - every store and call is literal; the three globals' owners are
/// `// inferred:` from the sibling functions.
pub unsafe fn da_boss_koopa_jr_demo_initialize_state_demo_after_jr_c_battle(actor: usize) {
    let tracker = platform::read_u32(0x8042_9D48) as usize;
    RecGlobal80429d48::at(tracker).set_unk_bca(1);
    let camera = platform::read_u32(0x8042_A328) as usize;
    RecGlobal8042a328::at(camera).set_unk_452(0);
    abi_call2!(0x800E_3910, platform::read_u32(0x8042_A070), 400);

    platform::in_frame(crate::platform::rel(0x8066_2D30u32), || da_boss_koopa_jr_demo_sort_players(actor));

    DaBossKoopaJrDemo::at(actor as usize).set_unk_3d0(0);
    DActor::at(actor as usize).set_action_state(1);
}

/// Thirteen-state transition controller linking two actors.
///
/// Decrements the shared `+0x3D0` timer, ticks the global `787` cue, and then
/// runs one of thirteen states: the `+0x424`/`+0x420` link, the camera-zoom
/// tween into `[0x80429DD0]+0x90110`, the four player emotes `165..168`, the
/// squared-distance gate and the terminal `0x80102260` fade.
///
/// # Original
/// - Ghidra: `FUN_80664610` at `0x80664610` (1,292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80664610_FUN_80664610.c`
///
/// # Arguments
/// * `this` - controller; state `+0x360`, timer `+0x3D0`, link actors
///   `+0x424`/`+0x420`, player `+0x470`, camera value `+0x418`/`+0x41C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances `+0x360`, writes `+0x3D0`, `+0x41C`, `+0x418` and the camera zoom,
/// edits bit 3 of both actors' `+0x120`, plays emotes `165..168` and the virtual
/// ids `67`/`68`, and finally calls `0x80102260(3, 0, 0, 5)`.
///
/// # Safety
/// `this` and both link actors must be live; the globals `0x80429D64`,
/// `0x80429C94`, `0x80429CA0` and `0x80429DD0` must be initialised.
///
/// # Confidence
/// medium - every state, timer, emote id and the state-7 `dx*dx+dy*dy+dz*dz`
/// reduction are literal. The export has **no** `+0x3D0` gate in state 7, so the
/// distance test runs on every tick; the two-actor link API is claimed by
/// address only.
pub unsafe fn da_boss_koopa_jr_demo_execute_state_demo_after_jr_c_battle(this: usize) {
    if (DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32) > 0 {
        let next = (DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32) - 1;
        DaBossKoopaJrDemo::at(this as usize).set_unk_3d0((next) as u32);
    }
    {
        let manager = platform::read_u32(0x8042_9D64) as usize;
        abi_call3!(ptr_at(ptr_at(manager) + 0x28), manager, 0x313, 0);
    }

    let state = DActor::at(this as usize).action_state() as i32;
    match state {
        0 => {
            abi_call1!(0x8005_C930, platform::read_u32(0x8042_9C94));
            DActor::at(this as usize).set_action_state((state + 1) as u32);
        }
        1 => {
            let first = DaBossKoopaJrDemo::at(this as usize).unk_424();
            abi_call1!(crate::platform::rel(0x8072_11D0), first);
            let slot = platform::read_i32(0x8042_9CA0) - 1;
            abi_call2!(
                crate::platform::rel(0x8072_1290),
                first,
                platform::read_u32(this + DaBossKoopaJrDemo::OFFSET_UNK_408 + slot as usize * 4)
            );
            DaBossKoopaJrDemo::at(this as usize).set_unk_3d0((0x96) as u32);
            DActor::at(this as usize).set_action_state((state + 1) as u32);
        }
        2 => {
            if (DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32) == 0 {
                DaBossKoopaJrDemo::at(this as usize).set_unk_41c(platform::read_f32(crate::platform::rel(0x807C_8BF0)));
                abi_call1!(crate::platform::rel(0x8066_2E10), this);
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        3 => {
            call_f32x2_u32(
                0x8015_F470,
                DaBossKoopaJrDemo::at(this as usize).unk_41c(),
                platform::read_f32(crate::platform::rel(0x807C_8BD0)),
                (this + DaBossKoopaJrDemo::OFFSET_UNK_418) as u32,
            );
            let camera = platform::read_u32(0x8042_9DD0) as usize;
            RecGlobal80429dd0::at(camera).set_unk_90110(DaBossKoopaJrDemo::at(this as usize).unk_418());
            if abi_call1!(crate::platform::rel(0x8066_3000), this) != 0 && abi_call1!(crate::platform::rel(0x8066_3050), this) != 0 {
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        4 => {
            call_f32x2_u32(
                0x8015_F470,
                DaBossKoopaJrDemo::at(this as usize).unk_41c(),
                platform::read_f32(crate::platform::rel(0x807C_8BD0)),
                (this + DaBossKoopaJrDemo::OFFSET_UNK_418) as u32,
            );
            let camera = platform::read_u32(0x8042_9DD0) as usize;
            RecGlobal80429dd0::at(camera).set_unk_90110(DaBossKoopaJrDemo::at(this as usize).unk_418());
            let mut all = true;
            for slot in 0..4u32 {
                let player = abi_call1!(0x8005_F900, slot);
                let present = abi_call2!(crate::platform::rel(0x8066_3180), this, slot);
                if present != 0 && abi_call1!(0x8005_2030, player) == 0 {
                    all = false;
                }
            }
            if all {
                DaBossKoopaJrDemo::at(this as usize).set_unk_3d0((0x1E) as u32);
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        5 => {
            if (DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32) == 0 {
                let second = DaBossKoopaJrDemo::at(this as usize).unk_420() as usize;
                let vtable = RecDaBossKoopaJrDemoUnk420::at(second).unk_60() as usize;
                abi_call2!(ptr_at(vtable + 0xD4), second, crate::platform::rel(0x8082_BCC4u32));
                DaBossKoopaJrDemo::at(this as usize).set_unk_3d0((0x1E) as u32);
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        6 => {
            if (DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32) == 0 {
                for slot in 0..4u32 {
                    let player = abi_call1!(0x8005_F900, slot);
                    let present = abi_call2!(crate::platform::rel(0x8066_3180), this, slot);
                    if present != 0 {
                        abi_call2!(0x8005_2170, player, 0xA5);
                        if player == DaBossKoopaJrDemo::at(this as usize).unk_470() {
                            let vtable = platform::read_u32(player as usize + DActor::OFFSET_VPTR) as usize;
                            abi_call3!(ptr_at(vtable + vslot::DA_PL_BASE_START_CUE_ROW_IF_SOUND_ON), player, 0x43, 0);
                        }
                    }
                }
                abi_call2!(
                    crate::platform::rel(0x8072_1290),
                    DaBossKoopaJrDemo::at(this as usize).unk_424(),
                    DaBossKoopaJrDemo::at(this as usize).unk_420()
                );
                let first = DaBossKoopaJrDemo::at(this as usize).unk_424() as usize;
                let second = DaBossKoopaJrDemo::at(this as usize).unk_420() as usize;
                RecDaBossKoopaJrDemoUnk424::at(first).set_unk_120(RecDaBossKoopaJrDemoUnk424::at(first).unk_120() & 0xFFFF_FFF7);
                RecDaBossKoopaJrDemoUnk420::at(second).set_unk_120(RecDaBossKoopaJrDemoUnk420::at(second).unk_120() | 8);
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        7 => {
            for slot in 0..4u32 {
                let player = abi_call1!(0x8005_F900, slot);
                let present = abi_call2!(crate::platform::rel(0x8066_3180), this, slot);
                if present != 0 && abi_call1!(0x8005_2030, player) != 0 {
                    abi_call2!(0x8005_2170, player, 0xA6);
                }
            }
            let first = DaBossKoopaJrDemo::at(this as usize).unk_424() as usize;
            let second = DaBossKoopaJrDemo::at(this as usize).unk_420() as usize;
            let dx = RecDaBossKoopaJrDemoUnk420::at(second).unk_ac() - RecDaBossKoopaJrDemoUnk424::at(first).unk_ac();
            let dy = RecDaBossKoopaJrDemoUnk420::at(second).unk_b0() - RecDaBossKoopaJrDemoUnk424::at(first).unk_b0();
            let dz = RecDaBossKoopaJrDemoUnk420::at(second).unk_b4() - RecDaBossKoopaJrDemoUnk424::at(first).unk_b4();
            // observed: the three paired-single words reduce the low lane to
            // `dx*dx + dy*dy + dz*dz`; `0x807C8BCC` is `500.0`.
            // `ps_mul f2=(dx,dy)^2`, `ps_madd f1=dz*dz+f2` (fused, then single),
            // `ps_sum0`: (dz*dz + dx*dx) + dy*dy, in that order.
            let dx2 = dx * dx;
            let dy2 = dy * dy;
            let lane = ((dz as f64) * (dz as f64) + dx2 as f64) as f32;
            if lane + dy2 < platform::read_f32(crate::platform::rel(0x807C_8BCC)) {
                // r3 = +0x424, r4 = +0x420 (0x8066493C/0x80664944).
                platform::call2(crate::platform::rel(0x8072_1270), first as u32, second as u32);
                DaBossKoopaJrDemo::at(this as usize).set_unk_3d0((0x14) as u32);
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        8 => {
            if (DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32) == 0 {
                abi_call1!(crate::platform::rel(0x8066_2F40), this);
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        9 => {
            let player = DaBossKoopaJrDemo::at(this as usize).unk_470();
            if abi_call1!(0x8005_2030, player) != 0 {
                for slot in 0..4u32 {
                    let slot_player = abi_call1!(0x8005_F900, slot);
                    if abi_call2!(crate::platform::rel(0x8066_3180), this, slot) != 0 {
                        abi_call2!(0x8005_2170, slot_player, 0xA7);
                    }
                }
                let vtable = platform::read_u32(player as usize + DActor::OFFSET_VPTR) as usize;
                abi_call3!(ptr_at(vtable + vslot::DA_PL_BASE_START_CUE_ROW_IF_SOUND_ON), player, 0x44, 0);
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        10 => {
            let animation = object_method(DaBossKoopaJrDemo::at(this as usize).unk_470() as usize + 0xDE8, 4);
            if call_f32_u32(0x8016_90E0, platform::read_f32(crate::platform::rel(0x807C_8BDC)), (animation + 0x28) as u32)
                != 0
            {
                for slot in 0..4u32 {
                    let player = abi_call1!(0x8005_F900, slot);
                    if abi_call2!(crate::platform::rel(0x8066_3180), this, slot) != 0 {
                        abi_call2!(0x8005_2170, player, 0xA8);
                    }
                }
                DaBossKoopaJrDemo::at(this as usize).set_unk_3d0((0x5A) as u32);
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        11 => {
            if (DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32) == 0 {
                DActor::at(this as usize).set_action_state((state + 1) as u32);
            }
        }
        12 => {
            abi_call4!(0x8010_2260, 3, 0, 0, 5);
        }
        _ => {}
    }
}

/// Five-state player-contact machine: arms an 80-frame window, drives every
/// registered player's Y target while the region predicate is set, parks them
/// with `0x93`, then publishes the region flag and plays the name-gated cue.
///
/// State `+0x360` is advanced, never reset, by this body. `+0x3D0` is the single
/// countdown and takes `80`, `20` and a `-1` per tick. The per-player Y target
/// `+0x3EC + 4*n` advances only for players accepted by `0x80663180`.
///
/// # Original
/// - Ghidra: `FUN_806639a0` at `0x806639A0` (1,096 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806639a0_FUN_806639a0.c`
///
/// # Arguments
/// * `this` - the trigger: state `+0x360`, countdown `+0x3D0`, player actor
///   `+0x470`, per-player targets `+0x3EC`, object id `+0x3D8`, interface
///   `+0x394`, widget `+0x43C`/`+0x460`, base/clamped Y `+0x47C`/`+0x480`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x3D0`, advances `+0x360`, writes `+0x480`/`+0x460`, sets
/// `0x8042A180`, and calls the player API (`0x80052080`, `0x80051F30`,
/// `0x80052170`, `0x8005CA50`, `0x8005E910`/`0x8005E930`).
///
/// # Safety
/// `this` and the two player globals `0x80429C94`/`0x80429CA0` must be live; the
/// two name constants and `0x803526F0` are read as data words by address.
///
/// # Confidence
/// medium - every branch, store, call and constant is literal. The wave-143
/// prose compared the state against `this + 0x360`; the raw words compare
/// `[0x80162D00(+0x3D8)] + 0x360` instead, which is what this body does.
pub unsafe fn run_player_demo_sequence_806639a0(this: usize) {
    let player_state = platform::read_u32(0x8042_9C94) as usize;
    let countdown = DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32;
    if countdown > 0 {
        DaBossKoopaJrDemo::at(this as usize).set_unk_3d0((countdown - 1) as u32);
    }

    match DActor::at(this as usize).action_state() as i32 {
        0 => {
            // Wait until player mode 3 is clear, then arm the 80-frame window.
            if abi_call2!(0x8004_DB40, DaBossKoopaJrDemo::at(this as usize).unk_470(), 3u32) == 0 {
                DaBossKoopaJrDemo::at(this as usize).set_unk_3d0((80) as u32);
                DActor::at(this as usize).set_action_state((1) as u32);
            }
        }
        1 => {
            let mut target = this + DaBossKoopaJrDemo::OFFSET_UNK_3EC;
            let mut ok = true;
            let count = platform::read_u32(0x8042_9CA0);
            let mut index = 0u32;
            while index < count {
                let actor = abi_call1!(0x8006_01E0, index);
                let state = abi_call1!(0x8005_F900, actor) as usize;
                // observed: the registration test re-runs the actor lookup.
                let actor = abi_call1!(0x8006_01E0, index);
                if abi_call2!(crate::platform::rel(0x8066_3180), this, actor) != 0 {
                    if (DaPlBase::at(state).flags_10d4() & 1) == 0
                        || (call0_ret(crate::platform::rel(0x8066_3290)) == 0
                            && (DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32) != 0)
                    {
                        ok = false;
                    } else {
                        // third argument is the 2.4 scale at 0x807C8B88.
                        abi_call3!(0x8005_2080, state, target, crate::platform::rel(0x807C_8B88u32));
                    }
                    target += 4;
                }
                index += 1;
            }

            if call0_ret(crate::platform::rel(0x8066_3290)) == 0 {
                let sound = DaBossKoopaJrDemo::at(this as usize).unk_470() as usize + 0xEA4;
                if (DaBossKoopaJrDemo::at(this as usize).unk_3d0() as i32) == 0 {
                    abi_call2!(0x8005_E930, sound, 1u32);
                } else {
                    abi_call2!(0x8005_E910, sound, 1u32);
                }
            }

            // observed: two Y windows; the region predicate picks which.
            let y = platform::read_f32(DaBossKoopaJrDemo::at(this as usize).unk_470() as usize + 0xB0);
            let (low, high) = if call0_ret(crate::platform::rel(0x8066_3290)) != 0 {
                (
                    platform::read_f32(crate::platform::rel(0x807C_8BA0)), // -708.0
                    platform::read_f32(crate::platform::rel(0x807C_8B9C)), // -660.0
                )
            } else {
                (
                    platform::read_f32(crate::platform::rel(0x807C_8BAC)), // -740.0
                    platform::read_f32(crate::platform::rel(0x807C_8BA8)), // -628.0
                )
            };
            if low < y && y < high {
                DaBossKoopaJrDemo::at(this as usize).set_unk_480(DaBossKoopaJrDemo::at(this as usize).unk_47c() - (high - y));
                // observed: f1 is the value just stored to `+0x480`.
                let f = crate::platform::guest_fn!(0x800E_80C0, fn(u32, f32) -> u32);
                f((this + DaBossKoopaJrDemo::OFFSET_DISP) as u32, DaBossKoopaJrDemo::at(this as usize).unk_480());
                DaBossKoopaJrDemo::at(this as usize).set_unk_460(DaBossKoopaJrDemo::at(this as usize).unk_480());
            }

            if ok {
                DaBossKoopaJrDemo::at(this as usize).set_unk_3d0((20) as u32);
                DActor::at(this as usize).set_action_state((2) as u32);
            }
        }
        2 => {
            let mut all = true;
            let count = platform::read_u32(0x8042_9CA0);
            let mut index = 0u32;
            while index < count {
                let actor = abi_call1!(0x8006_01E0, index);
                let state = abi_call1!(0x8005_F900, actor) as usize;
                let actor = abi_call1!(0x8006_01E0, index);
                if abi_call2!(crate::platform::rel(0x8066_3180), this, actor) != 0 {
                    if abi_call1!(0x8005_2120, state) != 0 {
                        all = false;
                    }
                    if abi_call1!(0x8005_2030, state) != 0
                        && (DaPlBase::at(state).flags_10d4() & 1) != 0
                    {
                        abi_call2!(0x8005_1F30, state, 0u32);
                        abi_call2!(0x8005_2170, state, 0x93u32); // 147
                    }
                }
                index += 1;
            }

            if all && abi_call1!(0x8005_CDD0, player_state) != 0 {
                if call0_ret(crate::platform::rel(0x8066_3290)) != 0 {
                    let object = abi_call1!(0x8016_2D00, DaBossKoopaJrDemo::at(this as usize).base_id());
                    abi_call1!(crate::platform::rel(0x80C3_27E0), object);
                }
                DActor::at(this as usize).set_action_state(((DActor::at(this as usize).action_state() as i32) + 1) as u32);
            }
        }
        3 => {
            // observed: three virtual hops object -> +0x60[0x3F0] ->
            // +0x394[0x28] -> [0][0x14](name).
            let object = abi_call1!(0x8016_2D00, DaBossKoopaJrDemo::at(this as usize).base_id()) as usize;
            let class_vtable = RecResultOf80162d00BossKoopaJrDemo::at(object).unk_60() as usize;
            let node = abi_call1!(ptr_at(class_vtable + 0x3F0), object) as usize;
            let interface_vtable = RecBossKoopaJrDemoSlot3f0::at(node).unk_394() as usize;
            let interface = abi_call1!(ptr_at(interface_vtable + 0x28), node + RecBossKoopaJrDemoSlot3f0::OFFSET_UNK_394) as usize;
            let name_vtable = platform::read_u32(interface) as usize;
            if abi_call2!(ptr_at(name_vtable + 0x14), interface, crate::platform::rel(0x8082_B5ACu32)) != 0 {
                abi_call2!(0x8005_CA50, player_state, 1u32);
                DActor::at(this as usize).set_action_state(((DActor::at(this as usize).action_state() as i32) + 1) as u32);
            }

            if call0_ret(crate::platform::rel(0x8066_3290)) == 0 {
                let interface_vtable = RecBossKoopaJrDemoSlot3f0::at(node).unk_394() as usize;
                let interface = abi_call1!(ptr_at(interface_vtable + 0x28), node + RecBossKoopaJrDemoSlot3f0::OFFSET_UNK_394) as usize;
                let name_vtable = platform::read_u32(interface) as usize;
                if abi_call2!(ptr_at(name_vtable + 0x14), interface, crate::platform::rel(0x80C6_F6B0u32)) != 0
                    && RecResultOf80162d00BossKoopaJrDemo::at(object).unk_360() > 4
                {
                    // observed: 0.022 from 0x807C8BA4.
                    call_f32_u32(crate::platform::rel(0x8066_3DF0), platform::read_f32(crate::platform::rel(0x807C_8BA4)), this as u32);
                }
            } else {
                let interface_vtable = RecBossKoopaJrDemoSlot3f0::at(node).unk_394() as usize;
                let interface = abi_call1!(ptr_at(interface_vtable + 0x28), node + RecBossKoopaJrDemoSlot3f0::OFFSET_UNK_394) as usize;
                let name_vtable = platform::read_u32(interface) as usize;
                if abi_call2!(ptr_at(name_vtable + 0x14), interface, crate::platform::rel(0x80C6_F6ECu32)) != 0 {
                    // observed: 0.022 from 0x807C8B98.
                    call_f32_u32(crate::platform::rel(0x8066_3DF0), platform::read_f32(crate::platform::rel(0x807C_8B98)), this as u32);
                }
            }
        }
        4 => {
            platform::write_u8(0x8042_A180, 1);
            let vtable = platform::read_u32(this + DActorState::OFFSET_STATE_MGR) as usize;
            abi_call2!(ptr_at(vtable + 0x18), this + DActorState::OFFSET_STATE_MGR, 0x8035_26F0);
        }
        _ => {}
    }
}

/// Returns the shared object at `0x8035_2730`.
///
/// # Original
/// - Ghidra: `FUN_80665120` at `0x80665120` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665120_FUN_80665120.c`
///
/// # Returns
/// `0x8035_2730`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80352730_80665120() -> u32 {
    0x8035_2730
}

/// Returns the shared object at `0x8035_26F0`.
///
/// # Original
/// - Ghidra: `FUN_80665130` at `0x80665130` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665130_FUN_80665130.c`
///
/// # Returns
/// `0x8035_26F0`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_803526f0_80665130() -> u32 {
    0x8035_26F0
}

/// Returns the shared object at `0x8035_26B0`.
///
/// # Original
/// - Ghidra: `FUN_80665140` at `0x80665140` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665140_FUN_80665140.c`
///
/// # Returns
/// `0x8035_26B0`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_803526b0_80665140() -> u32 {
    0x8035_26B0
}

/// Returns the shared object at `0x8035_2670`.
///
/// # Original
/// - Ghidra: `FUN_80665150` at `0x80665150` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665150_FUN_80665150.c`
///
/// # Returns
/// `0x8035_2670`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80352670_80665150() -> u32 {
    0x8035_2670
}

/// Drives the placement cursor's two lerp pairs and its post-selection slide.
///
/// # Original
/// - Ghidra: `FUN_80663df0` at `0x80663DF0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80663df0_FUN_80663df0.c`
///
/// # Arguments
/// * `value` - incoming cursor step, forwarded as the second `f32`.
/// * `this` - placement actor; progress `+0x484`, matrix `+0x43C`, state `+0x3E0`,
///   lerp pairs `+0x448`/`+0x44C`, `+0x460`/`+0x464`, `+0x450`/`+0x454`, chosen
///   coordinate `+0x474`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One `0x8015F470(1.0, value, &+0x484)` timing call, three matrix setters, three
/// [`clamp_and_lerp_floats_8065c210`] lerps, and when the state is `2` and [`da_boss_koopa_jr_demo_check_restart`] answers
/// `0` a `+0x474 - 32.0` write into `+0x454`.
///
/// # Safety
/// `this` must be live and expose a live `+0x43C` matrix object.
///
/// # Confidence
/// high - both lerp pairs, the `0x807C8BF0 = 1.0` / `0x807C8C08 = 32.0`
/// constants, the three matrix calls and the `+0x3E0 == 2` gate are literal.
pub unsafe fn lerp_disp_values_80663df0(value: f32, this: usize) {
    // observed: 0x8015F470 takes (f1, f2, r3) and 0x807C8BF0 is 1.0.
    call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_8BF0)),
        value,
        (this + DaBossKoopaJrDemo::OFFSET_UNK_484) as u32,
    );

    // observed: each 0x8065C210 result is left in f1, which the following
    // setter stores.
    let value = clamp_and_lerp_floats_8065c210(DaBossKoopaJrDemo::at(this).unk_484(), this + DaBossKoopaJrDemo::OFFSET_UNK_448, this + DaBossKoopaJrDemo::OFFSET_UNK_44C);
    call_f32_u32(0x800E_7DE0, value, (this + DaBossKoopaJrDemo::OFFSET_DISP) as u32);

    let value = clamp_and_lerp_floats_8065c210(DaBossKoopaJrDemo::at(this).unk_484(), this + DaBossKoopaJrDemo::OFFSET_UNK_460, this + DaBossKoopaJrDemo::OFFSET_UNK_464);
    call_f32_u32(0x800E_80C0, value, (this + DaBossKoopaJrDemo::OFFSET_DISP) as u32);

    if DaBossKoopaJrDemo::at(this).unk_3e0() == 2 && da_boss_koopa_jr_demo_check_restart() == 0 {
        DaBossKoopaJrDemo::at(this).set_unk_454(DaBossKoopaJrDemo::at(this).unk_474() - platform::read_f32(crate::platform::rel(0x807C_8C08)));
        let value = clamp_and_lerp_floats_8065c210(DaBossKoopaJrDemo::at(this).unk_484(), this + DaBossKoopaJrDemo::OFFSET_UNK_450, this + DaBossKoopaJrDemo::OFFSET_UNK_454);
        call_f32_u32(0x800E_7ED0, value, (this + DaBossKoopaJrDemo::OFFSET_DISP) as u32);
    }
}

/// Compares the part of `name` after the first `:` with the object's own name.
///
/// Same body as [`compare_name_suffix_806628d0`]; this is the second of five copies in the
/// `0x8066` block.
///
/// # Original
/// - Ghidra: `FUN_80665320` at `0x80665320` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665320_FUN_80665320.c`
///
/// # Arguments
/// * `object` - object whose vtable provides the name through slot `+0x20`.
/// * `name` - NUL-terminated string to compare.
///
/// # Returns
/// `true` when both strings match after the first `:` of each.
///
/// # Side effects
/// Two string scans and one virtual call.
///
/// # Safety
/// Both strings must be NUL-terminated; `object` must have a live vtable.
///
/// # Confidence
/// high - the instruction words are identical to `0x806628d0` except for the
/// three branch displacements, which land on the same relative targets.
pub unsafe fn compare_name_suffix_80665320(object: usize, name: usize) -> bool {
    let colon = abi_call2!(0x802E_1C40, name, 0x3A) as usize;
    let tail = if colon != 0 { colon + 1 } else { name };

    let own_name = vmethod0(object, 0x20) as usize;
    let own_colon = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;

    abi_call2!(0x802E_1AB4, own_colon + 1, tail) == 0
}

/// Walks the `+0x30` child chain and returns the parent of the first match.
///
/// # Original
/// - Ghidra: `FUN_80665240` at `0x80665240` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665240_FUN_80665240.c`
///
/// # Arguments
/// * `node` - head of a chain linked through `+0x30`.
///
/// # Returns
/// The node whose child answers the virtual query `+0xC` with a non-zero value,
/// after five unrolled steps and one self-recursive continuation.
///
/// # Side effects
/// Only the virtual query calls; nothing is written.
///
/// # Safety
/// Every object on the chain must be live and expose vtable slot `+0xC`.
///
/// # Confidence
/// medium - identical byte pattern to `0x806627F0`; the query's `this` argument
/// is dropped by Ghidra and inferred to be the child object.
pub unsafe fn find_ancestor_with_child_80665240(node: usize) -> usize {
    let mut current = node;
    // observed: five unrolled probe/advance steps, then the self-recursive tail.
    for _ in 0..5 {
        let child = Rec80665240Current::at(current).unk_30() as usize;
        if vmethod0(child, 0xC) != 0 {
            return current;
        }
        current = child;
    }
    platform::in_frame(crate::platform::rel(0x8066_5240u32), || find_ancestor_with_child_80665240(current))
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806653e0` at `0x806653E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806653e0_FUN_806653e0.c`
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
/// - Ghidra: `FUN_806653e0` at `0x806653E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806653e0_FUN_806653e0.c`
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
pub unsafe fn call_interface_slot_18_806653e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80665410` at `0x80665410` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665410_FUN_80665410.c`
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
/// - Ghidra: `FUN_80665410` at `0x80665410` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80665410_FUN_80665410.c`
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
pub unsafe fn call_interface_slot_24_80665410(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
