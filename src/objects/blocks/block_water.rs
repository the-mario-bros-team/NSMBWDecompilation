//! `daEnBlockWater_c`: 10 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk80a24490};
use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnBlockMain, DaEnBlockWater};
use crate::game::layouts::{Unk80429D40};


/// Allocates and initialises block B's `0x720`-byte actor.
///
/// The same six-step body as [`class_init_80a23300`], with the size `0x720` and the
/// class vtable `0x80B3A154`. The class name `daEnBlockWater_c` is inferred
/// from the vtable/state-string layout described in the section note.
///
/// # Original
/// - Ghidra: `FUN_80a24040` at `0x80A24040` (116 bytes)
/// - Symbol: `daEnBlockWater_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a24040_FUN_80a24040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// None; the allocator takes the size.
///
/// # Returns
/// The new actor, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x720` bytes and initialises two holders and two words.
///
/// # Safety
/// The allocator and both holder constructors must be callable.
///
/// # Confidence
/// high - the size, both vtable words and every call are literal; only the
/// class name is inferred.
pub unsafe fn class_init_80a24040() -> usize {
    let actor = call1(FN_801628C0, 0x720) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, W76_VT_CLASS_BASE);
        call1(FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(W76_VT_WATER));
        call1(FN_800145B0, (actor + 0x698) as u32);
        DaEnBlockWater::at(actor).set_unk_6bc(0);
        DaEnBlockWater::at(actor).set_unk_6c0(0);
    }
    actor
}

/// Places block B's model holder from the actor position and roll angle.
///
/// The position is passed to `0x800146B0` as `(x - 8.0, -(16.0 + y), z)` and
/// the model holder `+0x698` immediately receives the `+0xDC` scale together
/// with the negated `+0x104` roll through `0x800146F0`.
///
/// # Original
/// - Ghidra: `FUN_80a24490` at `0x80A24490` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a24490_FUN_80a24490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: block B instance with position `+0xAC` and angles `+0x100`.
///
/// # Side effects
/// Writes the `+0x698` holder transform.
///
/// # Safety
/// `actor` and the holder must be live.
///
/// # Confidence
/// high - both calls, the three constants and the negated roll are literal.
pub unsafe fn position_water_model_80a24490(actor: usize) {
    call4_f64x3(
        W76_FN_800146B0,
        (DBaseActor::at(actor).pos().x() - read_f32(crate::platform::rel(W76_DAT_80B2B824))) as f64,
        -(read_f32(crate::platform::rel(W76_DAT_80B2B838)) + DBaseActor::at(actor).pos().y()) as f64,
        DBaseActor::at(actor).pos().z() as f64,
        (actor + 0x698) as u32,
    );
    call3_f64(
        W76_FN_800146F0,
        DBaseActor::at(actor).scale().x() as f64,
        (actor + 0x698) as u32,
        (-((ActUnk80a24490::at(actor).unk_104()) as i16 as i32)) as u32,
    );
}

/// Steps block B's turn band `+0x714` towards or away from the Ã‚±`0x3FF` limit.
///
/// `param_2` selects the side. On the side-0 path the test is the roll `+0x104`
/// above `0x3FF`; on the side-1 path it is the roll below `-0x3FF`. When
/// the condition holds the band falls by `0x10` and clamps at `0`; otherwise
/// it rises by `0x10` and clamps at `0x100`.
///
/// # Original
/// - Ghidra: `FUN_80a24500` at `0x80A24500` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a24500_FUN_80a24500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: block B instance with roll `+0x104` and band `+0x714`.
/// - `side`: `0` or `1`; selects which roll limit is tested.
///
/// # Side effects
/// Writes the `i16` at `+0x714` (and clamps it).
///
/// # Safety
/// `actor` must be a writable block B instance.
///
/// # Confidence
/// high - both limits, the `0x10` step and the two clamps are literal.
pub unsafe fn step_water_turn_band_80a24500(actor: usize, side: u32) {
    let roll = (ActUnk80a24490::at(actor).unk_104()) as i16;
    let release = if side == 0 {
        roll > 0x3FF
    } else {
        roll < -0x3FF
    };

    if release {
        let step = (DaEnBlockWater::at(actor).turn_band() as i32 - 0x10) as i16;
        DaEnBlockWater::at(actor).set_turn_band((step as u16) as i16);
        if step > 0 {
            return;
        }
        DaEnBlockWater::at(actor).set_turn_band(0);
        return;
    }

    let step = (DaEnBlockWater::at(actor).turn_band() as i32 + 0x10) as i16;
    DaEnBlockWater::at(actor).set_turn_band((step as u16) as i16);
    if step < 0x100 {
        return;
    }
    DaEnBlockWater::at(actor).set_turn_band(0x100);
}

