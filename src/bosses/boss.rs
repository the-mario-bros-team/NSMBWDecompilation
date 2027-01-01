//! `dEnBoss_c`, the base of every boss actor (16 functions, `0x800983C0..0x8009AC70`).
//!
//! `dEnBoss_c` adds to `dEn_c` what all bosses share: the reaction to a stomp
//! ([`d_en_boss_fumi_proc`], `fumiProc`), the countdown that runs while the boss recovers
//! ([`d_en_boss_pre_execute`], `preExecute`), its own heap ([`d_en_boss_allocate`], `allocate`) and a sound
//! object whose playing sounds follow the boss ([`d_en_boss_post_execute`], `postExecute`). Start with the
//! constructor [`d_en_boss_construct`]; the fields are in `layouts/bosses/dEnBoss_c.json`. The rest are
//! the state-ID helpers and the two states that forward to `dEn_c`'s.

#![allow(unused_imports)]

use crate::game::layouts::{RecDEnBossPostExecuteSoundHandle, RecGlobalW113G51d8, RecGlobalW113G51f8, RecGlobalW69GInputState, RecGlobalW84GResourceManager, RecSFStateVirtualIdDEnBossSuperIdNode};
use crate::game::layouts::{DActorMultiState};
use crate::game::layouts::{DActor, DBaseActor, DEnBoss};
use crate::game::stage::*;

/// `dEnBoss_c`'s own vtable (stored at `+0x60` by the constructor).
const VTABLE: u32 = W84_VT_80311F88 as u32;
/// The two vtables the constructor installs on the sound object at `+0x544`.
const SOUND_BASE_VTABLE: u32 = W84_VT_80308A40 as u32;
const SOUND_VTABLE: u32 = W84_VT_80312318 as u32;
/// Number of sound handles (`NMSndObject<4>::SoundHandlePrm`) at `+0x5B8`.
const HANDLE_COUNT: u32 = 6;
/// Size of one of them.
const HANDLE_SIZE: usize = 8;
/// Constructor and destructor of one of them.
const HANDLE_CTOR: u32 = 0x8004_6470;
const HANDLE_DTOR: u32 = 0x8004_6490;
/// Byte that makes any hit drain all hit points at once.
const FLAG_INSTANT_DEFEAT: usize = W84_B_DRAIN_MODE;

/// Slots of `dEnBoss_c`'s actor vtable that [`d_en_boss_fumi_proc`], [`d_en_boss_pre_execute`] and
/// [`d_en_boss_allocate`] call. The `_34C`-style suffix is the slot; what a subclass does there is
/// not known from the base class.
mod slot {
    /// Called by `allocate` with the boss's heap current: the hooks that load models.
    pub(super) const ALLOCATE_A: usize = 0x2CC;
    pub(super) const ALLOCATE_B: usize = 0x2D0;
    /// Called after the hit timer has been set.
    pub(super) const ON_HIT: usize = 0x2D8;
    /// Called while the hit timer counts down.
    pub(super) const ON_TIMER_TICK: usize = 0x2DC;
    /// Called when the hit timer runs out.
    pub(super) const ON_TIMER_END: usize = 0x2E0;
    /// Returns the frames the hit timer starts with.
    pub(super) const HIT_TIMER_LENGTH: usize = 0x2EC;
    // Called when the hit leaves no hit points, in this order.
    pub(super) const DEFEAT_34C: usize = 0x34C;
    pub(super) const DEFEAT_360: usize = 0x360;
    pub(super) const DEFEAT_384: usize = 0x384;
    pub(super) const DEFEAT_2F0: usize = 0x2F0;
    pub(super) const DEFEAT_2F8: usize = 0x2F8;
    pub(super) const DEFEAT_330: usize = 0x330;
    // Called when the boss survives the hit, in this order.
    pub(super) const HURT_350: usize = 0x350;
    pub(super) const HURT_35C: usize = 0x35C;
    pub(super) const HURT_2F4: usize = 0x2F4;
    pub(super) const HURT_32C: usize = 0x32C;
    /// Returns a pointer to the byte naming the player that hit (slot of the *other* actor).
    pub(super) const PLAYER_NO: usize = 0x6C;
    /// The two slots that the forwarders call.
    pub(super) const FORWARD_16C: usize = 0x16C;
    pub(super) const FORWARD_170: usize = 0x170;
}

