//! `daWmStart_c`: 7 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs the object whose vtable slot `+0x60` is `0x808180B8`.
///
/// # Original
/// - Ghidra: `FUN_8077a110` at `0x8077A110` (148 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077a110_FUN_8077a110.c`
///
/// # Arguments
/// * `this` - freshly allocated object, writable for at least `0x204` bytes.
///
/// # Returns
/// `this`, matching the C.
///
/// # Side effects
/// Runs the shared base constructor `0x800F5FD0`, writes kill id `-1` at
/// `+0x184` and vtable `0x808180B8` at `+0x60`, constructs the `+0x18C`,
/// `+0x1AC` and `+0x1C4` sub-objects, and installs `0x803295D8` then
/// `0x80329548` at `+0x1B8`.
///
/// # Safety
/// `this` must be writable for at least `0x204` bytes.
///
/// # Confidence
/// high - the constructor chain, both vtables and every field offset are literal;
/// `0x800F5FD0` loses its `this` in the export, as in the other constructors in
/// this file.
pub unsafe fn fn_8077a110(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x184, 0xFFFF_FFFF);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_80B8));
    abi_call1!(0x8006_9020, this + 0x18C);
    platform::write_u32(this + 0x1A8, 0);
    abi_call1!(0x8016_A2F0, this + 0x1AC);
    platform::write_u32(this + 0x1BC, 0);
    platform::write_u32(this + 0x1B8, 0x8032_95D8);
    platform::write_u32(this + 0x1C0, 0);
    abi_call1!(0x8016_A5E0, this + 0x1C4);
    platform::write_u32(this + 0x1E0, 0);
    platform::write_u32(this + 0x1B8, 0x8032_9548);
    platform::write_u8(this + 0x200, 0);
    this
}


/// Selects the sound cue from the player-state helpers.
///
/// # Original
/// - Ghidra: `FUN_8077A850` at `0x8077A850` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077a850_FUN_8077a850.c`
///
/// # Arguments
/// * `this` - owner whose `+0x200` byte is set when a cue is issued.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800FB380` with cue `1`..`6` and sets `+0x200 = 1`.
///
/// # Safety
/// `this` must be a live owner.
///
/// # Confidence
/// high - every branch and cue id is literal; the no-argument helpers are
/// genuinely parameterless global queries.
pub unsafe fn fn_8077a850(this: usize) {
    if call0_ret(0x800F_B350) as u8 != 0 {
        return;
    }
    if abi_call1!(0x800F_D920, this) != 0 {
        return;
    }
    let state = call0_ret(0x800F_B330);
    if state == 0 {
        if call0_ret(0x800F_C9C0) != 0 {
            abi_call1!(0x800F_B380, 6);
            platform::write_u8(this + 0x200, 1);
        }
    } else if state == 9 {
        if call0_ret(0x800F_C9C0) == 0 {
            abi_call1!(0x800F_B380, 1);
        } else {
            abi_call1!(0x800F_B380, 4);
        }
        platform::write_u8(this + 0x200, 1);
    } else if state < 3 {
        if state > 0 {
            if call0_ret(0x800F_C9C0) == 0 {
                abi_call1!(0x800F_B380, 3);
            } else {
                abi_call1!(0x800F_B380, 6);
            }
            platform::write_u8(this + 0x200, 1);
        }
    } else {
        if call0_ret(0x800F_C9C0) == 0 {
            abi_call1!(0x800F_B380, 2);
        } else {
            abi_call1!(0x800F_B380, 5);
        }
        platform::write_u8(this + 0x200, 1);
    }
}

