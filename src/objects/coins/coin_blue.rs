//! `daEnBlueCoin_c`: 11 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::DBase;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnBlueCoin};
use crate::game::layouts::{DaEnBlueCoinPlayer};


/// Arms the blue coin's collect response in the ending scene.
///
/// The scene predicate `0x80081BA0` selects the branch. When it is false the
/// state word `+0x6A0` is cleared. Otherwise it becomes `0x2F` and, when the
/// ground query `0x80036A70` succeeds, the quantised position
/// `(+0x6E8, -(+0x6EC))` is submitted to `0x800777B0` together with the
/// player byte `+0x38F`, and the collect credit [`credit_blue_coin_80a257e0`] runs when the
/// owner word `+0x938` is set.
///
/// # Original
/// - Ghidra: `FUN_80a258a0` at `0x80A258A0` (168 bytes)
/// - Symbol: `daEnBlueCoin_c::executeState_Wait()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a258a0_FUN_80a258a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: blue-coin instance.
///
/// # Side effects
/// Writes `+0x6A0`, submits one position request and may credit a player.
///
/// # Safety
/// The scene manager `0x80429DD0` and the ground query must be live.
///
/// # Confidence
/// medium - every constant and call is literal; the two scene-side helpers are
/// named from their bodies, and the `0x2F` value is left unexplained because no
/// consumer is in this run.
pub unsafe fn execute_state_wait_80a258a0(actor: usize) {
    if call0_ret_u32(W76_FN_80081BA0) == 0 {
        DaEnBlueCoin::at(actor).set_unk_6a0(0);
        return;
    }

    DaEnBlueCoin::at(actor).set_unk_6a0(0x2F);
    if call1(W76_FN_80036A70, actor as u32) == 0 {
        return;
    }

    call4(
        W76_FN_800777B0,
        platform::read_u32(W76_DAT_80429DD0),
        ((DaEnBlueCoin::at(actor).unk_6e8() as i32) & 0xFFFF) as u32,
        (((-DaEnBlueCoin::at(actor).unk_6ec()) as i32) & 0xFFFF) as u32,
        crate::game::layouts::DActor::at(actor as usize).layer() as u32,
    );
    if DaEnBlueCoin::at(actor).unk_938() != 0 {
        crate::platform::in_frame(crate::platform::rel(0x80A2_57E0u32), || credit_blue_coin_80a257e0(actor));
    }
}

