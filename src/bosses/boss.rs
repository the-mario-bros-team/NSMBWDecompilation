//! `dEnBoss_c`, the base of every boss actor (16 functions, `0x800983C0..0x8009AC70`).
//!
//! `dEnBoss_c` adds to `dEn_c` what all bosses share: a hit reaction that drains the boss's hit
//! points ([`fn_80098d90`]), the countdown that runs while it recovers ([`fn_80098830`], its
//! `preExecute`) and six model records that are re-tinted every frame ([`fn_80098900`], its
//! `postExecute`). Start with the constructor [`fn_800983c0`]; the fields are in
//! `layouts/bosses/dEnBoss_c.json`. The other functions are small helpers: two walks of the
//! `+0x30` parent chain, a name compare and forwarding thunks.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DBaseActor, DEnBoss};
use crate::game::stage::*;

/// `dEnBoss_c`'s own vtable (stored at `+0x60` by the constructor).
const VTABLE: u32 = W84_VT_80311F88 as u32;
/// The two vtables the constructor installs on the sub-object at `+0x544`.
const LIST_BASE_VTABLE: u32 = W84_VT_80308A40 as u32;
const LIST_VTABLE: u32 = W84_VT_80312318 as u32;
/// Number of 8-byte records at `+0x5B8`.
const RECORD_COUNT: u32 = 6;
/// Stride of one record at `+0x5B8`.
const RECORD_SIZE: usize = 8;
/// Constructor and destructor of one record.
const RECORD_CTOR: u32 = 0x8004_6470;
const RECORD_DTOR: u32 = 0x8004_6490;
/// Byte that makes any hit drain all hit points at once.
const FLAG_INSTANT_DEFEAT: usize = W84_B_DRAIN_MODE;