/// Applies the `+0x714` turn band to the roll and flips `+0x716` at the end.
///
/// The band is first stepped by [`step_water_turn_band_80a24500`] with the current side byte
/// `+0x716`. On side `0` the band is added to the roll `+0x104`, on side `1`
/// it is subtracted. Whenever the band reaches zero the side byte flips, which
/// makes the roll oscillate between the two limits.
///
/// # Original
/// - Ghidra: `FUN_80a24580` at `0x80A24580` (128 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a24580_FUN_80a24580.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: block B instance.
///
/// # Side effects
/// Updates the roll `+0x104`, the band `+0x714` and the side byte `+0x716`.
///
/// # Safety
/// `actor` must be a writable block B instance.
///
/// # Confidence
/// high - the add/subtract pair, the zero test and the side flip are literal.
pub unsafe fn apply_water_turn_roll_80a24580(actor: usize) {
    step_water_turn_band_80a24500(actor, DaEnBlockWater::at(actor).turn_side() as u32);

    let band = DaEnBlockWater::at(actor).turn_band();
    if DaEnBlockWater::at(actor).turn_side() == 0 {
        let roll = ((ActUnk80a24490::at(actor).unk_104()) as i16).wrapping_add(band);
        DBaseActor::at(actor).angle().set_z((roll as u16) as i16);
        if band == 0 {
            DaEnBlockWater::at(actor).set_turn_side(1);
        }
    } else {
        let roll = ((ActUnk80a24490::at(actor).unk_104()) as i16).wrapping_sub(band);
        DBaseActor::at(actor).angle().set_z((roll as u16) as i16);
        if band == 0 {
            DaEnBlockWater::at(actor).set_turn_side(0);
        }
    }
}

/// Block B vanish predicate: raises the actor's effect record and retires it.
///
/// When the flag byte `+0x67D` is set the body copies the actor position
/// offset by `(-8.0, +8.0)` into a 12-byte record whose ninth byte is `+0x67E`,
/// submits it through `0x80088030` with the `0x80429E18` context, advances the
/// animation holder `+0x534` (`0x8007F950`) and retires the actor with
/// `0x80064D10(actor, 1)`.
///
/// # Original
/// - Ghidra: `FUN_80a24600` at `0x80A24600` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a24600_FUN_80a24600.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: block B instance.
///
/// # Returns
/// `true` when the flag byte was set, `false` otherwise.
///
/// # Side effects
/// Submits one effect record, advances the holder and may retire the actor.
///
/// # Safety
/// `actor` and the `0x80429E18` context must be valid when `+0x67D` is set.
///
/// # Confidence
/// medium - the constants, calls and offsets are literal; the exact field
/// meaning of the 12-byte record is inferred from the way `0x80088030`
/// consumes it.
pub unsafe fn retire_water_block_80a24600(actor: usize) -> bool {
    let armed = DaEnBlockMain::at(actor).wall_hit_pending() != 0;
    if armed {
        // observed: two floats, a mode byte and two zero bytes.
        let mut record = crate::platform::GuestLocal::new( [0u32; 3]);
        record[0] = (DBaseActor::at(actor).pos().x() - read_f32(crate::platform::rel(W76_DAT_80B2B824))).to_bits();
        record[1] = (read_f32(crate::platform::rel(W76_DAT_80B2B824)) + DBaseActor::at(actor).pos().y()).to_bits();
        record[2] = (DaEnBlockMain::at(actor).wall_hit_arg() as u32) << 24;

        call3(
            W76_FN_80088030,
            platform::read_u32(W76_DAT_80429E18),
            record.as_mut_ptr() as u32,
            0,
        );
        call1(FN_8007F950, (actor + 0x534) as u32);
        call2(FN_80064D10, actor as u32, 1);
    }
    armed
}

