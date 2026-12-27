//! daKazanRock_c: the falling rock of the kazan (volcano) set; the unit is kazan_rock.
//! Two states, Fall and BigFall, registered by kazan_rock_register_two_states_806b23f0; each has its own execute step (da_kazan_rock_execute_state_fall, da_kazan_rock_execute_state_big_fall) that rotates the rock, searches once for a landing point and sends it to the landing virtual.
//! da_kazan_rock_execute is the per-frame execute shared by both: interface and clip refresh, transform, landing dust, grounded latch, landing sound, drop check.
//! Constructor da_kazan_rock_c_class_init; model and clip setup kazan_rock_load_model_and_clip_806b1730; destructor da_kazan_rock_destruct.
//! Collision callback kazan_rock_on_collision_806b1da0 and target flag kazan_rock_try_set_flag_on_target_by_object_id_806b1eb0; ground tests is_pos_y_le_global_3c_plus_size_y_806b1ab0 and kazan_rock_call_80064f50_if_below_threshold_y_806b1ae0.
//! Start at da_kazan_rock_execute (per-frame step) and kazan_rock_play_sound_spawn_effects_and_request_delete_once_806b1b10 (activation).

#![allow(unused_imports)]

use crate::game::vslot;
use crate::game::layouts::{Tbl807CA950, Tbl807CA958, Tbl807F5080, Tbl807F508C, Tbl8082C138};
use crate::game::layouts::{DBase};
use crate::game::layouts::{DActor, DBaseActor, DCc, DaKazanRock, FBase, KazanRockGround, KazanRockHitTarget, KazanRockHolder};
use crate::platform::GuestLocal;
use crate::enemies::common_ag::{D_BASE_ACTOR_POS_MOVE, D_BC_CHECK_WATER, PSMTX_TRANS};
use crate::game::bases::*;
use crate::platform::rel;


/// Falling-state execute step: adds the angle step to the rotation, steps the collision object, and
/// then either searches for a landing point (once, while landing_done is clear) and sends it to the
/// actor's landing virtual, or, when the collision is blocked or the status bit is set, starts the
/// rock and flags its target.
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
/// position (writing `+0x46C = 1`), and otherwise calls [`kazan_rock_play_sound_spawn_effects_and_request_delete_once_806b1b10`] and
/// [`kazan_rock_try_set_flag_on_target_by_object_id_806b1eb0`].
///
/// # Safety
/// `actor` and its `+0x1EC` collision object must be live.
///
/// # Confidence
/// high - the three angle adds, both condition tests, the search call and the
/// virtual dispatch are explicit.
pub unsafe fn da_kazan_rock_execute_state_fall(actor: usize) {
    let rock = DaKazanRock::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    platform::call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let angle_x =
        (body.angle().x()).wrapping_add(
            rock.unk_45c() as i16,
        );
    let angle_y =
        (body.angle().y()).wrapping_add(
            rock.unk_45e() as i16,
        );
    let angle_z =
        (body.angle().z()).wrapping_add(
            rock.unk_460() as i16,
        );
    body.angle().set_x(angle_x as i16);
    body.angle().set_y(angle_y as i16);
    body.angle().set_z(angle_z as i16);

    abi_call1!(0x8007_2BC0, act.bc().addr as usize);
    let blocked = abi_call1!(0x8007_0CB0, act.bc().addr as usize);
    if blocked == 0 && (act.bc().unk_88() & 0x40_0000) == 0 {
        if rock.unk_46c() == 0 {
            let mut landing_y = GuestLocal::new(platform::read_f32(rel(0x807C_A94C)));
            let result = call_f32x2_u32x2(
                D_BC_CHECK_WATER,
                body.pos().x(),
                body.pos().y() - platform::read_f32(rel(0x807C_A960)),
                act.layer() as u32,
                ((landing_y.as_mut_ptr() as *mut f32)) as u32,
            );
            if result == 3 {
                let mut target = GuestLocal::new([
                    body.pos().x().to_bits(),
                    landing_y.to_bits(),
                    platform::read_u32(rel(0x807C_A964)),
                ]);
                let vtable = platform::read_u32(actor + DActor::OFFSET_VPTR) as usize;
                let function = platform::read_u32(vtable + vslot::D_ACTOR_POST_EFFECT_AND_SOUND_AT_POINT) as usize;
                call_f32_u32x2(
                    function,
                    platform::read_f32(rel(0x807C_A968)),
                    actor as u32,
                    target.as_mut_ptr() as u32,
                );
                rock.set_unk_46c(1);
            }
        }
    } else {
        platform::in_frame(rel(0x806B_1B10u32), || kazan_rock_play_sound_spawn_effects_and_request_delete_once_806b1b10(actor));
        platform::in_frame(rel(0x806B_1EB0u32), || kazan_rock_try_set_flag_on_target_by_object_id_806b1eb0(actor));
    }
}

