//! `daWmKoopaJr_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Constructs a second actor subclass on the shared base constructor.
///
/// Same initialisation sequence as the `+0x1E8` block of [`fn_8076b3f0`], but
/// the `0x38`-stride array gets six elements instead of two and the class
/// vtable is `0x80816B08`.
///
/// # Original
/// - Ghidra: `FUN_8076d3b0` at `0x8076D3B0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d3b0_FUN_8076d3b0.c`
/// - Raw words: `bl 0x800F5FD0`; `addi r4,r4,27400` (`0x80816B08`) stored at
///   `0x60`; `bl 0x80069020` on `+0x188`; `stw r0,0x1a4`; `bl 0x80169CD0` on
///   `+0x1A8`; `bl 0x802DC9A0(+0x1E8, 0x806F0060, 0x8064B270, 0x38, 6)`.
///
/// # Arguments
/// * `this` - storage for the new object; resource block `+0x188`, handle
///   `+0x1A4`, animation object `+0x1A8`, six-element array `+0x1E8`.
///
/// # Returns
/// `this`, from the trailing `mr r3,r31`.
///
/// # Side effects
/// Calls `0x800F5FD0`, `0x80069020`, `0x80169CD0` and `0x802DC9A0`, and writes
/// the vtable, the `+0x1A4` handle and the array descriptor.
///
/// # Safety
/// `this` must be writable storage for the object.
///
/// # Confidence
/// high - every displacement, the `0x38` stride and the count `6` are read from
/// the raw words, and the layout matches the already-translated [`fn_8076b3f0`].
pub unsafe fn fn_8076d3b0(this: usize) -> usize {
    abi_call1!(0x800F_5FD0, this);
    platform::write_u32(this + 0x60, crate::platform::rel(0x8081_6B08));
    abi_call1!(0x8006_9020, this + 0x188);
    platform::write_u32(this + 0x1A4, 0);
    abi_call1!(0x8016_9CD0, this + 0x1A8);
    abi_call5!(
        0x802D_C9A0,
        this + 0x1E8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        6
    );
    this
}


