//! `daWmTreasureShip_c`: 11 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Builds the `cobTreasureShip` course object in caller-provided storage.
///
/// # Original
/// - Ghidra: `FUN_80785c90` at `0x80785C90` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785c90_FUN_80785c90.c`
///
/// # Arguments
/// * `actor` - writable `cobTreasureShip` storage.
///
/// # Returns
/// `actor`, matching the C.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x80818DB8`, initialises the
/// model setup at `+0x184` and the model interface at `+0x1A0`.
///
/// # Safety
/// `actor` must provide the full object size and be suitably aligned.
///
/// # Confidence
/// high - every constant and offset is literal.
pub unsafe fn fn_80785c90(actor: usize) -> usize {
    abi_call1!(0x800F_5FD0, actor);
    platform::write_u32(actor + 0x60, crate::platform::rel(0x8081_8DB8));
    abi_call1!(0x8006_9020, actor + 0x184);
    abi_call1!(0x8016_A2F0, actor + 0x1A0);
    actor
}


/// Runs the treasure ship's per-frame model update when it is active.
///
/// # Original
/// - Ghidra: `FUN_80785e50` at `0x80785E50` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785e50_FUN_80785e50.c`
///
/// # Arguments
/// * `actor` - live treasure-ship object; active flag `+0x1AC`, model
///   interface `+0x1A0`.
///
/// # Returns
/// The constant 1.
///
/// # Side effects
/// Calls the model-interface slot at `+0x14` when `+0x1AC` is set.
///
/// # Safety
/// `actor` must be live and `+0x1A0` must hold a live interface object.
///
/// # Confidence
/// medium - the flag test and the vtable slot are literal; the export loses
/// the virtual call's arguments, so the interface object is passed as `this`.
pub unsafe fn fn_80785e50(actor: usize) -> u32 {
    if platform::read_u8(actor + 0x1AC) != 0 {
        let vtable = platform::read_u32(actor + 0x1A0) as usize;
        // inferred: the interface object at +0x1A0 is the `this` pointer that
        // Ghidra dropped from the indirect call.
        abi_call1!(platform::read_u32(vtable + 0x14) as usize, actor + 0x1A0);
    }
    1
}

/// Loads `g3d/model.brres` and binds the `cobTreasureShip` pane.
///
/// # Original
/// - Ghidra: `FUN_80785ea0` at `0x80785EA0` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785ea0_FUN_80785ea0.c`
///
/// # Arguments
/// * `actor` - object built by [`fn_80785c90`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens/closes the archive, stores the resource at `+0x1A0`, binds the pane
/// and starts the model animation.
///
/// # Safety
/// `actor` must be live with `+0x184`/`+0x1A0` initialised.
///
/// # Confidence
/// high - both resource strings and every offset are literal.
pub unsafe fn fn_80785ea0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x184,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let mut resource = crate::platform::GuestLocal::new( abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8081_8D98u32), // observed: "g3d/model.brres"
        crate::platform::rel(0x8081_8DA8u32)  // observed: "cobTreasureShip"
    ));
    let pane = abi_call2!(
        0x8023_9E30,
        (resource.as_mut_ptr() as *mut u32) as u32,
        crate::platform::rel(0x8081_8DA8u32)
    );
    let mut root = crate::platform::GuestLocal::new( pane);
    abi_call6!(
        0x8016_A3A0,
        actor + 0x1A0,
        (root.as_mut_ptr() as *mut u32) as u32,
        actor + 0x184,
        0x20,
        1,
        0
    );
    abi_call1!(0x800F_2A20, actor + 0x1A0);
    abi_call1!(0x8006_90E0, actor + 0x184);
}

/// Copies the treasure-ship transform into its model object.
///
/// # Original
/// - Ghidra: `FUN_80785f50` at `0x80785F50` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80785f50_FUN_80785f50.c`
///
/// # Arguments
/// * `actor` - object whose `+0x100..+0x104` rotation is copied.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebuilds `actor + 0x7C` and calls three virtual writers on `actor + 0x1A0`.
///
/// # Safety
/// `actor` must be live and its `+0x1A0` model interface must be initialised.
///
/// # Confidence
/// medium - the rotation copies are literal; the `0x8016xxxx` callees are
/// identified by argument shape only.
pub unsafe fn fn_80785f50(actor: usize) {
    let mut rot_x = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x100));
    let mut rot_y = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x102));
    let mut rot_z = crate::platform::GuestLocal::new( platform::read_u16(actor + 0x104));
    call_f32x3_u32(
        0x801C_0BD0,
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
        (actor + 0x7C) as u32,
    );
    abi_call4!(
        0x8016_EF50,
        actor + 0x7C,
        (rot_x.as_mut_ptr() as *mut u16) as u32,
        (rot_y.as_mut_ptr() as *mut u16) as u32,
        (rot_z.as_mut_ptr() as *mut u16) as u32
    );
    abi_call2!(0x8016_A170, actor + 0x1A0, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x1A0, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x1A0, 0);
}