/// Slots of `dEnBoss_c`'s actor vtable that [`fn_80098d90`], [`fn_80098830`] and
/// [`fn_80098700`] call. The `_34C`-style suffix is the slot; what a subclass does there is
/// not known from the base class.
mod slot {
    pub(super) const RESET_A: usize = 0x2CC;
    pub(super) const RESET_B: usize = 0x2D0;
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
unsafe fn actor_method(actor: usize, slot: usize) -> usize {
    read_u32(read_u32(actor + DActor::OFFSET_VPTR) as usize + slot) as usize
}

// ---------------------------------------------------------------------------
// 0x8009A960
// ---------------------------------------------------------------------------

/// Destroys an object through `0x8015F800` and frees its memory when `size` is positive.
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
pub unsafe fn fn_8009a960(this: usize, size: i32) -> usize {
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

/// Climbs the `+0x30` parent chain to the first node whose parent answers yes to vtable slot
/// `+0x0C`.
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
pub unsafe fn fn_8009aaa0(this: usize) -> usize {
    let mut node = this;
    for _ in 0..5 {
        let parent = read_u32(node + 0x30) as usize;
        let vtable = read_u32(parent) as usize;
        if platform::call1(read_u32(vtable + 0x0C) as usize, parent as u32) != 0 {
            return node;
        }
        node = parent;
    }
    platform::in_frame(0x8009_AAA0u32, || fn_8009aaa0(node))
}

// ---------------------------------------------------------------------------
// 0x8009AB80
// ---------------------------------------------------------------------------

/// Whether this object's name and `path` end in the same text after their last `:`.
///
/// # Original
/// - `FUN_8009ab80` at `0x8009AB80` (136 bytes). The same body as `fn_800b0690`.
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
pub unsafe fn fn_8009ab80(this: usize, path: usize) -> bool {
    let mut wanted = path;
    let colon = platform::call2(0x802E_1C40, path as u32, b':' as u32);
    if colon != 0 {
        wanted = colon as usize + 1;
    }
    let vtable = read_u32(this) as usize;
    let name = platform::call1(read_u32(vtable + 0x20) as usize, this as u32);
    let name_colon = platform::call2(0x802E_1C40, name, b':' as u32);
    platform::call2(0x802E_1AB4, name_colon + 1, wanted as u32) == 0
}

// ---------------------------------------------------------------------------
// 0x800983C0
// ---------------------------------------------------------------------------

/// The `dEnBoss_c` constructor: builds the `dEn_c` base, the sub-objects at `+0x524`, `+0x544`
/// and `+0x5B8`, and clears the hit-reaction fields.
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
pub unsafe fn fn_800983c0(this: usize) -> usize {
    platform::call1(0x8009_4E80, this as u32);
    let boss = DEnBoss::at(this);
    write_u32(this + DEnBoss::OFFSET_VPTR, VTABLE);
    platform::call1(0x8006_9020, boss.unk_524_addr());
    boss.set_hit_timer(0);
    let list = boss.unk_544_addr();
    let manager = read_u32(W84_G_RESOURCE_MANAGER) as usize;
    platform::call3(0x8019_7300, list, 0, read_u32(manager + 0x5BC));
    let one = read_u32(W84_W_VEC_A);
    let other = read_u32(W84_W_VEC_B);
    write_u32(list as usize, LIST_BASE_VTABLE);
    boss.set_unk_5a8(f32::from_bits(one));
    boss.set_unk_5ac(0);
    boss.set_unk_5b0(f32::from_bits(one));
    boss.set_unk_5b4(f32::from_bits(other));
    platform::call5(
        0x802D_C9A0,
        boss.records_addr(),
        RECORD_CTOR,
        RECORD_DTOR,
        RECORD_SIZE as u32,
        RECORD_COUNT,
    );
    platform::call3(0x8027_5570, list, 0, 4);
    boss.set_record_count(RECORD_COUNT);
    boss.set_unk_59c(1);
    write_u32(list as usize, LIST_VTABLE);
    boss.set_unk_5f0(0);
    boss.set_unk_5f4(0);
    boss.set_hit_points(0);
    this
}

// ---------------------------------------------------------------------------
// 0x800985B0
// ---------------------------------------------------------------------------

/// The `dEnBoss_c` destructor: destroys its sub-objects and the `dEn_c` base, and frees the
/// memory when `size` is positive.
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
/// Calls the sub-object destructors and `0x80095130` (the `dEn_c` destructor).
///
/// # Safety
/// A non-null `this` must be a constructed `dEnBoss_c`.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn fn_800985b0(this: usize, size: i32) -> usize {
    if this != 0 {
        let boss = DEnBoss::at(this);
        platform::call4(0x802D_CA98, boss.records_addr(), RECORD_DTOR, RECORD_SIZE as u32, RECORD_COUNT);
        platform::call2(0x8019_7380, boss.unk_544_addr(), 0);
        platform::call2(0x8006_9060, boss.unk_524_addr(), 0xFFFF_FFFF);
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

/// Stops and restarts the sound object at `+0x524` around the boss's two reset hooks.
///
/// # Original
/// - `FUN_80098700` at `0x80098700`.
///
/// # Arguments
/// - `this`: the boss.
///
/// # Side effects
/// Calls `0x8016A960` with the word at `0x80377C48`, slots `+0x2CC` and `+0x2D0`, then
/// `0x8016A9B0`.
///
/// # Safety
/// `this` must be a live `dEnBoss_c`.
///
/// # Confidence
/// medium - the calls match the listing; what the `+0x524` object is is not known.
pub unsafe fn fn_80098700(this: usize) {
    let sub_object = DEnBoss::at(this).unk_524_addr();
    platform::call6(
        0x8016_A960,
        sub_object,
        0xFFFF_FFFF,
        read_u32(W84_DAT_80377C48),
        0,
        0x20,
        0,
    );
    platform::call1(actor_method(this, slot::RESET_A), this as u32);
    platform::call1(actor_method(this, slot::RESET_B), this as u32);
    platform::call1(0x8016_A9B0, sub_object);
}

// ---------------------------------------------------------------------------
// 0x80098830
// ---------------------------------------------------------------------------

/// `dEnBoss_c::preExecute`: after the `dEn_c` one passes, counts the hit timer down and
/// releases the flag at `+0x5F4` once its button bit is up.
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
pub unsafe fn fn_80098830(this: usize) -> u32 {
    if platform::in_frame(0x8009_5240u32, || fn_80095240(this)) == 0 {
        return 0;
    }
    let boss = DEnBoss::at(this);
    if boss.hit_timer() > 0 {
        let left = boss.hit_timer() - 1;
        boss.set_hit_timer(left);
        let hook = if left < 1 { slot::ON_TIMER_END } else { slot::ON_TIMER_TICK };
        platform::call1(actor_method(this, hook), this as u32);
    }
    if boss.unk_5f4() != 0 {
        let input = read_u32(W69_G_INPUT_STATE) as usize;
        if read_u32(input + 0x30) & 2 == 0 {
            boss.set_unk_5f4(0);
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80098AD0
// ---------------------------------------------------------------------------

/// Whether the boss may be acted on: the result of the `0x80070CB0` probe of `+0x1EC`, or `0`
/// while the `+0x5F4` flag is set or the current state carries a tag.
///
/// # Original
/// - `FUN_80098ad0` at `0x80098AD0` (vtable slot `+0x150`).
///
/// # Arguments
/// - `this`: the boss.
///
/// # Returns
/// The probe result, or `0` when blocked.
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
pub unsafe fn fn_80098ad0(this: usize) -> u32 {
    if DEnBoss::at(this).unk_5f4() != 0 {
        return 0;
    }
    let state_manager = this + 0x394;
    let vtable = read_u32(state_manager) as usize;
    let state = platform::call1(read_u32(vtable + 0x28) as usize, state_manager as u32) as usize;
    let state_vtable = read_u32(state) as usize;
    let tagged = platform::call2(
        read_u32(state_vtable + 0x14) as usize,
        state as u32,
        W84_DESC_803576B4 as u32,
    );
    if tagged != 0 {
        return 0;
    }
    platform::call1(0x8007_0CB0, (this + 0x1EC) as u32)
}

// ---------------------------------------------------------------------------
// 0x80098D90
// ---------------------------------------------------------------------------

/// Applies one hit: takes its damage off the hit points, starts the hit timer, and runs the
/// defeat hooks when no hit points are left or the hurt hooks when some are.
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
/// also plays a sound for the player (`0x8005CB60`).
///
/// # Safety
/// `this`, `other` and the hit-point record must be live.
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn fn_80098d90(this: usize, other: usize) {
    let boss = DEnBoss::at(this);
    let record = boss.hit_points() as usize;
    if read_u8(FLAG_INSTANT_DEFEAT) == 0 {
        let record_vtable = read_u32(record) as usize;
        let damage = platform::call1(read_u32(record_vtable + 0x20) as usize, record as u32) as i32;
        let left = read_i32(record + 4).wrapping_sub(damage);
        write_u32(record + 4, left as u32);
        if left > 0 {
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
        write_u32(record + 4, 0);
        platform::call1(actor_method(this, slot::DEFEAT_2F0), this as u32);
        let sound_manager = read_u32(W84_G_SOUND_MANAGER);
        let player_no = platform::call1(actor_method(other, slot::PLAYER_NO), other as u32) as usize;
        platform::call2(0x8005_CB60, sound_manager, read_u8(player_no) as i8 as i32 as u32);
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

/// Forwards to the pointer-to-member at `first + 0x18`, with `second` as its object.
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
pub unsafe fn fn_8009ac40(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

/// As [`fn_8009ac40`], with the record at `first + 0x24`.
///
/// # Original
/// - `FUN_8009ac70` at `0x8009AC70` (48 bytes).
///
/// # Arguments
/// - `first`, `second`: as [`fn_8009ac40`].
///
/// # Side effects
/// Those of the member.
///
/// # Safety
/// As [`fn_8009ac40`].
///
/// # Confidence
/// high - matches the listing.
pub unsafe fn fn_8009ac70(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x24, second, first);
}

// ---------------------------------------------------------------------------
// 0x80099F80..0x8009A000
// ---------------------------------------------------------------------------

/// Passes the call on to vtable slot `+0x16C`.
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
pub unsafe fn fn_80099f80(this: usize) {
    platform::call1(actor_method(this, slot::FORWARD_16C), this as u32);
}

/// Passes the call on to vtable slot `+0x170`.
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
pub unsafe fn fn_80099fa0(this: usize) {
    platform::call1(actor_method(this, slot::FORWARD_170), this as u32);
}

/// Passes the call on to vtable slot `+0x16C` (byte-identical to [`fn_80099f80`]).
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
pub unsafe fn fn_80099fe0(this: usize) {
    platform::call1(actor_method(this, slot::FORWARD_16C), this as u32);
}

/// Passes the call on to vtable slot `+0x170` (byte-identical to [`fn_80099fa0`]).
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
pub unsafe fn fn_8009a000(this: usize) {
    platform::call1(actor_method(this, slot::FORWARD_170), this as u32);
}

// ---------------------------------------------------------------------------
// 0x80098900
// ---------------------------------------------------------------------------

/// `dEnBoss_c::postExecute`: after a finished frame (`mode` 2), converts the position, and if
/// the list at `+0x544` has a live entry, refreshes each of the six records' colour values.
/// Then runs the base `postExecute`.
///
/// # Original
/// - `FUN_80098900` at `0x80098900` (vtable slot `+0x28`, `postExecute`).
///
/// # Arguments
/// - `this`: the boss.
/// - `mode`: the `postExecute` result of the frame; only `2` does the record work.
///
/// # Side effects
/// Writes `+0x5E8`/`+0x5EC`; calls `0x8019ECE0`, the record setters (`0x80267420`,
/// `0x80267390`, `0x802674C0`) and `0x80095480`.
///
/// # Safety
/// `this` must be a live `dEnBoss_c`.
///
/// # Confidence
/// high for the control flow and calls; medium for what the records are.
pub unsafe fn fn_80098900(this: usize, mode: u32) {
    if mode == 2 {
        let boss = DEnBoss::at(this);
        let mut point = crate::platform::GuestLocal::new([0u32; 2]);
        platform::call2(
            W113_CALL_8006A4B0,
            point.as_mut_ptr() as u32,
            (this + DBaseActor::OFFSET_POS) as u32,
        );
        boss.set_unk_5e8(f32::from_bits(point[0]));
        boss.set_unk_5ec(f32::from_bits(point[1]));

        let list = boss.unk_544_addr();
        for slot in 0..4u32 {
            if platform::call2(W113_CALL_80275560, list, slot) as i32 <= 0 {
                continue;
            }
            platform::call4(
                W113_CALL_8019ECE0,
                boss.unk_5a0(),
                (this + DEnBoss::OFFSET_UNK_5A8) as u32,
                (this + DEnBoss::OFFSET_UNK_5E8) as u32,
                0,
            );
            let manager = read_u32(W113_G_51F8);
            let count = boss.record_count() as usize;
            for index in 0..count {
                let record = read_u32(boss.records_addr() as usize + index * RECORD_SIZE) as usize;
                if record == 0 {
                    continue;
                }
                let record_id = read_u32(record + 0x9C);
                let hidden_bits = !platform::call2(W113_CALL_80196660, manager, record_id);
                if hidden_bits & 1 == 0 {
                    let state = read_u32(W113_G_51D8) as usize;
                    let kind = read_u32(state + 0x14);
                    if kind == 3 || (kind == 2 && read_u32(state + 0x10) == 3) {
                        call1_f64_ptr2(W113_CALL_80267420, boss.unk_5a8() as f64, record as u32, 0);
                    }
                } else {
                    call1_f64_ptr2(W113_CALL_80267420, boss.unk_5a8() as f64, record as u32, 0);
                }
                if hidden_bits & 8 != 0 {
                    let id = read_u32(record + 0x9C);
                    let mut out = crate::platform::GuestLocal::new([0u32; 8]);
                    platform::call3(
                        W113_CALL_80275780,
                        read_u32(manager as usize + 0x100),
                        id,
                        out.as_mut_ptr() as u32,
                    );
                    // A negative offset is added to the looked-up record's fourth word.
                    let offset = boss.unk_5ac();
                    let layer = if offset < 0 { out[3].wrapping_add(offset as u32) } else { out[3] };
                    platform::call2(W113_CALL_80267390, record as u32, layer);
                }
                if hidden_bits & 2 != 0 {
                    call1_f64_ptr(W113_CALL_802674C0, boss.unk_5b4() as f64, record as u32);
                }
            }
            break;
        }
    }
    fn_80095480(this, mode);
}