/// Runs the sixteen-state "Koopa Jr. airship boarding" scripted sequence.
///
/// The state word at `+0x340` selects one of sixteen steps. Every step writes
/// the next state itself; the sequence first frames the camera on the player,
/// then walks the `koopaJr_all_root` helper along the bow (`+0x344`), plays the
/// `-180`/`180` rotations through `0x800F64C0`, and finally releases the helper
/// and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8076da30` at `0x8076DA30` (2,656 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076da30_FUN_8076da30.c`
///
/// # Arguments
/// * `this` - sequence actor; `+0x340` state, `+0x350` timer, `+0x354`
///   sub-state, `+0x35C` helper handle, `+0x344..+0x34C` frame target,
///   `+0x220`/`+0x258`/`+0x2C8`/`+0x300` trigger volumes, `+0x280` the
///   angle scale, `+0x60` the class vtable.
///
/// # Returns
/// `1` from the terminal state `0xF`, `0` from every other state.
///
/// # Side effects
/// Writes the state/timer/position fields, spawns and releases the helper
/// handle, plays sound ids `0x3F..0x45` through `0x80105240`, and drives the
/// camera through `0x800F6CD0`.
///
/// # Safety
/// `this` must be a live sequence object whose `+0x60` vtable is valid.
///
/// # Confidence
/// medium - every state, constant and call shape is literal in the export and
/// the raw words; `0x80169020`/`0x801690E0` volume tests and the
/// `0x8006C500(0x284,0)` lookup are `main.dol` interfaces named by shape, and
/// `0x8042DCDC` is the external speed scale.
pub unsafe fn fn_8076da30(this: usize) -> u32 {
    // observed: the entry loads; the r3 receiver survives the f31 spill.
    let player = platform::read_u32(0x8042_A1A0) as usize;
    let world = platform::read_u32(0x8042_A27C) as usize;
    let manager = platform::read_u32(0x8042_A26C) as usize;
    let state = platform::read_i32(this + 0x340);

    // observed: `vcall(+0x60, 0x68)(this)` closes most states.
    let exit = ptr_at(ptr_at(this + 0x60) + 0x68);

    match state {
        0 => {
            let mut target = crate::platform::GuestLocal::new( [0.0f32; 3]);
            abi_call3!(
                0x8010_0200,
                target.as_mut_ptr() as u32,
                platform::read_u32(0x8042_A18C),
                platform::read_u32(player + 0x22C)
            );
            platform::write_f32(this + 0x344, target[0]);
            platform::write_f32(this + 0x348, target[1]);
            platform::write_f32(this + 0x34C, target[2]);

            crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 3);
            // observed: 10.0, 0.2 * 2.5, 1.0 * 2.5, the vector, 0, 0x3C.
            call_f32x3_u32x5(
                0x800F_69F0,
                platform::read_f32(crate::platform::rel(0x807C_F1C0)),
                platform::read_f32(crate::platform::rel(0x807C_F1C8)) * platform::read_f32(crate::platform::rel(0x807C_F1B8)),
                platform::read_f32(crate::platform::rel(0x807C_F1CC)) * platform::read_f32(crate::platform::rel(0x807C_F1B8)),
                this as u32,
                target.as_ptr() as u32,
                0,
                0x3C,
                0x8037_7DE0,
            );

            platform::write_i32(this + 0x340, 1);
            platform::write_i32(this + 0x350, 0x1E);
        }
        1 => {
            let timer = platform::read_i32(this + 0x350) - 1;
            platform::write_i32(this + 0x350, timer);
            if timer == 0 {
                call_f32x2(crate::platform::rel(0x8075_F9E0), 1.0, 0.0);
                abi_call4!(0x8010_5240, world, 0x3F, this + 0xAC, 1);
            }
            if abi_call1!(0x800F_6AB0, this) != 0 {
                abi_call4!(0x8010_5240, world, 0x40, this + 0xAC, 1);
                abi_call5!(0x8010_3390, manager, 0xC, this + 0xAC, 0, 0);
                crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.5, 0.0, this as u32, 4);
                platform::write_i32(this + 0x340, 2);
            }
        }
        2 => {
            if abi_call1!(0x8016_9020, this + 0x2C8) != 0 {
                platform::write_i32(this + 0x350, 0x2D);
                crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.5, 0.0, this as u32, 1);
                platform::write_f32(this + 0x10C, platform::read_f32(crate::platform::rel(0x807C_F1D0)));
                let up = crate::platform::GuestLocal::new( [1.0f32, 0.0, 0.0]);
                abi_call2!(0x800F_6410, this, up.as_ptr() as u32);
                platform::write_u32(
                    this + 0x35C,
                    abi_call6!(
                        0x8010_3410,
                        manager,
                        2,
                        this + 0x1A8,
                        crate::platform::rel(0x8081_6AB0u32),
                        0,
                        0
                    ),
                );
                platform::write_i32(this + 0x340, 3);
            }
        }
        3 => {
            let timer = platform::read_i32(this + 0x350);
            if timer < 0xB {
                if timer < 1 {
                    crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 0);
                    platform::write_i32(this + 0x340, 4);
                    abi_call1!(exit, this);
                } else {
                    if platform::read_i32(this + 0x35C) >= 0 {
                        abi_call2!(0x8010_34E0, manager, platform::read_u32(this + 0x35C));
                        platform::write_i32(this + 0x35C, -1);
                    }
                    // observed: the `0x43300000` ladder converts the literal 10,
                    // so this step is `(-180.0 / 10.0) * scale`.
                    let step = platform::read_f32(crate::platform::rel(0x807C_F258))
                        / 10.0f32
                        * platform::read_f32(0x8042_DCDC);
                    platform::write_i32(this + 0x350, timer - 1);
                    abi_call3!(0x800F_64C0, this, step as i32 as i16 as u32, 1);
                    platform::write_f32(this + 0x10C, 0.0);
                }
            } else {
                if platform::read_i32(this + 0x354) == 1
                    && (call_f32_u32(
                        0x8016_90E0,
                        platform::read_f32(crate::platform::rel(0x807C_F250)),
                        (this + 0x220) as u32,
                    ) != 0
                        || call_f32_u32(
                            0x8016_90E0,
                            platform::read_f32(crate::platform::rel(0x807C_F254)),
                            (this + 0x220) as u32,
                        ) != 0)
                {
                    abi_call4!(0x8010_5240, world, 0x41, this + 0xAC, 1);
                }
                platform::write_i32(this + 0x350, timer - 1);
                abi_call1!(0x8006_CC00, this);
                abi_call1!(0x8006_CD40, this);
                let probe = crate::platform::GuestLocal::new( [
                    platform::read_f32(this + 0x344) + platform::read_f32(crate::platform::rel(0x807C_F1DC)),
                    platform::read_f32(this + 0x348),
                    platform::read_f32(this + 0x34C),
                ]);
                abi_call4!(
                    0x800F_6CD0,
                    this,
                    this + 0x344,
                    probe.as_ptr() as u32,
                    5
                );
            }
        }
        4 => {
            if platform::read_i32(this + 0x35C) < 0 {
                platform::write_u32(
                    this + 0x35C,
                    abi_call6!(
                        0x8010_3410,
                        manager,
                        2,
                        this + 0x1A8,
                        crate::platform::rel(0x8081_6AB0u32),
                        0,
                        0
                    ),
                );
            }
            abi_call1!(0x8006_CC00, this);
            abi_call1!(0x8006_CD40, this);
            let probe = crate::platform::GuestLocal::new( [
                platform::read_f32(this + 0x344) + platform::read_f32(crate::platform::rel(0x807C_F1DC)),
                platform::read_f32(this + 0x348),
                platform::read_f32(this + 0x34C),
            ]);
            abi_call4!(0x800F_6CD0, this, this + 0x344, probe.as_ptr() as u32, 5);
            // observed: 0x801C1650 returns the squared distance in f1, and
            // 0x802BE470 (a square root) takes it straight from f1.
            let squared = call_u32x2_f32(0x801C_1650, (this + 0xAC) as u32, (this + 0x344) as u32);
            // observed: `dVar7` is 200.0 here, so this is `200.0 < distance`.
            if f32_of_f32(0x802B_E470, squared) > platform::read_f32(crate::platform::rel(0x807C_F1DC)) {
                if platform::read_i32(this + 0x35C) >= 0 {
                    abi_call2!(0x8010_34E0, manager, platform::read_u32(this + 0x35C));
                    platform::write_i32(this + 0x35C, -1);
                }
                abi_call1!(exit, this);
            }
        }
        5 => {
            crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 0);
            platform::write_f32(this + 0x10C, 0.0);
            platform::write_i32(this + 0x350, 10);
            platform::write_i32(this + 0x340, 6);
        }
        6 => {
            let timer = platform::read_i32(this + 0x350);
            if (timer as u32).wrapping_sub(1) < 10 {
                let step = platform::read_f32(crate::platform::rel(0x807C_F258))
                    / 10.0f32
                    * platform::read_f32(0x8042_DCDC);
                abi_call3!(0x800F_64C0, this, step as i32 as i16 as u32, 1);
            } else if timer == 0 {
                let tilt = crate::platform::GuestLocal::new( [-1.0f32, 0.0, 0.0]);
                abi_call2!(0x800F_6410, this, tilt.as_ptr() as u32);
                abi_call1!(exit, this);
                platform::write_i32(this + 0x350, timer + 1);
            }
            platform::write_i32(this + 0x350, platform::read_i32(this + 0x350) - 1);
        }
        7 => {
            crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 5);
            abi_call4!(0x8010_5240, world, 0x42, this + 0xAC, 1);
            abi_call4!(0x8010_5240, world, 0x43, this + 0xAC, 1);
            platform::write_f32(this + 0x344, platform::read_f32(this + 0xAC));
            platform::write_f32(this + 0x348, platform::read_f32(this + 0xB0));
            platform::write_f32(this + 0x34C, platform::read_f32(this + 0xB4));
            let tilt = crate::platform::GuestLocal::new( [-1.0f32, 0.0, 0.0]);
            abi_call2!(0x800F_6410, this, tilt.as_ptr() as u32);
            platform::write_i32(this + 0x340, 8);
        }
        8 => {
            if call_f32_u32(
                0x8016_90E0,
                platform::read_f32(crate::platform::rel(0x807C_F260)),
                (this + 0x300) as u32,
            ) != 0
                || call_f32_u32(
                    0x8016_90E0,
                    platform::read_f32(crate::platform::rel(0x807C_F264)),
                    (this + 0x300) as u32,
                ) != 0
            {
                abi_call5!(0x8010_3390, manager, 0xC, this + 0xAC, 0, 0);
                abi_call4!(0x8010_5240, world, 0x40, this + 0xAC, 1);
            }
            if abi_call1!(0x8016_9020, this + 0x300) != 0 {
                platform::write_i32(this + 0x340, 9);
                platform::write_i32(this + 0x350, 4);
                crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 2.0, 0.0, this as u32, 1);
            }
        }
        9 => {
            let timer = platform::read_i32(this + 0x350);
            if timer < 1 {
                if platform::read_i32(this + 0x35C) < 0 {
                    platform::write_u32(
                        this + 0x35C,
                        abi_call6!(
                            0x8010_3410,
                            manager,
                            2,
                            this + 0x1A8,
                            crate::platform::rel(0x8081_6AB0u32),
                            0,
                            0
                        ),
                    );
                }
                platform::write_f32(this + 0x10C, platform::read_f32(crate::platform::rel(0x807C_F1D0)));
                let up = crate::platform::GuestLocal::new( [1.0f32, 0.0, 0.0]);
                abi_call2!(0x800F_6410, this, up.as_ptr() as u32);
                abi_call1!(0x8006_CC00, this);
                abi_call1!(0x8006_CD40, this);
                let t = abi_call2!(0x8006_C500, 0x284, 0) as usize;
                let probe = crate::platform::GuestLocal::new( [
                    platform::read_f32(t + 0xAC),
                    platform::read_f32(this + 0x348),
                    platform::read_f32(this + 0x34C),
                ]);
                abi_call4!(
                    0x800F_6CD0,
                    this,
                    this + 0x344,
                    probe.as_ptr() as u32,
                    5
                );
                let done = ptr_at(ptr_at(player + 0x60) + 0x64);
                if abi_call1!(done, player) != 0 {
                    abi_call1!(exit, this);
                }
            } else {
                // observed: the ladder converts the literal 4, so this step is
                // `(180.0 / 4.0) * scale`.
                let step = platform::read_f32(crate::platform::rel(0x807C_F26C))
                    / 4.0f32
                    * platform::read_f32(0x8042_DCDC);
                platform::write_i32(this + 0x350, timer - 1);
                abi_call3!(0x800F_64C0, this, step as i32 as i16 as u32, 1);
            }
        }
        0xA => {
            platform::write_f32(
                this + 0x10C,
                platform::read_f32(crate::platform::rel(0x807C_F268)) + platform::read_f32(crate::platform::rel(0x807C_F1D0)),
            );
            let up = crate::platform::GuestLocal::new( [1.0f32, 0.0, 0.0]);
            abi_call2!(0x800F_6410, this, up.as_ptr() as u32);
            platform::write_i32(this + 0x340, 0xB);
            platform::write_f32(this + 0x344, platform::read_f32(this + 0xAC));
            platform::write_f32(this + 0x348, platform::read_f32(this + 0xB0));
            platform::write_f32(this + 0x34C, platform::read_f32(this + 0xB4));
        }
        0xB => {
            if platform::read_i32(this + 0x354) == 1
                && (call_f32_u32(
                    0x8016_90E0,
                    platform::read_f32(crate::platform::rel(0x807C_F250)),
                    (this + 0x220) as u32,
                ) != 0
                    || call_f32_u32(
                        0x8016_90E0,
                        platform::read_f32(crate::platform::rel(0x807C_F254)),
                        (this + 0x220) as u32,
                    ) != 0)
            {
                abi_call4!(0x8010_5240, world, 0x41, this + 0xAC, 1);
            }
            abi_call1!(0x8006_CC00, this);
            abi_call1!(0x8006_CD40, this);
            let t = abi_call2!(0x8006_C500, 0x284, 0) as usize;
            let probe = crate::platform::GuestLocal::new( [
                platform::read_f32(t + 0xAC),
                platform::read_f32(this + 0x348),
                platform::read_f32(this + 0x34C),
            ]);
            abi_call4!(0x800F_6CD0, this, this + 0x344, probe.as_ptr() as u32, 5);
            if platform::read_f32(t + 0xAC) < platform::read_f32(this + 0xAC) {
                platform::write_f32(this + 0xAC, platform::read_f32(t + 0xAC));
                platform::write_f32(this + 0x10C, 0.0);
                platform::write_i32(this + 0x340, 0xC);
                if platform::read_i32(this + 0x35C) >= 0 {
                    abi_call2!(0x8010_34E0, manager, platform::read_u32(this + 0x35C));
                    platform::write_i32(this + 0x35C, -1);
                }
            }
        }
        0xC => {
            crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 2);
            platform::write_i32(this + 0x340, 0xD);
        }
        0xD => {
            let step = platform::read_f32(crate::platform::rel(0x807C_F270))
                / platform::read_f32(this + 0x280)
                * platform::read_f32(0x8042_DCDC);
            abi_call3!(0x800F_64C0, this, step as i32 as i16 as u32, 1);
            if abi_call1!(0x8016_9020, this + 0x258) != 0 {
                let t = abi_call2!(0x8006_C500, 0x284, 0) as usize;
                crate::platform::guest_fn!(crate::platform::rel(0x8076_E490usize), fn(f32, f32, f32, u32, u32) -> u32)(5.0, 1.0, 0.0, this as u32, 3);
                let target = crate::platform::GuestLocal::new( [
                    platform::read_f32(t + 0xAC),
                    platform::read_f32(t + 0xB0),
                    platform::read_f32(t + 0xB4),
                ]);
                let tilt = crate::platform::GuestLocal::new( [-1.0f32, 0.0, 0.0]);
                call_f32x3_u32x5(
                    0x800F_69F0,
                    platform::read_f32(crate::platform::rel(0x807C_F1FC)),
                    platform::read_f32(crate::platform::rel(0x807C_F204)) * platform::read_f32(crate::platform::rel(0x807C_F1B8)),
                    platform::read_f32(crate::platform::rel(0x807C_F208)) * platform::read_f32(crate::platform::rel(0x807C_F1B8)),
                    this as u32,
                    target.as_ptr() as u32,
                    0,
                    0x3C,
                    tilt.as_ptr() as u32,
                );
                platform::write_i32(this + 0x340, 0xE);
                abi_call4!(0x8010_5240, world, 0x44, this + 0xAC, 1);
                abi_call4!(0x8010_5240, world, 0x45, this + 0xAC, 1);
            }
        }
        0xE => {
            if abi_call1!(0x800F_6AB0, this) != 0 {
                abi_call1!(crate::platform::rel(0x8077_0AA0), 0);
                platform::write_i32(this + 0x340, 0xF);
            }
        }
        0xF => {
            abi_call1!(exit, this);
            return 1;
        }
        _ => {}
    }
    0
}