/// Big-fall execute step: the same flow as the falling step, but the landing search uses a
/// different offset and weight, and the fallback branch only starts the rock and flags its target
/// when the status bit is clear.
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
/// Same as [`da_kazan_rock_execute_state_fall`].
///
/// # Safety
/// Same as [`da_kazan_rock_execute_state_fall`].
///
/// # Confidence
/// high - the body is the sibling of `0x806B2010`; both differing constants
/// and the extra flag test are explicit.
pub unsafe fn da_kazan_rock_execute_state_big_fall(actor: usize) {
    let rock = DaKazanRock::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    platform::call1(D_BASE_ACTOR_POS_MOVE, actor as u32);

    let angle_x =
        (body.angle().x()).wrapping_add(
            rock.unk_45c() as i16,
        );
    let angle_y =
        (body.angle().y()).wrapping_add(
            rock.unk_45e() as i16,
        );
    let angle_z =
        (body.angle().z()).wrapping_add(
            rock.unk_460() as i16,
        );
    body.angle().set_x(angle_x as i16);
    body.angle().set_y(angle_y as i16);
    body.angle().set_z(angle_z as i16);

    abi_call1!(0x8007_2BC0, act.bc().addr as usize);
    let blocked = abi_call1!(0x8007_0CB0, act.bc().addr as usize);
    if blocked == 0 && (act.bc().unk_88() & 0x40_0000) == 0 {
        if rock.unk_46c() == 0 {
            let mut landing_y = GuestLocal::new(platform::read_f32(rel(0x807C_A94C)));
            let result = call_f32x2_u32x2(
                D_BC_CHECK_WATER,
                body.pos().x(),
                body.pos().y() - platform::read_f32(rel(0x807C_A940)),
                act.layer() as u32,
                ((landing_y.as_mut_ptr() as *mut f32)) as u32,
            );
            if result == 3 {
                let mut target = GuestLocal::new([
                    body.pos().x().to_bits(),
                    landing_y.to_bits(),
                    platform::read_u32(rel(0x807C_A964)),
                ]);
                let vtable = platform::read_u32(actor + DActor::OFFSET_VPTR) as usize;
                let function = platform::read_u32(vtable + vslot::D_ACTOR_POST_EFFECT_AND_SOUND_AT_POINT) as usize;
                call_f32_u32x2(
                    function,
                    platform::read_f32(rel(0x807C_A938)),
                    actor as u32,
                    target.as_mut_ptr() as u32,
                );
                rock.set_unk_46c(1);
            }
        }
    } else if (act.bc().unk_88() & 0x40_0000) == 0 {
        platform::in_frame(rel(0x806B_1B10u32), || kazan_rock_play_sound_spawn_effects_and_request_delete_once_806b1b10(actor));
        platform::in_frame(rel(0x806B_1EB0u32), || kazan_rock_try_set_flag_on_target_by_object_id_806b1eb0(actor));
    }
}


