//! `daKoopaFire_c`: 17 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec806bc410Current};
use crate::game::layouts::{DActor, DActorState, DBaseActor, DaKoopaFire};
use crate::game::bases::*;


/// Turns the object toward its linked target and rebuilds its facing vector.
///
/// The object word at `+0x6D8` is resolved with `0x80162D00`; when it is null
/// the whole body is skipped and only the virtual tail call runs. Otherwise the
/// target position is read with `0x8006CED0` and the two deltas
/// `(sample[1] - [+0xB0], sample[0] - [+0xAC])` are handed to the atan-style
/// helper `0x801611C0`, which returns a signed 16-bit angle.
///
/// The stored halfword `+0x104` is first biased by `+0x4000` and then stepped
/// toward that angle with `0x8015F4F0` (target in `r4`, step `0x64` in `r5`,
/// value in place at `r3`; it returns `1` when the target is reached). The
/// stepped halfword, read through GQR3 as an unsigned sample, is scaled by
/// `0x807CACCC` (`0.00390625`) and fed to the sine/cosine pair
/// `0x80237BD0`/`0x80237C40`; their results, times the per-character factor
/// selected by `(+4 & 0xF)` from the float table at `0x807F6678`, become the
/// `+0xEC`/`+0xE8` lanes. `+0xF0` is reset to `0x807CACB0` (zero), `+0x100`
/// and `+0x102` are cleared, and `+0x104` is stored back without the bias.
/// Finally virtual slot `0xF0` of the `+0x60` table is invoked with `this`.
///
/// # Original
/// - Ghidra: `FUN_806bbb90` at `0x806B_BB90` (320 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bbb90_FUN_806bbb90.c`
///
/// # Arguments
/// * `this` - live object; vtable `+0x60`, target handle `+0x6D8`, position
///   lanes `+0xAC`/`+0xB0`, per-character index `+4`, output lanes
///   `+0xE8`/`+0xEC`/`+0xF0` and angle triple `+0x100`/`+0x102`/`+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80162D00`, `0x8006CED0`, `0x801611C0`, `0x8015F4F0`,
/// `0x80237BD0`, `0x80237C40` and virtual slot `0xF0`; writes `this + 0xE8`,
/// `+0xEC`, `+0xF0`, `+0x100`, `+0x102` and `+0x104`.
///
/// # Safety
/// `this` must be live, its `+0x60` table valid, and the `0x807F6678` table
/// readable for the nibble-selected entry (`0x807F6678 + 4 * (nibble)`).
///
/// # Confidence
/// high - every store, call and branch is literal in the raw words. The
/// `ldexpf`/`unaff_GQR0` blocks in the export are compiler-save noise and are
/// not modelled; both `psq_l` words are GQR3 (type 5) single-element reads, so
/// the dequantise is `value as u16 as f32`. `// observed:` the `extsh` at
/// `0x806B_BBFC` is `extsh r4,r3` (X-form: source in 6-10, destination in
/// 11-15, the same idiom as `0x806B_9994` and `0x8016_1364`), i.e. the
/// sign-extended `r3` angle is moved to `r4` for the step call. Which of
/// `0x80237BD0`/`0x80237C40` is sine is `// inferred:` from the sibling
/// translations [`da_wm_island_calc_sway_offset`] and [`da_wm_island_calc_bob_offset`].
pub unsafe fn da_koopa_fire_execute_state_chase(this: usize) {
    let target = abi_call1!(0x8016_2D00, DaKoopaFire::at(this).base_id());
    if target != 0 {
        // observed: 0x8006CED0 writes a three-float position; only the first
        // two lanes are read here.
        let mut sample = crate::platform::GuestLocal::new( [0f32; 3]);
        abi_call2!(0x8006_CED0, sample.as_mut_ptr() as u32, target);

        // observed: f1 = sample[1] - [+0xB0], f2 = sample[0] - [+0xAC]; the
        // sibling 0x806B9800 feeds the same (y, x) order to 0x801611C0.
        let delta_y = sample[1] - DBaseActor::at(this as usize).pos().y();
        let delta_x = sample[0] - DBaseActor::at(this as usize).pos().x();
        let aim = call_f32x2(0x8016_11C0, delta_y, delta_x) as u16 as i16;

        let mut angle = crate::platform::GuestLocal::new( (DBaseActor::at(this as usize).angle().z() as u16).wrapping_add(0x4000));
        // observed: 0x8015F4F0 reads `*(i16*)r3`, compares it with the target
        // in r4 and steps it by at most r5, writing the result in place.
        abi_call3!(
            0x8015_F4F0,
            ((angle.as_mut_ptr() as *mut u16)) as u32,
            aim as i32 as u32,
            0x64,
        );

        // observed: both psq_l reads (0x806BBC2C/0x806BBC50) load the same
        // stepped halfword; GQR3 type 5 makes it `value as u16 as f32`.
        let radians = platform::read_f32(crate::platform::rel(0x807C_ACCC)) * (*angle as f32);
        let cosine = f32_of_f32(0x8023_7C40, radians);
        let sine = f32_of_f32(0x8023_7BD0, radians);

        let scale = platform::read_f32(
            crate::platform::rel(0x807F_6678) + (platform::read_u32(this + 4) & 0xF) as usize * 4,
        );

        DBaseActor::at(this as usize).speed().set_y(scale * sine);
        DBaseActor::at(this as usize).speed().set_x(scale * cosine);
        DBaseActor::at(this as usize).speed().set_z(platform::read_f32(crate::platform::rel(0x807C_ACB0)));
        DBaseActor::at(this as usize).angle().set_x((0) as i16);
        DBaseActor::at(this as usize).angle().set_y((0) as i16);
        DBaseActor::at(this as usize).angle().set_z((angle.wrapping_sub(0x4000)) as i16);
    }

    // observed: the tail call is `(**(this+0x60+0xF0))(this)`.
    actor_method0(this, 0xF0);
}


