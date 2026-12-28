//! daEnWakiJugem_c: the Lakitu spawner unit (lakitu_spawner, file d_enemiesNP). It is a dEn_c-based object with one own state, WakiMove.
//! Each frame da_en_waki_jugem_execute_state_waki_move looks up search_id in the base manager and checks the four player slots against the camera rectangle.
//! When a player is inside, lakitu_spawner_try_tick_respawn_timer_or_spawn_80b19ee0 runs the respawn timer; otherwise lakitu_spawner_clear_timer_and_set_other_438_if_present_80b19f50 clears it and flags the found object.
//! lakitu_spawner_spawn_actor_53_with_owner_id_80b19e30 spawns the class-0x53 marker that lakitu_spawner_try_tick_respawn_timer_or_spawn_80b19ee0 reads from when the timer runs out.
//! lakitu_spawner_delete_if_differing_player_count_matches_global_80b19da0 retires the spawner when every active player is on the other side.
//! Start at da_en_waki_jugem_execute_state_waki_move, then lakitu_spawner_try_tick_respawn_timer_or_spawn_80b19ee0 and lakitu_spawner_spawn_actor_53_with_owner_id_80b19e30.

#![allow(unused_imports)]

use crate::game::enemies::*;
use crate::game::layouts::{DEn};
use crate::game::layouts::{GlobalScene80429e00C241};
use crate::game::layouts::{DActor};
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaEnWakiJugem, WakiJugemPlayerRec, WakiMarkerObj};
use super::common_ag::*;
use crate::platform::rel;

// Module data the code reads, and the addresses of its strings and state IDs.
const F_8: usize = EN81_DAT_80B3243C;


/// Runs the WakiMove state: it looks up search_id in the base manager and scans the four player
/// slots for one inside the camera rectangle. When a player is inside it runs lakitu_spawner_try_tick_respawn_timer_or_spawn_80b19ee0 with the
/// found object; otherwise it runs lakitu_spawner_clear_timer_and_set_other_438_if_present_80b19f50.
///
/// # Original
/// - Ghidra: `FUN_80b19fa0` at `0x80B19FA0` (176 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19fa0_FUN_80b19fa0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: actor; `+0x524` is the class word handed to `0x80162D00`.
///
/// # Side effects
/// Calls [`lakitu_spawner_try_tick_respawn_timer_or_spawn_80b19ee0`] when a player is inside, otherwise [`lakitu_spawner_clear_timer_and_set_other_438_if_present_80b19f50`].
///
/// # Safety
/// The player table and the actor must be live.
///
/// # Confidence
/// high - the signed `i != 4` loop guard, the two guards and both arms are
/// literal; the three in-REL callees are already translated.
pub unsafe fn da_en_waki_jugem_execute_state_waki_move(this: usize) {
    let jugem = DaEnWakiJugem::at(this);
    let class = call1(F_MANAGER_SEARCH_BASE_BY_ID, jugem.search_id());

    let mut found = false;
    let mut index: i32 = 0;
    while index != 4 {
        let player = call1(DA_PY_MNG_GET_PLAYER, index as u32) as usize;
        if player != 0 && call2(rel(W135_FN_80B19CB0), this as u32, player as u32) != 0 {
            found = true;
            break;
        }
        index += 1;
    }

    if found {
        platform::in_frame(rel(0x80B1_9EE0u32), || lakitu_spawner_try_tick_respawn_timer_or_spawn_80b19ee0(this, class as i32));
    } else {
        lakitu_spawner_clear_timer_and_set_other_438_if_present_80b19f50(this, class as usize);
    }
}


