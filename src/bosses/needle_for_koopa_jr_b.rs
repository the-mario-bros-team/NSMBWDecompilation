//! `daNeedleForKoopaJrB_c`: 15 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DBaseActor, DaNeedleForKoopaJrB};
use crate::game::bases::*;


/// Loads `g3d/boss_koopaJr_toge.brres` and four copies of its pane.
///
/// # Original
/// `FUN_806FFDB0`, `0x806FFDB0`, 268 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ffdb0_FUN_806ffdb0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - Koopa Jr spike actor; accessor `+0x524`, resource `+0x540`,
///   four part objects at `+0x544` (stride `0x40`), animation `+0x8C4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES, binds the same `boss_koopaJr_toge` pane to four 0x40-byte
/// parts, then attaches the named animation to the model.
///
/// # Safety
/// `actor` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - the loop geometry and the animation binding are explicit.
pub unsafe fn load_needle_model_806ffdb0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaNeedleForKoopaJrB::OFFSET_ALLOCATOR_524,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_3A5Cu32),
        crate::platform::rel(0x8080_3A40u32)
    );
    DaNeedleForKoopaJrB::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaNeedleForKoopaJrB::OFFSET_RES_FILE, crate::platform::rel(0x8080_3A5Cu32));
    let mut part = actor + DaNeedleForKoopaJrB::OFFSET_UNK_544;
    let mut index = 0usize;
    loop {
        let mut model_binding = crate::platform::GuestLocal::new( [model]);
        abi_call6!(
            0x8016_9D90,
            part,
            model_binding.as_mut_ptr() as u32,
            actor + DaNeedleForKoopaJrB::OFFSET_ALLOCATOR_524,
            0x20,
            1,
            0
        );
        abi_call1!(0x8006_4BF0, part);
        index += 1;
        part += 0x40;
        if index >= 4 {
            break;
        }
    }

    let animation = abi_call2!(0x8023_A190, actor + DaNeedleForKoopaJrB::OFFSET_RES_FILE, crate::platform::rel(0x8080_3A5Cu32));
    let mut animation_model = crate::platform::GuestLocal::new( [model]);
    let mut animation_source = crate::platform::GuestLocal::new( [animation]);
    abi_call6!(
        0x8016_5C30,
        actor + DaNeedleForKoopaJrB::OFFSET_MAT_CLR_ANIM,
        animation_model.as_mut_ptr() as u32,
        animation_source.as_mut_ptr() as u32,
        actor + DaNeedleForKoopaJrB::OFFSET_ALLOCATOR_524,
        0,
        1
    );
    abi_call1!(0x8006_90E0, actor + DaNeedleForKoopaJrB::OFFSET_ALLOCATOR_524);
}

// ---------------------------------------------------------------------------
// Wave 50: boat-light helper tail (0x807001C0..0x80702520)
// ---------------------------------------------------------------------------
//
// This window is the helper tail of the `0xE18`-byte boat-light actor built by
// [`da_nice_boat_c_class_init`] and loaded by [`nice_boat_load_boat_light_model`]. Its create body `0x807041B0`
// calls the palette clear `0x80701CD0` and the array reset `0x80702DF0`; the
// per-frame bodies `0x80702E40`, `0x80702EA0`, `0x807032E0`, `0x80703390` and
// `0x80703CA0`/`0x80703D70` drive the rest. Three field groups recur:
//
// * `+0x574`: an inline array of two `0xE8`-byte objects (constructor
//   [`nice_boat_construct_light_element_e8`], destructor [`nice_boat_destroy_light_element_e8`]).
// * `+0x744`: an inline array of five `0x90`-byte light objects, each preceded
//   by a three-byte colour record at `+0xA2C + index * 3` (helpers
//   [`nice_boat_set_colour_record_indices`], [`nice_boat_colour_record_in_range`], [`nice_boat_advance_colour_record`]).
// * `+0xA14`: a palette block: four float colour words at `+0x00`, a fade
//   speed at `+0x0C`, four flags at `+0x10..+0x13` and current/previous palette
//   indices at `+0x14`/`+0x15` (helpers [`nice_boat_init_palette`]..[`nice_boat_play_previous_palette_sound`]).
// * `+0xDAC`: four two-byte player switch records (helpers
//   [`nice_boat_start_switch_sound`]/[`nice_boat_stop_switch_sound`]/[`nice_boat_debounce_switch_record`]).
//
// The NW4R member types embedded in these objects are not in the REL, so the
// bodies keep the literal offsets and leave the type names `// unknown:`.