/// Registers the rock's two states, Fall and BigFall, each with the shared state callback that
/// destroys a state object.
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
/// Builds two 0x30-byte descriptors and pushes them through [`push_registry_node_80600160`].
/// The `0x802DCD74`/`0x802DCDC0` prologue/epilogue pseudo-calls are omitted.
///
/// # Safety
/// The REL data/string blocks and the BSS descriptors must be readable and
/// writable; run once.
///
/// # Confidence
/// high - both state strings and the repeated nine-word template are explicit.
pub unsafe fn kazan_rock_register_two_states_806b23f0() {
    // observed: 0x802DCD74/0x802DCDC0 are compiler save/restore fragments.
    register_state_desc(
        rel(0x8082_C0C8),
        rel(0x807F_5210),
        rel(0x807F_524C),
        rel(0x807F_51C8),
        rel(0x806B_25B0),
        rel(0x8082_C0B8),
    );
    register_state_desc(
        rel(0x8082_C108),
        rel(0x807F_522C),
        rel(0x807F_524C),
        rel(0x807F_51EC),
        rel(0x806B_25B0),
        rel(0x8082_C0F8),
    );
}

/// Constructor: allocates the rock object, runs the base actor constructor, installs the rock's
/// vtable, sets up the accessor, clears the resource pointer, builds the model holder and the
/// helper object, and returns the new object or zero when allocation fails.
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
pub unsafe fn da_kazan_rock_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x480) as usize;
    let rock = DaKazanRock::at(actor);
    let fbase = DBase::at(actor);
    if actor != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        fbase.set_unk_60(rel(0x807F_50E8));
        abi_call1!(0x8006_9020, rock.unk_3d0_addr() as usize);
        rock.set_unk_3ec(0);
        abi_call1!(0x8016_9CD0, rock.unk_3f0_addr() as usize);
        platform::write_u32(rock.unk_430_addr() as usize, 0x8032_95D8);
        rock.set_unk_434(0);
        rock.set_unk_438(0);
        abi_call1!(0x8016_A5E0, actor + 0x43C);
        platform::write_u32(rock.unk_430_addr() as usize, 0x8032_9518);
        rock.set_unk_458(0);
    }
    actor
}

/// Loads the rock's resource file and binds its model and animation for the current variant: the
/// model goes on the model holder, the clip is created from the animation, and the accessor is
/// closed at the end.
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
pub unsafe fn kazan_rock_load_model_and_clip_806b1730(actor: usize) {
    let rock = DaKazanRock::at(actor);
    abi_call5!(
        0x8006_90C0,
        rock.unk_3d0_addr() as usize,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        rel(0x807F_50B0u32),
        rel(0x807F_5098u32)
    );
    rock.set_unk_3ec(resource);

    let variant = rock.unk_464() as usize;
    let pane = Tbl807F5080::at(rel(0x807F_5080)).arr_0(variant);
    let model = abi_call2!(0x8023_9E30, actor + 0x3EC, pane);
    let mut model_binding = GuestLocal::new([model]);
    abi_call6!(
        0x8016_9D90,
        rock.unk_3f0_addr() as usize,
        model_binding.as_mut_ptr() as u32,
        rock.unk_3d0_addr() as usize,
        0x128,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, rock.unk_3f0_addr() as usize);

    let animation_pane = Tbl807F508C::at(rel(0x807F_508C)).arr_0(variant);
    let animation = abi_call2!(0x8023_A190, actor + 0x3EC, animation_pane);
    let mut clip_binding = GuestLocal::new([model]);
    let mut clip_source = GuestLocal::new([animation]);
    abi_call6!(
        0x8016_5C30,
        rock.unk_430_addr() as usize,
        clip_binding.as_mut_ptr() as u32,
        clip_source.as_mut_ptr() as u32,
        rock.unk_3d0_addr() as usize,
        0,
        1
    );
    abi_call1!(0x8006_90E0, rock.unk_3d0_addr() as usize);
}