/// Dispatches a course-object event to the moving-platform actor's handlers.
///
/// Event `0x21` records the target object and snaps the actor to the camera;
/// event `0x22` runs the path update; event `4` either releases the actor or
/// restores its saved position. Every other event just marks the actor done.
///
/// # Original
/// - Ghidra: `FUN_80786000` at `0x80786000` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786000_FUN_80786000.c`
///
/// # Arguments
/// * `actor` - the event receiver; state at `+0x1B0`, flags `+0x1AC`/`+0x1AD`.
/// * `event` - event id; `-1` is ignored.
/// * `flag` - non-zero enables the enter-side handlers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xAC..+0x1C0`, the global course slots `+0x378`/`+0x37C` and the
/// done flag `+0x139`, and calls `0x80786170`, `0x80786290`, `0x80786330` or
/// `0x80786180`.
///
/// # Safety
/// `actor` must be live; the `0x8042A18C` scene and `0x80429F7C` course objects
/// must be initialised.
///
/// # Confidence
/// medium - every branch and constant is literal; the position call
/// `0x80100200` prints only two arguments here (the third is dropped by the
/// export) and `0x80786180` is called by address because its float-spline
/// body is deferred.
pub unsafe fn fn_80786000(actor: usize, event: i32, flag: i32) {
    if event == -1 {
        return;
    }
    if flag != 0 {
        if event == 0x21 {
            platform::write_u8(actor + 0x1AC, 1);
            platform::write_u16(actor + 0x102, 0x4000);
            let target = abi_call2!(0x8016_2D50, 0x296, 0) as usize;
            platform::write_u32(actor + 0x1C4, platform::read_u32(target + 0x1B4));
            let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
            // observed: the export shows only two arguments; the index that
            // every other caller passes is not recoverable here.
            abi_call3!(
                0x8010_0200,
                (point.as_mut_ptr() as *mut f32) as u32,
                platform::read_u32(0x8042_A18C),
                platform::read_u32(target + 0x1B4)
            );
            platform::write_u32(actor + 0x1B8, point[0].to_bits());
            platform::write_u32(actor + 0x1BC, point[1].to_bits());
            platform::write_u32(actor + 0x1C0, point[2].to_bits());
            platform::write_u32(actor + 0xAC, point[0].to_bits());
            platform::write_u32(actor + 0xB4, point[2].to_bits());
            platform::write_f32(
                actor + 0xB0,
                point[1] + platform::read_f32(crate::platform::rel(0x807C_F934)),
            );
            let course = platform::read_u32(0x8042_9F7C) as usize;
            platform::write_u32(course + 0x37C, platform::read_u32(actor + 0x1C4));
            platform::write_u32(
                course + 0x378,
                platform::read_u8(0x8042_A24E) as u32,
            );
            platform::write_u8(actor + 0x1AD, 0);
        } else if event == 0x22 {
            fn_80786170(actor);
        } else if event == 4 && platform::read_u8(actor + 0x1AD) != 0 {
            crate::platform::in_frame(crate::platform::rel(0x8078_6290u32), || fn_80786290(actor));
        }
    }
    if event == 0x22 {
        abi_call1!(crate::platform::rel(0x8078_6180), actor);
    } else if event == 4 {
        if platform::read_u8(actor + 0x1AD) == 0 {
            platform::write_u8(actor + 0x139, 1);
        } else {
            fn_80786330(actor);
        }
    } else {
        platform::write_u8(actor + 0x139, 1);
    }
}

/// Sets the moving-platform phase to 5.
///
/// # Original
/// - Ghidra: `FUN_80786170` at `0x80786170` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786170_FUN_80786170.c`
///
/// # Arguments
/// * `actor` - event receiver from [`fn_80786000`]; the export prints no
///   argument but the only caller passes the actor in `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the phase word `+0x1B0`.
///
/// # Safety
/// `actor` must be writable at `+0x1B0`.
///
/// # Confidence
/// medium - a single literal store; the argument is recovered from the caller
/// because Ghidra prints the callee as `void f(void)`.
pub unsafe fn fn_80786170(actor: usize) {
    platform::write_u32(actor + 0x1B0, 5);
}