/// Runs the `+0x14` virtual method of four embedded `0x40`-byte members.
///
/// # Original
/// - Ghidra: `FUN_807001c0` at `0x807001C0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807001c0_FUN_807001c0.c`
///
/// # Arguments
/// * `owner` - object whose four members start at `+0x544`.
///
/// # Returns
/// Always 1 (a success flag for the caller).
///
/// # Side effects
/// Four indirect calls through each member's own vtable.
///
/// # Safety
/// `owner` must be live and every member's vtable must hold a valid `+0x14`
/// slot.
///
/// # Confidence
/// high - the loop bound, the `0x40` stride and the `+0x14` slot are literal.
pub unsafe fn run_member_methods_807001c0(owner: usize) -> u32 {
    let mut member = owner + DaNeedleForKoopaJrB::OFFSET_UNK_544;
    for _ in 0..4 {
        vmethod0(member, 0x14);
        member += 0x40;
    }
    1
}

/// Resets the owner's four light/resource arrays.
///
/// The body locks a scene context, clears the object at `+0x8C4`, then walks
/// four entries of the three arrays at `+0x8FC`, `+0x192C` and `+0x295C` in
/// lock-step. The third array is reset from the second entry onwards, which
/// matches the "first light is the sun, the rest are extras" pattern in the
/// neighbouring frame code.
///
/// # Original
/// - Ghidra: `FUN_80700820` at `0x80700820` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700820_FUN_80700820.c`
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`). The prologue `bl` returns no
///   value; `mr r27,r3` and `addi r3,r3,0x148` right after it consume the
///   incoming owner, and the epilogue `bl` passes nothing (`void` routine).
///
/// # Arguments
/// - `owner`: the boat-light owner, incoming `r3`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls one reset on `+0x8C4` and up to three vtable resets per iteration.
///
/// # Safety
/// `owner` must be a live boat-light owner.
///
/// # Confidence
/// high - every offset, stride and call is literal.
pub unsafe fn da_needle_for_koopa_jr_b_initialize_state_die(owner: usize) {
    abi_call1!(0x8008_C380, owner + DActor::OFFSET_CC);

    let mut sun = owner + DaNeedleForKoopaJrB::OFFSET_UNK_8FC;
    let mut lights = owner + DaNeedleForKoopaJrB::OFFSET_UNK_192C;
    let mut extras = owner + DaNeedleForKoopaJrB::OFFSET_UNK_295C;
    for index in 0..4 {
        abi_call2!(0x8016_6110, owner + DaNeedleForKoopaJrB::OFFSET_MAT_CLR_ANIM, 0);
        vmethod0(sun, 0x10);
        vmethod0(lights, 0x10);
        if index > 0 {
            vmethod0(extras, 0x10);
        }
        sun += 0x128;
        lights += 0x128;
        extras += 0x128;
    }
}

/// Constructs the `0x398C`-byte actor with four inline arrays.
///
/// Runs the base constructor, installs vtable `0x80803AC0`, constructs the
/// member at `+0x524`, builds a fourteen-element array of 64-byte records at
/// `+0x544`, installs the two-step sub-object vtable at `+0x8C4`
/// (`0x803295D8` then `0x80329518`), constructs the embedded object at
/// `+0x8D0`, and builds three fourteen-element arrays of 296-byte records at
/// `+0x8FC`, `+0x192C` and `+0x295C`. `+0x8EC` is cleared between the first and
/// second of those three constructions.
///
/// # Original
/// - Ghidra: `FUN_806ffb50` at `0x806FFB50` (256 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ffb50_FUN_806ffb50.c`
///
/// # Arguments
/// * `this` - storage for the actor, already allocated by the caller.
///
/// # Returns
/// `this`, as the constructor's chained result.
///
/// # Side effects
/// Seven constructor calls plus four `__construct_array` calls
/// (`0x802DC9A0(ptr, ctor, dtor, size, count)`).
///
/// # Safety
/// `this` must be writable for at least `0x398C` bytes and the constructors
/// must accept a fresh object.
///
/// # Confidence
/// high - every vtable, size, count and store is literal; the layout
/// `0x544..0x8C4`, `0x8FC..0x192C`, `0x192C..0x295C`, `0x295C..0x398C` is
/// exactly `count * size`.
pub unsafe fn da_needle_for_koopa_jr_b_da_needle_for_koopa_jr_b_c(this: usize) -> usize {
    abi_call1!(0x8009_4E80, this);
    platform::write_u32(this + DActor::OFFSET_VPTR, crate::platform::rel(0x8080_3AC0));
    abi_call1!(0x8006_9020, this + DaNeedleForKoopaJrB::OFFSET_ALLOCATOR_524);

    DaNeedleForKoopaJrB::at(this).set_res_file(0);
    abi_call5!(
        0x802D_C9A0,
        this + DaNeedleForKoopaJrB::OFFSET_UNK_544,
        0x8016_9CD0,
        0x8016_9D20,
        0x40u32,
        0x0Eu32
    );

    DaNeedleForKoopaJrB::at(this).set_unk_8c8(0);
    DaNeedleForKoopaJrB::at(this).set_mat_clr_anim(0x8032_95D8);
    DaNeedleForKoopaJrB::at(this).set_unk_8cc(0);
    abi_call1!(0x8016_A5E0, this + DaNeedleForKoopaJrB::OFFSET_ALLOCATOR_8D0);
    DaNeedleForKoopaJrB::at(this).set_mat_clr_anim(0x8032_9518);

    DaNeedleForKoopaJrB::at(this).set_unk_8ec(0);
    abi_call5!(
        0x802D_C9A0,
        this + DaNeedleForKoopaJrB::OFFSET_UNK_8FC,
        crate::platform::rel(0x8065_BF50u32),
        crate::platform::rel(0x8065_7200u32),
        0x128u32,
        0x0Eu32
    );
    abi_call5!(
        0x802D_C9A0,
        this + DaNeedleForKoopaJrB::OFFSET_UNK_192C,
        crate::platform::rel(0x8065_BF50u32),
        crate::platform::rel(0x8065_7200u32),
        0x128u32,
        0x0Eu32
    );
    abi_call5!(
        0x802D_C9A0,
        this + DaNeedleForKoopaJrB::OFFSET_UNK_295C,
        crate::platform::rel(0x8065_BF50u32),
        crate::platform::rel(0x8065_7200u32),
        0x128u32,
        0x0Eu32
    );
    this
}

