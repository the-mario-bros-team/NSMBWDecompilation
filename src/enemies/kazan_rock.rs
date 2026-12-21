//! `daKazanRock_c`: 20 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// First execute variant: ages the rotation, walks the collision object, and
/// either starts the landing sequence or retires the actor.
///
/// # Original
/// `FUN_806b2010`, `0x806b2010`, 292 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2010_FUN_806b2010.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Adds the delta angles `+0x45C..+0x460` to `+0x100..+0x104`, steps the
/// collision object at `+0x1EC`, may call the `+0xCC` virtual with a landing
/// position (writing `+0x46C = 1`), and otherwise calls [`fn_806b1b10`] and
/// [`fn_806b1eb0`].
///
/// # Safety
/// `actor` and its `+0x1EC` collision object must be live.
///
/// # Confidence
/// high - the three angle adds, both condition tests, the search call and the
/// virtual dispatch are explicit.
pub unsafe fn fn_806b2010(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);

    let angle_x =
        (platform::read_u16(actor + 0x100) as i16).wrapping_add(
            platform::read_u16(actor + 0x45C) as i16,
        );
    let angle_y =
        (platform::read_u16(actor + 0x102) as i16).wrapping_add(
            platform::read_u16(actor + 0x45E) as i16,
        );
    let angle_z =
        (platform::read_u16(actor + 0x104) as i16).wrapping_add(
            platform::read_u16(actor + 0x460) as i16,
        );
    platform::write_u16(actor + 0x100, angle_x as u16);
    platform::write_u16(actor + 0x102, angle_y as u16);
    platform::write_u16(actor + 0x104, angle_z as u16);

    abi_call1!(0x8007_2BC0, actor + 0x1EC);
    let blocked = abi_call1!(0x8007_0CB0, actor + 0x1EC);
    if blocked == 0 && (platform::read_u32(actor + 0x274) & 0x40_0000) == 0 {
        if platform::read_u32(actor + 0x46C) == 0 {
            let mut landing_y = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x807C_A94C)));
            let result = call_f32x2_u32x2(
                0x8007_5270,
                platform::read_f32(actor + 0xAC),
                platform::read_f32(actor + 0xB0) - platform::read_f32(crate::platform::rel(0x807C_A960)),
                platform::read_u8(actor + 0x38F) as u32,
                ((landing_y.as_mut_ptr() as *mut f32)) as u32,
            );
            if result == 3 {
                let mut target = crate::platform::GuestLocal::new( [
                    platform::read_u32(actor + 0xAC),
                    landing_y.to_bits(),
                    platform::read_u32(crate::platform::rel(0x807C_A964)),
                ]);
                let vtable = platform::read_u32(actor + 0x60) as usize;
                let function = platform::read_u32(vtable + 0xCC) as usize;
                call_f32_u32x2(
                    function,
                    platform::read_f32(crate::platform::rel(0x807C_A968)),
                    actor as u32,
                    target.as_mut_ptr() as u32,
                );
                platform::write_u32(actor + 0x46C, 1);
            }
        }
    } else {
        platform::in_frame(crate::platform::rel(0x806B_1B10u32), || fn_806b1b10(actor));
        platform::in_frame(crate::platform::rel(0x806B_1EB0u32), || fn_806b1eb0(actor));
    }
}

