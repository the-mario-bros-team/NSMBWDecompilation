//! `daEnCarry_c`: 8 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


/// Reports whether a child record is finished or belongs to one of the two
/// end-of-level stages.
///
/// Two accepted shapes:
/// - state byte `+0x38C` equals `3` and bit `0` of the flags word `+0x4FC` is
///   set (the same pair [`shell_call_back_w`] gates on), or
/// - the stage id at `+0x08` is `0x87` or `0x85`.
///
/// # Original
/// - Ghidra: `FUN_80026bc0` at `0x80026BC0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80026bc0_FUN_80026bc0.c`
/// - observed: the stage id is read with `lhz` and compared with `cmpli`, so
///   the comparison is unsigned; the export's `short *` differs only in sign.
///
/// # Arguments
/// - `this`: player/controller record.
///
/// # Returns
/// `true` for the two cases above, `false` otherwise.
///
/// # Side effects
/// None; the body only reads.
///
/// # Safety
/// `this .. this + 0x500` must be readable.
///
/// # Confidence
/// high - every comparison and mask is literal; only the meaning of stages
/// `0x85`/`0x87` is inferred from their position in the level table.
pub unsafe fn da_en_carry_acm_is_carry_enemy(this: usize) -> bool {
    if crate::game::layouts::DActor::at(this as usize).kind() == 3 && (platform::read_u32(this + 0x4FC) & 1) != 0 {
        return true;
    }
    let stage = crate::game::layouts::FBase::at(this as usize).profile_name();
    stage == 0x87 || stage == 0x85
}

/// Selects the target id for a finished child record.
///
/// The child's owner sub-object at `+0x394` answers through virtual slot
/// `+0x28`; the returned object's virtual slot `+0x14` is then called with the
/// descriptor `0x80352DB4`. A non-zero answer selects the record's own target
/// byte `+0x38D`; a zero answer selects the first byte of the `other` record's
/// virtual `+0x6C` digit getter (the `+0x60` vtable slot used by
/// [`side_block_moveset`]).
///
/// # Original
/// - Ghidra: `FUN_80026c00` at `0x80026C00` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80026c00_FUN_80026c00.c`
/// - observed: both answers are bytes read with `lbz` and returned through
///   `extsb`, so the result is a sign-extended character.
///
/// # Arguments
/// - `this`: child record (owner `+0x394`, target byte `+0x38D`).
/// - `other`: record whose `+0x60` vtable answers the fallback digit.
///
/// # Returns
/// The sign-extended selected byte.
///
/// # Side effects
/// Two virtual calls on the `this` side, one on the `other` side; no writes.
///
/// # Safety
/// The `+0x394` owner chain and both `+0x60`/`+0x0` vtables must be live, and
/// the digit getter must return a readable string/byte pointer.
///
/// # Confidence
/// medium - the control flow and offsets are literal; the descriptor, the owner
/// type and the meaning of the selected byte are not identified.
pub unsafe fn da_en_carry_acm_shell_player_no(this: usize, other: usize) -> i32 {
    let owner_slot = vtable_method(this, 0x394, 0x28);
    let owner = platform::call1(owner_slot, p32(this + 0x394)) as usize;
    let test_slot = vtable_method(owner, 0, 0x14);
    let answer = platform::call2(test_slot, p32(owner), p32(DAT_80352DB4));

    let raw = if answer != 0 {
        crate::game::layouts::DActor::at(this as usize).owner_player() as u8
    } else {
        let digit_slot = vtable_method(other, 0x60, 0x6C);
        let digit = platform::call1(digit_slot, p32(other)) as usize;
        platform::read_u8(digit)
    };
    (raw as i8) as i32
}

/// Releases a manager record: run its embedded destructor, then free it when
/// `flag` is positive.
///
/// # Original
/// - Ghidra: `FUN_80026fb0` at `0x80026FB0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80026fb0_FUN_80026fb0.c`
/// - observed: `0x8015F800(this, 0)` is called with `r4 = 0`, so the embedded
///   destructor does not free the storage itself.
///
/// # Arguments
/// - `this`: record to release; `0` is allowed.
/// - `flag`: `> 0` also returns the storage to the allocator.
///
/// # Returns
/// `this`, unchanged (the original returns the incoming pointer even after
/// the free).
///
/// # Side effects
/// Runs the embedded destructor and may free `this`.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_virtual_id_da_boss_demo_destruct`]: null guard, destructor call and
/// free guard are literal.
pub unsafe fn s_f_state_virtual_id_da_en_carry_destruct(this: usize, flag: i32) -> usize {
    if this != 0 {
        platform::call2(FN_8015F800, p32(this), 0);
        if flag > 0 {
            platform::call1(FN_802B9280, p32(this));
        }
    }
    this
}