/// Loads `g3d/model.brres` and builds the `cobStart` panes.
///
/// # Original
/// - Ghidra: `FUN_8077AA30` at `0x8077AA30` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077aa30_FUN_8077aa30.c`
///
/// # Arguments
/// * `this` - start-gate actor: accessor `+0x18C`, resource `+0x1A8`, model
///   `+0x1AC`, second model at `+0x1B8`, variant nibble at `+0x04` bits 16-19.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the accessor at priority `0x20`, loads `cobStart` from
/// `g3d/model.brres`, binds the `0x20`-priority pane, builds the second
/// animation chain, sets its rate to `0.0` or `1.0` from the spawn nibble,
/// runs `0x800F2A20` and closes the accessor.
///
/// # Safety
/// `this` must be a live actor with the `+0x18C..+0x1BC` blocks writable.
///
/// # Confidence
/// high - both binding chains and the nibble-selected rate are literal.
pub unsafe fn fn_8077aa30(this: usize) {
    abi_call5!(
        0x8006_90C0,
        this + 0x18C,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_80A8u32), // observed: "cobStart"
        crate::platform::rel(0x8081_8098u32)  // observed: "g3d/model.brres"
    );
    platform::write_u32(this + 0x1A8, resource);

    let binding = abi_call2!(0x8023_9E30, this + 0x1A8, crate::platform::rel(0x8081_80A8u32));
    let mut single = crate::platform::GuestLocal::new( [binding]);
    abi_call6!(
        0x8016_A3A0,
        this + 0x1AC,
        single.as_mut_ptr() as u32,
        this + 0x18C,
        0x20,
        1,
        0
    );

    let animation = abi_call2!(0x8023_A200, this + 0x1A8, crate::platform::rel(0x8081_80A8u32));
    let mut pair = crate::platform::GuestLocal::new( [binding, animation]);
    abi_call6!(
        0x8016_6830,
        this + 0x1B8,
        pair.as_mut_ptr() as u32,
        (pair.as_ptr() as usize + 4) as u32,
        this + 0x18C,
        0,
        1
    );
    vmethod1(this + 0x1AC, 0x18, (this + 0x1B8) as u32);
    call_f32_u32x2(
        0x8016_6F10,
        platform::read_f32(crate::platform::rel(0x807C_F5EC)),
        (this + 0x1B8) as u32,
        0,
    );

    let variant = (platform::read_u32(this + 4) >> 16) & 0xF;
    if variant == 0 {
        call_f32_u32x2(
            0x8016_6EF0,
            platform::read_f32(crate::platform::rel(0x807C_F5EC)),
            (this + 0x1B8) as u32,
            0,
        );
    } else if variant == 1 {
        call_f32_u32x2(
            0x8016_6EF0,
            platform::read_f32(crate::platform::rel(0x807C_F5F0)),
            (this + 0x1B8) as u32,
            0,
        );
    }

    abi_call1!(0x800F_2A20, this + 0x1AC);
    abi_call1!(0x8006_90E0, this + 0x18C);
}