/// Block B state step: chooses the clip and arms the item request.
///
/// The actor's z position `+0xB4` is copied from `+0x700` and the four bytes at
/// `+0x675..+0x678` are cleared. When the mode word `+0x704` is `2` and the
/// item id `+0x70C` is zero the `Wait` record `0x80B6FA28` is entered.
///
/// Otherwise the item gate `0x80022770(actor, item_id)` is queried; when it
/// reports no item, the owner handle `0x80022390` and a position record
/// carrying the actor position, the `+0x694` byte and the item id are
/// submitted through `0x80022780` with the roll side `+0x104 > 0`. The id
/// `0x11` returns to `Wait` and clears the id, the id `10` plays
/// `0x80352B74` when `param_2` is 1 and `Wait` otherwise, and every other id
/// enters `0x80B6FA68` with mode `3`, timer `0x32`, four zeroed effect words,
/// the `0x80021100` callbacks and `+0x604` bit 9 cleared.
///
/// # Original
/// - Ghidra: `FUN_80a248e0` at `0x80A248E0` (496 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a248e0_FUN_80a248e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: block B instance.
/// - `param_2`: item-mode flag; only the value `1` selects the alternate clip.
///
/// # Side effects
/// Writes the height and four flags, may submit an item request, and awards
/// one of the three state records.
///
/// # Safety
/// `actor`, its owner `+0x394` and the class vtable must be live; the item
/// helpers must accept a block B actor.
///
/// # Confidence
/// medium - every constant, index and offset is literal; the roles of the item
/// gate, the handle query and the mode word are inferred from the flow.
pub unsafe fn update_water_item_state_80a248e0(actor: usize, param_2: u32) {
    ActUnk80a24490::at(actor).set_unk_b4(DaEnBlockWater::at(actor).saved_pos_z().to_bits());
    platform::write_u8(actor + DaEnBlockMain::OFFSET_FOOT_HANDLED, 0);
    ActUnk80a24490::at(actor).set_unk_676(0);
    ActUnk80a24490::at(actor).set_unk_677(0);
    ActUnk80a24490::at(actor).set_unk_678(0);

    let item = DaEnBlockWater::at(actor).item_id();
    if DaEnBlockWater::at(actor).item_mode() == 2 && item == 0 {
        w76_set_state(actor, crate::platform::rel(W76_STATE_80B6FA28));
        return;
    }

    if call2(W76_FN_80022770, actor as u32, item) as u8 == 0 {
        let handle = call1(W76_FN_80022390, actor as u32);
        // observed: position (3 words), the +0x694 byte, the item id and three
        // trailing zero bytes.
        let mut request = crate::platform::GuestLocal::new( [0u32; 6]);
        request[0] = DBaseActor::at(actor).pos().x().to_bits();
        request[1] = DBaseActor::at(actor).pos().y().to_bits();
        request[2] = DBaseActor::at(actor).pos().z().to_bits();
        request[3] = (DaEnBlockMain::at(actor).hit_player() as u32) << 24;
        request[4] = item;
        call4(
            W76_FN_80022780,
            actor as u32,
            request.as_mut_ptr() as u32,
            handle,
            ((ActUnk80a24490::at(actor).unk_104()) as i16 > 0) as u32,
        );
    }

    if item == 0x11 {
        w76_set_state(actor, crate::platform::rel(W76_STATE_80B6FA28));
        DaEnBlockWater::at(actor).set_item_id(0);
    } else if item == 10 {
        if param_2 == 1 {
            w76_set_state(actor, W76_CLIP_80352B74);
        } else {
            w76_set_state(actor, crate::platform::rel(W76_STATE_80B6FA28));
        }
    } else {
        w76_set_state(actor, crate::platform::rel(W76_STATE_80B6FA68));
        DaEnBlockWater::at(actor).set_item_mode(3);
        DaEnBlockWater::at(actor).set_unk_6a0(0x32);
        DaEnBlockWater::at(actor).set_unk_6d4(0);
        DaEnBlockWater::at(actor).set_unk_6d8(0);
        DaEnBlockWater::at(actor).set_unk_6dc(0x8002_1100);
        DaEnBlockWater::at(actor).set_unk_574(0);
        DaEnBlockWater::at(actor).set_unk_578(0);
        DaEnBlockWater::at(actor).set_unk_57c(0x8002_1100);
        platform::write_u32(
            actor + DaEnBlockWater::OFFSET_UNK_604,
            DaEnBlockWater::at(actor).unk_604() & 0xFFFF_FDFF,
        );
    }
    DaEnBlockMain::at(actor).set_foot_flags(0);
}