/// The function in `slot` of an actor's vtable. The vtable pointer at `+0x60` is loaded for
/// every call, as the original does.
///
/// # Safety
/// `actor` must be a live actor.
pub(crate) unsafe fn actor_method(actor: usize, slot: usize) -> usize {
    read_u32(read_u32(actor + DActor::OFFSET_VPTR) as usize + slot) as usize
}

/// Function address in slot `slot` of an object whose vtable pointer is its first word.
///
/// # Safety
/// `object` must be a live object with a vtable at `+0`.
pub(crate) unsafe fn object_method(object: usize, slot: usize) -> usize {
    read_u32(read_u32(object) as usize + slot) as usize
}

// ---------------------------------------------------------------------------
// 0x8009A960
// ---------------------------------------------------------------------------

/// Destructor of the class's `sFStateVirtualID_c`: destroys it through `sStateID_c::__dt` and
/// frees its memory when `size` is positive.
///
/// # Original
/// - `FUN_8009a960` at `0x8009A960` (92 bytes).
///
/// # Arguments
/// - `this`: object to destroy, or `0`.
/// - `size`: byte size; `operator delete` runs only when it is positive.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x8015F800(this, 0)` and, when `size > 0`, `0x802B9280` (which ignores `r4`).
///
/// # Safety
/// A non-null `this` must be a live heap object of the class that owns this destructor.
///
/// # Confidence
/// high - the null guard, both calls and the free condition match the listing.
pub unsafe fn s_f_state_virtual_id_d_en_boss_destruct(this: usize, size: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if size > 0 {
            platform::call2(DELETE_ONE, this as u32, size as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8009AAA0
// ---------------------------------------------------------------------------

/// `sFStateVirtualID_c::superID`: climbs the `+0x30` chain of state IDs to the first one whose
/// next link answers yes to vtable slot `+0x0C`.
///
/// # Original
/// - `FUN_8009aaa0` at `0x8009AAA0` (224 bytes): five probes, then a recursive call on the
///   fifth parent (`0x8009AB54 lwz r3,0x30(r31)`).
///
/// # Arguments
/// - `this`: node to start from.
///
/// # Returns
/// The first node whose parent's probe returned non-zero, or what the recursive call returns.
///
/// # Side effects
/// Calls vtable slot `+0x0C` on each parent it visits.
///
/// # Safety
/// Every visited `+0x30` link must be a live object with a readable vtable. The recursion is
/// unbounded, as in the original.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn s_f_state_virtual_id_d_en_boss_super_id(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let parent = RecSFStateVirtualIdDEnBossSuperIdNode::at(node).unk_30() as usize;
        if platform::call1(object_method(parent, 0x0C), parent as u32) != 0 {
            return node;
        }
        node = RecSFStateVirtualIdDEnBossSuperIdNode::at(node).unk_30() as usize;
    }
    platform::in_frame(0x8009_AAA0u32, || s_f_state_virtual_id_d_en_boss_super_id(node))
}

// ---------------------------------------------------------------------------
// 0x8009AB80
// ---------------------------------------------------------------------------

/// `sFStateID_c::isSameName`: whether this state's name and `path` end in the same text after
/// their last `:`.
///
/// # Original
/// - `FUN_8009ab80` at `0x8009AB80` (136 bytes). The same body as `s_f_state_id_d_en_toride_kokoopa_is_same_name`.
///
/// # Arguments
/// - `this`: object whose vtable slot `+0x20` returns its name string.
/// - `path`: NUL-terminated string to compare with.
///
/// # Returns
/// `true` when the two tails are equal.
///
/// # Side effects
/// Calls the name getter, `strrchr` (`0x802E1C40`) twice and `strcmp` (`0x802E1AB4`).
///
/// # Safety
/// `this` must be a live object with a callable `+0x20` slot; `path` must be readable.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn s_f_state_id_d_en_boss_is_same_name(this: usize, path: usize) -> bool {
    let mut wanted = path;
    let colon = platform::call2(0x802E_1C40, path as u32, b':' as u32);
    if colon != 0 {
        wanted = colon as usize + 1;
    }
    let name = platform::call1(object_method(this, 0x20), this as u32);
    let name_colon = platform::call2(0x802E_1C40, name, b':' as u32);
    platform::call2(0x802E_1AB4, name_colon + 1, wanted as u32) == 0
}