/// Second execute variant: same as [`fn_806b2010`] with different thresholds.
///
/// Differs only in the landing offset (`0x807CA940` instead of `0x807CA960`)
/// and the virtual weight (`0x807CA938` instead of `0x807CA968`), and in that
/// the `+0x40_0000` flag test gates a nested `else` branch.
///
/// # Original
/// `FUN_806b2230`, `0x806b2230`, 320 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2230_FUN_806b2230.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`fn_806b2010`].
///
/// # Safety
/// Same as [`fn_806b2010`].
///
/// # Confidence
/// high - the body is the sibling of `0x806B2010`; both differing constants
/// and the extra flag test are explicit.
pub unsafe fn fn_806b2230(actor: usize) {
    platform::call1(0x8006_CD40, actor as u32);

    let angle_x =
        (platform::read_u16(actor + 0x100) as i16).wrapping_add(
            platform::read_u16(actor + 0x45C) as i16,
        );
    let angle_y =
        (platform::read_u16(actor + 0x102) as i16).wrapping_add(
            platform::read_u16(actor + 0x45E) as i16,
        );
    let angle_z =
        (platform::read_u16(actor + 0x104) as i16).wrapping_add(
            platform::read_u16(actor + 0x460) as i16,
        );
    platform::write_u16(actor + 0x100, angle_x as u16);
    platform::write_u16(actor + 0x102, angle_y as u16);
    platform::write_u16(actor + 0x104, angle_z as u16);

    abi_call1!(0x8007_2BC0, actor + 0x1EC);
    let blocked = abi_call1!(0x8007_0CB0, actor + 0x1EC);
    if blocked == 0 && (platform::read_u32(actor + 0x274) & 0x40_0000) == 0 {
        if platform::read_u32(actor + 0x46C) == 0 {
            let mut landing_y = crate::platform::GuestLocal::new( platform::read_f32(crate::platform::rel(0x807C_A94C)));
            let result = call_f32x2_u32x2(
                0x8007_5270,
                platform::read_f32(actor + 0xAC),
                platform::read_f32(actor + 0xB0) - platform::read_f32(crate::platform::rel(0x807C_A940)),
                platform::read_u8(actor + 0x38F) as u32,
                ((landing_y.as_mut_ptr() as *mut f32)) as u32,
            );
            if result == 3 {
                let mut target = crate::platform::GuestLocal::new( [
                    platform::read_u32(actor + 0xAC),
                    landing_y.to_bits(),
                    platform::read_u32(crate::platform::rel(0x807C_A964)),
                ]);
                let vtable = platform::read_u32(actor + 0x60) as usize;
                let function = platform::read_u32(vtable + 0xCC) as usize;
                call_f32_u32x2(
                    function,
                    platform::read_f32(crate::platform::rel(0x807C_A938)),
                    actor as u32,
                    target.as_mut_ptr() as u32,
                );
                platform::write_u32(actor + 0x46C, 1);
            }
        }
    } else if (platform::read_u32(actor + 0x274) & 0x40_0000) == 0 {
        platform::in_frame(crate::platform::rel(0x806B_1B10u32), || fn_806b1b10(actor));
        platform::in_frame(crate::platform::rel(0x806B_1EB0u32), || fn_806b1eb0(actor));
    }
}


/// Registers the two `daKazanRock_c` states: `Fall` and `BigFall`.
///
/// # Original
/// `FUN_806B23F0`, `0x806B23F0`, 448 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b23f0_FUN_806b23f0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds two 0x30-byte descriptors and pushes them through [`fn_80600160`].
/// The `0x802DCD74`/`0x802DCDC0` prologue/epilogue pseudo-calls are omitted.
///
/// # Safety
/// The REL data/string blocks and the BSS descriptors must be readable and
/// writable; run once.
///
/// # Confidence
/// high - both state strings and the repeated nine-word template are explicit.
pub unsafe fn fn_806b23f0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    register_state_desc(
        crate::platform::rel(0x8082_C0C8),
        crate::platform::rel(0x807F_5210),
        crate::platform::rel(0x807F_524C),
        crate::platform::rel(0x807F_51C8),
        crate::platform::rel(0x806B_25B0),
        crate::platform::rel(0x8082_C0B8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_C108),
        crate::platform::rel(0x807F_522C),
        crate::platform::rel(0x807F_524C),
        crate::platform::rel(0x807F_51EC),
        crate::platform::rel(0x806B_25B0),
        crate::platform::rel(0x8082_C0F8),
    );
}

/// Allocates `0x480` bytes and constructs an actor with an accessor, a model
/// holder and one helper pair.
///
/// # Original
/// `FUN_806B1500`, `0x806b1500`, 152 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1500_FUN_806b1500.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Runs the base constructor `0x80066FC0`, writes the vtable `0x807F50E8` at
/// `+0x60`, initialises the accessor `+0x3D0`, clears `+0x3EC`, builds the
/// model holder `+0x3F0`, and creates the helper pair `+0x430`/`+0x43C`.
///
/// # Safety
/// The allocator, base constructor and helpers must be ready.
///
/// # Confidence
/// high - every call and field offset is explicit; the class name is
/// `// unknown:`.
pub unsafe fn fn_806b1500() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x480) as usize;
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + 0x60, crate::platform::rel(0x807F_50E8));
        abi_call1!(0x8006_9020, actor + 0x3D0);
        platform::write_u32(actor + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, actor + 0x3F0);
        platform::write_u32(actor + 0x430, 0x8032_95D8);
        platform::write_u32(actor + 0x434, 0);
        platform::write_u32(actor + 0x438, 0);
        abi_call1!(0x8016_A5E0, actor + 0x43C);
        platform::write_u32(actor + 0x430, 0x8032_9518);
        platform::write_u32(actor + 0x458, 0);
    }
    actor
}