/// Walks up to five links of the `+0x30` chain.
///
/// At each level the current object's child (`+0x30`) is probed through its
/// own virtual slot `+0xC`; a non-zero answer returns the current object. When
/// all five probes answer zero, the body recurses with the fifth child as the
/// new head, so the chain can be longer than five.
///
/// # Original
/// - Ghidra: `FUN_800270f0` at `0x800270F0` (224 bytes)
/// - Evidence: `work/ghidra/main/export/800270f0_FUN_800270f0.c` (the
///   `main-gb` export set has no file for this address; the body was confirmed
///   with `node ppc159.js work/dol/main.elf 800270F0`)
/// - observed: the fifth probe is followed by
///   `lwz r3,0x30(r31)` / `bl 0x800270f0`, i.e. the recursion head is the
///   fifth child, not its child.
///
/// # Arguments
/// - `this`: head of the chain.
///
/// # Returns
/// The first object whose child answered non-zero, or the recursive result.
///
/// # Side effects
/// Calls virtual slot `+0xC` up to five times per level.
///
/// # Safety
/// Every reachable `+0x30` must be a live object with a vtable, and the chain
/// must end (the original recurses on the same shape).
///
/// # Confidence
/// high - the five unrolled probes and the recursion argument are literal; the
/// probe call carries the child in `r3` when the slot is entered, so the child
/// is forwarded here.
pub unsafe fn s_f_state_virtual_id_da_en_carry_super_id(this: usize) -> usize {
    let mut object = this;
    let mut probes = 4;
    while probes != 0 {
        let child = platform::read_u32(object + 0x30) as usize;
        let test = vtable_method(object, 0x30, 0xC);
        if platform::call1(test, p32(child)) != 0 {
            return object;
        }
        object = child;
        probes -= 1;
    }

    // Fifth probe; on failure the recursion head is the fifth child itself.
    let child = platform::read_u32(object + 0x30) as usize;
    let test = vtable_method(object, 0x30, 0xC);
    if platform::call1(test, p32(child)) != 0 {
        return object;
    }
    platform::in_frame(0x8002_70F0u32, || s_f_state_virtual_id_da_en_carry_super_id(child))
}

/// Compares a name against the current name of an object.
///
/// Both strings are searched for the first `':'` (`0x3A`); when the separator
/// is present the tail after it is used, otherwise the whole string. The
/// object's own name comes from virtual slot `+0x20`; the two tails are then
/// compared through `0x802E1AB4`.
///
/// # Original
/// - Ghidra: `FUN_800271d0` at `0x800271D0` (136 bytes)
/// - Evidence: `work/ghidra/main/export/800271d0_FUN_800271d0.c` (the
///   `main-gb` export set has no file for this address; the body was confirmed
///   with `node ppc159.js work/dol/main.elf 800271D0`)
/// - observed: the sequel `cmpi`/`li r3,1`/`li r3,0` returns the boolean
///   equality, and `addi r3,r3,1` is applied to the second scan result without
///   a null test, exactly as in [`s_f_state_id_da_boss_demo_is_same_name`].
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns its name.
/// - `name`: name to compare.
///
/// # Returns
/// `true` when the two `':'` tails are equal.
///
/// # Side effects
/// One virtual call through `+0x20`; no writes.
///
/// # Safety
/// `name` and the returned name must be readable C strings containing a `':'`.
///
/// # Confidence
/// high - the 34 words are identical to [`s_f_state_id_da_boss_demo_is_same_name`] apart from the two
/// `bl` displacements.
pub unsafe fn s_f_state_id_da_en_carry_is_same_name(this: usize, name: usize) -> bool {
    let mut key = name;
    let hit = platform::call2(FN_802E1C40, key as u32, 0x3A);
    if hit != 0 {
        key = hit as usize + 1;
    }
    let current = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(FN_802E1C40, current, 0x3A);
    platform::call2(FN_802E1AB4, tail.wrapping_add(1), key as u32) == 0
}

/// Second `+0x18` descriptor forward, at the end of the `0x80026B50` run.
///
/// # Original
/// - Ghidra: `FUN_80027290` at `0x80027290` (48 bytes)
/// - Evidence: `work/ghidra/main/export/80027290_FUN_80027290.c` (the
///   `main-gb` export set has no file for this address; the body was confirmed
///   with `node ppc159.js work/dol/main.elf 80027290`)
///
/// # Arguments
/// - `a`: object whose descriptor lives at `+0x18`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must address a live three-word descriptor.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_id_da_en_bros_base_execute_state`].
pub unsafe fn s_f_state_id_da_en_carry_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Second `+0x24` descriptor forward, immediately after [`s_f_state_id_da_en_carry_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_800272c0` at `0x800272C0` (48 bytes)
/// - Evidence: `work/ghidra/main/export/800272c0_FUN_800272c0.c` (the
///   `main-gb` export set has no file for this address; the body was confirmed
///   with `node ppc159.js work/dol/main.elf 800272C0`)
///
/// # Arguments
/// - `a`: object whose descriptor lives at `+0x24`.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x24` must address a live three-word descriptor.
///
/// # Confidence
/// high - byte-identical to [`s_f_state_id_da_en_bros_base_finalize_state`].
pub unsafe fn s_f_state_id_da_en_carry_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}