/// Allocates and constructs the `0x718`-byte actor with vtable `0x807F66C8`.
///
/// # Original
/// `FUN_806BA9A0`, `0x806ba9a0`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/806ba9a0_FUN_806ba9a0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None. The allocator and constructors are called by absolute address.
///
/// # Returns
/// Nothing. The C prototype is `void`; the object pointer is not returned.
///
/// # Side effects
/// Allocates `0x718` bytes, runs `0x80066FC0`, installs `0x807F7D88` and then
/// `0x807F66C8` at `+0x60`, builds the `+0x3D0` accessor, the `+0x3F0` model
/// holder and two `0x802D7AA0` transform blocks at `+0x488`/`+0x5B0`, and
/// clears the state words at `+0x3EC..+0x6D4`.
///
/// # Safety
/// Requires the main.dol allocator, base constructor and subobject
/// constructors to be available.
///
/// # Confidence
/// high - every constructor call and store is explicit. The initial
/// `0x802DCD74` call is a compiler register-save thunk and is omitted.
pub unsafe fn da_koopa_fire_c_class_init() -> usize {
    let actor = abi_call1!(0x8016_28C0, 0x718) as usize;
    if actor != 0 {
        // observed: Ghidra lost the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, actor);
        platform::write_u32(actor + DaKoopaFire::OFFSET_VPTR, crate::platform::rel(0x807F_7D88));
        abi_call1!(0x8006_9020, actor + DaKoopaFire::OFFSET_ALLOCATOR_3D0);
        DaKoopaFire::at(actor).set_res_file(0);
        abi_call1!(0x8016_9CD0, actor + DaKoopaFire::OFFSET_MODEL);
        DaKoopaFire::at(actor).set_unk_430(0);
        platform::write_u32(actor + DaKoopaFire::OFFSET_TEX_SRT_ANIM, 0x8032_95D8);
        DaKoopaFire::at(actor).set_unk_438(0);
        DaKoopaFire::at(actor).set_unk_43c(0);
        abi_call1!(0x8016_A5E0, actor + DaKoopaFire::OFFSET_ALLOCATOR_440);
        platform::write_u32(actor + DaKoopaFire::OFFSET_TEX_SRT_ANIM, 0x8032_9578);
        DaKoopaFire::at(actor).set_unk_45c(0);
        DaKoopaFire::at(actor).set_unk_460(0);

        // unknown: 0x802D7AA0 is a shared transform-block constructor.
        abi_call1!(0x802D_7AA0, actor + DaKoopaFire::OFFSET_EFFECT_488);
        DaKoopaFire::at(actor).set_effect_488(0x8032_9958);
        DaKoopaFire::at(actor).set_unk_59c(0);
        DaKoopaFire::at(actor).set_unk_5a0(0);
        DaKoopaFire::at(actor).set_unk_5a4(0);
        DaKoopaFire::at(actor).set_unk_5a5(0);
        DaKoopaFire::at(actor).set_unk_5a8(0);
        DaKoopaFire::at(actor).set_unk_5ac(0);

        abi_call1!(0x802D_7AA0, actor + DaKoopaFire::OFFSET_EFFECT_5B0);
        DaKoopaFire::at(actor).set_effect_5b0(0x8032_9958);
        DaKoopaFire::at(actor).set_unk_6c4(0);
        DaKoopaFire::at(actor).set_unk_6c8(0);
        DaKoopaFire::at(actor).set_unk_6cc(0);
        DaKoopaFire::at(actor).set_unk_6cd(0);
        DaKoopaFire::at(actor).set_unk_6d0(0);
        DaKoopaFire::at(actor).set_unk_6d4(0);
        platform::write_u32(actor + DaKoopaFire::OFFSET_VPTR, crate::platform::rel(0x807F_66C8));
    }
    // observed: 0x802DCDC0 is a compiler register-restore thunk; omitted.
    actor // r3: the new actor, or 0 (`mr r3,r29`)
}