/// Resets the `+0x33C` word and seeds the three scale floats with `0.01`.
///
/// # Original
/// - Ghidra: `FUN_8076d8b0` at `0x8076D8B0` (32 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d8b0_FUN_8076d8b0.c`
///
/// # Arguments
/// * `this` - actor record; cleared word `+0x33C`, scale `+0xDC..+0xE4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes four words.
///
/// # Safety
/// `this` must be writable through `+0xE4`.
///
/// # Confidence
/// high - `lis r4,0x807D; lfs f0,-0xDCC(r4)` resolves to `0x807CF234 = 0.01`.
pub unsafe fn fn_8076d8b0(this: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_F234)); // 0.01
    platform::write_u32(this + 0x33C, 0);
    platform::write_f32(this + 0xDC, scale);
    platform::write_f32(this + 0xE0, scale);
    platform::write_f32(this + 0xE4, scale);
}

/// Stores one entry of the `0x807CF238` mode table at `+0x340`.
///
/// # Original
/// - Ghidra: `FUN_8076da10` at `0x8076DA10` (24 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076da10_FUN_8076da10.c`
///
/// # Arguments
/// * `this` - actor record; written word `+0x340`.
/// * `index` - table index; the `slwi r0,r4,2` scales it by four.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x340`.
///
/// # Safety
/// `this` must be writable at `+0x340`.
///
/// # Confidence
/// high - the base `0x807CF238` and the `lwzx` are literal; the first four
/// entries read `0, 5, 7, 0xB`.
pub unsafe fn fn_8076da10(this: usize, index: u32) {
    let value = platform::read_u32(crate::platform::rel(0x807C_F238) + index as usize * 4);
    platform::write_u32(this + 0x340, value);
}