/// Loads the `kazan_rock` BRRES and binds its variant model and clip.
///
/// # Original
/// `FUN_806B1730`, `0x806b1730`, 256 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1730_FUN_806b1730.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; accessor `+0x3D0`, model `+0x3F0`, clip `+0x430`,
///   variant field `+0x464`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_kazan_rock_807f50b0` from
/// `s_g3d_kazan_rock_brres_807f5098`, stores the container at `+0x3EC`,
/// selects the model pane from the table at `0x807F5080` using
/// `*(i32 *)(actor + 0x464)`, binds it with priority `0x128`, selects the
/// animation from the table at `0x807F508C`, creates the clip at `+0x430`,
/// and releases the accessor.
///
/// # Safety
/// `actor` must be a live actor and the variant field must index both pane
/// tables.
///
/// # Confidence
/// high - the resource strings, both tables and the binding offsets are
/// explicit; the variant meaning is `// inferred:`.
pub unsafe fn fn_806b1730(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_50B0u32),
        crate::platform::rel(0x807F_5098u32)
    );
    platform::write_u32(actor + 0x3EC, resource);

    let variant = platform::read_u32(actor + 0x464) as usize;
    let pane = platform::read_u32(crate::platform::rel(0x807F_5080) + variant * 4);
    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, pane);
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        actor + 0x3D0,
        0x128,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + 0x3F0);

    let animation_pane = platform::read_u32(crate::platform::rel(0x807F_508C) + variant * 4);
    let animation = abi_call2!(0x8023_A190, actor + 0x3EC, animation_pane);
    let mut clip_binding = crate::platform::GuestLocal::new( [model]);
    let mut clip_source = crate::platform::GuestLocal::new( [animation]);
    abi_call6!(
        0x8016_5C30,
        actor + 0x430,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        actor + 0x3D0,
        0,
        1
    );
    abi_call1!(0x8006_90E0, actor + 0x3D0);
}

/// Advances the actor one frame and returns `1`.
///
/// Refreshes the interface at `+0x394` (virtual `+0x10`) and the clip block at
/// `+0x430` (virtual `+0x14`), rebuilds the model transform, spawns the landing
/// dust while `+0x46C` is clear, latches the ground test into `+0x468`, plays
/// sound `0x2CC` on the first grounded frame, and calls `0x806B1AE0`.
///
/// # Original
/// `FUN_806b1830`, `0x806b1830`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1830_FUN_806b1830.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `0x480`-byte `kazan_rock` object from [`fn_806b1500`].
///
/// # Returns
/// Always `1`, matching the C's `return 1;`.
///
/// # Side effects
/// Calls four virtual slots, writes `+0x468`, queues sound `0x2CC` through
/// `0x80198C30` with the sound manager at `0x80429D60`, and calls
/// `0x806B1AE0` by address.
///
/// # Safety
/// `actor` must be live and both embedded vtables must contain the slots used
/// here.
///
/// # Confidence
/// high - every call, store and constant is explicit; `0x806B1AE0` is called
/// by address because its own decompilation ends in `halt_baddata`.
pub unsafe fn fn_806b1830(actor: usize) -> u32 {
    vmethod0(actor + 0x394, 0x10);
    vmethod0(actor + 0x430, 0x14);

    platform::in_frame(crate::platform::rel(0x806B_1970u32), || fn_806b1970(actor));

    if platform::read_u32(actor + 0x46C) == 0 {
        platform::in_frame(crate::platform::rel(0x806B_1D40u32), || fn_806b1d40(actor));
    }

    if platform::read_u32(actor + 0x468) == 0 {
        let landed = fn_806b1ab0(actor);
        platform::write_u32(actor + 0x468, landed as u32);
        if landed {
            // observed: the C sizes this scratch block as 8 bytes; the callee
            // writes the converted position consumed by the sound call.
            // The original's slots: `r1 + 8` and `r1 + 0x10`.
            let mut sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
            let position = crate::platform::GuestLocal::at_frame(0x10, [
                platform::read_f32(actor + 0xAC),
                platform::read_f32(actor + 0xB0) - platform::read_f32(actor + 0x31C),
                platform::read_f32(actor + 0xB4),
            ]);
            abi_call2!(
                0x8006_A4B0,
                sample.as_mut_ptr() as u32,
                position.as_ptr() as u32
            );
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x2CC,
                sample.as_ptr() as u32,
                0
            );
        }
    }

    // observed: the decompiler truncates 0x806B1AE0 at `halt_baddata`; the
    // call site itself is intact, so the callee stays an address.
    abi_call1!(crate::platform::rel(0x806B_1AE0), actor);
    1
}