/// Per-frame execute shared by both states: refreshes the interface and clip, rebuilds the
/// transform, plays the variant's one-shot effect while landing_done is clear, latches the ground
/// test into grounded on the first check, plays the landing sound on the first grounded frame, and
/// runs the drop check. Always returns 1.
///
/// # Original
/// `FUN_806b1830`, `0x806b1830`, 232 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b1830_FUN_806b1830.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live `0x480`-byte `kazan_rock` object from [`da_kazan_rock_c_class_init`].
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
pub unsafe fn da_kazan_rock_execute(actor: usize) -> u32 {
    let rock = DaKazanRock::at(actor);
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    vmethod0(rock.unk_394_addr() as usize, 0x10);
    vmethod0(rock.unk_430_addr() as usize, 0x14);

    platform::in_frame(rel(0x806B_1970u32), || kazan_rock_rebuild_model_transform_806b1970(actor));

    if rock.unk_46c() == 0 {
        platform::in_frame(rel(0x806B_1D40u32), || kazan_rock_call_80094600_or_80094630_by_variant_806b1d40(actor));
    }

    if rock.unk_468() == 0 {
        let landed = is_pos_y_le_global_3c_plus_size_y_806b1ab0(actor);
        rock.set_unk_468(landed as u32);
        if landed {
            // observed: the C sizes this scratch block as 8 bytes; the callee
            // writes the converted position consumed by the sound call.
            // The original's slots: `r1 + 8` and `r1 + 0x10`.
            let mut sample = crate::platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
            let position = crate::platform::GuestLocal::at_frame(0x10, [
                body.pos().x(),
                body.pos().y() - act.visible_size().y(),
                body.pos().z(),
            ]);
            let sound = platform::read_u32(0x8042_9D60);
            abi_call2!(
                0x8006_A4B0,
                sample.as_mut_ptr() as u32,
                position.as_ptr() as u32
            );
            abi_call4!(
                0x8019_8C30,
                sound,
                0x2CC,
                sample.as_ptr() as u32,
                0
            );
        }
    }

    // observed: the decompiler truncates 0x806B1AE0 at `halt_baddata`; the
    // call site itself is intact, so the callee stays an address.
    abi_call1!(rel(0x806B_1AE0), actor);
    1
}

/// Rebuilds the model transform from the rock's position and rotation: adjusts the pair through a
/// helper, builds the transform matrix, applies the three rotation components through setters,
/// updates the model, and copies the result into the effect position.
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
/// snapshot at `+0x470` (through [`kazan_rock_copy_node_0_world_position_to_470_806b1a60`]).
///
/// # Safety
/// `actor` must be live; the model holder at `+0x3F0` must be initialised.
///
/// # Confidence
/// high - every call, offset and argument is explicit; the float arguments are
/// single precision even though the C prints `(double)`.
pub unsafe fn kazan_rock_rebuild_model_transform_806b1970(actor: usize) {
    let rock = DaKazanRock::at(actor);
    let body = DBaseActor::at(actor);
    let mut position = GuestLocal::at_frame(0x1C, [
        body.pos().x(),
        body.pos().y(),
        body.pos().z(),
    ]);
    let mut angles = GuestLocal::at_frame(0x14, [
        (body.angle().x() as u16),
        (body.angle().y() as u16),
        (body.angle().z() as u16),
    ]);

    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        angles.as_mut_ptr() as u32,
        1
    );
    call_f32x3_u32(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        body.matrix_addr(),
    );

    // observed: each setter receives a pointer to one halfword copy.
    let mut angle_y = GuestLocal::at_frame(0x10, [angles[1]]);
    abi_call2!(0x8016_EDD0, body.matrix_addr() as usize, angle_y.as_mut_ptr() as u32);
    let mut angle_x = GuestLocal::at_frame(0xC, [angles[0]]);
    abi_call2!(0x8016_ECB0, body.matrix_addr() as usize, angle_x.as_mut_ptr() as u32);
    let mut angle_z = GuestLocal::at_frame(8, [angles[2]]);
    abi_call2!(0x8016_EEF0, body.matrix_addr() as usize, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, rock.unk_3f0_addr() as usize, body.matrix_addr() as usize);
    abi_call2!(0x8016_A150, rock.unk_3f0_addr() as usize, body.scale().addr as usize);
    abi_call2!(0x8016_A1A0, rock.unk_3f0_addr() as usize, 0);
    platform::in_frame(rel(0x806B_1A60u32), || kazan_rock_copy_node_0_world_position_to_470_806b1a60(actor));
}