/// Allocates a new spawner object, runs the enemy base constructor on it and installs the class
/// vtable. Returns the object, or null when the allocation fails.
///
/// # Original
/// - Ghidra: `FUN_80b19ba0` at `0x80B19BA0` (76 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19ba0_FUN_80b19ba0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// The new marker, or `0` when the allocator fails.
///
/// # Side effects
/// Allocates `0x530` bytes and writes the vtable word.
///
/// # Safety
/// The allocator and base constructor must be callable.
///
/// # Confidence
/// high - the size and the single store are literal.
pub unsafe fn da_en_waki_jugem_c_class_init() -> usize {
    let object = call1(F_BASE_NW, 0x530) as usize;
    if object != 0 {
        call1(D_EN_CT, object as u32);
        platform::write_u32(object + DActor::OFFSET_VPTR, rel(EN81_VT_80B6AAB8));
    }
    object
}

/// Registration callback: runs the embedded helper's reset method, then the marker retire check,
/// and returns 1.
///
/// # Original
/// - Ghidra: `FUN_80b19c60` at `0x80B19C60` (72 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19c60_FUN_80b19c60.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - marker object.
///
/// # Returns
/// Constant `1`.
///
/// # Side effects
/// Calls one virtual method and the side-count retire walk.
///
/// # Safety
/// The `+0x394` sub-object and its vtable must be valid.
///
/// # Confidence
/// high - the slot offset, receiver and constant return are literal.
pub unsafe fn da_en_waki_jugem_execute(this: usize) -> u32 {
    let holder = this + 0x394;
    call1(vmethod(holder, 0, 0x10), holder as u32);
    platform::in_frame(rel(0x80B1_9DA0u32), || lakitu_spawner_delete_if_differing_player_count_matches_global_80b19da0(this));
    1
}

/// Reports whether another actor lies inside the camera rectangle of the camera_slot player. Marker
/// actors (class 0x53) are never counted.
///
/// # Original
/// - Ghidra: `FUN_80b19cb0` at `0x80B19CB0` (232 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19cb0_FUN_80b19cb0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - marker object; byte `+0x52D` selects the camera slot.
/// * `other` - candidate actor whose position is `+0xAC`/`+0xB0`.
///
/// # Returns
/// `1` when the candidate is inside the rectangle, else `0`.
///
/// # Safety
/// The player table, stage camera and both actors must be live.
///
/// # Confidence
/// medium - the class test, the four rectangle reads and both comparisons are
/// literal; which extent is width and which is height is inferred from the
/// arithmetic.
pub unsafe fn lakitu_spawner_is_other_in_slot_camera_rect_80b19cb0(this: usize, other: usize) -> u32 {
    let jugem = DaEnWakiJugem::at(this);
    if call2(DA_PL_BASE_IS_STATUS, other as u32, 0x53) != 0 {
        return 0;
    }

    let player_index =
        platform::read_u8(platform::read_u32(EN81_DAT_8042A1C8) as usize + 0x120E) as usize;
    let mut player = platform::read_u32(EN81_DAT_80429E98) as usize + player_index * 0x3B0;
    if WakiJugemPlayerRec::at(player).unk_2c() == 0 {
        player = 0;
    }

    let mut extent = GuestLocal::new([0u32; 4]);
    call3(
        EN81_FN_8008E890,
        player as u32,
        jugem.camera_slot() as u32,
        extent.as_mut_ptr() as u32,
    );
    let x = f32::from_bits(extent[0]);
    let y = f32::from_bits(extent[1]);
    let width = f32::from_bits(extent[2]);
    let height = f32::from_bits(extent[3]);

    let px = DBaseActor::at(other).pos().x();
    let py = DBaseActor::at(other).pos().y();
    // observed 0x80B19D34..0x80B19D68: four `fcmpo` + `cror` + `bne`, so a NaN is outside.
    u32::from(x <= px && px <= x + width && py <= y && y - height <= py)
}