/// Invalidates the `+0x35C` handle and falls through to [`fn_8076d8b0`].
///
/// # Original
/// - Ghidra: `FUN_8076d8a0` at `0x8076D8A0` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d8a0_FUN_8076d8a0.c`
///
/// # Arguments
/// * `this` - actor record; written word `+0x35C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x35C = -1` and then runs the [`fn_8076d8b0`] stores.
///
/// # Safety
/// `this` must be writable through `+0xE4`.
///
/// # Confidence
/// high - `li r0,-1; stw r0,0x35C(r3)` then `b 0x8076D8B0`, which is the body
/// just above.
pub unsafe fn fn_8076d8a0(this: usize) {
    platform::write_u32(this + 0x35C, 0xFFFF_FFFF);
    // observed: tail branch (b 0x8076D8B0), same receiver in r3.
    fn_8076d8b0(this);
}

/// Runs `0x8076DA10` and latches `+0x33C`.
///
/// # Original
/// - Ghidra: `FUN_8076d8e0` at `0x8076D8E0` (52 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d8e0_FUN_8076d8e0.c`
///
/// # Arguments
/// * `this` - live object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8076DA10(this)` and writes `1` at `+0x33C`.
///
/// # Safety
/// `this` must be valid for the callee.
///
/// # Confidence
/// high - the call, the literal `1` and the `stw` are literal.
pub unsafe fn fn_8076d8e0(this: usize, index: u32) {
    // observed: `r4` (the index) passes straight through to 0x8076DA10.
    abi_call2!(crate::platform::rel(0x8076_DA10), this, index);
    platform::write_u32(this + 0x33C, 1);
}