/// Copies the current model transform into the effect position.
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
pub unsafe fn kazan_rock_copy_node_0_world_position_to_470_806b1a60(actor: usize) {
    let rock = DaKazanRock::at(actor);
    let mut transform = GuestLocal::at_frame_unwritten(8, [0u8; 52]);
    abi_call3!(
        0x8016_8180,
        rock.unk_3f0_addr() as usize,
        0,
        transform.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_F130, transform.as_mut_ptr() as u32, actor + 0x470);
}

/// Returns whether the rock's height has reached the scene's ground height plus the rock's small
/// margin.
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
pub unsafe fn is_pos_y_le_global_3c_plus_size_y_806b1ab0(actor: usize) -> bool {
    let act = DActor::at(actor);
    let body = DBaseActor::at(actor);
    body.pos().y()
        <= platform::read_f32(platform::read_u32(0x8042_9E00) as usize + 0x3C) + act.visible_size().y()
}

/// Starts the rock once: fills the shared sound table on first use and, while the activation flag
/// is clear, plays the variant's sound at the rock's position, spawns the two landing effects, and
/// calls the activation helper on the rock.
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
/// through [`kazan_rock_create_big_block_frag_effect_by_variant_806b1be0`] and [`kazan_rock_spawn_smoke_and_grain_806b1c90`].
///
/// # Safety
/// `actor` must be live; `+0x464` must index the two-word sound table.
///
/// # Confidence
/// high - the lazy-init guard, the table read and the branch are explicit.
pub unsafe fn kazan_rock_play_sound_spawn_effects_and_request_delete_once_806b1b10(actor: usize) {
    let rock = DaKazanRock::at(actor);
    let body = DBaseActor::at(actor);
    let fbase = FBase::at(actor);
    // observed: the table is built once, guarded by the byte at 0x8082C140.
    if platform::read_u8(rel(0x8082_C140)) == 0 {
        platform::write_u32(rel(0x8082_C138), 0x2CA);
        platform::write_u32(rel(0x8082_C13C), 0x2CB);
        platform::write_u8(rel(0x8082_C140), 1);
    }

    if !fbase.delete_request() {
        let variant = rock.unk_464() as usize;
        let sound = Tbl8082C138::at(rel(0x8082_C138)).arr_0(variant);
        let mut sample = GuestLocal::new([0u32; 3]);
        abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, body.pos().addr as usize);
        abi_call4!(
            0x8019_8C30,
            platform::read_u32(0x8042_9D60),
            sound,
            sample.as_ptr() as u32,
            0
        );
        platform::in_frame(rel(0x806B_1BE0u32), || kazan_rock_create_big_block_frag_effect_by_variant_806b1be0(actor));
        platform::in_frame(rel(0x806B_1C90u32), || kazan_rock_spawn_smoke_and_grain_806b1c90(actor));
        abi_call1!(0x8016_2510, actor);
    }
}