/// Handles one state command for the point-result / date-file screen object.
///
/// `0x60` arms the transform request on the manager at `0x8042A284`, `0x61`
/// hands the child to effect `0x21`, `0x3C` shows the child and `0x62` arms the
/// keyframe request with a stack pointer. The second phase always runs, ticks
/// the `+0x1FC` countdown and, at zero, calls `vtable[0x68]` (and the area
/// record toggle for `0x61`/`0x3C`).
///
/// # Original
/// - Ghidra: `FUN_8077ac30` at `0x8077AC30` (1,012 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077ac30_FUN_8077ac30.c`
///
/// # Arguments
/// * `this` - command target; vtable `+0x60`, children `+0x1E4`/`+0x1E8`,
///   readiness `+0x1EC`, countdown `+0x1FC`.
/// * `command` - `0x3C`, `0x60`, `0x61`, `0x62`; `-1` returns immediately.
/// * `run_first` - non-zero runs the "arm" phase before the "tick" phase.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `0x8042A284` manager block (mode, target pointer, keyframe table),
/// the child visibility bytes and the countdown; may call the virtual
/// `+0x68`/`0x30` entries.
///
/// # Safety
/// `this`, `[0x8042A284]`, `[0x8042A1A0]` and `[0x8042A18C]` must be live.
///
/// # Confidence
/// medium - every branch, store and countdown is literal; the `+0x29C` virtual
/// method is assumed to fill the three-float out-vector, which is how the body
/// consumes `r3`.
pub unsafe fn fn_8077ac30(this: usize, command: i32, run_first: i32) {
    if command == -1 {
        return;
    }
    let manager = platform::read_u32(0x8042_A284) as usize;

    if run_first != 0 {
        if command == 0x60 {
            if platform::read_u32(this + 0x1E8) == 0 || platform::read_u8(this + 0x1EC) == 0 {
                let vtable = ptr_at(this + 0x60);
                abi_call1!(ptr_at(vtable + 0x68), this);
            } else {
                // observed: the +0x29C virtual fills r1+0x08..+0x10.
                let holder = platform::read_u32(0x8042_A1A0) as usize;
                let secondary = platform::read_u32(holder + 0x29C) as usize;
                let method = ptr_at(ptr_at(secondary + 4) + 0x30);
                let mut vec = crate::platform::GuestLocal::new( [0.0f32; 3]);
                abi_call2!(method, vec.as_mut_ptr(), secondary);
                platform::write_f32(this + 0x1F0, vec[0]);
                platform::write_f32(this + 0x1F4, vec[1]);
                platform::write_f32(this + 0x1F8, vec[2]);
                platform::write_i32(manager + 0x604, 2);
                platform::write_u32(manager + 0x5F4, (this + 0x1F0) as u32);
                platform::write_i32(manager + 0x5F0, 0);
                platform::write_u8(manager + 0x624, 0);
                platform::write_i32(manager + 0x608, 0);
                platform::write_u32(manager + 0x71C, crate::platform::rel(0x807C_F5D8));
                platform::write_i32(this + 0x1FC, 0x1E);
            }
        } else if command == 0x61 {
            if platform::read_u32(this + 0x1E8) != 0 && platform::read_u8(this + 0x1EC) != 0 {
                platform::write_u8(this + 0x124, 0);
                let child = platform::read_u32(this + 0x1E8) as usize;
                platform::write_u8(child + 0x124, 1);
                abi_call5!(
                    0x8010_3390,
                    platform::read_u32(0x8042_A26C),
                    0x21u32,
                    (child + 0xAC) as u32,
                    0u32,
                    0u32
                );
                let third = platform::read_u32(this + 0x1E4) as usize;
                platform::write_u8(third + 0x124, 1);
                platform::write_i32(this + 0x1FC, 0);
            }
        } else if command == 0x3C {
            if platform::read_u32(this + 0x1E8) != 0
                && platform::read_u8(this + 0x1EC) == 0
                && abi_call1!(0x800F_D920, this) != 0
            {
                platform::write_u8(this + 0x124, 1);
                let child = platform::read_u32(this + 0x1E8) as usize;
                platform::write_u8(child + 0x124, 0);
                platform::write_i32(this + 0x1FC, 0);
            }
        } else if command == 0x62 {
            if platform::read_u32(this + 0x1E8) == 0 || platform::read_u8(this + 0x1EC) == 0 {
                let vtable = ptr_at(this + 0x60);
                abi_call1!(ptr_at(vtable + 0x68), this);
            } else {
                // observed: the shipped bytes store a *stack* pointer into the
                // manager; that is reproduced verbatim, not "fixed".
                let mut scratch = crate::platform::GuestLocal::new( [0u8; 12]);
                platform::write_i32(manager + 0x604, 7);
                platform::write_u32(manager + 0x5F4, scratch.as_mut_ptr() as u32);
                platform::write_i32(manager + 0x5F0, 0);
                platform::write_u8(manager + 0x624, 0);
                platform::write_i32(manager + 0x608, 0);
                platform::write_u32(manager + 0x71C, crate::platform::rel(0x807C_F5D8));
                platform::write_i32(this + 0x1FC, 0x1E);
            }
        }
    }

    if command == 0x60 {
        if platform::read_u32(manager + 0x5F4) == 0 {
            if platform::read_i32(this + 0x1FC) < 1 {
                let vtable = ptr_at(this + 0x60);
                abi_call1!(ptr_at(vtable + 0x68), this);
            } else {
                let countdown = platform::read_i32(this + 0x1FC) - 1;
                platform::write_i32(this + 0x1FC, countdown);
            }
        }
    } else if command == 0x61 {
        if platform::read_u32(this + 0x1E8) == 0 || platform::read_u8(this + 0x1EC) == 0 {
            let vtable = ptr_at(this + 0x60);
            abi_call1!(ptr_at(vtable + 0x68), this);
        } else if platform::read_i32(this + 0x1FC) < 1 {
            // observed: area record at 0x8042A18C + n*0xBF8 + 0x1A0, flag 1.
            let area = platform::read_u32(0x8042_A18C) as usize;
            let n = platform::read_i32(area + 0x338C);
            let target = (area as i32)
                .wrapping_add(n.wrapping_mul(0xBF8))
                .wrapping_add(0x1A0);
            abi_call2!(0x800F_1710, target as u32, 1u32);
            let vtable = ptr_at(this + 0x60);
            abi_call1!(ptr_at(vtable + 0x68), this);
        } else {
            let countdown = platform::read_i32(this + 0x1FC) - 1;
            platform::write_i32(this + 0x1FC, countdown);
        }
    } else if command == 0x3C {
        if platform::read_u32(this + 0x1E8) == 0 || abi_call1!(0x800F_D920, this) == 0 {
            let vtable = ptr_at(this + 0x60);
            abi_call1!(ptr_at(vtable + 0x68), this);
        } else if platform::read_i32(this + 0x1FC) < 1 {
            // observed: the same record with flag 0.
            let area = platform::read_u32(0x8042_A18C) as usize;
            let n = platform::read_i32(area + 0x338C);
            let target = (area as i32)
                .wrapping_add(n.wrapping_mul(0xBF8))
                .wrapping_add(0x1A0);
            abi_call2!(0x800F_1710, target as u32, 0u32);
            let vtable = ptr_at(this + 0x60);
            abi_call1!(ptr_at(vtable + 0x68), this);
        } else {
            let countdown = platform::read_i32(this + 0x1FC) - 1;
            platform::write_i32(this + 0x1FC, countdown);
        }
    } else if command == 0x62 {
        if platform::read_u32(manager + 0x5F4) == 0 {
            let same = platform::read_f32(manager + 0x4EC)
                == platform::read_f32(manager + 0x4E0)
                && platform::read_f32(manager + 0x4F0) == platform::read_f32(manager + 0x4E4)
                && platform::read_f32(manager + 0x4F4) == platform::read_f32(manager + 0x4E8);
            if same {
                if platform::read_i32(this + 0x1FC) < 1 {
                    let vtable = ptr_at(this + 0x60);
                    abi_call1!(ptr_at(vtable + 0x68), this);
                } else {
                    let countdown = platform::read_i32(this + 0x1FC) - 1;
                    platform::write_i32(this + 0x1FC, countdown);
                }
            }
        }
    } else {
        platform::write_u8(this + 0x139, 1);
    }
}