/// Loads the `boss_ef_attack` BRRES and binds the `koopa_attack` model.
///
/// # Original
/// `FUN_806BABC0`, `0x806babc0`, 304 bytes,
/// `work/ghidra/rel-d_basesNP/export/806babc0_FUN_806babc0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor; accessor `+0x3D0`, resource `+0x3EC`, model
///   `+0x3F0`, animation `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES at `0x8042A038 + 4`, resolves
/// `s_boss_ef_attack_807F6610`/`s_g3d_boss_ef_attack_brres_807F65F4`, binds
/// `s_koopa_attack_807F6620`, builds the model and animation objects, applies
/// scale `0x807CACB4`, and releases the accessor.
///
/// # Safety
/// `actor` must be live and the resource manager initialised.
///
/// # Confidence
/// high - every call, resource string and offset is explicit.
pub unsafe fn load_attack_model_806babc0(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaKoopaFire::OFFSET_ALLOCATOR_3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807F_6610u32),
        crate::platform::rel(0x807F_65F4u32)
    );
    DaKoopaFire::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaKoopaFire::OFFSET_RES_FILE, crate::platform::rel(0x807F_6620u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaKoopaFire::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaKoopaFire::OFFSET_ALLOCATOR_3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BE0, actor + DaKoopaFire::OFFSET_MODEL);

    let mut clip = crate::platform::GuestLocal::new( abi_call2!(0x8023_A270, actor + DaKoopaFire::OFFSET_RES_FILE, crate::platform::rel(0x807F_6620u32)));
    DaKoopaFire::at(actor).set_unk_430(*clip);
    let mut pair_model = crate::platform::GuestLocal::new( model);
    abi_call6!(
        0x8016_7420,
        actor + DaKoopaFire::OFFSET_TEX_SRT_ANIM,
        (pair_model.as_mut_ptr() as *mut u32) as u32,
        (clip.as_mut_ptr() as *mut u32) as u32,
        actor + DaKoopaFire::OFFSET_ALLOCATOR_3D0,
        0,
        1
    );
    let mut clip_ref = crate::platform::GuestLocal::new( [DaKoopaFire::at(actor).unk_430()]);
    abi_call5!(
        0x8016_7800,
        actor + DaKoopaFire::OFFSET_TEX_SRT_ANIM,
        actor + DaKoopaFire::OFFSET_MODEL,
        clip_ref.as_mut_ptr() as u32,
        0,
        0
    );
    abi_call3!(0x8016_7B60, actor + DaKoopaFire::OFFSET_TEX_SRT_ANIM, 0, 0);
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_ACB4)),
        (actor + DaKoopaFire::OFFSET_MODEL) as u32,
        (actor + DaKoopaFire::OFFSET_TEX_SRT_ANIM) as u32,
    );
    abi_call1!(0x8006_90E0, actor + DaKoopaFire::OFFSET_ALLOCATOR_3D0);
}