// ---------------------------------------------------------------------------
// 0x800983C0
// ---------------------------------------------------------------------------

/// The `dEnBoss_c` constructor: builds the `dEn_c` base, the heap allocator, the sound object
/// and its handles, and clears the hit-reaction fields.
///
/// # Original
/// - `FUN_800983c0` at `0x800983C0` (240 bytes).
///
/// # Arguments
/// - `this`: storage for the object (at least `0x5FC` bytes).
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls the `dEn_c` constructor `0x80094E80`, `0x80069020`, `0x80197300`, the array
/// constructor `0x802DC9A0` and `0x80275570`; writes the vtables and fields.
///
/// # Safety
/// `this` must be writable through `+0x5FC` and the resource manager must be live.
///
/// # Confidence
/// high - every store and call matches the listing.
pub unsafe fn d_en_boss_construct(this: usize) -> usize {
    platform::call1(0x8009_4E80, this as u32);
    let boss = DEnBoss::at(this);
    write_u32(this + DEnBoss::OFFSET_VPTR, VTABLE);
    platform::call1(0x8006_9020, boss.allocator_addr());
    boss.set_hit_timer(0);
    let sound = boss.sound_addr();
    let manager = read_u32(W84_G_RESOURCE_MANAGER) as usize;
    platform::call3(0x8019_7300, sound, 0, RecGlobalW84GResourceManager::at(manager).unk_5bc());
    let one = read_u32(W84_W_VEC_A);
    let other = read_u32(W84_W_VEC_B);
    write_u32(sound as usize, SOUND_BASE_VTABLE);
    boss.set_volume(f32::from_bits(one));
    boss.set_priority_offset(0);
    boss.set_unk_5b0(f32::from_bits(one));
    boss.set_pan(f32::from_bits(other));
    platform::call5(
        0x802D_C9A0,
        boss.handles_addr(),
        HANDLE_CTOR,
        HANDLE_DTOR,
        HANDLE_SIZE as u32,
        HANDLE_COUNT,
    );
    platform::call3(0x8027_5570, sound, 0, 4);
    boss.set_handle_count(HANDLE_COUNT);
    boss.set_unk_59c(1);
    write_u32(sound as usize, SOUND_VTABLE);
    boss.set_unk_5f0(0);
    boss.set_quake_taken(0);
    boss.set_hit_points(0);
    this
}

// ---------------------------------------------------------------------------
// 0x800985B0
// ---------------------------------------------------------------------------