/// Rebuilds the model transform from the actor position and rotation.
///
/// Copies the position at `+0xAC..+0xB4` and the three `s16` angles at
/// `+0x100..+0x104`, lets `0x80064AF0` adjust the pair, builds the matrix at
/// `+0x7C` with `0x801C0BD0`, applies the three rotation components, hands the
/// result to the model holder at `+0x3F0`, and snapshots it through
/// [`fn_806b1a60`].
///
/// # Original
/// `FUN_806b1970`, `0x806b1970`, 228 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1970_FUN_806b1970.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix at `+0x7C`, the model transforms at `+0x3F0`, and the
/// snapshot at `+0x470` (through [`fn_806b1a60`]).
///
/// # Safety
/// `actor` must be live; the model holder at `+0x3F0` must be initialised.
///
/// # Confidence
/// high - every call, offset and argument is explicit; the float arguments are
/// single precision even though the C prints `(double)`.
pub unsafe fn fn_806b1970(actor: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC),
        platform::read_f32(actor + 0xB0),
        platform::read_f32(actor + 0xB4),
    ]);
    let mut angles = crate::platform::GuestLocal::new( [
        platform::read_u16(actor + 0x100),
        platform::read_u16(actor + 0x102),
        platform::read_u16(actor + 0x104),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (actor + 0x7C) as u32,
    );

    // observed: each setter receives a pointer to one halfword copy.
    let mut angle_y = crate::platform::GuestLocal::new( [angles[1]]);
    abi_call2!(0x8016_EDD0, actor + 0x7C, angle_y.as_mut_ptr() as u32);
    let mut angle_x = crate::platform::GuestLocal::new( [angles[0]]);
    abi_call2!(0x8016_ECB0, actor + 0x7C, angle_x.as_mut_ptr() as u32);
    let mut angle_z = crate::platform::GuestLocal::new( [angles[2]]);
    abi_call2!(0x8016_EEF0, actor + 0x7C, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + 0x3F0, actor + 0x7C);
    abi_call2!(0x8016_A150, actor + 0x3F0, actor + 0xDC);
    abi_call2!(0x8016_A1A0, actor + 0x3F0, 0);
    platform::in_frame(crate::platform::rel(0x806B_1A60u32), || fn_806b1a60(actor));
}

/// Snapshots the current model transform into the effect position at `+0x470`.
///
/// # Original
/// `FUN_806b1a60`, `0x806b1a60`, 68 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1a60_FUN_806b1a60.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x80168180` fills a 52-byte transform block from the model holder
/// `+0x3F0`; `0x8016F130` copies its position into `+0x470`.
///
/// # Safety
/// `actor` must be live and `+0x3F0` must hold an initialised model holder.
///
/// # Confidence
/// high - the two calls, their arguments and the 52-byte scratch block are
/// explicit.
pub unsafe fn fn_806b1a60(actor: usize) {
    let mut transform = crate::platform::GuestLocal::new( [0u8; 52]);
    abi_call3!(
        0x8016_8180,
        actor + 0x3F0,
        0,
        transform.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_F130, transform.as_mut_ptr() as u32, actor + 0x470);
}

/// Tests whether the actor has reached the ground listed by the scene.
///
/// # Original
/// `FUN_806b1ab0`, `0x806b1ab0`, 44 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1ab0_FUN_806b1ab0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object; `+0xB0` is its height and `+0x31C`
///   the small threshold added to the scene ground.
///
/// # Returns
/// `true` when `height <= scene_ground + +0x31C`.
///
/// # Side effects
/// Reads the scene pointer at `0x80429E00` and the field at `+0x3C`.
///
/// # Safety
/// `actor` and the scene object must be readable.
///
/// # Confidence
/// high - the single comparison and both offsets are explicit.
pub unsafe fn fn_806b1ab0(actor: usize) -> bool {
    platform::read_f32(actor + 0xB0)
        <= platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x3C) + platform::read_f32(actor + 0x31C)
}