/// Spawns the landing dust cloud at the rock's position, choosing the effect and its height from
/// the variant.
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
pub unsafe fn kazan_rock_create_big_block_frag_effect_by_variant_806b1be0(actor: usize) {
    let rock = DaKazanRock::at(actor);
    let body = DBaseActor::at(actor);
    let zero = platform::read_f32(rel(0x807C_A94C));
    let (effect, height) = if rock.unk_464() == 0 {
        (4u32, platform::read_f32(rel(0x807C_A930)))
    } else {
        (5u32, platform::read_f32(rel(0x807C_A934)))
    };

    // observed: locals -0x18..-0x4 form one 24-byte block; `&local_18` is the
    // only pointer passed, so the callee reads position and size together.
    let mut parameters = GuestLocal::new([
        body.pos().x() + zero,
        body.pos().y() + height,
        body.pos().z() + zero,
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

/// Spawns the box smoke and grain effects at the effect position, with variant-specific scales and
/// a height taken from the rock's own height.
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
pub unsafe fn kazan_rock_spawn_smoke_and_grain_806b1c90(actor: usize) {
    let rock = DaKazanRock::at(actor);
    let body = DBaseActor::at(actor);
    let variant = rock.unk_464() as usize;
    // observed: the C stores x, z, then y+0x807CA948 into the vector.
    let mut position = GuestLocal::new([
        rock.unk_470(),
        rock.unk_474(),
        platform::read_f32(rel(0x807C_A948)) + body.pos().z(),
    ]);
    let smoke_scale = Tbl807CA950::at(rel(0x807C_A950)).arr_0(variant);
    let mut smoke = GuestLocal::new([smoke_scale; 3]);
    let grain_scale = Tbl807CA958::at(rel(0x807C_A958)).arr_0(variant);
    let mut grain = GuestLocal::new([grain_scale; 3]);

    abi_call5!(
        0x8016_C890,
        rel(0x807F_50BCu32),
        0,
        position.as_mut_ptr() as u32,
        0,
        smoke.as_mut_ptr() as u32
    );
    abi_call5!(
        0x8016_C890,
        rel(0x807F_50D0u32),
        0,
        position.as_mut_ptr() as u32,
        0,
        grain.as_mut_ptr() as u32
    );
}

/// Starts the one-shot effect for the variant at the effect position: one effect for variant zero,
/// a different one otherwise.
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
pub unsafe fn kazan_rock_call_80094600_or_80094630_by_variant_806b1d40(actor: usize) {
    let rock = DaKazanRock::at(actor);
    let body = DBaseActor::at(actor);
    // observed: the record order in memory is x, z, y+0x807CA948.
    let mut record = GuestLocal::at_frame(8, [
        rock.unk_470(),
        rock.unk_474(),
        platform::read_f32(rel(0x807C_A948)) + body.pos().z(),
    ]);
    if rock.unk_464() == 0 {
        abi_call1!(0x8009_4600, record.as_mut_ptr() as u32);
    } else {
        abi_call1!(0x8009_4630, record.as_mut_ptr() as u32);
    }
}

/// Collision callback for the rock's collider: when the other object is in state 1 or 2, it marks
/// the collider as hit and asks the other object whether it handles the contact; if not, it
/// forwards the contact to the other object's second handler, and if so, it starts the rock. For
/// other states except 3 it plays one of two contact sounds chosen by the collision kind.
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
pub unsafe fn kazan_rock_on_collision_806b1da0(record: usize, collision: usize) {
    let other = DCc::at(collision).owner() as usize;
    let owner = DCc::at(record).owner();
    let state = DActor::at(other).kind();

    if state == 1 || state == 2 {
        DCc::at(record).set_unk_a1(DCc::at(record).unk_a1() | 2);
        let vtable = platform::read_u32(other + DActor::OFFSET_VPTR) as usize;
        let handled = abi_call1!(platform::read_u32(vtable + vslot::DA_PL_BASE_GET_UNK_1070) as usize, other);
        if handled == 0 {
            let respond = platform::read_u32(vtable + vslot::DA_PL_BASE_SET_DAMAGE) as usize;
            abi_call3!(respond, other, owner, 0);
        } else {
            platform::in_frame(rel(0x806B_1B10u32), || kazan_rock_play_sound_spawn_effects_and_request_delete_once_806b1b10(owner as usize));
        }
    } else if state != 3 {
        let kind = DCc::at(collision).unk_2d();
        if kind == 1 {
            let mut sample = GuestLocal::new([0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, DBaseActor::at(other).pos().addr as usize);
            abi_call4!(
                0x8019_8C30,
                platform::read_u32(0x8042_9D60),
                0x266,
                sample.as_ptr() as u32,
                0
            );
        } else if kind == 2 {
            let mut sample = GuestLocal::new([0u32; 2]);
            abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, DBaseActor::at(other).pos().addr as usize);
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

/// Looks up the record linked to the rock and, depending on the id of the object it points to, sets
/// one of two flags on that object.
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
pub unsafe fn kazan_rock_try_set_flag_on_target_by_object_id_806b1eb0(actor: usize) {
    let act = DActor::at(actor);
    let holder = abi_call1!(0x800D_9900, act.rc().addr as usize) as usize;
    if holder != 0 {
        let target = KazanRockHolder::at(holder).target_obj() as usize;
        if target != 0 {
            let id = KazanRockHitTarget::at(target).object_id();
            if id == 0x23B {
                KazanRockHitTarget::at(target).set_flag_23b(1);
            } else if id == 0x1EC {
                KazanRockHitTarget::at(target).set_flag_1ec(1);
            }
        }
    }
}

/// Destructor: tears down the clip, the model holder and the accessor, then the base object, and
/// frees the storage when asked. Returns the object.
///
/// # Original
/// `FUN_806b2370`, `0x806b2370`, 128 bytes,
/// `work/ghidra/rel-d_basesNP/export/806b2370_FUN_806b2370.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - object from [`da_kazan_rock_c_class_init`], or zero.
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
pub unsafe fn da_kazan_rock_destruct(actor: usize, free: i32) -> usize {
    let rock = DaKazanRock::at(actor);
    if actor != 0 {
        abi_call2!(0x8016_5E70, rock.unk_430_addr() as usize, 0xFFFF_FFFF);
        abi_call2!(0x8016_9D20, rock.unk_3f0_addr() as usize, 0xFFFF_FFFF);
        abi_call2!(0x8006_9060, rock.unk_3d0_addr() as usize, 0xFFFF_FFFF);
        abi_call2!(0x8006_71B0, actor, 0);
        if free > 0 {
            abi_call1!(0x8016_2920, actor);
        }
    }
    actor
}

/// Destroys a registered state object and frees it when asked.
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
/// high - the body and both call sites in `kazan_rock_register_two_states_806b23f0` are explicit.
pub unsafe fn s_f_state_virtual_id_da_kazan_rock_destruct(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(0x8015_F800, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Drops the rock when its height falls below the scene's ground height minus the drop margin, by
/// handing it to the base fall handler; otherwise returns the rock unchanged.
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
pub unsafe fn kazan_rock_call_80064f50_if_below_threshold_y_806b1ae0(actor: usize) -> u32 {
    let body = DBaseActor::at(actor);
    let ground = platform::read_u32(0x8042_9E00) as usize;
    let threshold = KazanRockGround::at(ground).ground_y() - KazanRockGround::at(ground).drop_margin();
    if body.pos().y() < threshold {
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

/// Draw entry: forwards its arguments to the interface's draw dispatch and returns the result.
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
pub unsafe fn s_f_state_id_da_kazan_rock_execute_state(interface: usize, object: u32) -> u32 {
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

/// Pre-draw entry: forwards its arguments to the interface's preDraw dispatch and returns the
/// result.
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
pub unsafe fn s_f_state_id_da_kazan_rock_finalize_state(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