/// Loads the `koopaJr` model and binds its six animation clips.
///
/// # Original
/// - Ghidra: `FUN_8076d680` at `0x8076D680` (368 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d680_FUN_8076d680.c`
///
/// # Arguments
/// * `this` - the actor being constructed; resource block `+0x188`, BRRES handle
///   `+0x1A4`, animation object `+0x1A8`, six clip slots at `+0x1E8` (stride
///   `0x38`) with their start bytes at `+0x21C`.
///
/// # Returns
/// Nothing. The export's `void` is the `_savegpr` artefact; `r3` survives.
///
/// # Side effects
/// Builds the resource block, loads `g3d/koopaJr.brres` (`koopaJr`), resolves
/// the model, creates the animation object, binds the six clip names
/// `wait`/`run`/`jump_st`/`jumpA`/`jump_ed`/`shock_wmap`, clears bit 8 of the
/// `mask` node's `+0x14`, releases `+0x1A8` and `+0x188` and installs the
/// `character_SV` / `g3d/model.brres` pair.
///
/// # Safety
/// `this` must be the freshly allocated block and the resource system and
/// relocated string table at `0x808169D8` must be readable.
///
/// # Confidence
/// high - the same call sequence as [`fn_807a1610`], with the six clip names
/// read out of the relocated pointer table and `0x807CF1A0` a six-byte zero run.
pub unsafe fn fn_8076d680(this: usize) {
    // unknown: 0x800690C0 builds the BRRES accessor; 0x80377C48 is the arena
    // handle and 0x20 the alignment.
    abi_call5!(
        0x8006_90C0,
        this + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    platform::write_u32(
        this + 0x1A4,
        abi_call3!(
            0x800D_F180,
            platform::read_u32(0x8042_A038) + 4,
            crate::platform::rel(0x8081_6A80u32), // observed: "koopaJr"
            crate::platform::rel(0x8081_6A68u32), // observed: "g3d/koopaJr.brres"
        ),
    );
    // unknown: 0x80239E30 resolves one named model inside the BRRES.
    let mut model = crate::platform::GuestLocal::new( abi_call2!(0x8023_9E30, this + 0x1A4, crate::platform::rel(0x8081_6A80u32)));
    // unknown: 0x80169D90 constructs one model-part adapter (0x20 = part size,
    // 1 = initially visible).
    abi_call6!(
        0x8016_9D90,
        this + 0x1A8,
        (model.as_mut_ptr() as *mut u32) as u32,
        this + 0x188,
        0x20,
        1,
        0
    );

    for slot in 0..6usize {
        // observed: 0x80816A50 is the relocated clip-name pointer table.
        let clip = abi_call2!(
            0x8023_A0B0,
            this + 0x1A4,
            platform::read_u32(crate::platform::rel(0x8081_6A50) + slot * 4)
        );
        let mut binding = crate::platform::GuestLocal::new( [*model]);
        let mut source = crate::platform::GuestLocal::new( [clip]);
        let record = this + 0x1E8 + slot * 0x38;
        // unknown: 0x801650D0 binds one clip to one animation slot.
        abi_call5!(
            0x8016_50D0,
            record,
            binding.as_mut_ptr() as u32,
            source.as_mut_ptr() as u32,
            this + 0x188,
            0
        );
        // observed: the six bytes at 0x807CF1A0 are all zero.
        platform::write_u8(
            this + 0x21C + slot * 0x38,
            platform::read_u8(crate::platform::rel(0x807C_F1A0) + slot),
        );
        // observed: 0x807CF230 is 0.0f.
        call_f32_u32(0x8016_80E0, platform::read_f32(crate::platform::rel(0x807C_F230)), record as u32);
        call_f32_u32(0x8016_8FE0, platform::read_f32(crate::platform::rel(0x807C_F230)), record as u32);
    }

    // observed: the "mask" node's +0x14 word has bit 8 cleared.
    let mask = abi_call2!(0x8023_B200, (model.as_mut_ptr() as *mut u32) as u32, crate::platform::rel(0x8081_6A88u32));
    if mask != 0 {
        let flags = platform::read_u32(mask as usize + 0x14);
        platform::write_u32(mask as usize + 0x14, flags & 0xFFFF_FEFF);
    }

    // unknown: 0x800F2A40 releases the animation object.
    abi_call1!(0x800F_2A40, this + 0x1A8);
    abi_call1!(0x8006_90E0, this + 0x188);
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(0x8081_6A90u32), // observed: "character_SV"
        crate::platform::rel(0x8081_6AA0u32), // observed: "g3d/model.brres"
        crate::platform::rel(0x8081_6A90u32),
        1
    );
}