/// Deleting destructor of the `daEnBlockWater_c` state class.
///
/// The two-stage state destructor already seen twice in this run: the engine
/// callback `0x8015F800` for any non-null record and the free callback
/// `0x802B9280` for a positive flag.
///
/// # Original
/// - Ghidra: `FUN_80a24f20` at `0x80A24F20` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a24f20_FUN_80a24f20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `state`: state record to tear down; may be null.
/// - `free_flag`: positive values release the block.
///
/// # Returns
/// `state`, unchanged.
///
/// # Side effects
/// `0x8015F800(state, 0)`, then `0x802B9280(state)` when the flag is positive.
///
/// # Safety
/// `state` must be a live record of this class or null.
///
/// # Confidence
/// high - the same three-step body as [`delete_staff_roll_state_80a23180`] and [`delete_swich_state_80a23ec0`].
pub unsafe fn delete_water_state_80a24f20(state: usize, free_flag: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if free_flag > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// First `0x802DCBFC` this-adjusting forwarder of `daEnBlockWater_c`.
///
/// # Original
/// - Ghidra: `FUN_80a25040` at `0x80A25040` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25040_FUN_80a25040.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_keronpa_execute_state`].
///
/// # Confidence
/// medium - the call is literal; the `r12` receiver shuffle is outside the
/// printed body.
pub unsafe fn fn_80a25040(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second `0x802DCBFC` this-adjusting forwarder of the blue coin.
///
/// # Original
/// - Ghidra: `FUN_80a25070` at `0x80A25070` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25070_FUN_80a25070.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: state object base.
/// - `param_2`: forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// Same modelled `r12` convention as [`s_f_state_id_da_en_keronpa_execute_state`].
///
/// # Confidence
/// medium - same shape as [`fn_80a25040`], with adjustor `0x24` instead of `0x18`;
/// the call itself is literal.
pub unsafe fn fn_80a25070(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Rises to `player.y - 8` with an `8.0 * sin` bob while `+0x71C` is set.
///
/// The rise target is the player's height minus two `4.0` margins (i.e. `-8`).
/// A zero manager word re-seeds the direction and phase. The bob angle `+0x712`
/// steps by `Ã‚±0x400` (sign of `+0x71C`), the phase `+0x710` by `0x400` and wraps
/// at `0x8000`, which clears the direction, the phase and the angle.
///
/// # Original
/// - Ghidra: `FUN_80a24ad0` at `0x80A24AD0` (312 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a24ad0_FUN_80a24ad0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the water block; `+0x61C` is its y offset, `+0x710` the phase, `+0x712`
///   the bob angle, `+0x718` the one-frame manager shadow and `+0x71C` the signed
///   bob direction.
///
/// # Side effects
/// Writes `+0xB0`, `+0x710`, `+0x712`, `+0x718`, `+0x71C` and calls
/// [`apply_water_turn_roll_80a24580`].
///
/// # Safety
/// The player pointer (`0x80429DD0`), the record manager (`0x80429D40`) and the
/// actor must be live.
///
/// # Confidence
/// high - the two `4.0` margins, both `0x400` steps, the `0x8000` wrap and the
/// `8.0` bob amplitude are literal and agree with the export.
pub unsafe fn update_water_bob_80a24ad0(this: usize) {
    // observed: the manager pointer is dereferenced before the `0x8FEC4` add.
    let player_y = read_f32(
        platform::read_u32(W141_PTR_80429DD0) as usize + 0x8FE_C4,
    );
    let rise = (player_y - 4.0) - 4.0;

    let manager = platform::read_u32(W141_PTR_80429D40);
    if Unk80429D40::at(manager as usize).unk_2c() == 0
        && DaEnBlockWater::at(this).manager_shadow() != 0
    {
        platform::write_u32(this + DaEnBlockWater::OFFSET_BOB_DIRECTION, DaEnBlockWater::at(this).manager_shadow());
        DaEnBlockWater::at(this).set_bob_angle(0);
        DaEnBlockWater::at(this).set_bob_phase(0);
    }

    let mut bob = 0.0f32;
    if DaEnBlockWater::at(this).bob_direction() as u32 != 0 {
        let angle = DaEnBlockWater::at(this).bob_angle();
        // observed: a signed test on the direction word selects the step sign.
        let angle = if (DaEnBlockWater::at(this).bob_direction()) < 0 {
            angle.wrapping_sub(0x400)
        } else {
            angle.wrapping_add(0x400)
        };
        DaEnBlockWater::at(this).set_bob_angle((angle as u16) as i16);

        let phase = DaEnBlockWater::at(this).bob_phase().wrapping_add(0x400);
        DaEnBlockWater::at(this).set_bob_phase(phase);
        if phase >= 0x8000 {
            DaEnBlockWater::at(this).set_bob_phase(0);
            DaEnBlockWater::at(this).set_bob_direction(0);
            DaEnBlockWater::at(this).set_bob_angle(0);
        }
        // observed: `0x80B2B844` = 1/256 and `0x80B2B824` = 8.0.
        bob = 8.0
            * w141_sin16(DaEnBlockWater::at(this).bob_angle() as u16 as f32 * (1.0 / 256.0));
    }

    ActUnk80a24490::at(this).set_unk_b0(bob + (rise + DaEnBlockWater::at(this).y_offset()));
    crate::platform::in_frame(crate::platform::rel(0x80A2_4580u32), || apply_water_turn_roll_80a24580(this));
    platform::write_u32(this + DaEnBlockWater::OFFSET_MANAGER_SHADOW, Unk80429D40::at(manager as usize).unk_2c());
}