/// Restarts the path from a new target object.
///
/// Looks up a position with `0x80772BD0`, stores it at `+0x1B4..+0x1C0`, and
/// publishes it into the global course object for the next frame.
///
/// # Original
/// - Ghidra: `FUN_80786290` at `0x80786290` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786290_FUN_80786290.c`
///
/// # Arguments
/// * `actor` - event receiver; target handle `+0x1C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1B4..+0x1C0`, resets the phase `+0x1B0`, and writes the course
/// slots `+0x378`/`+0x37C` of `0x80429F7C`.
///
/// # Safety
/// The scene `0x8042A18C` and course `0x80429F7C` globals must be live.
///
/// # Confidence
/// medium - all offsets and the call order are literal; `0x80772BD0` is
/// identified as a position lookup by its arguments and result use.
pub unsafe fn fn_80786290(actor: usize) {
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let course = platform::read_u32(0x8042_9F7C) as usize;
    let target = abi_call3!(crate::platform::rel(0x8077_2BD0), scene, 0, platform::read_u32(actor + 0x1C4));
    platform::write_u32(actor + 0x1B4, target);
    let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
    abi_call3!(
        0x8010_0200,
        (point.as_mut_ptr() as *mut f32) as u32,
        scene,
        target
    );
    platform::write_u32(actor + 0x1B8, point[0].to_bits());
    platform::write_u32(actor + 0x1BC, point[1].to_bits());
    platform::write_u32(actor + 0x1C0, point[2].to_bits());
    platform::write_u32(course + 0x37C, platform::read_u32(actor + 0x1B4));
    platform::write_u32(course + 0x378, platform::read_u8(0x8042_A24E) as u32);
    platform::write_u32(actor + 0x1B0, 0);
}

/// Restores the saved position and marks the platform done.
///
/// # Original
/// - Ghidra: `FUN_80786330` at `0x80786330` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786330_FUN_80786330.c`
///
/// # Arguments
/// * `actor` - event receiver.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `+0x1B4` into `+0x1C4` and `+0x1B8..+0x1C0` into `+0xAC..+0xB4`,
/// then sets the done flag `+0x139`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - five literal copies and one flag store.
pub unsafe fn fn_80786330(actor: usize) {
    platform::write_u32(actor + 0x1C4, platform::read_u32(actor + 0x1B4));
    platform::write_u32(actor + 0xAC, platform::read_u32(actor + 0x1B8));
    platform::write_u32(actor + 0xB0, platform::read_u32(actor + 0x1BC));
    platform::write_u32(actor + 0xB4, platform::read_u32(actor + 0x1C0));
    platform::write_u8(actor + 0x139, 1);
}

/// Reads the object id packed into bits `16..23` of the actor flags word.
///
/// # Original
/// - Ghidra: `FUN_80786360` at `0x80786360` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786360_FUN_80786360.c`
///
/// # Arguments
/// * `actor` - object whose `+0x04` flags word is read.
///
/// # Returns
/// The id, or `0xFFFFFFFF` when the byte is `0xFF` (no target).
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be readable at `+0x04`.
///
/// # Confidence
/// high - one shift/mask and one sentinel test.
pub unsafe fn fn_80786360(actor: usize) -> u32 {
    let value = (platform::read_u32(actor + 4) >> 0x10) & 0xFF;
    if value == 0xFF {
        return 0xFFFF_FFFF;
    }
    value
}

/// Snaps the platform onto the object named by its packed id.
///
/// When [`fn_80786360`] returns a real id the actor is marked active, moved to
/// that object's position (raised by `0x807CF948`) and remembers the handle at
/// `+0x1C4`; otherwise the active flags are cleared. Either way the rotation
/// word, previous position and speed are reset.
///
/// # Original
/// - Ghidra: `FUN_80786380` at `0x80786380` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786380_FUN_80786380.c`
///
/// # Arguments
/// * `actor` - event receiver.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x1AC..+0x1AD`, `+0xAC..+0xB4`, `+0x128..+0x134`, `+0x1C4` and the
/// rotation word `+0x102`.
///
/// # Safety
/// The scene `0x8042A18C` must hold a live object.
///
/// # Confidence
/// medium - every offset and call is literal; the first `0x80786360` call
/// prints with no argument and is re-issued with the actor below.
pub unsafe fn fn_80786380(actor: usize) {
    let scene = platform::read_u32(0x8042_A18C);
    let target = fn_80786360(actor);
    if target == 0xFFFF_FFFF {
        platform::write_u8(actor + 0x1AD, 0);
        platform::write_u8(actor + 0x1AC, 0);
    } else {
        platform::write_u8(actor + 0x1AD, 1);
        platform::write_u8(actor + 0x1AC, 1);
        let mut point = crate::platform::GuestLocal::new( [0.0f32; 3]);
        abi_call3!(0x8010_0200, (point.as_mut_ptr() as *mut f32) as u32, scene, target);
        platform::write_u32(actor + 0xAC, point[0].to_bits());
        platform::write_u32(actor + 0xB4, point[2].to_bits());
        platform::write_f32(
            actor + 0xB0,
            point[1] + platform::read_f32(crate::platform::rel(0x807C_F948)),
        );
        platform::write_u32(actor + 0x1C4, fn_80786360(actor));
    }
    platform::write_u16(actor + 0x102, 0x4000);
    platform::write_u32(actor + 0x128, platform::read_u32(actor + 0xAC));
    platform::write_u32(actor + 0x12C, platform::read_u32(actor + 0xB0));
    platform::write_u32(actor + 0x130, platform::read_u32(actor + 0xB4));
    platform::write_u32(actor + 0x134, platform::read_u32(crate::platform::rel(0x807C_F94C)));
}