/// Closes the animation object, then tells `0x800F6920` the actor is finished.
///
/// # Original
/// - Ghidra: `FUN_8076d620` at `0x8076D620` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076d620_FUN_8076d620.c`
/// - Raw words: `lwz r12,0x1a8(r3)`, `lwz r12,0x14(r12)`, `addi r3,r3,0x1a8`,
///   `bcctr`; then `mr r3,r31`, `li r4,1`, `bl 0x800F6920`, `li r3,1`.
/// - Neighbour: the already-translated [`fn_8076d680`], the `koopaJr` loader.
///
/// # Arguments
/// * `this` - the ship actor; animation object at `+0x1A8`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Runs virtual slot `+0x14` of the `+0x1A8` object with `this + 0x1A8`, then
/// `0x800F6920(this, 1)`.
///
/// # Safety
/// `this` must be live and `+0x1A8` must hold a valid vtable pointer.
///
/// # Confidence
/// high - the vtable fetch, slot `0x14` and the reversed call order (virtual
/// first, `0x800F6920` second) are explicit; it is the mirror of [`fn_8076ec00`].
pub unsafe fn fn_8076d620(this: usize) -> u32 {
    vmethod0(this + 0x1A8, 0x14);
    abi_call2!(0x800F_6920, this, 1);
    1
}