/// Spawns or clears the `"s0"`/`"s1"` child pair of a ride actor.
///
/// The resource key is selected by bits 12..15 of the flag word `+4`: non-zero
/// picks `"s1"`, zero picks `"s0"`. The body then takes one of two arms. The
/// create arm (mode probe `0x800FB350` clear and `0x800FD920` zero) sets the
/// live flag `+0x1EC` and spawns the child pair for the current mode; the clear
/// arm clears it and spawns a single pair for the effect probe that fired. Both
/// arms differ in exactly one place: the create arm clears `+0x124` on **both**
/// children, the clear arm clears it on `this` only.
///
/// # Original
/// - Ghidra: `FUN_8077a4b0` at `0x8077A4B0` (924 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077a4b0_FUN_8077a4b0.c`
///
/// # Arguments
/// * `this` - owner; flags `+0x4`, registry `+0x1AC`, position `+0xAC`, children
///   `+0x1E4`/`+0x1E8`, live flag `+0x1EC`, active byte `+0x124`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the two child pointers, the live flag and one or three `+0x124` bytes,
/// and calls the scene effect reset `0x800F1710` with argument `0` or `1`.
///
/// # Safety
/// `this` must be live; the registry at `+0x1AC` must be initialised and the
/// scene at `0x8042A18C` must be mapped.
///
/// # Confidence
/// medium - the four mode arms, the two strings and all fourteen `0x800F2A00`
/// calls are literal; `0x800F2A00` itself is unclaimed and is described only by
/// its argument shape `(id, owner, flags, position, 0) -> child`.
pub unsafe fn fn_8077a4b0(this: usize) {
    // `addi r5,r1,0x10` (filled by 0x80168230), later `addi r6,r1,0x10`:
    // 0x800F2A00 keeps this slot's address in `0x80429D98`.
    let mut block = crate::platform::GuestLocal::at_frame_unwritten(0x10, [0u8; 16]);
    // observed: `rlwinm. r0,r0,16,28,31`, i.e. bits 16..19 of `+4`.
    let first = (platform::read_u32(this + 4) >> 16) & 0xF == 0;
    let name = if first {
        crate::platform::rel(0x8081_8094u32) // "s0"
    } else {
        crate::platform::rel(0x8081_8090u32) // "s1"
    };
    // observed: the key is `stw`'d to `r1 + 8` ("s0" arm) or `r1 + 0xC`
    // ("s1" arm) and that slot's address goes to 0x80164F00.
    let key = crate::platform::GuestLocal::at_frame(if first { 8 } else { 0xC }, abi_call1!(0x8016_8400, this + 0x1AC));
    let id = abi_call2!(0x8016_4F00, ((key.as_ptr() as *const u32)) as u32, name);
    abi_call3!(0x8016_8230, this + 0x1AC, id, block.as_mut_ptr() as u32);

    if call0_ret(0x800F_B350) as u8 == 0 && abi_call1!(0x800F_D920, this) == 0 {
        // observed: create arm.
        let mode = call0_ret(0x800F_B330) as i32;
        platform::write_u8(this + 0x1EC, 1);
        abi_call2!(
            0x800F_1710,
            platform::read_u32(0x8042_A18C) as usize
                + platform::read_i32(
                    platform::read_u32(0x8042_A18C) as usize + 0x338C
                ) as usize
                    * 0xBF8
                + 0x1A0,
            0u32
        );
        let plain = platform::read_u32(crate::platform::rel(0x8083_2BD4));
        let raised = plain | 0x10000;

        // observed: four mode arms. Mode 0 with a zero game-mode probe only
        // clears both slots; negative modes spawn nothing at all.
        let child_id = if mode == 0 {
            if call0_ret(0x800F_C9C0) == 0 {
                platform::write_u32(this + 0x1E4, 0);
                platform::write_u32(this + 0x1E8, 0);
                0
            } else {
                0x27C
            }
        } else if mode == 9 {
            0x27D
        } else if mode >= 3 {
            0x27B
        } else if mode >= 1 {
            0x27C
        } else {
            0
        };
        if child_id != 0 {
            let first = abi_call5!(
                0x800F_2A00,
                child_id,
                this,
                raised,
                block.as_ptr() as u32,
                0u32
            );
            platform::write_u32(this + 0x1E4, first);
            let second = abi_call5!(
                0x800F_2A00,
                0x27Eu32,
                this,
                plain,
                (this + 0xAC) as u32,
                0u32
            );
            platform::write_u32(this + 0x1E8, second);
            // observed: both children lose their `+0x124` byte here.
            let first = platform::read_u32(this + 0x1E4) as usize;
            platform::write_u8(first + 0x124, 0);
            let second = platform::read_u32(this + 0x1E8) as usize;
            platform::write_u8(second + 0x124, 0);
        }
    } else {
        // observed: clear arm.
        platform::write_u8(this + 0x1EC, 0);
        let plain = platform::read_u32(crate::platform::rel(0x8083_2BD4));
        abi_call2!(
            0x800F_1710,
            platform::read_u32(0x8042_A18C) as usize
                + platform::read_i32(
                    platform::read_u32(0x8042_A18C) as usize + 0x338C
                ) as usize
                    * 0xBF8
                + 0x1A0,
            1u32
        );
        let child_id = if call0_ret(0x800F_B3C0) != 0 {
            0x27D
        } else if call0_ret(0x800F_B460) != 0 {
            0x27B
        } else if call0_ret(0x800F_B410) != 0 {
            0x27C
        } else {
            0
        };
        if child_id != 0 {
            let first = abi_call5!(
                0x800F_2A00,
                child_id,
                this,
                plain,
                block.as_ptr() as u32,
                0u32
            );
            platform::write_u32(this + 0x1E4, first);
            let second = abi_call5!(
                0x800F_2A00,
                0x27Eu32,
                this,
                plain,
                (this + 0xAC) as u32,
                0u32
            );
            platform::write_u32(this + 0x1E8, second);
            // observed: `stb r30,292(r31)` - only `this` is cleared here.
            platform::write_u8(this + 0x124, 0);
        }
    }

    abi_call1!(crate::platform::rel(0x8077_A850), this);
}