/// Counts the active players whose class byte differs from this spawner's. It retires the spawner
/// when that count equals the global active-player count.
///
/// # Original
/// - Ghidra: `FUN_80b19da0` at `0x80B19DA0` (140 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19da0_FUN_80b19da0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - marker object with the class byte at `+0x349`.
///
/// # Side effects
/// Calls `0x80064D10(this, 1)` when every active player is on the other side.
///
/// # Safety
/// The player slots and the global count must be readable.
///
/// # Confidence
/// high - the four-slot loop, the byte comparison and the equality test are
/// literal.
pub unsafe fn lakitu_spawner_delete_if_differing_player_count_matches_global_80b19da0(this: usize) {
    let mut different = 0u32;
    let mut index = 0u32;
    while index < 4 {
        let player = call1(DA_PY_MNG_GET_PLAYER, index) as usize;
        if player != 0 && DActor::at(player).unk_349() != DActor::at(this).unk_349() {
            different += 1;
        }
        index += 1;
    }
    if different == platform::read_u32(EN81_DAT_80429CA0) {
        call2(D_ACTOR_DELETE_ACTOR, this as u32, 1);
    }
}

/// Spawns a class-0x53 marker above the stage, at the owner's y and the camera height. The marker's
/// flags take spawn_flags and bit 24 of the owner's flags, and the marker's back-pointer is set to
/// the owner. Returns the marker, or null when the spawn fails.
///
/// # Original
/// - Ghidra: `FUN_80b19e30` at `0x80B19E30` (164 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19e30_FUN_80b19e30.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - owner object; `+0xB0` is copied and `+0x04` supplies the flags.
///
/// # Side effects
/// Creates one scene object and writes its `+0x6E8` back-pointer.
///
/// # Safety
/// The stage object at `0x80429E00` and the camera at `0x80429D48` must be
/// live.
///
/// # Confidence
/// medium - the position, flag expression and store are literal; the callee
/// `0x80068BC0` returns a single-precision height that Ghidra prints as a
/// `double`.
pub unsafe fn lakitu_spawner_spawn_actor_53_with_owner_id_80b19e30(this: usize) -> u32 {
    let jugem = DaEnWakiJugem::at(this);
    let height = call1_ret_f32(
        D_ACTOR_CREATE_MNG_ADD_ZPOS_COUNT,
        platform::read_u32(EN81_DAT_80429D48),
    );
    let scene = platform::read_u32(EN81_DAT_80429E00) as usize;

    let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    position[0] = (ro_f32(F_8)
        + (GlobalScene80429e00C241::at(scene).unk_38() + GlobalScene80429e00C241::at(scene).unk_40()))
    .to_bits();
    position[1] = DBaseActor::at(this).pos().y().to_bits();
    position[2] = height.to_bits();

    let flags = (platform::read_u32(this + 4) & 0x0100_0000)
        | jugem.spawn_flags() as u32
        | 0x110;
    let spawned = call5(
        D_ACTOR_CONSTRUCT,
        0x53,
        flags,
        position.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;
    if spawned != 0 {
        WakiMarkerObj::at(spawned).set_unk_6e8(platform::read_u32(this));
    }
    spawned as u32
}

/// Clears respawn_timer on the spawner and sets the flag on the given object. Does nothing when the
/// object is null.
///
/// # Original
/// - Ghidra: `FUN_80b19f50` at `0x80B19F50` (28 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19f50_FUN_80b19f50.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - marker object.
/// * `other` - optional object; the function returns immediately when null.
///
/// # Side effects
/// Two halfword stores.
///
/// # Safety
/// `other` must be writable when non-null.
///
/// # Confidence
/// high - the guard and both stores are literal.
pub unsafe fn lakitu_spawner_clear_timer_and_set_other_438_if_present_80b19f50(this: usize, other: usize) {
    let jugem = DaEnWakiJugem::at(this);
    if other == 0 {
        return;
    }
    jugem.set_respawn_timer(0);
    platform::write_u16(other + 0x438, 1);
}

/// Destructor for the spawner: tears down the base enemy object and, when mode is positive, frees
/// its memory. Returns the pointer.
///
/// # Original
/// - Ghidra: `FUN_80b1a050` at `0x80B1A050` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a050_FUN_80b1a050.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - object to release, may be null.
/// * `mode` - when positive, the heap release also runs.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - the guard, the two calls and the return are literal.
pub unsafe fn da_en_waki_jugem_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(D_EN_DT, this as u32, 0);
        if mode > 0 {
            call1(F_BASE_DL, this as u32);
        }
    }
    this
}