/// Commits the electric-line host and re-emits the three effects on its four
/// nodes.
///
/// The per-frame companion of [`da_needle_for_koopa_jr_b_initialize_state_die`] in the same `0xE18`-byte owner:
/// it commits the host object at `+0x8C4` through its virtual `+0x14`, plays SE
/// `0x5B3` at the owner position, then rebuilds one vector per node from the
/// base position and emits `Wm_jr_electricglow` and `Wm_jr_electricspark` on all
/// four entries of the `+0x8FC`/`+0x192C` arrays and
/// `Wm_jr_electricline` on entries 1..3 of the `+0x295C` array (half a node
/// lower).
///
/// # Original
/// - Ghidra: `FUN_807005c0` at `0x807005C0` (600 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807005c0_FUN_807005c0.c`
///
/// # Arguments
/// * `this` - the owner. It is not an argument: `__savegprlr_24` preserves
///   `r3`. Position `+0xAC..+0xB4`, side byte `+0x348`, host `+0x8C4`, the
///   three `0x128`-stride arrays at `+0x8FC`/`+0x192C`/`+0x295C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Commits the host, plays one SE, and dispatches the `+0xA0` element virtual
/// twelve times.
///
/// # Safety
/// The host at `+0x8C4` and all twelve array elements must expose a valid vtable
/// with slot `+0xA0` (and `+0x14` for the host).
///
/// # Confidence
/// medium - all 150 words decoded and all six geometry constants read;
/// `0x80199390`/`0x8006A4B0` stay address-only and the host `+0x14` slot is
/// `// inferred:` from its single call site.
pub unsafe fn da_needle_for_koopa_jr_b_execute_state_idle(this: usize) {
    // 1. commit the host (no argument beyond the object itself).
    vmethod0(this + DaNeedleForKoopaJrB::OFFSET_MAT_CLR_ANIM, 0x14);

    // 2. one positional SE per frame.
    let mut sample = crate::platform::GuestLocal::new( [0u32; 2]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + DBaseActor::OFFSET_POS);
    abi_call5!(
        0x8019_9390,
        platform::read_u32(0x8042_9D60),
        0x5B3,
        platform::read_u32(this),
        sample.as_ptr() as u32,
        0
    );

    // 3. pre-computed row geometry. The `0x43300000`/`xoris 0x8000` idiom at
    // 0x80700654 is the inline literal 3.0, not a parameter.
    let base_x = DBaseActor::at(this as usize).pos().x();
    let y = DBaseActor::at(this as usize).pos().y();
    let z = DBaseActor::at(this as usize).pos().z();
    let top = platform::read_f32(crate::platform::rel(0x807C_C4D0)) + (y - platform::read_f32(crate::platform::rel(0x807C_C4D4)));
    let step = platform::read_f32(crate::platform::rel(0x807C_C4D8)) / 3.0;
    let side = DActor::at(this as usize).facing() as usize;
    let node_x = base_x
        + (platform::read_u8(0x8042_C1A0 + side) as i8 as f32)
            * platform::read_f32(crate::platform::rel(0x807C_C4AC));

    let glow = crate::platform::rel(0x8080_3A84); // "Wm_jr_electricglow"
    let spark = crate::platform::rel(0x8080_3A98); // "Wm_jr_electricspark"
    let line = crate::platform::rel(0x8080_3AAC); // "Wm_jr_electricline"

    for i in 0..4usize {
        let mut position = crate::platform::GuestLocal::new( [node_x, top + i as f32 * step, z]);
        vmethod5(
            this + DaNeedleForKoopaJrB::OFFSET_UNK_8FC + i * 0x128,
            0xA0,
            glow,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        vmethod5(
            this + DaNeedleForKoopaJrB::OFFSET_UNK_192C + i * 0x128,
            0xA0,
            spark,
            0,
            position.as_ptr() as u32,
            0,
            0,
        );
        if i > 0 {
            position[1] -= step * platform::read_f32(crate::platform::rel(0x807C_C4E0));
            vmethod5(
                this + DaNeedleForKoopaJrB::OFFSET_UNK_295C + i * 0x128,
                0xA0,
                line,
                0,
                position.as_ptr() as u32,
                0,
                0,
            );
        }
    }
}

/// Spawns the four `Wm_jr_electricstart` effects and binds the spine animation.
///
/// # Original
/// - Ghidra: `FUN_807003c0` at `0x8070_03C0` (492 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807003c0_FUN_807003c0.c`
///
/// # Arguments
/// * `this` - the `boss_koopaJr` actor; position `+0xAC..+0xB4`, character byte
///   `+0x348`, resource `+0x540`, four part objects `+0x544 + i*0x40`, part
///   buffer `+0x8C4`. Ghidra drops the `r3` parameter because it mistakes the
///   `0x802DCD6C` save helper for a call that returns it.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits four `Wm_jr_electricstart` effects spread symmetrically from
/// `y - 104.0` to `y + 104.0` (x shifted by the character byte times `13.5`),
/// with the third halfword flag set to `0x7FFF` when that byte is `1`; then
/// resolves `boss_koopaJr_toge` on `+0x540` and binds it into each of the four
/// part objects through their virtual `+0x18`.
///
/// # Safety
/// `this` must be live, the character table at `0x8042C1A0` must be filled, and
/// each `+0x544 + i*0x40` object must expose a valid vtable.
///
/// # Confidence
/// high - the `psq_st`/`psq_l` pairs at `0x807003D4..0x807003EC` and
/// `0x80700578..0x80700590` are GQR0 scalar saves of `f28`..`f31` (the `r1`
/// slots `0x50..0x88`), so no GQR model is needed. Every constant is read out
/// of the REL: `0x807CC4D0 = 8.0`, `0x807CC4D4 = 112.0`, `0x807CC4D8 = 208.0`,
/// `0x807CC4AC = 13.5`, `0x807CC4C0 = 1.0`, and the magic
/// `0x807CC4B8 = 4503601774854144.0 (2^52 + 2^31)` used with `xoris` for the
/// three integer-to-float conversions (`3`, the loop index and the character
/// byte). The strings are `0x80803A5C` = `boss_koopaJr_toge` and `0x80803A70` =
/// `Wm_jr_electricstart`.
pub unsafe fn da_needle_for_koopa_jr_b_initialize_state_idle(this: usize) {
    // observed: `li r0,3` converted with the 0x4330/`xoris` pair, clamped up to
    // 1.0 (`fcmpo` + `fmr`), then 208.0 divided by it: the 3-step spacing is
    // 208.0 / 3.0 and spans y - 104.0 .. y + 104.0.
    let steps = 3.0f32;
    let divisor = steps.max(platform::read_f32(crate::platform::rel(0x807C_C4C0)));
    let step_y = platform::read_f32(crate::platform::rel(0x807C_C4D8)) / divisor;
    let base_y = platform::read_f32(crate::platform::rel(0x807C_C4D0))
        + (DBaseActor::at(this as usize).pos().y() - platform::read_f32(crate::platform::rel(0x807C_C4D4)));

    for index in 0..4u32 {
        // observed: `lbz 0x348(r31)` then `lbzx` into the 0x8042C1A0 table and
        // `extsb`, converted with the signed magic into a single.
        let character = DActor::at(this as usize).facing();
        let lane = platform::read_u8(0x8042_C1A0 + character as usize) as i8 as f32;
        let position = crate::platform::GuestLocal::new( [
            DBaseActor::at(this as usize).pos().x() + lane * platform::read_f32(crate::platform::rel(0x807C_C4AC)),
            base_y + step_y * index as f32,
            DBaseActor::at(this as usize).pos().z(),
        ]);
        let mut flags = crate::platform::GuestLocal::new( [0u16; 3]);
        if character == 1 {
            flags[2] = 0x7FFF;
        }
        abi_call5!(
            0x8016_C890,
            crate::platform::rel(0x8080_3A70u32), // observed: "Wm_jr_electricstart"
            0,
            position.as_ptr(),
            flags.as_mut_ptr(),
            0,
        );
    }

    let animation = abi_call2!(
        0x8023_A190,
        this + DaNeedleForKoopaJrB::OFFSET_RES_FILE,
        crate::platform::rel(0x8080_3A5Cu32) // observed: "boss_koopaJr_toge"
    );
    let mut handle = crate::platform::GuestLocal::new( [animation]);
    let mut object = this + DaNeedleForKoopaJrB::OFFSET_UNK_544;
    for _ in 0..4 {
        abi_call5!(
            0x8016_5FD0,
            this + DaNeedleForKoopaJrB::OFFSET_MAT_CLR_ANIM,
            object,
            handle.as_mut_ptr(),
            0,
            0,
        );
        vmethod1(object, 0x18, (this + DaNeedleForKoopaJrB::OFFSET_MAT_CLR_ANIM) as u32);
        object += 0x40;
    }
}

/// Snaps the actor's horizontal speed to its target when the per-player sign
/// byte says the move is still outward.
///
/// # Original
/// - Ghidra: `FUN_80700320` at `0x80700320` (160 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700320_FUN_80700320.c`
///
/// # Arguments
/// * `this` - live object; variant byte `+0x348`, speed `+0xAC`, target `+0x8F0`,
///   actor vtable at `+0x60`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800955F0`, optionally writes `+0xAC` and dispatches virtual slot
/// `+0xD4` with the string/record at `0x8082F110`.
///
/// # Safety
/// `this` must be live and the `main.dol` byte table at `0x8042C1A0` readable.
///
/// # Confidence
/// high - the signed-byte table load, the `fmuls` product and the
/// `fcmpo`/`bc 4,1` (branch unless greater) are all literal; Ghidra's
/// `DAT_807cc4dc < X` is the same `X > 0.0` test.
pub unsafe fn da_needle_for_koopa_jr_b_execute_state_demo_awake(this: usize) {
    // observed: `0x800955F0` is the shared actor step; Ghidra loses its `this`.
    abi_call1!(0x8009_55F0, this);
    let row = DActor::at(this as usize).facing() as usize;
    // observed: 2^52 magic conversion of the signed character table byte.
    let sign = platform::read_u8(0x8042_C1A0 + row) as i8 as f32;
    let delta = DBaseActor::at(this as usize).pos().x() - DaNeedleForKoopaJrB::at(this).unk_8f0();
    if sign * delta > 0.0 {
        let target = DaNeedleForKoopaJrB::at(this).unk_8f0();
        DBaseActor::at(this as usize).pos().set_x(target);
        actor_method1(this, 0xD4, crate::platform::rel(0x8082_F110));
    }
}

/// Destroys the three `0x128`-byte actor arrays, the two 64-byte arrays and the
/// base object, optionally freeing the block.
///
/// # Original
/// - Ghidra: `FUN_806ffc50` at `0x806F_FC50` (212 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806ffc50_FUN_806ffc50.c`
///
/// # Arguments
/// * `this` - owner block, or zero.
/// * `free_flag` - when positive the block is also released.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs three 14-element `0x128`-byte array destructors through `0x8065_7200`,
/// the `+0x8C4` and `+0x524` accessors, a 14-element `0x40`-byte array through
/// `0x8016_9D20`, the base destructor `0x8009_5130`, then `0x8016_2920` when
/// `free_flag > 0`.
///
/// # Safety
/// `this` must be a live block and not freed twice.
///
/// # Confidence
/// high - every array descriptor (`0x128`×`0xE`, `0x40`×`0xE`), the two `-1`
/// sentinels and the `free_flag > 0` branch are literal.
pub unsafe fn da_needle_for_koopa_jr_b_destruct(this: usize, free_flag: i32) -> usize {
    if this != 0 {
        abi_call4!(0x802D_CA98, this + DaNeedleForKoopaJrB::OFFSET_UNK_295C, crate::platform::rel(0x8065_7200u32), 0x128, 0x0E);
        abi_call4!(0x802D_CA98, this + DaNeedleForKoopaJrB::OFFSET_UNK_192C, crate::platform::rel(0x8065_7200u32), 0x128, 0x0E);
        abi_call4!(0x802D_CA98, this + DaNeedleForKoopaJrB::OFFSET_UNK_8FC, crate::platform::rel(0x8065_7200u32), 0x128, 0x0E);
        abi_call2!(0x8016_5E70, this + DaNeedleForKoopaJrB::OFFSET_MAT_CLR_ANIM, 0xFFFF_FFFF);
        abi_call4!(0x802D_CA98, this + DaNeedleForKoopaJrB::OFFSET_UNK_544, 0x8016_9D20, 0x40, 0x0E);
        abi_call2!(0x8006_9060, this + DaNeedleForKoopaJrB::OFFSET_ALLOCATOR_524, 0xFFFF_FFFF);
        abi_call2!(0x8009_5130, this, 0);
        if free_flag > 0 {
            abi_call1!(0x8016_2920, this);
        }
    }
    this
}


/// Destroys a registered state object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80700c50` at `0x80700C50` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700c50_FUN_80700c50.c`
///
/// # Arguments
/// * `object` - state object; may be null.
/// * `free` - when positive the object's storage is released.
///
/// # Returns
/// `object`, so the caller can chain the result.
///
/// # Side effects
/// Tears the object down through `0x8015F800` and, when `free > 0`, releases
/// it through `0x802B9280`.
///
/// # Safety
/// `object` must be a live state object or null.
///
/// # Confidence
/// high - the null guard, the two calls and the signed test are literal.
pub unsafe fn destroy_state_object_80700c50(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Destroys a registered state object and optionally frees it.
///
/// Byte-identical to [`destroy_state_object_80700c50`]; the pair are two instantiations of the
/// same registered-state destructor.
///
/// # Original
/// - Ghidra: `FUN_80700cb0` at `0x80700CB0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700cb0_FUN_80700cb0.c`
///
/// # Arguments
/// * `object` - state object; may be null.
/// * `free` - when positive the object's storage is released.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Tears the object down through `0x8015F800` and optionally frees it.
///
/// # Safety
/// `object` must be a live state object or null.
///
/// # Confidence
/// high - the null guard, the two calls and the signed test are literal.
pub unsafe fn destroy_state_object_80700cb0(object: usize, free: i32) -> usize {
    if object != 0 {
        abi_call2!(0x8015_F800, object, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, object);
        }
    }
    object
}

/// Walks a `+0x30` child chain while the child's `+0x0C` virtual returns zero.
///
/// Five links are followed inline; the walk then recurses on the fifth, so the walk is
/// unbounded but each stack frame handles five levels.
///
/// # Original
/// - Ghidra: `FUN_80700df0` at `0x80700DF0` (224 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700df0_FUN_80700df0.c`
///
/// # Arguments
/// * `owner` - object whose `+0x30` word is the first child.
///
/// # Returns
/// The first child whose `+0x0C` virtual returns non-zero, or the result of
/// the recursive call when five children fail the test.
///
/// # Side effects
/// Up to five indirect calls per frame.
///
/// # Safety
/// Every visited child must be live and expose a valid `+0x0C` slot.
///
/// # Confidence
/// high - the unrolled depth, the recursion and the slot are literal.
pub unsafe fn find_chain_node_80700df0(owner: usize) -> usize {
    // observed 0x80700E04..0x80700EA8: each probe is `*(parent+0x30)` and a hit
    // returns the parent (`0x80700EB0/EB8 mr r3,r31`); after five failed probes
    // (four advances) the recursion gets the fifth probed node.
    let mut parent = owner;
    for _ in 0..5 {
        let node = ptr_at(parent + 0x30);
        if vmethod0(node, 0x0C) != 0 {
            return parent;
        }
        parent = ptr_at(parent + 0x30);
    }
    platform::in_frame(crate::platform::rel(0x8070_0DF0u32), || find_chain_node_80700df0(parent))
}

/// Compares the part after `:` of an object's name with a wanted suffix.
///
/// # Original
/// - Ghidra: `FUN_80700ed0` at `0x80700ED0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700ed0_FUN_80700ed0.c`
///
/// # Arguments
/// * `object` - object whose `+0x20` virtual returns its name string.
/// * `name` - wanted name; its `:` prefix is skipped when present.
///
/// # Returns
/// `true` when both suffixes are equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` and `name` must point to live objects/NUL-terminated strings.
///
/// # Confidence
/// medium - both `0x802E1C40` calls take `:` and return a pointer, and
/// `0x802E1AB4` compares two strings; those identities are inferred, while the
/// control flow is literal.
pub unsafe fn compare_name_suffix_80700ed0(object: usize, name: usize) -> bool {
    let mut wanted = name;
    let separator = abi_call2!(0x802E_1C40, wanted, 0x3A) as usize;
    if separator != 0 {
        wanted = separator + 1;
    }
    let own_name = vmethod0(object, 0x20) as usize;
    let own_separator = abi_call2!(0x802E_1C40, own_name, 0x3A) as usize;
    abi_call2!(0x802E_1AB4, own_separator + 1, wanted) == 0
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80700f90` at `0x80700F90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700f90_FUN_80700f90.c`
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
/// - Ghidra: `FUN_80700f90` at `0x80700F90` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700f90_FUN_80700f90.c`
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
pub unsafe fn call_interface_slot_18_80700f90(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80700fc0` at `0x80700FC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700fc0_FUN_80700fc0.c`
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
/// - Ghidra: `FUN_80700fc0` at `0x80700FC0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80700fc0_FUN_80700fc0.c`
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
pub unsafe fn call_interface_slot_24_80700fc0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Returns the class-name constant `0x80377A04` for the wire-mesh manager.
///
/// # Original
/// `FUN_806ff900`, `0x806FF900`, 12 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ff900_FUN_806ff900.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// The constant `0x80377A04`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No pointer is dereferenced.
///
/// # Confidence
/// high - the body is a single constant return.
pub unsafe fn return_data_80377a04_806ff900() -> u32 {
    0x8037_7A04
}