/// Runs the three-state rail alignment machine of the `cobKoopaShip`-family
/// object.
///
/// State `5` samples the spline `0x8015F140` at `+0x1BC` towards `+0xB0` with
/// `(0.008, 5.0, 1.0)` and enters the countdown when the result is within
/// `FLT_EPSILON`; state `6` counts `+0x1C8` down and then arms the scene's
/// `+0x604`/`+0x5F4`/`+0x5F0`/`+0x624`/`+0x608` hand-over; state `7` sets
/// `+0x139` once the scene's `+0x5F4` pointer is released.
///
/// # Original
/// - Ghidra: `FUN_80786180` at `0x8078_6180` (264 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80786180_FUN_80786180.c`
/// - Raw words: `r31 = 0x807CF930` feeds `+0x8`/`+0xC`/`+0x10`/`+0x14`, i.e.
///   `0x807CF938` = 0.008, `0x807CF93C` = 5.0, `0x807CF940` = 1.0 and
///   `0x807CF944` = `FLT_EPSILON`; `bl 0x8015F140` receives `r3 = this + 0xB0`
///   and `f1 = *(this + 0x1BC)`; `4C401382` is the `cror` that folds the
///   `fabs`/`frsp` test; `lwz r6,-0x570C(r4)` is the scene `0x8042A284`.
///
/// # Arguments
/// * `this` - rail-rider object: state `+0x1B0`, spline position `+0x1BC`,
///   countdown `+0x1C8`, position `+0xAC..+0xB4`, active byte `+0x139`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May call `0x8015F140` and writes the scene hand-over words
/// `0x8042A284 + 0x5F0`, `+0x5F4`, `+0x604`, `+0x608`, `+0x624`.
///
/// # Safety
/// `this` and the scene at `0x8042A284` must be live.
///
/// # Confidence
/// high - the state ids, the four float constants, the branch polarity and all
/// six scene words are literal.
pub unsafe fn fn_80786180(this: usize) {
    let scene = platform::read_u32(0x8042_A284) as usize;

    match platform::read_i32(this + 0x1B0) {
        5 => {
            let delta = call_f32x4_u32(
                0x8015_F140,
                platform::read_f32(this + 0x1BC),
                platform::read_f32(crate::platform::rel(0x807C_F938)),
                platform::read_f32(crate::platform::rel(0x807C_F93C)),
                platform::read_f32(crate::platform::rel(0x807C_F940)),
                (this + 0xB0) as u32,
            )
            .abs();
            if delta <= platform::read_f32(crate::platform::rel(0x807C_F944)) {
                platform::write_i32(this + 0x1C8, 0x3C);
                platform::write_i32(this + 0x1B0, 6);
            }
        }
        6 => {
            if platform::read_i32(this + 0x1C8) > 0 {
                platform::write_i32(this + 0x1C8, platform::read_i32(this + 0x1C8) - 1);
            }
            if platform::read_i32(this + 0x1C8) == 0 {
                platform::write_i32(scene + 0x604, 7);
                platform::write_u32(scene + 0x5F4, (this + 0xAC) as u32);
                platform::write_u32(scene + 0x5F0, 0);
                platform::write_u8(scene + 0x624, 0);
                platform::write_u32(scene + 0x608, 0);
                platform::write_i32(this + 0x1B0, 7);
            }
        }
        7 => {
            if platform::read_u32(scene + 0x5F4) == 0 {
                platform::write_u8(this + 0x139, 1);
            }
        }
        _ => {}
    }
}