/// Destructor for the state-id helper object (not the spawner): tears down the state id and frees
/// it when mode is positive. Returns the pointer.
///
/// # Original
/// - Ghidra: `FUN_80b1a1c0` at `0x80B1A1C0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a1c0_FUN_80b1a1c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `this` - object to release, may be null.
/// * `mode` - when positive, the heap release also runs.
///
/// # Returns
/// `this`.
///
/// # Safety
/// `this` must be a live object or null.
///
/// # Confidence
/// high - the body is a literal duplicate of [`s_f_state_virtual_id_da_en_waki_iga_puku_destruct`].
pub unsafe fn s_f_state_virtual_id_da_en_waki_jugem_destruct(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(S_STATE_ID_DT, this as u32, 0);
        if mode > 0 {
            call1(DL, this as u32);
        }
    }
    this
}

/// Forwards the execute call through the first object's interface at slot 0x18, passing the second
/// object as receiver and first argument and the first object as second argument.
///
/// # Original
/// - Ghidra: `FUN_80b1a2e0` at `0x80B1A2E0` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a2e0_FUN_80b1a2e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `first` - object whose embedded descriptor supplies the `r12` interface.
/// * `second` - the object pointer, passed first and second.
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
pub unsafe fn s_f_state_id_da_en_waki_jugem_execute_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// Forwards the finalize call through the first object's interface at slot 0x24, with the same
/// argument order as the execute forwarder.
///
/// # Original
/// - Ghidra: `FUN_80b1a310` at `0x80B1A310` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b1a310_FUN_80b1a310.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `first`: the `this`-shaped word; also forms the hidden `r12 = first+0x24`.
/// - `second`: the payload word, passed first and second.
///
/// # Side effects
/// Everything `0x802DCBFC` does; nothing local.
///
/// # Safety
/// Both values must be valid for the target.
///
/// # Confidence
/// medium - the three-register shuffle is literal; the hidden `r12`
/// this-adjust pointer (`first + 0x24`) is modelled by `interface_call`,
/// exactly as recorded for the wave-130 forwarders.
pub unsafe fn s_f_state_id_da_en_waki_jugem_finalize_state(first: u32, second: u32) {
    // observed: interface_call builds the r12 descriptor from the first operand.
    crate::game::bases::interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

/// Counts down respawn_timer while the spawner's gate word is zero and the flag argument is zero.
/// When the timer is already zero it spawns a marker with lakitu_spawner_spawn_actor_53_with_owner_id_80b19e30, copies the marker's first
/// word into search_id and re-arms the timer to 0x80.
///
/// # Original
/// - Ghidra: `FUN_80b19ee0` at `0x80B19EE0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80b19ee0_FUN_80b19ee0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x500` is the outer gate, `+0x524` the position word
///   and `+0x528` the `u16` countdown.
/// - `flag`: incoming `r4`; the body only runs when it is zero.
///
/// # Side effects
/// While `+0x500 == 0` and `flag == 0`: when `+0x528` is zero it loads a fresh
/// position from `0x80B19E30(this)` and re-arms the timer to `0x80`, otherwise
/// it decrements the timer.
///
/// # Safety
/// `0x80B19E30` must be callable with `r3 = this`.
///
/// # Confidence
/// high - both gates, the re-arm value and the decrement are literal.
pub unsafe fn lakitu_spawner_try_tick_respawn_timer_or_spawn_80b19ee0(this: usize, flag: i32) {
    let jugem = DaEnWakiJugem::at(this);
    if DEn::at(this).timer_0() != 0 || flag != 0 {
        return;
    }
    if jugem.respawn_timer() == 0 {
        let source = call1(rel(W131_FN_80B19E30), this as u32) as usize;
        jugem.set_search_id(WakiMarkerObj::at(source).unk_0());
        jugem.set_respawn_timer(0x80);
    } else {
        jugem.set_respawn_timer(jugem.respawn_timer() - 1);
    }
}
