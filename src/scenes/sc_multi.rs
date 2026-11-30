//! `dScMulti_c`: 9 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a `dScMulti_c` screen in place.
///
/// Runs base constructor `0x800E19B0`, installs class vtable `0x8081E0D0` at
/// `+0x60`, builds the NW4R interface group, creates the ten-entry callback
/// table at `+0xB0`, and copies the two configuration vectors into `+0x120`
/// and `+0x19C..+0x1BC`.
///
/// # Original
/// `FUN_807ad000`, `0x807AD000`, 300 bytes,
/// `work/ghidra/rel-d_basesNP/export/807ad000_FUN_807ad000.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8015FC90`, `0x8015F600` (callback table) and `0x802BF3D0` /
/// `0x802BFF30` (two sub-object constructors); writes `+0x70`, `+0x74`,
/// `+0x78..+0x88`, `+0x120..+0x124`, `+0x138`, `+0x19C..+0x1BC`, and the
/// global `0x80833890`.
///
/// # Safety
/// `actor` must point to a whole allocated object and the base/NW4R
/// constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:` from
/// the adjacent `dScMulti_c` table and vtable family.
pub unsafe fn fn_807ad000(actor: usize) -> usize {
    // inferred: Ghidra renders the base-constructor call 0x800E19B0 without
    // its `this`; the new object is passed here, as with 0x8006C420 above.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_E0D0));
    platform::write_u32(actor + 0x74, crate::platform::rel(0x8081_E150));
    platform::write_u32(actor + 0x78, crate::platform::rel(0x807D_1018));
    platform::write_u32(actor + 0x7C, crate::platform::rel(0x8081_E180));
    platform::write_u32(actor + 0x80, crate::platform::rel(0x8081_E198));
    platform::write_u32(actor + 0x84, actor as u32);
    platform::write_u32(actor + 0x88, 0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        0x8015_FC90,
        actor + 0x8C,
        actor + 0x78,
        actor + 0x7C,
        crate::platform::rel(0x8083_38A0u32)
    );
    platform::write_u32(actor + 0x74, crate::platform::rel(0x8081_E120));
    // unknown: 0x8015F600 constructs a fixed callback table at +0xB0.
    abi_call3!(0x8015_F600, actor + 0xB0, crate::platform::rel(0x8081_E038u32), 10);
    // unknown: 0x802BF3D0 constructs the sub-object at +0xD8.
    abi_call1!(0x802B_F3D0, actor + 0xD8);
    let v0 = platform::read_u32(crate::platform::rel(0x807D_0768));
    let v1 = platform::read_u32(crate::platform::rel(0x807D_076C));
    let v2 = platform::read_u32(crate::platform::rel(0x807D_0770));
    platform::write_u32(actor + 0x138, 0x8035_0078);
    platform::write_u32(actor + 0x19C, v0);
    platform::write_u32(actor + 0x1A0, v1);
    platform::write_u32(actor + 0x1A4, v0);
    platform::write_u32(actor + 0x1A8, v0);
    platform::write_u32(actor + 0x1AC, v0);
    platform::write_u32(actor + 0x1B0, v0);
    platform::write_u32(actor + 0x1B4, v0);
    platform::write_u32(actor + 0x1B8, v2);
    platform::write_u32(actor + 0x1BC, v0);
    // unknown: 0x802BFF30 constructs the sub-object at +0x1C0.
    abi_call1!(0x802B_FF30, actor + 0x1C0);
    let v3 = platform::read_u32(crate::platform::rel(0x807D_0778));
    platform::write_u32(actor + 0x120, platform::read_u32(crate::platform::rel(0x807D_0774)));
    platform::write_u32(actor + 0x124, v3);
    platform::write_u32(actor + 0x70, (actor + 0xB0) as u32);
    platform::write_u32(crate::platform::rel(0x8083_3890), actor as u32);
    actor
}

/// Plain release template for the course-setup scene stack.
///
/// # Original
/// - Ghidra: `FUN_807AD170` at `0x807AD170` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad170_FUN_807ad170.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Calls `0x802B9280` when both guards pass.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guards and the release are literal.
pub unsafe fn fn_807ad170(object: usize, free: i32) -> usize {
    if object != 0 && free > 0 {
        // observed: the export drops the argument; the object is in r3.
        abi_call1!(0x802B_9280, object);
    }
    object
}