/// Advances the effect actor one frame and counts two timers.
///
/// # Original
/// `FUN_806BACF0`, `0x806bacf0`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bacf0_FUN_806bacf0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor; interface `+0x394`, counters `+0x6E0`/`+0x710`.
///
/// # Returns
/// Always `1` (the state handler's "continue" result).
///
/// # Side effects
/// Refreshes interface virtual `+0x10`, calls `0x80064F50(actor, 4)`, and
/// increments the two counters at `+0x6E0` and `+0x710`.
///
/// # Safety
/// `actor` must be live and its interface initialised.
///
/// # Confidence
/// high - the virtual slot, helper call and both increments are explicit.
pub unsafe fn advance_effect_actor_806bacf0(actor: usize) -> u32 {
    vmethod0(actor + DActorState::OFFSET_STATE_MGR, 0x10);
    abi_call2!(0x8006_4F50, actor, 4);
    DaKoopaFire::at(actor).set_unk_6e0(DaKoopaFire::at(actor).unk_6e0() + 1);
    DaKoopaFire::at(actor).set_unk_710(DaKoopaFire::at(actor).unk_710() + 1);
    1
}

/// Builds the three collision points for the effect actor.
///
/// # Original
/// `FUN_806BAED0`, `0x806baed0`, 420 bytes,
/// `work/ghidra/rel-d_basesNP/export/806baed0_FUN_806baed0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor; scale `+0xDC`/`+0xE0`, collision block `+0x1EC`,
///   point storage `+0x6E4..+0x704`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Converts the nine `main.dol` triangle coordinates at
/// `0x807F65AC..0x807F65CC` to fixed-point by the actor's X/Y scales and
/// submits the three 3-word points to `0x8006D090`.
///
/// # Safety
/// `actor` must be live and the collision block must be initialised.
///
/// # Confidence
/// high - all nine coordinates and the three pointers are explicit. The
/// `CONCAT44(0x43300000, x ^ 0x80000000) - 0x807CACC0` expression is the
/// compiler's signed-int-to-double conversion; `0x807CACB8` is `4096.0f`, so
/// each coordinate round-trips through the fixed-point scale before the actor
/// scale is applied.
pub unsafe fn build_collision_points_806baed0(actor: usize) {
    let scale = platform::read_f32(crate::platform::rel(0x807C_ACB8));
    let scale_x = DBaseActor::at(actor).scale().x();
    let scale_y = DBaseActor::at(actor).scale().y();
    let roundtrip = |value: i32| scale * ((value as f32) / scale);

    DaKoopaFire::at(actor).set_unk_6e4(platform::read_u32(crate::platform::rel(0x807F_65B8)));
    DaKoopaFire::at(actor).set_unk_6e8((roundtrip(platform::read_i32(crate::platform::rel(0x807F_65BC))) * scale_x) as i32);
    DaKoopaFire::at(actor).set_unk_6ec((roundtrip(platform::read_i32(crate::platform::rel(0x807F_65C0))) * scale_y) as i32);
    DaKoopaFire::at(actor).set_unk_6f0(platform::read_u32(crate::platform::rel(0x807F_65AC)));
    DaKoopaFire::at(actor).set_unk_6f4((roundtrip(platform::read_i32(crate::platform::rel(0x807F_65B0))) * scale_x) as i32);
    DaKoopaFire::at(actor).set_unk_6f8((roundtrip(platform::read_i32(crate::platform::rel(0x807F_65B4))) * scale_y) as i32);
    DaKoopaFire::at(actor).set_unk_6fc(platform::read_u32(crate::platform::rel(0x807F_65C4)));
    DaKoopaFire::at(actor).set_unk_700((roundtrip(platform::read_i32(crate::platform::rel(0x807F_65C8))) * scale_y) as i32);
    DaKoopaFire::at(actor).set_unk_704((roundtrip(platform::read_i32(crate::platform::rel(0x807F_65CC))) * scale_x) as i32);

    abi_call5!(
        0x8006_D090,
        actor + DActor::OFFSET_BC,
        actor,
        actor + DaKoopaFire::OFFSET_UNK_6E4,
        actor + DaKoopaFire::OFFSET_UNK_6F0,
        actor + DaKoopaFire::OFFSET_UNK_6FC
    );
}