/// Dispatches virtual slot `0x14` on the `0x1AC` interface and returns
/// `1`.
///
/// # Original
/// - Ghidra: `FUN_8077a9f0` at `0x8077A9F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077a9f0_FUN_8077a9f0.c`
///
/// # Arguments
/// * `this` - object whose interface pointer lives at `0x1AC`.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Calls `*(*(this + 0x1AC) + 0x14)(this + 0x1AC)`.
///
/// # Safety
/// `this + 0x1AC` must hold a live vtable with a valid `0x14` slot.
///
/// # Confidence
/// high - the `lwzu` pre-increment, the slot load, the `bctrl` and the
/// `li r3,1` after the frame restore are literal.
pub unsafe fn fn_8077a9f0(this: usize) -> u32 {
    vmethod0(this + 0x1AC, 0x14);
    1
}

/// Rebuilds the model matrix from the position and the three Euler angles.
///
/// # Original
/// - Ghidra: `FUN_8077ab80` at `0x8077AB80` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8077ab80_FUN_8077ab80.c`
///
/// # Arguments
/// * `this` - object with position `+0xAC..+0xB4`, matrix `+0x7C`, angles
///   `+0x100..+0x104` and draw adapter `+0x1AC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the `+0x7C` matrix through `0x801C0BD0`, sets the three angles with
/// `0x8016EF50`, copies the matrix into the `+0x1AC` adapter, installs the
/// `+0xDC` parent transform and enables the adapter with `0x8016A1A0(adapter, 0)`.
///
/// # Safety
/// `this` must be live and its `+0x1AC` adapter constructed.
///
/// # Confidence
/// high - identical in shape to [`fn_807828c0`] and byte-identical to
/// [`fn_8078d710`]; the three position words are the `f32` arguments Ghidra
/// loses behind `0x801C0BD0`.
pub unsafe fn fn_8077ab80(this: usize) {
    let mut angle_x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut angle_z = crate::platform::GuestLocal::new( [0u16; 2]);
    angle_x[0] = platform::read_u16(this + 0x100);
    angle_y[0] = platform::read_u16(this + 0x102);
    angle_z[0] = platform::read_u16(this + 0x104);

    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
        (this + 0x7C) as u32,
    );
    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        angle_x.as_mut_ptr() as u32,
        angle_y.as_mut_ptr() as u32,
        angle_z.as_mut_ptr() as u32,
    );
    abi_call2!(0x8016_A170, this + 0x1AC, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x1AC, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x1AC, 0);
}