/// Release template that also tears down the `+0x18` link object.
///
/// # Original
/// - Ghidra: `FUN_807AD1B0` at `0x807AD1B0` (96 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad1b0_FUN_807ad1b0.c`
///
/// # Arguments
/// * `object` - object to release; may be null.
/// * `free` - positive when the block must be returned to the heap.
///
/// # Returns
/// The same `object` pointer.
///
/// # Side effects
/// Releases the link at `+0x18` through `0x8015F9F0`, then optionally frees the
/// block through `0x802B9280`.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guards and both calls are literal.
pub unsafe fn fn_807ad1b0(object: usize, free: i32) -> usize {
    if object != 0 {
        if object + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, object + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Captures the 10x10 course grid into the two byte planes.
///
/// # Original
/// - Ghidra: `FUN_807AD420` at `0x807AD420` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad420_FUN_807ad420.c`
/// - Removed: the modelled `_savegpr_24` prologue call (`0x802DCD68`) and the
///   `_restgpr_24` epilogue call (`0x802DCDB4`). The prologue `bl` returns no
///   value; `lwz r4,188(r3)` and `mr r24,r3` use the incoming scene.
///
/// # Arguments
/// * `scene` - the course scene object, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For each of ten rows and ten columns calls `0x8062ED90` and writes the two
/// returned bytes into `screen + row*0x50 + col*8 + 0x770` (or `+0x400` when
/// bit `0x40` of `0x80429F80` is set), temporarily publishing the row index at
/// `holder + 0x500` and restoring it afterwards.
///
/// # Safety
/// The scene table, the holder and the 10x10 grid must be live.
///
/// # Confidence
/// medium - the strides, mask and index swap are literal; the two-byte output
/// layout of `0x8062ED90` is inferred from the stack order in the export.
pub unsafe fn fn_807ad420(scene: usize) {
    let screen = platform::read_u32(0x8042_9F7C) as usize;
    let holder = platform::read_u32(scene + 0xBC) as usize;
    let saved = platform::read_u32(holder + 0x500);

    for row in 0..10usize {
        let base = screen + row * 0x50;
        for col in 0..10usize {
            platform::write_u32(holder + 0x500, row as u32);
            // inferred: the export declares `local_28` before `local_27[39]`,
            // so byte 0 is local_28 and byte 1 is local_27[0].
            let mut out = crate::platform::GuestLocal::new( [0u8; 40]);
            let ptr = out.as_mut_ptr();
            abi_call4!(
                crate::platform::rel(0x8062_ED90),
                holder,
                (ptr as usize + 1) as u32,
                ptr as u32,
                col as u32
            );
            if platform::read_u32(0x8042_9F80) & 0x40 == 0 {
                platform::write_u8(base + 0x770 + col * 8, out[1]);
                platform::write_u8(base + 0x771 + col * 8, out[0]);
            } else {
                platform::write_u8(base + 0x400 + col * 8, out[1]);
                platform::write_u8(base + 0x401 + col * 8, out[0]);
            }
        }
    }

    platform::write_u32(holder + 0x500, saved);
}

/// Queues the exit page when the course-setup confirm is pressed.
///
/// # Original
/// - Ghidra: `FUN_807AD4F0` at `0x807AD4F0` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad4f0_FUN_807ad4f0.c`
///
/// # Arguments
/// * `screen` - live screen; `+0x74` is its interface view.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls virtual slot `+0x10` of `0x8042A440`; when the result is exactly `1`
/// it pushes descriptor `0x808338E0` through the `+0x74` vtable.
///
/// # Safety
/// Both vtables must be valid.
///
/// # Confidence
/// medium - the slot and descriptor are literal; their roles are inferred.
pub unsafe fn fn_807ad4f0(screen: usize) {
    let manager = platform::read_u32(0x8042_A440) as usize;
    let result = vmethod0(manager, 0x10);
    // observed: clz(x - 1) >> 5 is the compiler's test for x == 1.
    if (result.wrapping_sub(1).leading_zeros() >> 5) != 0 {
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_38E0));
    }
}