/// Scans the actor registry for the first entry of one 4-bit kind.
///
/// # Original
/// - Ghidra: `FUN_8076e660` at `0x8076E660` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076e660_FUN_8076e660.c`
/// - Raw words: `li r3,0x284` + `li r4,0` before the first call,
///   `mr r4,r3` after each `bl 0x80162D50`, `lwz r0,0x4(r3)`,
///   `rlwinm r0,r0,0,28,31` (the `& 0xF`), `cmp cr0,r31,r0` + `bc 4,2` looping
///   with `r4` holding the previous result, `mr r3,r4` at the exit.
///
/// # Arguments
/// * `kind` - the 4-bit kind to match against `(record + 4) & 0xF`.
///
/// # Returns
/// The matching record pointer, or `0` when the list is exhausted.
///
/// # Side effects
/// Walks the `0x284`-pool list through `0x8016_2D50(size, previous)`.
///
/// # Safety
/// The registry must be initialised; every returned record must be readable.
///
/// # Confidence
/// high - the pool id `0x284`, the `& 0xF` mask and the carry of the previous
/// record into `r4` are literal. The existing [`fn_80770c50`] doc already calls
/// this the spawn-by-type factory.
pub unsafe fn fn_8076e660(kind: u32) -> u32 {
    let mut previous = 0u32;
    loop {
        let found = abi_call2!(0x8016_2D50, 0x284, previous);
        if found == 0 {
            return 0;
        }
        previous = found;
        if (platform::read_u32(found as usize + 4) & 0xF) == kind {
            return found;
        }
    }
}