/// Spawns the Koopa fire attack effect once per enabled frame.
///
/// # Original
/// `FUN_806BB230`, `0x806bb230`, 204 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bb230_FUN_806bb230.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - live actor; model holder `+0x3F0`, transform `+0x5B0`,
///   position `+0xDC..+0xE4`, angles `+0x100..+0x104`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x807F66C1` is set, reads the effect transform through
/// `0x800E78E0`, advances its pitch by `0x807F66C4`, and calls the `+0x5B0`
/// virtual `+0xA0` with `s_Wm_ko_fireattack_807F6630` and the three local
/// blocks.
///
/// # Safety
/// `actor` must be live and the effect manager initialised.
///
/// # Confidence
/// high - the flag, strings, stack blocks and virtual slot are explicit. The
/// 12-byte local sample is printed as an 8-byte array plus a separate `float`;
/// the Rust models the three words as one array, as the callee writes them.
pub unsafe fn spawn_attack_effect_806bb230(actor: usize) {
    if platform::read_u8(crate::platform::rel(0x807F_66C1)) != 0 {
        let mut sample = crate::platform::GuestLocal::new( [0u32; 3]);
        abi_call4!(
            0x800E_78E0,
            sample.as_mut_ptr() as u32,
            actor + DaKoopaFire::OFFSET_MODEL,
            crate::platform::rel(0x807F_6620u32),
            0x8037_7DC8
        );
        let pitch = f32::from_bits(sample[2]) + platform::read_f32(crate::platform::rel(0x807F_66C4));
        sample[2] = pitch.to_bits();

        let mut angles = crate::platform::GuestLocal::new( [0u16; 3]);
        angles[0] = DBaseActor::at(actor).angle().x() as u16;
        angles[1] = DBaseActor::at(actor).angle().y() as u16;
        angles[2] = DBaseActor::at(actor).angle().z() as u16;
        let mut position = crate::platform::GuestLocal::new( [
            DBaseActor::at(actor).scale().x().to_bits(),
            DBaseActor::at(actor).scale().y().to_bits(),
            DBaseActor::at(actor).scale().z().to_bits(),
        ]);

        let vtable = DaKoopaFire::at(actor).effect_5b0() as usize;
        let function = platform::read_u32(vtable + 0xA0) as usize;
        abi_call6!(
            function,
            (actor + DaKoopaFire::OFFSET_EFFECT_5B0) as u32,
            crate::platform::rel(0x807F_6630u32),
            0,
            sample.as_mut_ptr() as u32,
            angles.as_mut_ptr() as u32,
            position.as_mut_ptr() as u32
        );
    }
}

/// Walks up to five `+0x30` links looking for the first object whose vtable
/// slot `+0x0C` returns zero, then recurses one level further.
///
/// # Original
/// `FUN_806BC410`, `0x806bc410`, 224 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bc410_FUN_806bc410.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - head of the `+0x30` chain.
///
/// # Returns
/// The object at which the walk stopped, or the recursive result.
///
/// # Side effects
/// Calls virtual `+0x0C` on each child; the five inline steps become a bounded
/// loop plus one recursive call.
///
/// # Safety
/// Every visited object must be live and every `+0x30` child must expose the
/// same vtable shape.
///
/// # Confidence
/// high - the five unrolled checks and the recursion target are explicit.
pub unsafe fn find_ancestor_with_child_806bc410(object: usize) -> usize {
    let mut current = object;
    let mut depth = 0;
    while depth < 5 {
        let child = Rec806bc410Current::at(current).unk_30() as usize;
        if vmethod0(child, 0x0C) != 0 {
            return current;
        }
        current = Rec806bc410Current::at(current).unk_30() as usize;
        depth += 1;
    }
    platform::in_frame(crate::platform::rel(0x806B_C410u32), || find_ancestor_with_child_806bc410(current))
}

/// Compares the part of two names after the first `:` separator.
///
/// # Original
/// `FUN_806BC4F0`, `0x806bc4f0`, 136 bytes,
/// `work/ghidra/rel-d_basesNP/export/806bc4f0_FUN_806bc4f0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `object` - object whose first-word virtual `+0x20` returns a name string.
/// * `name` - second name string.
///
/// # Returns
/// `true` when both suffixes compare equal.
///
/// # Side effects
/// Reads the strings through `0x802E1C40` (find `':'`) and `0x802E1AB4`
/// (compare); no memory is written.
///
/// # Safety
/// Both strings must be NUL-terminated and the `+0x20` virtual must return a
/// readable string.
///
/// # Confidence
/// high - the separator constant and both helper calls are explicit.
pub unsafe fn compare_name_suffix_806bc4f0(object: usize, name: usize) -> bool {
    let separator = abi_call2!(0x802E_1C40, name, 0x3A);
    let tail = if separator != 0 {
        (separator as usize) + 1
    } else {
        name
    };

    let object_name = vmethod0(object, 0x20);
    let object_separator = abi_call2!(0x802E_1C40, object_name, 0x3A);
    // observed: the C does not null-check the second lookup; it always adds one.
    let object_tail = (object_separator as usize) + 1;

    abi_call2!(0x802E_1AB4, object_tail, tail) == 0
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806baab0` at `0x806BAAB0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806baab0_FUN_806baab0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806baab0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8037_7A04`.
///
/// # Original
/// - Ghidra: `FUN_806baac0` at `0x806BAAC0` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806baac0_FUN_806baac0.c`
///
/// # Returns
/// `0x8037_7A04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn return_data_80377a04_806baac0() -> u32 {
    0x8037_7A04
}