/// Drives the course-setup menu: row switch, confirm and cancel.
///
/// # Original
/// - Ghidra: `FUN_807AD720` at `0x807AD720` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad720_FUN_807ad720.c`
///
/// # Arguments
/// * `screen` - live screen; `+0xC0` owner, `+0xBC` course table,
///   `+0xD0` selected row.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the owner byte `+0x295` is clear it leaves the screen and releases the
/// `0x8042A4A8` scene handle; otherwise it switches `+0xD0` on input bits `4`
/// and `8`, or on confirm (`0x900`) sets the owner's `+0x296`/`+0x298` flags
/// and pushes a descriptor. A `0x800B53A0` fallback sets `+0x299`.
///
/// # Safety
/// The screen, its owner and the input pad table must be live.
///
/// # Confidence
/// medium - every branch, mask and descriptor is literal; the `+0x295`/`+0x296`
/// flag roles are inferred from the branch order.
pub unsafe fn fn_807ad720(screen: usize) {
    let owner = platform::read_u32(screen + 0xC0) as usize;

    if platform::read_u8(owner + 0x295) == 0 {
        platform::write_u8(platform::read_u32(screen + 0xBC) as usize + 0x510, 0);
        vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_38E0));
        abi_call1!(0x8019_CC70, platform::read_u32(0x8042_A4A8));
        return;
    }

    if platform::read_u8(owner + 0x297) != 0 {
        return;
    }

    let pad = platform::read_u32(
        platform::read_u32(0x8042_9F50) as usize
            + platform::read_u32(0x8042_A464) as usize * 4
            + 4,
    ) as usize;
    let input = platform::read_u32(pad + 0x1C);

    if platform::read_i32(screen + 0xD0) == 1 && (input & 4) != 0 {
        platform::write_u32(screen + 0xD0, 0);
        platform::write_u32(owner + 0x284, 0);
    } else if platform::read_i32(screen + 0xD0) == 0 && (input & 8) != 0 {
        platform::write_u32(screen + 0xD0, 1);
        platform::write_u32(platform::read_u32(screen + 0xC0) as usize + 0x284, 1);
    } else {
        let confirm = vmethod1(platform::read_u32(0x8042_A468) as usize, 0x20, 0x900);
        if confirm == 0 {
            if abi_call1!(0x800B_53A0, 0) != 0 {
                platform::write_u8(owner + 0x299, 1);
                platform::write_u32(owner + 0x284, 1);
            }
        } else {
            platform::write_u8(owner + 0x296, 1);
            if platform::read_i32(screen + 0xD0) == 0 {
                platform::write_u8(owner + 0x298, 1);
                vmethod1(screen + 0x74, 0x18, crate::platform::rel(0x8083_3960));
            }
        }
    }
}

/// Leaves the course-setup scene and restores the game tempo.
///
/// # Original
/// - Ghidra: `FUN_807AD8C0` at `0x807AD8C0` (124 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad8c0_FUN_807ad8c0.c`
///
/// # Arguments
/// * `screen` - live screen; `+0xC0` owner byte `+0x297` gates the handler.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80614D40(0x10)`, releases the global screen through `0x800BB560`,
/// stops the scene through `0x800B0DB0(0)` and sets the exit mode `10` with
/// argument `2` or `1` depending on bit `0x20` of `0x80429F80`.
///
/// # Safety
/// The screen and both managers must be initialised.
///
/// # Confidence
/// high - the gate, the call order and the two mode words are literal.
pub unsafe fn fn_807ad8c0(screen: usize) {
    if platform::read_u8(platform::read_u32(screen + 0xC0) as usize + 0x297) == 0 {
        abi_call1!(crate::platform::rel(0x8061_4D40), 0x10);
        abi_call1!(0x800B_B560, platform::read_u32(0x8042_9F7C));
        abi_call1!(0x800B_0DB0, 0);
        if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
            abi_call3!(0x800E_1E60, 10, 2, 0);
        } else {
            abi_call3!(0x800E_1E60, 10, 1, 0);
        }
    }
}