/// Applies the model's halfword source angles and copies the transform to the
/// `+0x1A8` animation object.
///
/// Builds three two-halfword vectors from `+0x100`, `+0x102`, `+0x104`, applies
/// them through `0x8016EF50`, then copies the matrix at `+0x7C` and the colour
/// at `+0xDC` to the animation object.
///
/// # Original
/// - Ghidra: `FUN_8076d7f0` at `0x8076D7F0` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/8076d7f0_FUN_8076d7f0.c`
/// - Raw words: `lfs r1,0xac` / `lfs r2,0xb0` / `lfs r3,0xb4` are the three
///   float arguments lost by Ghidra before `addi r3,r3,124` and
///   `bl 0x801c0bd0`; the three `lha` + `sth` + `lhz` + `sth` pairs place
///   `+0x100`/`+0x102`/`+0x104` into the `r1+8`/`r1+0xC`/`r1+0x10` slots;
///   `addi r3,r31,424` is `+0x1A8`.
///
/// # Arguments
/// * `this` - actor with the position `+0xAC..+0xB4`, the matrix `+0x7C`,
///   the source angles `+0x100..+0x104`, the colour `+0xDC` and the
///   animation object `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801C0BD0`, `0x8016EF50`, `0x8016A170`, `0x8016A150` and
/// `0x8016A1A0`.
///
/// # Safety
/// `this` must be live and the animation object at `+0x1A8` initialised.
///
/// # Confidence
/// high - identical shape to the translated `fn_8075aa50`, with every offset
/// read out of the raw words; only the engine role of `0x8016EF50` is
/// unnamed.
pub unsafe fn fn_8076d7f0(this: usize) {
    let source_x = platform::read_u16(this + 0x100);
    let source_y = platform::read_u16(this + 0x102);
    let source_z = platform::read_u16(this + 0x104);

    // observed: the three float locals in the C body are the position
    // arguments of 0x801C0BD0; Ghidra printed only the matrix pointer.
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
        (this + 0x7C) as u32,
    );

    // observed: each local is a two-halfword slot; the C sets only element 0.
    let mut x = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut y = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut z = crate::platform::GuestLocal::new( [0u16; 2]);
    x[0] = source_x;
    y[0] = source_y;
    z[0] = source_z;
    abi_call4!(
        0x8016_EF50,
        this + 0x7C,
        x.as_mut_ptr() as u32,
        y.as_mut_ptr() as u32,
        z.as_mut_ptr() as u32
    );

    abi_call2!(0x8016_A170, this + 0x1A8, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x1A8, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x1A8, 0);
}

/// Re-points one of the six animation bindings when the selected index changes.
///
/// # Original
/// - Ghidra: `FUN_8076e490` at `0x8076E490` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8076e490_FUN_8076e490.c`
///
/// # Arguments
/// * `this` - actor; current binding index at `+0x354`, resource at `+0x1A4`,
///   animation holder at `+0x1A8`, six bindings at `+0x1E8` stride `0x38`.
/// * `index` - binding index `0..5` (also indexes the `0x80816A50` and
///   `0x807CF1A0` tables).
/// * `f1` - first float forwarded to `0x80169F80`.
/// * `f2` - second float forwarded to `0x801680E0`.
/// * `f3` - third float forwarded to `0x80168FE0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds the binding and stores `index` at `+0x354` when it differs from the
/// current value.
///
/// # Safety
/// `this` must be live and `index` in `0..6`.
///
/// # Confidence
/// high - the guard, the three table reads, the `0x38` stride and the mixed
/// float/integer register use are literal.
pub unsafe fn fn_8076e490(this: usize, index: usize, f1: f32, f2: f32, f3: f32) {
    if platform::read_u32(this + 0x354) != index as u32 {
        let mut binding = crate::platform::GuestLocal::new( [0u32; 4]);
        binding[0] = abi_call2!(
            0x8023_A0B0,
            this + 0x1A4,
            platform::read_u32(crate::platform::rel(0x8081_6A50) + index * 4)
        );
        let slot = this + index * 0x38 + 0x1E8;
        abi_call4!(
            0x8016_51F0,
            slot,
            this + 0x1A8,
            binding.as_mut_ptr() as u32,
            platform::read_u32(crate::platform::rel(0x807C_F1A0) + index * 4)
        );
        call_f32_u32x2(0x8016_9F80, f1, (this + 0x1A8) as u32, slot as u32);
        call_f32_u32(0x8016_80E0, f2, slot as u32);
        call_f32_u32(0x8016_8FE0, f3, slot as u32);
        platform::write_u32(this + 0x354, index as u32);
    }
}