/// Starts the actor when it is still inactive.
///
/// Lazily initialises the two sound ids at `0x8082C138`/`0x8082C13C`, then -
/// only while the activation byte `+0xB` is clear - selects the sound from
/// `0x8082C138[+0x464]`, queues it, spawns the two dust effects, and calls
/// `0x80162510`.
///
/// # Original
/// `FUN_806b1b10`, `0x806b1b10`, 200 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1b10_FUN_806b1b10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the one-time sound table at `0x8082C138..0x8082C140`, queues a sound
/// through `0x80198C30` using the manager at `0x80429D60`, and spawns effects
/// through [`fn_806b1be0`] and [`fn_806b1c90`].
///
/// # Safety
/// `actor` must be live; `+0x464` must index the two-word sound table.
///
/// # Confidence
/// high - the lazy-init guard, the table read and the branch are explicit.
pub unsafe fn fn_806b1b10(actor: usize) {
    // observed: the table is built once, guarded by the byte at 0x8082C140.
    if platform::read_u8(crate::platform::rel(0x8082_C140)) == 0 {
        platform::write_u32(crate::platform::rel(0x8082_C138), 0x2CA);
        platform::write_u32(crate::platform::rel(0x8082_C13C), 0x2CB);
        platform::write_u8(crate::platform::rel(0x8082_C140), 1);
    }

    if platform::read_u8(actor + 0xB) == 0 {
        let variant = platform::read_u32(actor + 0x464) as usize;
        let sound = platform::read_u32(crate::platform::rel(0x8082_C138) + variant * 4);
        let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, actor + 0xAC);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            sound,
            sample.as_ptr() as u32,
            0
        );
        platform::in_frame(crate::platform::rel(0x806B_1BE0u32), || fn_806b1be0(actor));
        platform::in_frame(crate::platform::rel(0x806B_1C90u32), || fn_806b1c90(actor));
        abi_call1!(0x8016_2510, actor);
    }
}

/// Spawns the landing dust cloud selected by the variant field `+0x464`.
///
/// # Original
/// `FUN_806b1be0`, `0x806b1be0`, 168 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1be0_FUN_806b1be0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls effect spawner `0x80092830` with the manager at `0x80429EE8`, a
/// 6-float parameter block (position plus size) and effect id `4` or `5`.
///
/// # Safety
/// `actor` and the effect manager must be live.
///
/// # Confidence
/// high - every constant and the two variant branches are explicit; the
/// 6-float block is reconstructed from the contiguous stack locals.
pub unsafe fn fn_806b1be0(actor: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_A94C));
    let (effect, height) = if platform::read_u32(actor + 0x464) == 0 {
        (4u32, platform::read_f32(crate::platform::rel(0x807C_A930)))
    } else {
        (5u32, platform::read_f32(crate::platform::rel(0x807C_A934)))
    };

    // observed: locals -0x18..-0x4 form one 24-byte block; `&local_18` is the
    // only pointer passed, so the callee reads position and size together.
    let mut parameters = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0xAC) + zero,
        platform::read_f32(actor + 0xB0) + height,
        platform::read_f32(actor + 0xB4) + zero,
        zero,
        height,
        zero,
    ]);
    abi_call4!(
        0x8009_2830,
        platform::read_u32(0x8042_9EE8),
        parameters.as_mut_ptr() as u32,
        effect,
        0xFFFF_FFFF
    );
}