/// Destroys the `+0x18` sub-object and optionally releases the state storage.
///
/// # Original
/// - Ghidra: `FUN_807ad210` at `0x807AD210` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807ad210_FUN_807ad210.c`
///
/// # Arguments
/// * `state` - state object with an interface sub-object at `+0x18`, or null.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015_F9F0(state + 0x18, 0)` and, when `free > 0`, `0x802B_9280`.
///
/// # Safety
/// `state` must be null or a live object with a constructed sub-object at
/// `+0x18`.
///
/// # Confidence
/// high - instruction-for-instruction the [`fn_806357e0`] template; the extra
/// `beq` after the null test is the compiler's repeated `cmpi` guard, and
/// `addic. r3,r3,24` is the `+0x18 != 0` check.
pub unsafe fn fn_807ad210(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(0x8015_F9F0, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Re-publishes the four player slots' save records after a course change.
///
/// When `[holder+0x510]` is set (holder = `[this+0xBC]`) it clears `+0xD4` and
/// dispatches descriptor `0x80833920` through the interface at `+0x74`.
/// Otherwise, when `+0x50F` is set, it reads the two bytes of the current save
/// (`0x8062ED90`), builds the same 16-byte record `0x8079F790` uses
/// (`record[5] = 0xFF`, `record[0xC..0x10]` = both bytes twice), refreshes the
/// four `0x80354E50`/`0x80354E70`/`0x80354E80` slot tables through
/// `0x800B4710` and submits the record with `0x800BB780`.
///
/// # Original
/// - Ghidra: `FUN_807ad590` at `0x807AD590` (300 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ad590_FUN_807ad590.c`
/// - Raw words: `bl 0x802DCD68` (save helper, dropped); `lwz r4,0xBC(r3)`;
///   `lbz r0,0x510(r4)`; `lwzu r12,0x74(r3)` + `lwz r12,0x18(r12)` + `bctr`;
///   `lbz r0,0x50F(r4)`; `bl 0x8062ED90(r4,r1+9,r1+8,[r4+0x4F4])`;
///   the `stb` ladder into `r1+0x15..0x1F`; `bl 0x800B4710` with
///   `0x80354E50/0x80354E60/0x80354E70/0x80354E80`; `bl 0x800BB780`.
///
/// # Arguments
/// * `this` - session object; holder at `+0xBC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May clear `+0xD4` and dispatch, or rewrite the four slot tables and submit a
/// save record.
///
/// # Safety
/// `this`, the holder and its interface at `+0x74` must be live; the four slot
/// tables must be writable.
///
/// # Confidence
/// high - the two gate bytes, the `0x18` slot, the descriptor, the record byte
/// map and the `0x4F4` argument are literal. There is **no** `psq_*`
/// instruction anywhere in the shipped 300 bytes (the earlier deferral was
/// mistaken); the only save/restore helpers are `0x802DCD68`/`0x802DCDB4`,
/// which are dropped per the brief.
pub unsafe fn fn_807ad590(this: usize) {
    let holder = platform::read_u32(this + 0xBC) as usize;

    if platform::read_u8(holder + 0x510) != 0 {
        platform::write_u32(this + 0xD4, 0);
        vmethod1(this + 0x74, 0x18, crate::platform::rel(0x8083_3920));
    } else if platform::read_u8(holder + 0x50F) != 0 {
        let mut bytes = crate::platform::GuestLocal::new( [0u8; 2]);
        abi_call4!(
            crate::platform::rel(0x8062_ED90),
            holder,
            (bytes.as_mut_ptr() as usize + 1) as u32,
            bytes.as_ptr() as u32,
            platform::read_u32(holder + 0x4F4)
        );
        let first = bytes[1];
        let second = bytes[0];

        let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
        record[5] = 0xFF;
        record[0xC] = first;
        record[0xD] = second;
        record[0xE] = first;
        record[0xF] = second;

        for slot in 0..4usize {
            if abi_call1!(0x800B_4710, slot as u32) != 0 {
                let index = platform::read_u32(0x8035_4E60 + slot * 4) as usize;
                platform::write_u32(0x8035_4E50 + slot * 4, 1);
                platform::write_u32(0x8035_4E70 + index * 4, 0);
                platform::write_u32(0x8035_4E80 + index * 4, 0);
            } else {
                platform::write_u32(0x8035_4E50 + slot * 4, 0);
            }
        }

        abi_call2!(
            0x800B_B780,
            platform::read_u32(0x8042_9F7C),
            record.as_ptr() as u32
        );
    }
}
