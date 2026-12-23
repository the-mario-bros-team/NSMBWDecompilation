//! `daEnWakiJugem_c`: 12 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Probes the four player slots and dispatches on the class word.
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
/// Calls [`fn_80b19ee0`] when a player is inside, otherwise [`fn_80b19f50`].
///
/// # Safety
/// The player table and the actor must be live.
///
/// # Confidence
/// high - the signed `i != 4` loop guard, the two guards and both arms are
/// literal; the three in-REL callees are already translated.
pub unsafe fn da_en_waki_jugem_execute_state_waki_move(this: usize) {
    let class = call1(W135_FN_80162D00, platform::read_u32(this + 0x524));

    let mut found = false;
    let mut index: i32 = 0;
    while index != 4 {
        let player = call1(W135_FN_8005F900, index as u32) as usize;
        if player != 0 && call2(crate::platform::rel(W135_FN_80B19CB0), this as u32, player as u32) != 0 {
            found = true;
            break;
        }
        index += 1;
    }

    if found {
        platform::in_frame(crate::platform::rel(0x80B1_9EE0u32), || fn_80b19ee0(this, class as i32));
    } else {
        fn_80b19f50(this, class as usize);
    }
}


/// Allocates the `0x530`-byte spawn marker: zeroed allocation, base
/// constructor, then class vtable `0x80B6AAB8` at `+0x60`.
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
    let object = call1(EN81_FN_801628C0, 0x530) as usize;
    if object != 0 {
        call1(EN81_FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(EN81_VT_80B6AAB8));
    }
    object
}

/// Marker registration callback: resets the `+0x394` helper through its
/// virtual `+0x10` slot and then runs [`fn_80b19da0`].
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
pub unsafe fn fn_80b19c60(this: usize) -> u32 {
    let holder = this + 0x394;
    let vtable = platform::read_u32(holder) as usize;
    call1(platform::read_u32(vtable + 0x10) as usize, holder as u32);
    platform::in_frame(crate::platform::rel(0x80B1_9DA0u32), || fn_80b19da0(this));
    1
}

/// Tests whether another actor lies inside the current player-camera
/// rectangle, after rejecting actors of class `0x53`.
///
/// The rectangle comes from `0x8008E890` and is interpreted as
/// `[x, y, width, height]`, with the y band spanning `y - height .. y` - the
/// same layout already used by `fn_80b191b0` in this file.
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
pub unsafe fn fn_80b19cb0(this: usize, other: usize) -> u32 {
    if call2(EN81_FN_80056CF0, other as u32, 0x53) != 0 {
        return 0;
    }

    let player_index =
        platform::read_u8(platform::read_u32(EN81_DAT_8042A1C8) as usize + 0x120E) as usize;
    let mut player = platform::read_u32(EN81_DAT_80429E98) as usize + player_index * 0x3B0;
    if platform::read_u32(player + 0x2C) == 0 {
        player = 0;
    }

    let mut extent = crate::platform::GuestLocal::new( [0u32; 4]);
    call3(
        EN81_FN_8008E890,
        player as u32,
        platform::read_u8(this + 0x52D) as u32,
        extent.as_mut_ptr() as u32,
    );
    let x = f32::from_bits(extent[0]);
    let y = f32::from_bits(extent[1]);
    let width = f32::from_bits(extent[2]);
    let height = f32::from_bits(extent[3]);

    let px = read_f32(other + 0xAC);
    let py = read_f32(other + 0xB0);
    if px < x || x + width < px || y < py || py < y - height {
        0
    } else {
        1
    }
}

/// Counts the live players whose `+0x349` class byte differs from this
/// marker's, and retires the marker when that count equals the global
/// active-player count.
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
pub unsafe fn fn_80b19da0(this: usize) {
    let mut different = 0u32;
    let mut index = 0u32;
    while index < 4 {
        let player = call1(EN81_FN_8005F900, index) as usize;
        if player != 0 && platform::read_u8(player + 0x349) != platform::read_u8(this + 0x349) {
            different += 1;
        }
        index += 1;
    }
    if different == platform::read_u32(EN81_DAT_80429CA0) {
        call2(EN81_FN_80064D10, this as u32, 1);
    }
}

/// Spawns the `0x53` marker object above the stage origin and back-links the
/// spawning object into its `+0x6E8`.
///
/// The spawn position is `stage_x + stage_width + 0x80B3243C` in x, the
/// owner's `+0xB0` word in y, and the camera height returned by `0x80068BC0`
/// in z. The flag word keeps bit 24 of `+0x04`, ORs the byte at `+0x52E` and
/// forces `0x110`.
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
pub unsafe fn fn_80b19e30(this: usize) -> u32 {
    let height = call1_ret_f32(
        EN81_FN_80068BC0,
        platform::read_u32(EN81_DAT_80429D48),
    );
    let scene = platform::read_u32(EN81_DAT_80429E00) as usize;

    let mut position = crate::platform::GuestLocal::at_frame(8, [0u32; 3]);
    position[0] = (read_f32(crate::platform::rel(EN81_DAT_80B3243C))
        + (read_f32(scene + 0x38) + read_f32(scene + 0x40)))
    .to_bits();
    position[1] = platform::read_u32(this + 0xB0);
    position[2] = height.to_bits();

    let flags = (platform::read_u32(this + 4) & 0x0100_0000)
        | platform::read_u8(this + 0x52E) as u32
        | 0x110;
    let spawned = call5(
        EN81_FN_80064610,
        0x53,
        flags,
        position.as_mut_ptr() as u32,
        0,
        0,
    ) as usize;
    if spawned != 0 {
        platform::write_u32(spawned + 0x6E8, platform::read_u32(this));
    }
    spawned as u32
}

/// Clears the marker's `+0x528` timer and marks the other object at `+0x438`.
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
pub unsafe fn fn_80b19f50(this: usize, other: usize) {
    if other == 0 {
        return;
    }
    platform::write_u16(this + 0x528, 0);
    platform::write_u16(other + 0x438, 1);
}

/// Second freeing helper: base teardown `0x80095130` and, for a positive
/// `mode`, the release `0x80162920`.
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
pub unsafe fn fn_80b1a050(this: usize, mode: i32) -> usize {
    if this != 0 {
        call2(EN81_FN_80095130, this as u32, 0);
        if mode > 0 {
            call1(EN81_FN_80162920, this as u32);
        }
    }
    this
}

/// Third copy of the freeing helper, identical to [`s_f_state_virtual_id_da_en_waki_iga_puku_destruct`].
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
        call2(EN81_FN_8015F800, this as u32, 0);
        if mode > 0 {
            call1(EN81_FN_802B9280, this as u32);
        }
    }
    this
}

/// 48-byte argument-swapping forwarder belonging to the `0x5F8` family.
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

/// First `0x802DCBFC` argument-swapping forwarder of the bucket tail.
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

/// Advances the `+0x528` gate timer of the two-argument bucket callback.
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
pub unsafe fn fn_80b19ee0(this: usize, flag: i32) {
    if platform::read_u16(this + 0x500) != 0 || flag != 0 {
        return;
    }
    if platform::read_u16(this + 0x528) == 0 {
        let source = call1(crate::platform::rel(W131_FN_80B19E30), this as u32) as usize;
        platform::write_u32(this + 0x524, platform::read_u32(source));
        platform::write_u16(this + 0x528, 0x80);
    } else {
        platform::write_u16(
            this + 0x528,
            platform::read_u16(this + 0x528) - 1,
        );
    }
}