/// Spawns the `"Wm_en_hit"` effect at the contact point, or latches the child.
///
/// Read as plain English: unless this actor's `+0x524` latch is already set,
/// ask the owner object at `+0x394` (virtual slot `+0x28`, then virtual slot
/// `+0x14` with the shipped descriptor `0x80352DB4`) whether the hit is
/// refused. When the query answers zero - or when the latch was already set -
/// `0x800954D0(this, {(contact + 0x90), (contact + 0x94), 5500.0})` spawns the
/// hit effect. Otherwise the child record is tested with [`da_en_carry_acm_is_carry_enemy`], and
/// when that gate is open (state `3` + flag bit 0, or stage `0x85`/`0x87`) the
/// child's own `+0x524` latch is set to `1`.
///
/// `0x800954D0` is documented in this module as the `"Wm_en_hit"` spawner
/// ([`FN_800954D0_B`]); the two sides of the gate are exact complements, i.e.
/// the body spawns exactly when the owner query answers `0` (or is skipped).
///
/// # Original
/// - Ghidra: `FUN_80026ca0` at `0x80026CA0` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80026ca0_FUN_80026ca0.c`
/// - observed: the `blr` is at `0x80026D80` and the next entry starts at
///   `0x80026D90`, so the extent is `0xE4` (228) bytes with four words of
///   padding - the `functions.tsv` size is exact, not a prologue artefact.
/// - observed: Ghidra prints the third vector component as
///   `*(undefined4 *)(unaff_r2 + -0x7d38)`; the disassembly is
///   `lfs f0,0xffff82c8(r2)`, i.e. the `5500.0` slot `0x8042B348`.
/// - observed: the stores at `0x8(r1)`/`0xC(r1)` duplicate the first two
///   components of the vector that `0x10(r1)` then receives; nothing reads the
///   `0x8(r1)` copy, so it is a dead store and is not reproduced.
/// - observed: the `-answer | answer` test of the export is
///   `neg r0,r3` / `or r0,r0,r3` / `rlwinm. r0,r0,1,31,31`, which sets the sign
///   bit exactly when the answer is non-zero, i.e. `answer == 0`.
///
/// # Arguments
/// - `this`: actor record; `+0x394` owner object, `+0x524` this actor's latch.
/// - `contact`: collision record whose `+0x90`/`+0x94` pair is the effect point
///   (the same pair the sibling body `0x800396A0` publishes as the aim point).
/// - `child`: target/partner record; `+0x524` receives the latch, and
///   [`da_en_carry_acm_is_carry_enemy`] reads its `+0x38C`/`+0x4FC`/`+0x08` fields.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two virtual calls on the owner chain, one effect spawn, or one child gate
/// call plus one byte store.
///
/// # Safety
/// `this + 0x394` must be a live owner whose slot `+0x28` returns an object with
/// slot `+0x14`; `contact` must be readable at `+0x90..+0x98`; `child` must be
/// readable at the [`da_en_carry_acm_is_carry_enemy`] offsets and writable at `+0x524`.
///
/// # Confidence
/// high - every load, store, call, register move and comparison is literal, and
/// the caller at `0x800393A0` (`this` = `r28`, `contact` = `r29`,
/// `child = *(r5 + 4)` in `r27`) confirms the three-argument shape. Only the
/// meaning of the two `+0x524` latches and of the owner query is inferred: the
/// export identifies neither, and the polarity is kept exactly as shipped.
pub unsafe fn da_en_carry_shell_damage_effect(this: usize, contact: usize, child: usize) {
    let mut spawn = true;
    if platform::read_u8(this + 0x524) == 0 {
        let owner_slot = vtable_method(this, 0x394, 0x28);
        let owner = platform::call1(owner_slot, p32(this + 0x394)) as usize;
        let test_slot = vtable_method(owner, 0, 0x14);
        let answer = platform::call2(test_slot, p32(owner), p32(DAT_80352DB4));
        if answer != 0 {
            spawn = false;
        }
    }

    if spawn {
        // observed: `0x10(r1)` receives the triple; the `0x8(r1)` pair is a
        // dead duplicate.
        let aim = crate::platform::GuestLocal::new( [
            read_f32(contact + 0x90),
            read_f32(contact + 0x94),
            read_f32(F32_SDA2_7D38_F222),
        ]);
        platform::call2(FN_800954D0_B, p32(this), p32(aim.as_ptr() as usize));
    } else if da_en_carry_acm_is_carry_enemy(child) {
        platform::write_u8(child + 0x524, 1);
    }
}