/// `dEnBoss_c::~dEnBoss_c`: destroys the sound handles, the sound object, the heap allocator and
/// the `dEn_c` base, and frees the memory when `size` is positive.
///
/// # Original
/// - `FUN_800985b0` at `0x800985B0` (vtable slot `+0x48`). The `+0x544` null tests in the
///   listing can never fail, so its release is unconditional.
///
/// # Arguments
/// - `this`: boss to destroy, or `0`.
/// - `size`: the memory is freed (`0x80162920`) when this is positive.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls the sub-object destructors and `dEn_c::~dEn_c`.
///
/// # Safety
/// A non-null `this` must be a constructed `dEnBoss_c`.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn d_en_boss_destruct(this: usize, size: i32) -> usize {
    if this != 0 {
        let boss = DEnBoss::at(this);
        if (this as u32).wrapping_add(0x544) != 0 {
            platform::call4(
                0x802D_CA98,
                boss.handles_addr(),
                HANDLE_DTOR,
                HANDLE_SIZE as u32,
                HANDLE_COUNT,
            );
            platform::call2(0x8019_7380, boss.sound_addr(), 0);
        }
        platform::call2(0x8006_9060, boss.allocator_addr(), 0xFFFF_FFFF);
        platform::call2(0x8009_5130, this as u32, 0);
        if size > 0 {
            platform::call1(0x8016_2920, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x80098700
// ---------------------------------------------------------------------------

/// `dEnBoss_c::allocate`: makes a frame heap for the boss current, lets the two hooks load into
/// it, then shrinks the heap to what they used.
///
/// # Original
/// - `FUN_80098700` at `0x80098700`.
///
/// # Arguments
/// - `this`: the boss.
///
/// # Side effects
/// Calls `mHeapAllocator_c::createFrmHeapToCurrent` (parent heap from `0x80377C48`), slots
/// `+0x2CC` and `+0x2D0`, then `adjustFrmHeapRestoreCurrent`.
///
/// # Safety
/// `this` must be a live `dEnBoss_c`.
///
/// # Confidence
/// high - matches the listing; the callee names come from the symbol map.
pub unsafe fn d_en_boss_allocate(this: usize) {
    let allocator = DEnBoss::at(this).allocator_addr();
    platform::call6(
        0x8016_A960,
        allocator,
        0xFFFF_FFFF,
        read_u32(W84_DAT_80377C48),
        0,
        0x20,
        0,
    );
    platform::call1(actor_method(this, slot::ALLOCATE_A), this as u32);
    platform::call1(actor_method(this, slot::ALLOCATE_B), this as u32);
    platform::call1(0x8016_A9B0, allocator);
}

// ---------------------------------------------------------------------------
// 0x80098830
// ---------------------------------------------------------------------------

/// `dEnBoss_c::preExecute`: after the `dEn_c` one passes, counts the hit timer down and
/// forgets the taken quake once the quake is over.
///
/// # Original
/// - `FUN_80098830` at `0x80098830` (vtable slot `+0x24`, `preExecute`).
///
/// # Arguments
/// - `this`: the boss.
///
/// # Returns
/// `0` when `dEn_c::preExecute` (`0x80095240`) says to skip this frame, else `1`.
///
/// # Side effects
/// Decrements the hit timer and calls slot `+0x2DC` while it runs or `+0x2E0` when it ends.
///
/// # Safety
/// `this` must be a live `dEnBoss_c`.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn d_en_boss_pre_execute(this: usize) -> u32 {
    if platform::in_frame(0x8009_5240u32, || d_en_pre_execute(this)) == 0 {
        return 0;
    }
    let boss = DEnBoss::at(this);
    if boss.hit_timer() > 0 {
        let left = boss.hit_timer() - 1;
        boss.set_hit_timer(left);
        let hook = if left < 1 { slot::ON_TIMER_END } else { slot::ON_TIMER_TICK };
        platform::call1(actor_method(this, hook), this as u32);
    }
    if boss.quake_taken() != 0 {
        let input = read_u32(W69_G_INPUT_STATE) as usize;
        if RecGlobalW69GInputState::at(input).unk_30() & 2 == 0 {
            boss.set_quake_taken(0);
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80098AD0
// ---------------------------------------------------------------------------

/// `dEnBoss_c::isQuakeDamage`: whether a quake hurts the boss now: it stands on the ground
/// (`dBc_c::isFoot`), has not taken this quake yet and its state carries no tag.
///
/// # Original
/// - `FUN_80098ad0` at `0x80098AD0` (vtable slot `+0x150`).
///
/// # Arguments
/// - `this`: the boss.
///
/// # Returns
/// The `isFoot` result, or `0` when blocked.
///
/// # Side effects
/// Calls slot `+0x28` of the state manager at `+0x394`, slot `+0x14` of the object it returns
/// (with the descriptor at `0x803576B4`), then `0x80070CB0`.
///
/// # Safety
/// `this` must be a live `dEnBoss_c`.
///
/// # Confidence
/// high - matches the listing; what the tag means is not known.
pub unsafe fn d_en_boss_is_quake_damage(this: usize) -> u32 {
    if DEnBoss::at(this).quake_taken() != 0 {
        return 0;
    }
    let state_manager = this + DActorMultiState::OFFSET_STATE_MGR;
    let state = platform::call1(object_method(state_manager, 0x28), state_manager as u32) as usize;
    let tagged = platform::call2(
        object_method(state, 0x14),
        state as u32,
        W84_DESC_803576B4 as u32,
    );
    if tagged != 0 {
        return 0;
    }
    platform::call1(0x8007_0CB0, (this + DActor::OFFSET_BC) as u32)
}

// ---------------------------------------------------------------------------
// 0x80098D90
// ---------------------------------------------------------------------------

/// `dEnBoss_c::fumiProc`: applies one stomp: takes its damage off the hit points, starts the hit
/// timer, and runs the defeat hooks when no hit points are left or the hurt hooks when some
/// are.
///
/// # Original
/// - `FUN_80098d90` at `0x80098D90`.
///
/// # Arguments
/// - `this`: the boss being hit.
/// - `other`: the actor that hit it.
///
/// # Side effects
/// The hit-point record at `+0x5F8` gets `+4` reduced (or zeroed when the instant-defeat byte
/// is set); its slot `+0x20` gives the damage and `+0x3C` hears about a survived hit. A defeat
/// also tells the demo manager which player beat the boss (`setBossDownPlayerNo`).
///
/// # Safety
/// `this`, `other` and the hit-point record must be live.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn d_en_boss_fumi_proc(this: usize, other: usize) {
    let boss = DEnBoss::at(this);
    let record = boss.hit_points() as usize;
    if read_u8(FLAG_INSTANT_DEFEAT) == 0 {
        let record_vtable = read_u32(record) as usize;
        let damage = platform::call1(read_u32(record_vtable + 0x20) as usize, record as u32) as i32;
        let left = read_i32(record + 4).wrapping_sub(damage);
        write_u32(record + 4, left as u32);
        if left > 0 {
            // observed: 0x80098DF8 loads the vtable again.
            let record_vtable = read_u32(record) as usize;
            platform::call2(read_u32(record_vtable + 0x3C) as usize, record as u32, damage as u32);
        }
    } else {
        write_u32(record + 4, 0);
    }
    let frames = platform::call1(actor_method(this, slot::HIT_TIMER_LENGTH), this as u32);
    boss.set_hit_timer(frames as i32);
    platform::call1(actor_method(this, slot::ON_HIT), this as u32);
    let record = boss.hit_points() as usize;
    if read_i32(record + 4) < 1 {
        platform::call1(actor_method(this, slot::DEFEAT_34C), this as u32);
        platform::call1(actor_method(this, slot::DEFEAT_360), this as u32);
        platform::call1(actor_method(this, slot::DEFEAT_384), this as u32);
        // observed: 0x80098E84 loads the record pointer again.
        write_u32(boss.hit_points() as usize + 4, 0);
        platform::call1(actor_method(this, slot::DEFEAT_2F0), this as u32);
        let demo_manager = read_u32(W84_G_SOUND_MANAGER);
        let player_no = platform::call1(actor_method(other, slot::PLAYER_NO), other as u32) as usize;
        platform::call2(0x8005_CB60, demo_manager, read_u8(player_no) as i8 as i32 as u32);
        platform::call2(actor_method(this, slot::DEFEAT_2F8), this as u32, other as u32);
        platform::call1(actor_method(this, slot::DEFEAT_330), this as u32);
    } else {
        platform::call1(actor_method(this, slot::HURT_350), this as u32);
        platform::call1(actor_method(this, slot::HURT_35C), this as u32);
        platform::call2(actor_method(this, slot::HURT_2F4), this as u32, other as u32);
        platform::call1(actor_method(this, slot::HURT_32C), this as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x8009AC40 / 0x8009AC70
// ---------------------------------------------------------------------------

/// `sFStateID_c::executeState`: calls the state ID's execute member (`+0x18`) on `second`.
///
/// # Original
/// - `FUN_8009ac40` at `0x8009AC40` (48 bytes).
///
/// # Arguments
/// - `first`: holds the pointer-to-member record and is passed on as the second argument.
/// - `second`: object the member is called on.
///
/// # Side effects
/// Those of the member.
///
/// # Safety
/// Both must be what the member expects.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn s_f_state_id_d_en_boss_execute_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// `sFStateID_c::finalizeState`: as [`s_f_state_id_d_en_boss_execute_state`], with the record at `+0x24`.
///
/// # Original
/// - `FUN_8009ac70` at `0x8009AC70` (48 bytes).
///
/// # Arguments
/// - `first`, `second`: as [`s_f_state_id_d_en_boss_execute_state`].
///
/// # Side effects
/// Those of the member.
///
/// # Safety
/// As [`s_f_state_id_d_en_boss_execute_state`].
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn s_f_state_id_d_en_boss_finalize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// ---------------------------------------------------------------------------
// 0x80099F80..0x8009A000
// ---------------------------------------------------------------------------

/// `dEnBoss_c::initializeState_DieFire`: does what vtable slot `+0x16C` does.
///
/// # Original
/// - `FUN_80099f80` at `0x80099F80` (16 bytes, a tail call; the table lists it at `+0x28C`).
///
/// # Arguments
/// - `this`: the boss.
///
/// # Side effects
/// Those of the slot.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn d_en_boss_initialize_state_die_fire(this: usize) {
    platform::call1(actor_method(this, slot::FORWARD_16C), this as u32);
}

/// `dEnBoss_c::executeState_DieFire`: does what vtable slot `+0x170` does.
///
/// # Original
/// - `FUN_80099fa0` at `0x80099FA0` (16 bytes; table slot `+0x290`).
///
/// # Arguments
/// - `this`: the boss.
///
/// # Side effects
/// Those of the slot.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn d_en_boss_execute_state_die_fire(this: usize) {
    platform::call1(actor_method(this, slot::FORWARD_170), this as u32);
}

/// `dEnBoss_c::initializeState_DieShell`: the same body as [`d_en_boss_initialize_state_die_fire`].
///
/// # Original
/// - `FUN_80099fe0` at `0x80099FE0` (16 bytes; table slot `+0x2A4`).
///
/// # Arguments
/// - `this`: the boss.
///
/// # Side effects
/// Those of the slot.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn d_en_boss_initialize_state_die_shell(this: usize) {
    platform::call1(actor_method(this, slot::FORWARD_16C), this as u32);
}

/// `dEnBoss_c::executeState_DieShell`: the same body as [`d_en_boss_execute_state_die_fire`].
///
/// # Original
/// - `FUN_8009a000` at `0x8009A000` (16 bytes; table slot `+0x2A8`).
///
/// # Arguments
/// - `this`: the boss.
///
/// # Side effects
/// Those of the slot.
///
/// # Safety
/// `this` must be a live actor.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn d_en_boss_execute_state_die_shell(this: usize) {
    platform::call1(actor_method(this, slot::FORWARD_170), this as u32);
}

// ---------------------------------------------------------------------------
// 0x80098900
// ---------------------------------------------------------------------------

/// `dEnBoss_c::postExecute`: after a finished frame (`mode` 2), if the boss's sound object has a
/// sound playing, sets the volume, priority and pan of its handles for where the boss is now.
/// Then runs `dEn_c::postExecute`.
///
/// # Original
/// - `FUN_80098900` at `0x80098900` (vtable slot `+0x28`, `postExecute`).
///
/// # Arguments
/// - `this`: the boss.
/// - `mode`: the `postExecute` result of the frame; only `2` does the sound work.
///
/// # Side effects
/// Writes the sound position at `+0x5E8`; calls `Snd2DCalc`, `BasicSound::SetVolume`,
/// `SetPlayerPriority` and `SetPan` on the handles, and `dEn_c::postExecute`.
///
/// # Safety
/// `this` must be a live `dEnBoss_c`.
///
/// # Confidence
/// high - matches the listing; callee names from the symbol map.
pub unsafe fn d_en_boss_post_execute(this: usize, mode: u32) {
    if mode == 2 {
        let boss = DEnBoss::at(this);
        let mut screen = crate::platform::GuestLocal::new([0u32; 2]);
        platform::call2(
            W113_CALL_8006A4B0,
            screen.as_mut_ptr() as u32,
            (this + DBaseActor::OFFSET_POS) as u32,
        );
        boss.sound_pos().set_x(f32::from_bits(screen[0]));
        boss.sound_pos().set_y(f32::from_bits(screen[1]));

        let sound = boss.sound_addr();
        for slot in 0..4u32 {
            if platform::call2(W113_CALL_80275560, sound, slot) as i32 <= 0 {
                continue;
            }
            platform::call4(
                W113_CALL_8019ECE0,
                boss.unk_5a0(),
                (this + DEnBoss::OFFSET_VOLUME) as u32,
                (this + DEnBoss::OFFSET_SOUND_POS) as u32,
                0,
            );
            let manager = read_u32(W113_G_51F8);
            let count = boss.handle_count() as usize;
            for index in 0..count {
                let sound_handle = read_u32(boss.handles_addr() as usize + index * HANDLE_SIZE) as usize;
                if sound_handle == 0 {
                    continue;
                }
                let sound_id = RecDEnBossPostExecuteSoundHandle::at(sound_handle).unk_9c();
                let clear_flags = !platform::call2(W113_CALL_80196660, manager, sound_id);
                if clear_flags & 1 == 0 {
                    let state = read_u32(W113_G_51D8) as usize;
                    let kind = RecGlobalW113G51d8::at(state).unk_14();
                    if kind == 3 || (kind == 2 && RecGlobalW113G51d8::at(state).unk_10() == 3) {
                        call1_f64_ptr2(W113_CALL_80267420, boss.volume() as f64, sound_handle as u32, 0);
                    }
                } else {
                    call1_f64_ptr2(W113_CALL_80267420, boss.volume() as f64, sound_handle as u32, 0);
                }
                if clear_flags & 8 != 0 {
                    let id = RecDEnBossPostExecuteSoundHandle::at(sound_handle).unk_9c();
                    let mut info = crate::platform::GuestLocal::new([0u32; 8]);
                    platform::call3(
                        W113_CALL_80275780,
                        RecGlobalW113G51f8::at(manager as usize).unk_100(),
                        id,
                        info.as_mut_ptr() as u32,
                    );
                    // A negative offset is added to the sound info's fourth word.
                    let offset = boss.priority_offset();
                    let priority = if offset < 0 { info[3].wrapping_add(offset as u32) } else { info[3] };
                    platform::call2(W113_CALL_80267390, sound_handle as u32, priority);
                }
                if clear_flags & 2 != 0 {
                    call1_f64_ptr(W113_CALL_802674C0, boss.pan() as f64, sound_handle as u32);
                }
            }
            break;
        }
    }
    d_en_post_execute(this, mode);
}