/// Spawns the two box-smoke effects at the model position.
///
/// # Original
/// `FUN_806b1c90`, `0x806b1c90`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1c90_FUN_806b1c90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits `Wm_ob_cmnboxsmoke` (`0x807F50BC`) and `Wm_ob_cmnboxgrain`
/// (`0x807F50D0`) through `0x8016C890`, using the position from `+0x470` and
/// per-variant scale words from the tables at `0x807CA950`/`0x807CA958`.
///
/// # Safety
/// `actor` must be live and `+0x464` must index both tables.
///
/// # Confidence
/// high - both strings, both table reads and the vector order are explicit.
pub unsafe fn fn_806b1c90(actor: usize) {
    let variant = platform::read_u32(actor + 0x464) as usize;
    // observed: the C stores x, z, then y+0x807CA948 into the vector.
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0x470),
        platform::read_f32(actor + 0x474),
        platform::read_f32(crate::platform::rel(0x807C_A948)) + platform::read_f32(actor + 0xB4),
    ]);
    let smoke_scale = platform::read_u32(crate::platform::rel(0x807C_A950) + variant * 4);
    let mut smoke = crate::platform::GuestLocal::new( [smoke_scale; 3]);
    let grain_scale = platform::read_u32(crate::platform::rel(0x807C_A958) + variant * 4);
    let mut grain = crate::platform::GuestLocal::new( [grain_scale; 3]);

    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_50BCu32),
        0,
        position.as_mut_ptr() as u32,
        0,
        smoke.as_mut_ptr() as u32
    );
    abi_call5!(
        0x8016_C890,
        crate::platform::rel(0x807F_50D0u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        grain.as_mut_ptr() as u32
    );
}

/// Starts the one-shot effect chosen by the variant field `+0x464`.
///
/// # Original
/// `FUN_806b1d40`, `0x806b1d40`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1d40_FUN_806b1d40.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80094600` when `+0x464` is zero, otherwise `0x80094630`, with a
/// three-float record built from `+0x470`, `+0x474` and `+0xB4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the branch and the record are explicit; the two callees stay
/// unresolved addresses.
pub unsafe fn fn_806b1d40(actor: usize) {
    // observed: the record order in memory is x, z, y+0x807CA948.
    let mut record = crate::platform::GuestLocal::new( [
        platform::read_f32(actor + 0x470),
        platform::read_f32(actor + 0x474),
        platform::read_f32(crate::platform::rel(0x807C_A948)) + platform::read_f32(actor + 0xB4),
    ]);
    if platform::read_u32(actor + 0x464) == 0 {
        abi_call1!(0x8009_4600, record.as_mut_ptr() as u32);
    } else {
        abi_call1!(0x8009_4630, record.as_mut_ptr() as u32);
    }
}

/// Collision callback for the actor.
///
/// Reads the other actor from `collision + 4` and its state byte `+0x38C`.
/// For states `1`/`2` it sets bit 1 of `record + 0xA1` and asks the other
/// actor's virtual `+0x3D4`; when that returns zero it dispatches virtual
/// `+0x3F4`, otherwise it starts this actor through [`fn_806b1b10`]. For any
/// state other than `3` it plays one of two collision sounds based on
/// `collision + 0x2D`.
///
/// # Original
/// `FUN_806b1da0`, `0x806b1da0`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1da0_FUN_806b1da0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `record` - this actor's collision record; `+4` is the owner object and
///   `+0xA1` its collision flags.
/// * `collision` - incoming collision record; `+4` is the other actor and
///   `+0x2D` the hit kind.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xA1`, calls two virtual slots on the other actor, may start this
/// actor, and may queue sound `0x266` or `0x269`.
///
/// # Safety
/// Both records and the other actor must be live with valid vtables.
///
/// # Confidence
/// high - both branches, the flag write and the virtual slots are explicit.
pub unsafe fn fn_806b1da0(record: usize, collision: usize) {
    let other = platform::read_u32(collision + 4) as usize;
    let owner = platform::read_u32(record + 4);
    let state = platform::read_u8(other + 0x38C);

    if state == 1 || state == 2 {
        platform::write_u8(record + 0xA1, platform::read_u8(record + 0xA1) | 2);
        let vtable = platform::read_u32(other + 0x60) as usize;
        let handled = abi_call1!(platform::read_u32(vtable + 0x3D4) as usize, other);
        if handled == 0 {
            let respond = platform::read_u32(vtable + 0x3F4) as usize;
            abi_call3!(respond, other, owner, 0);
        } else {
            platform::in_frame(crate::platform::rel(0x806B_1B10u32), || fn_806b1b10(owner as usize));
        }
    } else if state != 3 {
        let kind = platform::read_u8(collision + 0x2D);
        if kind == 1 {
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, other + 0xAC);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x266,
                sample.as_ptr() as u32,
                0
            );
        } else if kind == 2 {
            let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, other + 0xAC);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x269,
                sample.as_ptr() as u32,
                0
            );
        }
    }
}