/// Returns the shared object at `0x8082_CB44`.
///
/// # Original
/// - Ghidra: `FUN_806bc310` at `0x806BC310` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bc310_FUN_806bc310.c`
///
/// # Returns
/// `0x8082_CB44`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn get_static_8082cb44_806bc310() -> u32 {
    crate::platform::rel(0x8082_CB44)
}

/// Returns the shared object at `0x8082_CB04`.
///
/// # Original
/// - Ghidra: `FUN_806bc320` at `0x806BC320` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bc320_FUN_806bc320.c`
///
/// # Returns
/// `0x8082_CB04`, always.
///
/// # Side effects
/// None.
///
/// # Confidence
/// high - `lis`/`addi`/`blr`; no loads or branches.
pub unsafe fn get_static_8082cb04_806bc320() -> u32 {
    crate::platform::rel(0x8082_CB04)
}

/// Empty 4-byte body (`blr`).
///
/// # Original
/// - Ghidra: `FUN_806bb220` at `0x806BB220` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bb220_FUN_806bb220.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the raw word is `4E800020`.
pub unsafe fn noop_806bb220() {}

/// Stores the `u16` at `+0x6DC` and forwards the descriptor through `+0x394`.
///
/// # Original
/// - Ghidra: `FUN_806baeb0` at `0x806BAEB0` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806baeb0_FUN_806baeb0.c`
///
/// # Arguments
/// * `this` - object with the interface at `+0x394`.
/// * `value` - halfword stored at `+0x6DC`.
///
/// # Returns
/// The slot's return value.
///
/// # Side effects
/// Stores `+0x6DC` and dispatches slot `+0x18` with `0x8082C7BC`.
///
/// # Safety
/// The `+0x394` vtable must be live.
///
/// # Confidence
/// high - `sth`, `lwzu`, the recomputed `-0x3844` descriptor and `bctr` are
/// literal.
pub unsafe fn set_field_6dc_and_call_state_mgr_slot18_806baeb0(this: usize, value: u16) -> u32 {
    DaKoopaFire::at(this).set_unk_6dc(value);
    vmethod1(this + DActorState::OFFSET_STATE_MGR, 0x18, crate::platform::rel(0x8082_C7BC))
}

/// Deleting destructor with a doubled null test before the teardown.
///
/// # Original
/// - Ghidra: `FUN_806bc2b0` at `0x806BC2B0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/806bc2b0_FUN_806bc2b0.c`
///
/// # Arguments
/// * `this` - object to tear down in place, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0`, and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object accepted by `0x8015_F800`.
///
/// # Confidence
/// high - the 92-byte extent only adds a second, redundant `beq` on `r3`
/// (`4182000c` at `0x806BC2D4`) before the `0x8015_F800` call; the reachable
/// behaviour is identical to [`s_f_state_virtual_id_da_kazan_mgr_destruct`].
pub unsafe fn delete_destructor_806bc2b0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806bc5b0` at `0x806BC5B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bc5b0_FUN_806bc5b0.c`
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
/// - Ghidra: `FUN_806bc5b0` at `0x806BC5B0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bc5b0_FUN_806bc5b0.c`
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
pub unsafe fn call_interface_slot_18_806bc5b0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_806bc5e0` at `0x806BC5E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bc5e0_FUN_806bc5e0.c`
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
/// - Ghidra: `FUN_806bc5e0` at `0x806BC5E0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806bc5e0_FUN_806bc5e0.c`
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
pub unsafe fn call_interface_slot_24_806bc5e0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
