//! `daBigHanaMgr_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Dispatches state `0x808286A0` when a higher player exists.
///
/// # Original
/// `FUN_80651910`, `0x80651910`, 80 bytes,
/// `work/ghidra/rel-d_basesNP/export/80651910_FUN_80651910.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - the `0x3E0`-byte object from [`fn_80651390`]. Ghidra lost this
///   argument on the call to [`fn_806517c0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`fn_806517c0`] and dispatches through `+0x394`.
///
/// # Safety
/// `actor` and its interface vtable must be valid.
///
/// # Confidence
/// medium - the call and dispatch are explicit; the lost argument is inferred
/// from the callee's body.
pub unsafe fn fn_80651910(actor: usize) {
    if fn_806517c0(actor) != 0 {
        vmethod1(actor + 0x394, 0x18, crate::platform::rel(0x8082_86A0));
    }
}

/// Resets the 40-record global spawn ring, then re-registers the actor.
///
/// # Original
/// - Ghidra: `FUN_80651990` at `0x80651990` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651990_FUN_80651990.c`
///
/// # Arguments
/// * `actor` - actor whose `+0x3D0` descriptor selects the sprite record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the owner's `+0x168` is zero, clears the ring count at `0x80828430`
/// and the two spawn words of each 12-byte record at `0x80828438`; then calls
/// [`crate::game::stage::fn_800a7640`] and `0x800D90C0` with the descriptor's
/// low byte.
///
/// # Safety
/// The scene pointer at `0x80429F10` must be initialised; `actor` must be live.
///
/// # Confidence
/// medium - the guard, the stores and the ring arithmetic are literal; the
/// role of `0x800A7640` is `// inferred:` from its body, which swaps the
/// cached actor at `owner + 0x168` after refreshing the previous one.
pub unsafe fn fn_80651990(actor: usize) {
    // observed: 0x80429F10 holds a pointer to the scene/owner object; it is
    // written as `param_1 + 0x32C` in FUN_807B73D0.
    let owner = platform::read_u32(0x8042_9F10) as usize;

    if platform::read_u32(owner + 0x168) == 0 {
        platform::write_u32(crate::platform::rel(0x8082_8430), 0);
        // 40 records of three words starting at +8. The C clears the first two
        // words of each record; the third (the record's height) is untouched.
        for index in 0..40usize {
            let record = crate::platform::rel(0x8082_8438) + index * 12;
            platform::write_u32(record, 0xFFFF_FFFF);
            platform::write_u32(record + 4, 0xFFFF_FFFF);
        }
    }

    // [`crate::game::stage::fn_800a7640`]: stores the actor at `owner + 0x168`
    // after arming the previously cached one.
    abi_call2!(0x800A_7640, owner, actor);
    abi_call1!(0x800D_90C0, platform::read_u32(actor + 0x3D0) & 0xFF);
}

/// Consumes the head of the 40-entry pending-effect queue and spawns the actor
/// it describes.
///
/// # Original
/// - Ghidra: `FUN_80651a60` at `0x80651A60` (452 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80651a60_FUN_80651a60.c`
///
/// # Arguments
/// * `this` - the spawner; byte/halfword of the queue entry, spawn handle
///   `+0x3D8` and the `+0xAC` position block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the queue count at `0x80828430` is positive and the visibility probe
/// returns true, the head entry's two words are packed into a 12-byte
/// descriptor and the 40-entry table at `0x80828438` is compacted, its last
/// entry marked with two `-1` words and the count decremented. Then
/// `0x806514D0` builds the actor and `0x80651830` binds its sprite.
///
/// # Safety
/// The queue block `0x80828430..0x80828610` must be writable and the actor and
/// stage tables reachable. The original passes an uninitialised 20-byte frame
/// slot to the factory; this translation zeroes it.
///
/// # Confidence
/// medium - the queue layout (count at `+0`, 40 twelve-byte entries at `+8`
/// whose first two words are shifted while the third word of each slot stays
/// put), the `-1` words at `+0x1DC`/`+0x1E0` that clear the last entry's first
/// two words, the descriptor word
/// `0x807E5408` and both callees are literal; the entry field roles are
/// inferred from [`fn_806514d0`].
pub unsafe fn fn_80651a60(this: usize) {
    let queue = crate::platform::rel(0x8082_8430usize);

    // observed: `0 < *(int*)0x80828430`.
    if platform::read_i32(queue) <= 0 {
        return;
    }
    // observed: the second argument of 0x806515B0 is dead; the callee only
    // reads `r3` (see fn_806515b0).
    if !fn_806515b0(this) {
        return;
    }

    // observed: descriptor = { 0x807E5408, -1, -1 }.
    let mut descriptor = crate::platform::GuestLocal::new( [crate::platform::rel(0x807E_5408u32), 0xFFFF_FFFF, 0xFFFF_FFFF]);

    if platform::read_i32(queue) > 0 {
        // observed: the head entry's two words replace the -1 placeholders.
        descriptor[1] = platform::read_u32(queue + 0x8);
        descriptor[2] = platform::read_u32(queue + 0xc);

        // observed: five outer blocks of `0x54` bytes (seven 12-byte entries
        // each); within a block the first two words of every entry are copied
        // from the next entry one slot up.
        let mut block = queue;
        for _ in 0..5 {
            for slot in 0..7usize {
                let dest = block + 8 + 12 * slot;
                let src = block + 0x14 + 12 * slot;
                platform::write_u32(dest, platform::read_u32(src));
                platform::write_u32(dest + 4, platform::read_u32(src + 4));
            }
            block += 0x54;
        }
        // observed: the tail covers entries 35..39 - four are shifted and the
        // last one is cleared below.
        for slot in 0..4usize {
            let dest = queue + 12 * (35 + slot) + 8;
            let src = queue + 12 * (36 + slot) + 8;
            platform::write_u32(dest, platform::read_u32(src));
            platform::write_u32(dest + 4, platform::read_u32(src + 4));
        }

        // observed: clear the last entry's word pair and shrink the count.
        let count = platform::read_i32(queue);
        platform::write_u32(queue + 0x1DC, 0xFFFF_FFFF);
        platform::write_u32(queue + 0x1E0, 0xFFFF_FFFF);
        platform::write_i32(queue, count - 1);
    }

    // observed: the 20-byte scratch slot at `r1+0x14` is never initialised by
    // the original; the factory fills it.
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 5]);
    let created = fn_806514d0(this, scratch.as_mut_ptr() as usize, descriptor.as_ptr() as usize);
    crate::game::layouts::DaBigHanaMgr::at(this as usize).set_unk_3d8(created);
    fn_80651830(this, descriptor.as_ptr() as usize);
}