/// Blue-coin collect step: scales the coin and plays sound `0x237`.
///
/// The timer `+0x93C` is armed with `0x1C` and five motion words are seeded
/// from the constant block at `0x80B2E428`: `+0xF4 = 1.0`, `+0xF8 = -8.0`,
/// `+0xFC = 0.0`, `+0x114 = -0.1875` and `+0xEC = 3.0`. The player slot byte
/// `+0x93E` selects the per-player variant through `0x80069530`, and the sound
/// `0x237` is submitted with the quantised actor position.
///
/// # Original
/// - Ghidra: `FUN_80a25950` at `0x80A25950` (180 bytes)
/// - Symbol: `daEnBlueCoin_c::initializeState_DemoUp()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25950_FUN_80a25950.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: blue-coin instance.
///
/// # Side effects
/// Writes five motion words and the timer, and plays one sound.
///
/// # Safety
/// The sound manager at `0x80429D60` and the slot byte must be valid.
///
/// # Confidence
/// high - all five constants, the timer value and the sound id are literal.
pub unsafe fn initialize_state_demo_up(actor: usize) {
    DaEnBlueCoin::at(actor).set_unk_93c(0x1C);
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_x(read_f32(crate::platform::rel(W76_DAT_80B2E428)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_y(read_f32(crate::platform::rel(W76_DAT_80B2E42C)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed_target().set_z(read_f32(crate::platform::rel(W76_DAT_80B2B85C)));
    crate::game::layouts::DBaseActor::at(actor as usize).set_gravity(read_f32(crate::platform::rel(W76_DAT_80B2E430)));
    crate::game::layouts::DBaseActor::at(actor as usize).speed().set_y(read_f32(crate::platform::rel(W76_DAT_80B2E440)));

    let player = DaEnBlueCoin::at(actor).unk_93e() as i32;
    let variant = call1(W76_FN_80069530, player as u32);

    let sound_manager = platform::read_u32(W76_DAT_80429D60);
    let mut position = crate::platform::GuestLocal::new( [0u32; 2]);
    call2(
        FN_8006A4B0,
        position.as_mut_ptr() as u32,
        (actor + DBaseActor::OFFSET_POS) as u32,
    );
    call4(
        FN_80198C30,
        sound_manager,
        0x237,
        position.as_mut_ptr() as u32,
        variant,
    );
}

/// Blue-coin per-frame step: spins, counts the collect timer and pays out.
///
/// The base actor steps `0x8006CDE0` and `0x800955F0` run, the yaw `+0x102`
/// advances by `0x800` and the timer `+0x93C` is tested. While it is non-zero
/// it simply counts down. When it reaches zero the local player
/// (`0x80060250`), the collect effect (`0x800E20A0` with a zero offset and the
/// `0x8042A050` manager) and the base retire walk (`0x80162510`) run.
///
/// # Original
/// - Ghidra: `FUN_80a25a20` at `0x80A25A20` (148 bytes)
/// - Symbol: `daEnBlueCoin_c::executeState_DemoUp()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25a20_FUN_80a25a20.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: blue-coin instance.
///
/// # Side effects
/// Adds `0x800` to the yaw, counts the timer down, and on the zero crossing
/// credits the player, raises the effect and retires the actor.
///
/// # Safety
/// `actor`, its player slot and the effect manager must be live.
///
/// # Confidence
/// medium - the call order, constants and offsets are literal; that
/// `0x80060250` adds the coin score follows from its own export, while the
/// effect's six-argument shape is inferred from the `0x800E20A0` prototype.
pub unsafe fn execute_state_demo_up_80a25a20(actor: usize) {
    call1(FN_8006CDE0, actor as u32);
    call1(FN_800955F0, actor as u32);

    let yaw = crate::game::layouts::DBaseActor::at(actor as usize).angle().y().wrapping_add(0x800);
    crate::game::layouts::DBaseActor::at(actor as usize).angle().set_y((yaw as u16) as i16);

    if DaEnBlueCoin::at(actor).unk_93c() == 0 {
        let player = DaEnBlueCoin::at(actor).unk_93e() as i32;
        call1(FN_80060250, player as u32);
        call6_f64x2(
            FN_800E20A0,
            read_f32(crate::platform::rel(W76_DAT_80B2B85C)) as f64,
            read_f32(crate::platform::rel(W76_DAT_80B2B85C)) as f64,
            platform::read_u32(W76_DAT_8042A050),
            actor as u32,
            0,
            player as u32,
        );
        call1(FN_80162510, actor as u32);
    } else {
        let timer = DaEnBlueCoin::at(actor).unk_93c().wrapping_sub(1);
        DaEnBlueCoin::at(actor).set_unk_93c((timer as u16) as i16);
    }
}


/// Allocates and initialises the `0x940`-byte blue coin.
///
/// The constructor follows the same three-stage vtable chain as the `0xAF8`
/// coin container at `0x80A42180`: base actor table `0x80301EA8`, the coin
/// table `0x80B3A828`, a second base table `0x80302D78`, and finally the
/// class's own table `0x80B3A53C`.
///
/// Along the way it initialises the animation holder `+0x534`, the model
/// holder `+0x698`, the render-list holder `+0x74C` and three small list
/// objects at `+0x76C`/`+0x7AC`/`+0x7EC`. Two colour/animation holders at
/// `+0x82C` and `+0x864` get `0x80168D10` plus the `0x80B330E0` table, and a
/// third sub-object at `+0x89C` gets `0x8016A5E0` with the intermediate table
/// `0x803295D8` rewritten to `0x80329578`. The tail initialises the blue-coin
/// holders at `+0x8D0` and `+0x8F0` (`+0x8EC` cleared) and the owner word
/// `+0x930`/`+0x934`.
///
/// The constructor is bracketed by the `_savegpr_27`/`_restgpr_27` pair.
///
/// # Original
/// - Ghidra: `FUN_80a250a0` at `0x80A250A0` (288 bytes)
/// - Symbol: `daEnBlueCoin_c_classInit()`
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a250a0_FUN_80a250a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair.
///
/// # Arguments
/// None; the allocator takes the size.
///
/// # Returns
/// The new actor, or `0` when the allocation failed. `mr r3,r29` before
/// `_restgpr_27` publishes the allocation.
///
/// # Side effects
/// Allocates `0x940` bytes and initialises eleven holders and three sub-objects.
///
/// # Safety
/// Every holder constructor must accept a fresh block.
///
/// # Confidence
/// high - the size, the four tables, the offsets and every call are literal.
pub unsafe fn class_init_80a250a0() -> usize {
    let actor = call1(FN_801628C0, 0x940) as usize;
    if actor != 0 {
        call1(FN_80094E80, actor as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, W76_VT_CLASS_BASE);
        call1(FN_8007F7A0, (actor + 0x534) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(W76_VT_COIN));
        call1(FN_800145B0, (actor + 0x698) as u32);
        platform::write_u32(actor + DBase::OFFSET_VPTR, W76_VT_COIN_BASE);
        call1(FN_80069020, (actor + 0x74C) as u32);
        DaEnBlueCoin::at(actor).set_unk_768(0);
        call1(FN_80169CD0, (actor + 0x76C) as u32);
        call1(FN_80169CD0, (actor + 0x7AC) as u32);
        call1(FN_80169CD0, (actor + 0x7EC) as u32);

        call1(FN_80168D10, (actor + DaEnBlueCoin::OFFSET_UNK_82C) as u32);
        DaEnBlueCoin::at(actor).set_unk_82c(crate::platform::rel(W76_VT_ANIM_BASE));
        call1(FN_80168D10, (actor + DaEnBlueCoin::OFFSET_UNK_864) as u32);
        DaEnBlueCoin::at(actor).set_unk_864(crate::platform::rel(W76_VT_ANIM_BASE));

        DaEnBlueCoin::at(actor).set_unk_89c(W76_VT_SUB_TEMP);
        DaEnBlueCoin::at(actor).set_unk_8a0(0);
        DaEnBlueCoin::at(actor).set_unk_8a4(0);
        call1(FN_8016A5E0, (actor + 0x8A8) as u32);
        DaEnBlueCoin::at(actor).set_unk_89c(W76_VT_SUB_SECOND);
        DaEnBlueCoin::at(actor).set_unk_8c4(0);

        platform::write_u32(actor + DBase::OFFSET_VPTR, crate::platform::rel(W76_VT_BLUE_COIN));
        call1(FN_80069020, (actor + 0x8D0) as u32);
        DaEnBlueCoin::at(actor).set_unk_8ec(0);
        call1(FN_80169CD0, (actor + 0x8F0) as u32);
        DaEnBlueCoin::at(actor).set_unk_930(0);
        DaEnBlueCoin::at(actor).set_unk_934(0);
    }
    actor
}

/// Deleting destructor of the coin base class (vtable `0x80B3A828`).
///
/// Releases the model holder `+0x698` (`0x800145F0` with mask `-1`), the
/// animation holder `+0x534` (`0x8007F810` with mask `-1`) and the base actor
/// (`0x80095130(actor, 0)`). A positive `free_flag` then calls the allocator's
/// free `0x80162920`. The export repeats the null test around the inner block;
/// and that repetition is preserved.
///
/// # Original
/// - Ghidra: `FUN_80a251c0` at `0x80A251C0` (124 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a251c0_FUN_80a251c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: coin instance; may be null.
/// - `free_flag`: positive values return the block to the heap.
///
/// # Returns
/// `actor`, unchanged.
///
/// # Side effects
/// Destroys both holders and the base actor; may free the block.
///
/// # Safety
/// `actor` must be a live coin instance or null.
///
/// # Confidence
/// high - the three destructor calls, the two masks and the free test are
/// literal; this is vtable slot `+0x48` of `0x80B3A828`.
pub unsafe fn delete_blue_coin_80a251c0(actor: usize, free_flag: i32) -> usize {
    if actor != 0 {
        call2(W76_FN_800145F0, (actor + 0x698) as u32, 0xFFFF_FFFF);
        if actor != 0 {
            call2(FN_8007F810, (actor + 0x534) as u32, 0xFFFF_FFFF);
            call2(FN_80095130, actor as u32, 0);
        }
        if free_flag > 0 {
            call1(FN_80162920, actor as u32);
        }
    }
    actor
}

/// Blue-coin release step (vtable slot `+0x14`): detach the owner and clip.
///
/// When the owner word `+0x930` is present, its first render request is looked
/// up (`0x80078520(owner, 0)`) and popped from the list at `+0x698`
/// (`0x80014860`). The animation holder `+0x534` is advanced afterwards.
///
/// # Original
/// - Ghidra: `FUN_80a256d0` at `0x80A256D0` (84 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a256d0_FUN_80a256d0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: blue-coin instance.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Pops one render request from `+0x698` and advances `+0x534`.
///
/// # Safety
/// `+0x930` must be null or a live object with a readable request table.
///
/// # Confidence
/// medium - the calls and offsets are literal; the pop semantics come from the
/// `0x80014860` export, as in [`release_swich_child_80a23850`].
pub unsafe fn release_blue_coin_80a256d0(actor: usize) -> u32 {
    let owner = DaEnBlueCoin::at(actor).unk_930();
    if owner != 0 {
        let request = call2(W76_FN_80078520, owner, 0) as usize;
        call2(W76_FN_80014860, request as u32, (actor + 0x698) as u32);
    }
    call1(FN_8007F950, (actor + 0x534) as u32);
    1
}

/// Binds `g3d/obj_coin.brres` and its `obj_coin_blue` node.
///
/// The model holder `+0x8D0` is reset with element size `0x20` and the heap
/// word `0x80377C48`; `0x800DF180` loads the `obj_coin` model from
/// `g3d/obj_coin.brres` into `+0x8EC`; the `obj_coin_blue` node is looked up
/// (`0x80239E30`) and bound into the animation holder `+0x8F0`
/// (`0x80169D90`). The body then commits both holders (`0x80064BF0`,
/// `0x800690E0`).
///
/// This is the blue sibling of the red-coin binder [`bind_red_coin_model_80af1500`]: same three
/// calls, same element size, only the holder offsets and the node name differ.
///
/// # Original
/// - Ghidra: `FUN_80a25730` at `0x80A25730` (172 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25730_FUN_80a25730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: blue-coin instance.
///
/// # Side effects
/// Writes the model record `+0x8EC` and binds both holders.
///
/// # Safety
/// The archive manager at `0x8042A038` and both holders must be valid.
///
/// # Confidence
/// high - the three resource strings, the element size and every call are
/// literal, and the body matches the translated red-coin binder exactly.
pub unsafe fn bind_blue_coin_model_80a25730(actor: usize) {
    call5(
        FN_800690C0,
        (actor + 0x8D0) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W76_DAT_80377C48),
        0,
        0x20,
    );
    let model = call3(
        FN_800DF180,
        platform::read_u32(W76_DAT_8042A038) + 4,
        crate::platform::rel(W76_STR_OBJ_COIN),
        crate::platform::rel(W76_STR_G3D_OBJ_COIN),
    );
    DaEnBlueCoin::at(actor).set_unk_8ec(model);

    let mut nodes = crate::platform::GuestLocal::new( [call2(FN_80239E30, (actor + DaEnBlueCoin::OFFSET_UNK_8EC) as u32, crate::platform::rel(W76_STR_OBJ_COIN_BLUE))]);
    call6(
        FN_80169D90,
        (actor + 0x8F0) as u32,
        nodes.as_mut_ptr() as u32,
        (actor + 0x8D0) as u32,
        0x20,
        1,
        0,
    );
    call1(FN_80064BF0, (actor + 0x8F0) as u32);
    call1(FN_800690E0, (actor + 0x8D0) as u32);
}

/// Credits the blue coin to the player whose `+0x3D0` matches `+0x938`.
///
/// Two object lists are walked with `0x80162D50`: class `0x250` first, then
/// class `0x251`. The first object whose `+0x3D0` equals the coin's owner word
/// `+0x938` gets its counter `+0x3E8` incremented; walking stops at the end of
/// the second list.
///
/// # Original
/// - Ghidra: `FUN_80a257e0` at `0x80A257E0` (160 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a257e0_FUN_80a257e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `actor`: blue-coin instance; only `+0x938` is read.
///
/// # Side effects
/// Increments one player's `+0x3E8` counter.
///
/// # Safety
/// The two object lists must be live and every returned object must expose
/// `+0x3D0` and `+0x3E8`.
///
/// # Confidence
/// medium - the two loop bodies, the two class ids and the two offsets are
/// literal; that `+0x3E8` is the coin counter is inferred from the increment
/// and from the `0x80060250` score call in [`execute_state_demo_up_80a25a20`].
pub unsafe fn credit_blue_coin_80a257e0(actor: usize) {
    let owner = DaEnBlueCoin::at(actor).unk_938();

    let mut current = 0u32;
    loop {
        current = call2(FN_80162D50, 0x250, current);
        if current == 0 {
            break;
        }
        let player = current as usize;
        if DaEnBlueCoinPlayer::at(player).unk_3d0() == owner {
            let count = DaEnBlueCoinPlayer::at(player).unk_3e8().wrapping_add(1);
            DaEnBlueCoinPlayer::at(player).set_unk_3e8(count);
            return;
        }
    }

    let mut current = 0u32;
    loop {
        current = call2(FN_80162D50, 0x251, current);
        if current == 0 {
            return;
        }
        let player = current as usize;
        if DaEnBlueCoinPlayer::at(player).unk_3d0() == owner {
            let count = DaEnBlueCoinPlayer::at(player).unk_3e8().wrapping_add(1);
            DaEnBlueCoinPlayer::at(player).set_unk_3e8(count);
            return;
        }
    }
}

/// Deleting destructor of block D's state class.
///
/// The fourth copy of the two-stage state destructor in this run.
///
/// # Original
/// - Ghidra: `FUN_80a25db0` at `0x80A25DB0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25db0_FUN_80a25db0.c`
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
/// high - the same three-step body as [`delete_staff_roll_state_80a23180`].
pub unsafe fn delete_coin_state_80a25db0(state: usize, free_flag: i32) -> usize {
    if state != 0 {
        call2(FN_8015F800, state as u32, 0);
        if free_flag > 0 {
            call1(FN_802B9280, state as u32);
        }
    }
    state
}

/// First `0x802DCBFC` this-adjusting forwarder of block D.
///
/// # Original
/// - Ghidra: `FUN_80a25ed0` at `0x80A25ED0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25ed0_FUN_80a25ed0.c`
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
pub unsafe fn call_interface_slot_18_80a25ed0(param_1: u32, param_2: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

// --- 137e.1 `0x80A25F00` this-adjust destructor thunk, `+0x24` --------------

/// Forwards a pointer-to-member destructor whose hidden descriptor sits at
/// `object + 0x24`.
///
/// The raw stream is `r5 = param_1`, `r3 = param_2`, `r12 = r5 + 0x24`, then
/// `bl 0x802DCBFC`; the dispatcher reads a 12-byte descriptor at `r12`. The
/// hidden register cannot be passed through [`platform::call3`], so this row
/// keeps the same `partial` convention as the five wave-152 forwarders.
///
/// `0x80B3ABE8` (slot `+8` of the table at `0x80B3ABE0`) is the vtable word
/// that installs this thunk; the table's neighbouring slots are
/// `0x80A25EA0`/`0x80A25ED0`.
///
/// # Original
/// - Ghidra: `FUN_80a25f00` at `0x80A25F00` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a25f00_FUN_80a25f00.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `param_1`: object whose `+0x24` sub-object owns the descriptor.
/// - `param_2`: receiver, also forwarded as the second integer argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`; the real callee is the
/// descriptor's target (a destructor), which is runtime data.
///
/// # Safety
/// `param_1 + 0x24` must hold a valid descriptor and `param_2` must be the
/// matching object.
///
/// # Confidence
/// medium - the visible call and the `+0x24` adjust are literal; the hidden
/// `r12` operand is modelled by `interface_call`.
pub unsafe fn call_interface_slot_24_80a25f00(param_1: u32, param_2: u32) {
    // observed: `addi r12,r5,0x24` / `bl 0x802DCBFC`.
    // observed: interface_call models the hidden r12 descriptor pointer.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}