/// Marks a hit flag on the actor that this effect is attached to.
///
/// Looks the owner up with `0x800D9900(actor + 0x2DC)`, reads its object at
/// `+4`, then switches on the object's id at `+8`: `0x23B` sets
/// `+0x135B`, `0x1EC` sets `+0x484`.
///
/// # Original
/// `FUN_806b1eb0`, `0x806b1eb0`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1eb0_FUN_806b1eb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `kazan_rock` object whose `+0x2DC` holds the lookup key.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one byte at `owner + 0x135B` or `owner + 0x484`.
///
/// # Safety
/// The lookup result, when non-zero, must be a two-level live structure.
///
/// # Confidence
/// high - the lookup chain, both ids and both stores are explicit; the ids are
/// `// unknown:` class discriminators.
pub unsafe fn fn_806b1eb0(actor: usize) {
    let holder = abi_call1!(0x800D_9900, actor + 0x2DC) as usize;
    if holder != 0 {
        let target = platform::read_u32(holder + 4) as usize;
        if target != 0 {
            let id = platform::read_u16(target + 8);
            if id == 0x23B {
                platform::write_u8(target + 0x135B, 1);
            } else if id == 0x1EC {
                platform::write_u8(target + 0x484, 1);
            }
        }
    }
}

/// Destroys the `kazan_rock` actor and optionally frees it.
///
/// Tears down the clip block at `+0x430`, the model holder at `+0x3F0`, the
/// accessor at `+0x3D0`, and the base object, in that order.
///
/// # Original
/// `FUN_806b2370`, `0x806b2370`, 128 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2370_FUN_806b2370.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object from [`fn_806b1500`], or zero.
/// * `free` - positive when the caller owns the storage and wants it released.
///
/// # Returns
/// `actor` unchanged, matching the C.
///
/// # Side effects
/// Calls `0x80165E70`, `0x80169D20`, `0x80069060`, `0x800671B0`, and
/// `0x80162920` when `free > 0`.
///
/// # Safety
/// `actor` must be null or a live object of this layout.
///
/// # Confidence
/// high - the guard, the four teardown calls and the optional free are
/// explicit.
pub unsafe fn fn_806b2370(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8016_5E70, actor + 0x430, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, actor + 0x3F0, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, actor + 0x3D0, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Destroys a registered `daKazanRock_c` state object and optionally frees it.
///
/// This is the callback that [`fn_806b23f0`] registers for
/// `StateID_Fall` and `StateID_BigFall`.
///
/// # Original
/// `FUN_806b25b0`, `0x806b25b0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b25b0_FUN_806b25b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `state` - registered state object, or zero.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `state` unchanged, matching the C.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and optionally `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live state object.
///
/// # Confidence
/// high - the body and both call sites in `fn_806b23f0` are explicit.
pub unsafe fn fn_806b25b0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Drops the actor when it is below the ground threshold at `0x80429E00`.
///
/// # Original
/// - Ghidra: `FUN_806b1ae0` at `0x806B1AE0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b1ae0_FUN_806b1ae0.c`
///
/// # Arguments
/// * `actor` - live actor whose height is `+0xB0`.
///
/// # Returns
/// The callee's value when the actor falls, otherwise `actor`.
///
/// # Side effects
/// When `+0xB0 < *(ground+0x3C) - *(ground+0x44)`, tail-calls
/// `0x80064F50(actor, 0)`.
///
/// # Safety
/// `0x80429E00` must hold the ground record and `actor` must be live.
///
/// # Confidence
/// high - the two ground loads, the `fsubs`/`fcmpo` comparison and the
/// `bclr` are literal; the export's truncation is the tail branch.
pub unsafe fn fn_806b1ae0(actor: usize) -> u32 {
    let ground = platform::read_u32(0x8042_9E00) as usize;
    let threshold = platform::read_f32(ground + 0x3C) - platform::read_f32(ground + 0x44);
    if platform::read_f32(actor + 0xB0) < threshold {
        return abi_call2!(0x8006_4F50, actor, 0);
    }
    actor as u32
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806b26d0` at `0x806B26D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b26d0_FUN_806b26d0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806b26d0` at `0x806B26D0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b26d0_FUN_806b26d0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806b26d0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806b2700` at `0x806B2700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b2700_FUN_806b2700.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806b2700` at `0x806B2700` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806b2700_FUN_806b2700.c`
///
/// # Arguments
/// * `interface` - object whose `+0x24` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x24` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn fn_806b2700(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
