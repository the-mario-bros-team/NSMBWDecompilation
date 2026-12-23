//! `daFloorJrC_c`: 22 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{Rec80684500Flags, Rec80684680Other};
use crate::game::layouts::{Rec80684500Actor, Rec80684500Candidate, Rec80684500Mover, Rec80684680Cell, Rec80684680Entry, Rec80685090Child, RecDaFloorJrCUnk69c, RecDaFloorJrCUnk6a0};
use crate::game::layouts::{FBase};
use crate::bosses::boss::actor_method;
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DaFloorJrC};
use crate::game::bases::*;


/// Loads the `boss_koopaJr_move_asiba` model.
///
/// # Original
/// `FUN_80684B90`, `0x80684b90`, 172 bytes,
/// `work/ghidra/rel-d_basesNP/export/80684b90_FUN_80684b90.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - owner actor; the resource accessor is at `+0x524`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads `s_boss_koopaJr_move_asiba_807edaf8` from
/// `s_g3d_boss_koopaJr_move_asiba_brre_807edad4`, stores the container at
/// `+0x540`, binds the model at `+0x544` with draw priority `0x120`, and
/// finalises it.
///
/// # Safety
/// `actor` must be a live actor and the resource manager must be initialised.
///
/// # Confidence
/// high - both strings, the priority and every call are explicit.
pub unsafe fn load_asiba_model_80684b90(actor: usize) {
    abi_call5!(
        0x8006_90C0,
        actor + DaFloorJrC::OFFSET_ALLOCATOR,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x807E_DAF8u32),
        crate::platform::rel(0x807E_DAD4u32)
    );
    DaFloorJrC::at(actor).set_res_file(resource);

    let model = abi_call2!(0x8023_9E30, actor + DaFloorJrC::OFFSET_RES_FILE, crate::platform::rel(0x807E_DAF8u32));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        actor + DaFloorJrC::OFFSET_MODEL,
        binding.as_mut_ptr() as u32,
        actor + DaFloorJrC::OFFSET_ALLOCATOR,
        0x120,
        1,
        0
    );
    abi_call1!(0x8006_4BF0, actor + DaFloorJrC::OFFSET_MODEL);
    abi_call1!(0x8006_90E0, actor + DaFloorJrC::OFFSET_ALLOCATOR);
}

/// Initialises the `0x8A8`-byte board actor in place with vtable `0x807EDB10`.
///
/// This is the in-place twin of [`da_floor_jr_a_da_floor_jr_a_c`] with one extra vtable; the
/// `0x806842D0` allocator wrapper runs the *twin* (`0x80683750`) and then
/// overwrites `+0x60` with `0x807ED83C`.
///
/// # Original
/// - Ghidra: `FUN_80684a30` at `0x80684A30` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684a30_FUN_80684a30.c`
///
/// # Arguments
/// * `actor` - writable storage for the derived object.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Runs the base constructor `0x80094E80`, writes vtable `0x807EDB10` at
/// `+0x60`, builds the accessor `+0x524`, clears `+0x540`, builds the model
/// holder `+0x544` and the animation block `+0x584`.
///
/// # Safety
/// `actor` must point to a whole writable object and the NW4R builders must be
/// initialised.
///
/// # Confidence
/// high - the vtable and all four builders are explicit.
pub unsafe fn da_floor_jr_c_da_floor_jr_c_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x80094E80.
    abi_call1!(0x8009_4E80, actor);
    platform::write_u32(actor + DaFloorJrC::OFFSET_VPTR, crate::platform::rel(0x807E_DB10));
    abi_call1!(0x8006_9020, actor + DaFloorJrC::OFFSET_ALLOCATOR);
    DaFloorJrC::at(actor).set_res_file(0);
    abi_call1!(0x8016_9CD0, actor + DaFloorJrC::OFFSET_MODEL);
    abi_call1!(0x8007_F7A0, actor + DaFloorJrC::OFFSET_BG_COLLISION);
    actor
}

/// Resets the derived actor's scale and registers a flat animation probe.
///
/// # Original
/// - Ghidra: `FUN_80684d90` at `0x80684D90` (176 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684d90_FUN_80684d90.c`
///
/// # Arguments
/// * `actor` - live `0x8A8`-byte actor; scale `+0xDC..+0xE4`, animation
///   `+0x584`, variant byte `+0x38F`, state word `+0x654`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1.0` to the three scale words, registers the seven-word probe
/// `(-16, 8, 16, -64, 0x80684680, 0, 0)` with `0x8007FB10`, sets `+0x654 = 1`
/// and starts the animation with `0x8007F900`.
///
/// # Safety
/// `actor` must be a fully constructed derived actor.
///
/// # Confidence
/// medium - every constant and both calls are literal; the probe word roles are
/// `// inferred:` from the call shape.
pub unsafe fn reset_scale_and_probe_80684d90(actor: usize) {
    // observed: DAT_807c9878 is 1.0f; it resets the model scale.
    let mut scale = crate::platform::GuestLocal::new( [1.0f32, 1.0f32, 1.0f32]);
    DBaseActor::at(actor as usize).scale().set_x(scale[0]);
    DBaseActor::at(actor as usize).scale().set_y(scale[0]);
    DBaseActor::at(actor as usize).scale().set_z(scale[0]);

    // observed: -16, 8, 16, -64 (DAT_807c987c/9880/9884/9888), then the
    // 0x80684680 callback and two zero words.
    let mut probe = crate::platform::GuestLocal::new( [
        (-16.0f32).to_bits(),
        8.0f32.to_bits(),
        16.0f32.to_bits(),
        (-64.0f32).to_bits(),
        crate::platform::rel(0x8068_4680),
        0,
        0,
    ]);
    // unknown: 0x8007FB10 registers the probe for the animation block.
    abi_call6!(
        0x8007_FB10,
        actor + DaFloorJrC::OFFSET_BG_COLLISION,
        actor,
        probe.as_mut_ptr() as u32,
        3,
        DActor::at(actor as usize).layer() as u32,
        scale.as_mut_ptr() as u32
    );
    DaFloorJrC::at(actor).set_unk_654(1);
    abi_call1!(0x8007_F900, actor + DaFloorJrC::OFFSET_BG_COLLISION);
}

/// Rebuilds the actor matrix from its position, three angles and two offsets.
///
/// # Original
/// - Ghidra: `FUN_80684e40` at `0x80684E40` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684e40_FUN_80684e40.c`
///
/// # Arguments
/// * `actor` - live actor; position `+0xAC..+0xB4`, angles `+0x100..+0x104`,
///   matrix `+0x7C`, model holder `+0x544`, scale `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds the `+0x7C` matrix through `0x801C0BD0`, applies the Y, X and Z
/// rotations with `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, concatenates a
/// `+16`-unit Y offset and a `-16`-unit X offset with `0x801C0540`, then binds
/// the matrix and the scale to the model holder.
///
/// # Safety
/// `actor` must be live and the `+0x544` model holder initialised.
///
/// # Confidence
/// medium - every call, offset and constant is explicit; the rotation slot
/// order is read from the three distinct setters.
pub unsafe fn rebuild_actor_matrix_80684e40(actor: usize) {
    let matrix = actor + DBaseActor::OFFSET_MATRIX;
    // observed: 0x801C0BD0 builds a translation matrix from three floats.
    call_f32x3_u32(
        0x801C_0BD0,
        DBaseActor::at(actor as usize).pos().x(),
        DBaseActor::at(actor as usize).pos().y(),
        DBaseActor::at(actor as usize).pos().z(),
        matrix as u32,
    );

    // observed: the setters receive a pointer to a copied halfword angle.
    let mut angle_y = crate::platform::GuestLocal::new( [(DBaseActor::at(actor as usize).angle().y() as u16)]);
    abi_call2!(0x8016_EDD0, matrix, angle_y.as_mut_ptr() as u32);

    let mut offset_y = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(0x801C_0BD0, 0.0, 16.0, 0.0, offset_y.as_mut_ptr() as u32);
    abi_call3!(0x801C_0540, matrix, offset_y.as_mut_ptr() as u32, matrix);

    let mut angle_x = crate::platform::GuestLocal::new( [(DBaseActor::at(actor as usize).angle().x() as u16)]);
    abi_call2!(0x8016_ECB0, matrix, angle_x.as_mut_ptr() as u32);

    let mut offset_x = crate::platform::GuestLocal::new( [0u32; 12]);
    call_f32x3_u32(0x801C_0BD0, 0.0, -16.0, 0.0, offset_x.as_mut_ptr() as u32);
    abi_call3!(0x801C_0540, matrix, offset_x.as_mut_ptr() as u32, matrix);

    let mut angle_z = crate::platform::GuestLocal::new( [(DBaseActor::at(actor as usize).angle().z() as u16)]);
    abi_call2!(0x8016_EEF0, matrix, angle_z.as_mut_ptr() as u32);

    abi_call2!(0x8016_A170, actor + DaFloorJrC::OFFSET_MODEL, matrix);
    abi_call2!(0x8016_A150, actor + DaFloorJrC::OFFSET_MODEL, actor + DBaseActor::OFFSET_SCALE);
}

/// Stops and resets the actor's interface and animation blocks.
///
/// # Original
/// - Ghidra: `FUN_80684f60` at `0x80684F60` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684f60_FUN_80684f60.c`
///
/// # Arguments
/// * `actor` - live actor; interface block `+0x148`, animation `+0x584`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Calls `0x8008C380(actor + 0x148)` and stops the animation through
/// `0x8007F950(actor + 0x584)`.
///
/// # Safety
/// `actor` must be a fully constructed actor.
///
/// # Confidence
/// high - both calls and the literal return value are explicit.
pub unsafe fn remove_collision_80684f60(actor: usize) -> u32 {
    abi_call1!(0x8008_C380, actor + DActor::OFFSET_CC);
    abi_call1!(0x8007_F950, actor + DaFloorJrC::OFFSET_BG_COLLISION);
    1
}

/// Arms the actor's four-frame countdown for a given kind byte.
///
/// # Original
/// - Ghidra: `FUN_80684fa0` at `0x80684FA0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684fa0_FUN_80684fa0.c`
///
/// # Arguments
/// * `actor` - live actor; countdown `+0x680`, flags `+0x684`/`+0x68F`.
/// * `kind` - byte copied into `+0x68F`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Only when `+0x680` is zero: sets the `+0x684` flag, stores `kind` and seeds
/// the countdown with `4` (`DAT_807c9824` is `4.0f`, stored as a word).
///
/// # Safety
/// `actor` must be a fully constructed actor.
///
/// # Confidence
/// high - the guard and all three stores are literal.
pub unsafe fn arm_countdown_80684fa0(actor: usize, kind: u8) {
    if DaFloorJrC::at(actor).unk_680() == 0 {
        DaFloorJrC::at(actor).set_unk_684(1);
        DaFloorJrC::at(actor).set_unk_68f(kind);
        // observed: DAT_807c9824 is 4.0f and the C stores `(int)fVar1`.
        DaFloorJrC::at(actor).set_unk_680(4);
    }
}

/// Advances the actor's height by a clamped delta.
///
/// # Original
/// - Ghidra: `FUN_80684fe0` at `0x80684FE0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684fe0_FUN_80684fe0.c`
///
/// # Arguments
/// * `delta` - height step; the C prints it as `double`, the call site loads a
///   single-precision value.
/// * `actor` - live actor; base height `+0x66C`, output `+0xB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xB0 = *(f32 *)(+0x66C) + min(delta, 64.0)` (`DAT_807c9830` is
/// `64.0f`).
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the clamp and the single store are literal.
pub unsafe fn set_height_from_base_clamped_80684fe0(delta: f32, actor: usize) {
    let clamped = if delta > 64.0 { 64.0 } else { delta };
    DBaseActor::at(actor).pos().set_y(DaFloorJrC::at(actor).unk_66c() + clamped);
}

/// Applies one animation frame value to the actor's model.
///
/// # Original
/// - Ghidra: `FUN_80685010` at `0x80685010` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685010_FUN_80685010.c`
///
/// # Arguments
/// * `actor` - live actor; model holder `+0x544`.
/// * `source` - word holding the frame value (only the first word is used).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80168880(model, 0, 3, &value, 0)` with a two-word copy of `source`.
///
/// # Safety
/// `actor` must be live, the model holder initialised and `source` readable.
///
/// # Confidence
/// medium - the call shape is explicit; the meaning of slot `3` is
/// `// unknown:`.
pub unsafe fn write_model_value_80685010(actor: usize, source: usize) {
    let mut value = crate::platform::GuestLocal::new( [platform::read_u32(source), 0u32]);
    abi_call5!(
        0x8016_8880,
        actor + DaFloorJrC::OFFSET_MODEL,
        0,
        3,
        value.as_mut_ptr() as u32,
        0
    );
}

/// Advances and clamps the actor's `+0x678` value to `-0.7 ..= 0.7`.
///
/// # Original
/// - Ghidra: `FUN_80685050` at `0x80685050` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685050_FUN_80685050.c`
///
/// # Arguments
/// * `delta` - step added to `+0x678`.
/// * `actor` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Stores the advanced value, then the clamped value, into `+0x678`
/// (`DAT_807c9834` is `0.7f`).
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - the two stores and the clamp bounds are literal.
pub unsafe fn advance_clamped_value_80685050(delta: f32, actor: usize) {
    let value = DaFloorJrC::at(actor).unk_678() + delta;
    DaFloorJrC::at(actor).set_unk_678(value);
    // observed: the C keeps `-0.7` when the sum is below it and clamps to
    // `0.7` when the sum is above it.
    let clamped = if value < -0.7 {
        -0.7
    } else if value > 0.7 {
        0.7
    } else {
        value
    };
    DaFloorJrC::at(actor).set_unk_678(clamped);
}

/// Spawns the partner effect for every free rider slot on the board.
///
/// # Original
/// - Ghidra: `FUN_80685090` at `0x80685090` (172 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685090_FUN_80685090.c`
///
/// # Arguments
/// * `actor` - live actor; armed flag `+0x684`, child pointers `+0x69C` and
///   `+0x6A0`, kind byte `+0x68F`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries `0x80162D50(0x12F, 0)`; for each of the two children that is non-null
/// and not armed (`+0x684 == 0`) calls `0x80686350(child_height, query,
/// actor, slot, kind)`.
///
/// # Safety
/// `actor` must be live and every non-null child a live actor.
///
/// # Confidence
/// medium - the loop, both guards and the five arguments are explicit; the
/// `0x12F` query id is `// unknown:`.
pub unsafe fn add_manager_records_for_sub_actors_80685090(actor: usize) {
    if DaFloorJrC::at(actor).unk_684() == 0 {
        return;
    }
    // unknown: 0x80162D50 is a main.dol query keyed by 0x12F.
    let query = abi_call2!(0x8016_2D50, 0x12F, 0);
    if query == 0 {
        return;
    }

    for slot in 0..2usize {
        let child = platform::read_u32(actor + DaFloorJrC::OFFSET_UNK_69C + slot * 4) as usize;
        if child != 0 && Rec80685090Child::at(child).unk_684() == 0 {
            call_f32_u32x4(
                crate::platform::rel(0x8068_6350),
                Rec80685090Child::at(child).unk_ac(),
                query,
                actor as u32,
                slot as u32,
                DaFloorJrC::at(actor).unk_68f() as u32,
            );
        }
    }
}

/// Clears the actor's secondary flag byte at `+0x68E`.
///
/// # Original
/// - Ghidra: `FUN_80685140` at `0x80685140` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685140_FUN_80685140.c`
///
/// # Arguments
/// * `actor` - live actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `+0x68E`.
///
/// # Safety
/// `actor` must be at least `0x68F` bytes of writable storage.
///
/// # Confidence
/// high - a single byte store.
pub unsafe fn set_unk_68e_80685140(actor: usize) {
    DaFloorJrC::at(actor).set_unk_68e(0);
}

/// Rolls the actor's per-slot edge history forward by one frame.
///
/// # Original
/// - Ghidra: `FUN_80685260` at `0x80685260` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685260_FUN_80685260.c`
///
/// # Arguments
/// * `actor` - live actor; float history `+0x66C..+0x674` and edge flags
///   `+0x684..+0x68D`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `+0x670` into `+0x674` and `+0x66C` into `+0x670`; shifts the four
/// edge bytes `+0x686..+0x689` into `+0x68A..+0x68D` and clears them; then
/// copies `+0x684` into `+0x685` and clears `+0x684`.
///
/// # Safety
/// `actor` must be a live actor.
///
/// # Confidence
/// high - every copy and clear is literal.
pub unsafe fn da_floor_jr_c_clear_player_info(actor: usize) {
    DaFloorJrC::at(actor).set_unk_674(DaFloorJrC::at(actor).unk_670().to_bits());
    DaFloorJrC::at(actor).set_unk_670(f32::from_bits(DaFloorJrC::at(actor).unk_66c().to_bits()));

    for index in 0..4 {
        platform::write_u8(
            actor + DaFloorJrC::OFFSET_UNK_68A + index,
            platform::read_u8(actor + DaFloorJrC::OFFSET_UNK_686 + index),
        );
        platform::write_u8(actor + DaFloorJrC::OFFSET_UNK_686 + index, 0);
    }

    DaFloorJrC::at(actor).set_unk_685(DaFloorJrC::at(actor).unk_684());
    if DaFloorJrC::at(actor).unk_684() != 0 {
        DaFloorJrC::at(actor).set_unk_684(0);
    }
}

/// Tests whether one slot has a new, not-yet-consumed edge.
///
/// # Original
/// - Ghidra: `FUN_806852c0` at `0x806852C0` (40 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806852c0_FUN_806852c0.c`
///
/// # Arguments
/// * `actor` - live actor.
/// * `slot` - byte index `0`..`3`.
///
/// # Returns
/// `1` when `+slot + 0x686` is set and `+slot + 0x68A` is clear, else `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor + slot + 0x68A` must be readable.
///
/// # Confidence
/// high - the two byte tests and both return values are literal.
pub unsafe fn da_floor_jr_c_check_player_flag(actor: usize, slot: usize) -> u32 {
    if Rec80684500Flags::at(actor).unk_686_flags(slot) == 0 {
        return 0;
    }
    if Rec80684500Flags::at(actor).unk_68a_flags(slot) != 0 {
        return 0;
    }
    1
}

/// Runs the four-stage virtual hand-off used by the `+0x60`/`+0x394` actor
/// pair and reports success.
///
/// The first three dispatches read the class vtable stored at `this + 0x60`:
/// slot `+0x280` with `this` as the receiver, slot `+0x284` with `this` as an
/// extra argument, and slot `+0xD4` with the descriptor `0x8082_A8E8`. The
/// fourth dispatch goes through the embedded interface object at `+0x394`
/// (its vtable pointer lives at that address), slot `+0x1C`, with the
/// interface address as `this`.
///
/// # Original
/// - Ghidra: `FUN_80684b10` at `0x8068_4B10` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684b10_FUN_80684b10.c`
///
/// # Arguments
/// * `this` - live actor; class vtable at `+0x60`, interface object at `+0x394`.
///
/// # Returns
/// The constant `1`, matching the C's `return 1`.
///
/// # Side effects
/// Four virtual calls; no memory is written directly.
///
/// # Safety
/// `this` must be live, `+0x60` must hold the class vtable with valid `+0x280`,
/// `+0x284` and `+0xD4` slots, and `+0x394` must hold an interface vtable with
/// a valid `+0x1C` slot.
///
/// # Confidence
/// high - the four slot offsets, the receiver rewrites (`mr r3,r31`,
/// `addi r3,r31,0x394`) and the descriptor literal are read directly from the
/// raw words; only the class identity is `// unknown:`.
pub unsafe fn run_virtual_handoff_80684b10(this: usize) -> u32 {
    actor_method0(this, 0x280);
    actor_method1(this, 0x284, this as u32);
    actor_method1(this, 0xD4, crate::platform::rel(0x8082_A8E8));

    // observed: the interface vtable pointer is stored at `this + 0x394`
    // itself, so `vmethod0`'s `*(obj)` load matches `lwz r12,0x394(r31)`.
    vmethod0(this + DActorMultiState::OFFSET_STATE_MGR, 0x1C);

    1
}

/// Damped vertical integrator for the carried-rock state machine.
///
/// Reads the two optional partner links at `+0x69C`/`+0x6A0` (falling back to
/// the target at `+0x694`), blends their `+0x670` heights with the target and
/// the current rate, writes the new rate to `+0xEC`, advances `+0x66C` and
/// clamps it to `target - 32.0 .. target + 32.0`. The final word is a tail call
/// to the spring helper `0x8015F470` with the motion block at `+0x678`.
///
/// # Original
/// - Ghidra: `FUN_80685150` at `0x80685150` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685150_FUN_80685150.c`
///
/// # Arguments
/// * `this` - actor; timer `+0x680`, rate `+0xEC`, position `+0x66C`/`+0x670`,
///   target `+0x694`, links `+0x69C`/`+0x6A0`, spring block `+0x678`/`+0x67C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x680` while positive, writes `+0xEC` and `+0x66C`, and tail
/// calls `0x8015F470` with `(0.0, this[+0x67C], this + 0x678)`.
///
/// # Safety
/// `this` must be live through `+0x6A0`; the two optional links must be null
/// or readable through `+0x670`.
///
/// # Confidence
/// high - all five table loads (`0x807C9810` = 0.05, `0x807C9814` = 0.02,
/// `0x807C9818` = 0.95, `0x807C9828` = -32.0, `0x807C982C` = 32.0) and the
/// `0x807C9860` = 0.0 seed were re-read from the raw words. The Ghidra export
/// truncates at the `halt_baddata()` marker and drops the tail call; the raw
/// `b 0x8015F470` at `0x80685250` is literal and is reproduced here. The
/// `cmpi`/`bc 4,1` pair folds to `timer > 0`, and `bc 4,0`/`bc 4,1` fold to the
/// two clamp bounds.
pub unsafe fn damped_vertical_integrator_80685150(this: usize) {
    if DaFloorJrC::at(this).unk_680() > 0 {
        DaFloorJrC::at(this).set_unk_680(DaFloorJrC::at(this).unk_680() - 1);
    }

    let base = DaFloorJrC::at(this).unk_670();
    let target = DaFloorJrC::at(this).unk_694();

    let first_link = DaFloorJrC::at(this).unk_69c() as usize;
    let first = if first_link == 0 {
        target
    } else {
        RecDaFloorJrCUnk69c::at(first_link).unk_670()
    } - base;

    let second_link = DaFloorJrC::at(this).unk_6a0() as usize;
    let second = if second_link == 0 {
        target
    } else {
        RecDaFloorJrCUnk6a0::at(second_link).unk_670()
    } - base;

    let velocity = (DBaseActor::at(this as usize).speed().y()
        + DaFloorJrC::at(this).unk_678()
        + (target - DaFloorJrC::at(this).unk_66c()) * platform::read_f32(crate::platform::rel(0x807C_9810))
        + (platform::read_f32(crate::platform::rel(0x807C_9860)) + first + second)
            * platform::read_f32(crate::platform::rel(0x807C_9814)))
        * platform::read_f32(crate::platform::rel(0x807C_9818));
    DBaseActor::at(this as usize).speed().set_y(velocity);

    let mut next = base + velocity;
    let low = target + platform::read_f32(crate::platform::rel(0x807C_9828));
    let high = target + platform::read_f32(crate::platform::rel(0x807C_982C));
    if next < low {
        next = low;
    } else if high < next {
        next = high;
    }
    DaFloorJrC::at(this).set_unk_66c(next);

    call_f32x2_u32(
        0x8015_F470,
        platform::read_f32(crate::platform::rel(0x807C_9860)),
        DaFloorJrC::at(this).unk_67c(),
        (this + DaFloorJrC::OFFSET_UNK_678) as u32,
    );
}


/// Returns the actor's secondary flag byte.
///
/// # Original
/// - Ghidra: `FUN_806852f0` at `0x806852F0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806852f0_FUN_806852f0.c`
///
/// # Arguments
/// * `actor` - live actor.
///
/// # Returns
/// The byte at `+0x68E`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor + 0x68E` must be readable.
///
/// # Confidence
/// high - a single byte load.
pub unsafe fn get_unk_68e_806852f0(actor: usize) -> u8 {
    DaFloorJrC::at(actor).unk_68e()
}

/// Releases one crumbling-board variant and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80685530` at `0x80685530` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685530_FUN_80685530.c`
///
/// # Arguments
/// * `actor` - object to release; may be null.
/// * `free` - when positive, the storage is freed after teardown.
///
/// # Returns
/// The same `actor` pointer.
///
/// # Side effects
/// Calls `0x8015F800(actor, 0)` and, when `free > 0`, `0x802B9280(actor)`.
///
/// # Safety
/// `actor` must be a live board actor or zero.
///
/// # Confidence
/// high - the null guard, both calls and the return value are explicit.
pub unsafe fn destroy_and_free_object_80685530(actor: usize, free: i32) -> usize {
    if actor != 0 {
        abi_call2!(0x8015_F800, actor, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, actor);
        }
    }
    actor
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_80685650` at `0x80685650` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685650_FUN_80685650.c`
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
/// - Ghidra: `FUN_80685650` at `0x80685650` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685650_FUN_80685650.c`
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
pub unsafe fn call_interface_slot_18_80685650(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_80685680` at `0x80685680` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80685680_FUN_80685680.c`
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
pub unsafe fn call_interface_slot_24_80685680(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}


/// Compares a lane offset against the height gap towards a second actor.
///
/// The `lane` index selects a signed byte from the `0x8042C1A0` table, which is
/// turned into a world-space offset (`byte * 32.0 * 0.5`), added to the second
/// actor's `+0xAC` height, and handed to `0x80072DB0` together with the
/// transform block at `+0x1EC`. The two floats that routine returns are used as
/// a lane-dependent X/Z correction of this actor's own `+0xAC` height.
///
/// # Original
/// - Ghidra: `FUN_806843b0` at `0x806843B0` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806843b0_FUN_806843b0.c`
///
/// # Arguments
/// * `this` - live actor; height `+0xAC`, mirror byte `+0x348`, transform
///   `+0x1EC`.
/// * `other` - live actor whose height at `+0xAC` is the reference point.
/// * `lane` - small non-negative index into the byte table at `0x8042C1A0`.
///
/// # Returns
/// `true` when `lane * (this_height - (other_height + lane * 16.0))` is below
/// zero, i.e. when the two heights straddle the lane-offset plane.
///
/// # Side effects
/// Calls `0x80072DB0` (unknown, two-float out buffer); no memory writes.
///
/// # Safety
/// `this` and `other` must be live and `lane` must index the byte table.
///
/// # Confidence
/// high - the raw words `0x806843B0..0x806844E4` decode to the sequence below.
/// Two corrections against the export: (a) the `0x4330` word at `0x80684414`
/// pairs with `xoris r4,r4,0x8000` (`0x80684418`) and subtracts the signed magic
/// `0x807C9868 = 4503601774854144.0 (2^52 + 2^31)`, so the table byte is
/// sign-extended by the `extsb` at `0x80684410`; (b) the multipliers really are
/// single precision (`fmuls f1,f2,f1` at `0x80684408` with `f2 = 32.0` at
/// `0x807C9874` and `f1 = 0.5` at `0x807C985C`, then `fmuls` by the lane value),
/// so `byte as f32` is modelled directly instead of the `ldexpf` noise.
pub unsafe fn check_lane_x_gap_806843b0(this: usize, other: usize, lane: i32) -> bool {
    // observed: lbzx into the 0x8042C1A0 table followed by extsb.
    let lane_value = platform::read_u8(0x8042_C1A0 + lane as usize) as i8 as f32;
    // observed: f2 = 32.0 (0x807C9874), f1 = 0.5 (0x807C985C); the compiler
    // folds the pair into 16.0 before multiplying by the lane byte.
    let step = platform::read_f32(crate::platform::rel(0x807C_9874)) * platform::read_f32(crate::platform::rel(0x807C_985C));
    let offset = lane_value * step;

    // unknown: 0x80072DB0 fills two floats from the transform at `this + 0x1EC`
    // and the lane offset angle.
    let mut local = crate::platform::GuestLocal::new( [0.0f32; 2]);
    call_u32x2_f32_arg(
        0x8007_2DB0,
        (this + DActor::OFFSET_BC) as u32,
        local.as_mut_ptr() as u32,
        offset,
    );

    let other_height = DBaseActor::at(other).pos().x();
    let target = offset + other_height;
    let mut height = DBaseActor::at(this).pos().x();
    if lane == 0 {
        if DActor::at(this).facing() == 0 {
            height += local[1];
        } else {
            // observed: `fneg` of the first output then `fadds`.
            height -= local[0];
        }
    } else if DActor::at(this).facing() == 0 {
        height -= local[1];
    } else {
        height += local[0];
    }

    // observed: `fsubs f1,f30,f31`, `fmuls f1,f2,f1` by the lane value, then
    // `fcmpo` against 0.0 (0x807C9860) and `rlwinm` of the CR0 LT bit.
    lane_value * (height - target) < 0.0f32
}

/// Splits a `-0.5` height step over the two `+0x69C` sub-actors of a `0x130`
/// actor and re-arms both of them.
///
/// # Original
/// - Ghidra: `FUN_80684500` at `0x80684500` (384 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684500_FUN_80684500.c`
///
/// # Arguments
/// * `owner` - container whose `+4` word is the stepped actor (its `+0x69C`
///   array holds the two candidates and its `+0xB0` height is the reference).
/// * `trigger` - container whose `+4` word is the `0x130`-type actor that is
///   flagged at `+0x5F8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets `trigger[+0x5F8] = 1`, calls [`arm_countdown_80684fa0`] with `0xFF` on the stepped
/// actor and on each accepted candidate, and advances each candidate's
/// `+0x678` accumulator through [`advance_clamped_value_80685050`].
///
/// # Safety
/// Both containers, the two actors and their `+0x69C` entries must be live.
///
/// # Confidence
/// medium - the export loses both parameters through the `0x802DCD6C`
/// save thunk, which stores `r3`/`r4`; `r3 + 4` and `r4 + 4` are then read
/// directly at `0x80684524`/`0x80684528`, so the two receivers are recovered
/// literally. The `0x130` type word, the `0.0 ..= 12.0` window and the `-0.5`
/// step are literal. The last occupant divides the already-divided value
/// (`fdivs f30,f30,f0` at `0x80684630` loops over the same `f30`), and a run
/// with no occupant passes the raw `-0.5`; both are reproduced.
pub unsafe fn split_step_over_sub_actors_80684500(owner: usize, trigger: usize) {
    let actor = platform::read_u32(trigger + 4) as usize;
    let mover = platform::read_u32(owner + 4) as usize;
    if Rec80684500Actor::at(actor).unk_8() != 0x130 {
        return;
    }
    if platform::in_frame(crate::platform::rel(0x8065_73B0u32), || check_in_either_state_806573b0(actor)) == 0 {
        return;
    }
    Rec80684500Actor::at(actor).set_unk_5f8(1);

    let mut slots = [0usize; 2];
    let mut count = 0u32;
    for lane in 0..2usize {
        // observed: `FUN_806843B0(actor, mover, lane) == 0` is the hit test.
        if !platform::in_frame(crate::platform::rel(0x8068_43B0u32), || check_lane_x_gap_806843b0(actor, mover, lane as i32)) {
            let candidate = Rec80684500Mover::at(mover).unk_69c_list(lane) as usize;
            let delta = Rec80684500Mover::at(mover).unk_b0() - Rec80684500Candidate::at(candidate).unk_b0();
            if 0.0 <= delta && delta <= platform::read_f32(crate::platform::rel(0x807C_9820)) {
                slots[lane] = candidate;
                count += 1;
            }
        }
    }

    arm_countdown_80684fa0(mover, 0xFF);

    let mut amount = platform::read_f32(crate::platform::rel(0x807C_97FC)); // -0.5
    for lane in 0..2usize {
        if slots[lane] != 0 {
            arm_countdown_80684fa0(slots[lane], 0xFF);
            amount /= count as f32;
            advance_clamped_value_80685050(amount, slots[lane]);
        }
    }
    advance_clamped_value_80685050(amount, mover);
}

/// Handles the carried-object contact and the `0x130`/`0x135` spawn replies.
///
/// # Original
/// - Ghidra: `FUN_80684680` at `0x80684680` (936 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80684680_FUN_80684680.c`
///
/// # Arguments
/// * `this` - the ridden actor: slot table `+0x668`, carried flags
///   `+0x686`, pose id `+0x38D`, body list `+0x69C`.
/// * `other` - the rider: actor id `+8`, mode byte `+0x38C`, view `+0x60`,
///   vertical speed `+0xEC`, class-token owner `+0x1464`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Marks the carried slot, spawns the impact amount through `0x80685050`,
/// posts `0x80828A60` through virtual `+0xD4`, and halves the amount when a
/// second body is inside the `[0, 12]` height window.
///
/// # Safety
/// `this` and `other` must be live actors; `other+0x60`, `other+0x1464` and the
/// returned token object must hold valid vtables.
///
/// # Confidence
/// high - the export's `func_0x802dcd6c()` 64-bit return is the documented
/// `r25-r31` save helper, so `r3 = this`, `r4 = other` survive (the high word is
/// `this`, the low word `other`). The `char` id is `extsb`-signed, so negative
/// ids index before `+0x686`.
pub unsafe fn handle_actor_contact_80684680(this: usize, other: usize) {
    if DActor::at(other).kind() != 1 {
        let id = FBase::at(other).profile_name();
        let slot = DaFloorJrC::at(this).unk_668() as usize;
        if id == 0x130 {
            Rec80684680Other::at(other).set_unk_5fa_flags(slot, 1);
            if abi_call1!(crate::platform::rel(0x8068_52F0), this) != 0 {
                let method = actor_method(other, 0xD4);
                abi_call2!(method, other, crate::platform::rel(0x8082_8A60u32));
                DActor::at(this).set_owner_player(platform::read_u8(actor_method0(other, 0x6C) as usize) as i8);
            } else if Rec80684680Other::at(other).unk_5fa_flags(slot) != 0
                && Rec80684680Other::at(other).unk_608_flags(slot) == 0
                && DBaseActor::at(other).speed().y() <= platform::read_f32(crate::platform::rel(0x807C_9860))
            {
                call_f32_u32(
                    crate::platform::rel(0x8068_5050),
                    DBaseActor::at(other).speed().y() * platform::read_f32(crate::platform::rel(0x807C_9804)),
                    this as u32,
                );
            }
        } else if id == 0x135 {
            if abi_call1!(crate::platform::rel(0x8068_52F0), this) != 0 && platform::read_u8(crate::platform::rel(0x807C_A498)) != 0 {
                DBaseActor::at(other).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_A4A8)));
            }
        } else if abi_call1!(crate::platform::rel(0x8068_52F0), this) != 0 {
            DBaseActor::at(other).speed().set_y(platform::read_f32(crate::platform::rel(0x807C_9870)));
        }
        return;
    }

    // observed: `lbz` + `extsb` - the carried id is a signed byte.
    let carried = platform::read_u8(actor_method0(other, 0x6C) as usize) as i8;
    let cell = (this as isize + carried as isize) as usize;
    Rec80684680Cell::at(cell).set_unk_686(1);
    if abi_call2!(crate::platform::rel(0x8068_52C0), this, carried as i32 as u32) == 0 {
        if abi_call1!(crate::platform::rel(0x8068_52F0), this) != 0 {
            let method = actor_method(other, 0x3FC);
            call_f32x2_u32x4(
                method,
                platform::read_f32(crate::platform::rel(0x807C_981C)),
                DBaseActor::at(other).speed().x(),
                other as u32,
                1,
                2,
                0,
            );
        }
        return;
    }

    if abi_call2!(0x8005_6CF0, other, 0x1C) != 0
        || abi_call2!(0x8005_6CF0, other, 0x1F) != 0
    {
        let zero = platform::read_f32(crate::platform::rel(0x807C_9860));
        let twelve = platform::read_f32(crate::platform::rel(0x807C_9820));
        let mut hit = 0usize;
        let mut index = 0usize;
        while index < 2 {
            if abi_call3!(crate::platform::rel(0x8068_43B0), other, this, index) == 0 {
                let entry = ptr_at(this + index * 4 + 0x69C);
                let delta = DBaseActor::at(this).pos().y() - Rec80684680Entry::at(entry).unk_b0();
                if zero <= delta && delta <= twelve {
                    hit = entry;
                    break;
                }
            }
            index += 1;
        }
        abi_call2!(crate::platform::rel(0x8068_4FA0), this, carried as i32 as u32);
        let mut amount = platform::read_f32(crate::platform::rel(0x807C_97FC));
        if hit != 0 {
            abi_call2!(crate::platform::rel(0x8068_4FA0), hit, carried as i32 as u32);
            amount *= platform::read_f32(crate::platform::rel(0x807C_985C));
            call_f32_u32(crate::platform::rel(0x8068_5050), amount, hit as u32);
        }
        call_f32_u32(crate::platform::rel(0x8068_5050), amount, this as u32);
        return;
    }

    // observed: three class tokens are tested in turn; the third shares the
    // second's `0.05` factor, and only `0.03`/`0.05`/`0.0` are reachable.
    let mut factor = DBaseActor::at(other).speed().y();
    let mut token = vmethod0(other + 0x1464, 0x28) as usize;
    if vmethod1(token, 0x10, 0x8035_425C) != 0 {
        factor *= platform::read_f32(crate::platform::rel(0x807C_9800));
    } else {
        token = vmethod0(other + 0x1464, 0x28) as usize;
        if vmethod1(token, 0x10, 0x8035_429C) != 0 {
            factor *= platform::read_f32(crate::platform::rel(0x807C_9808));
        } else {
            token = vmethod0(other + 0x1464, 0x28) as usize;
            if vmethod1(token, 0x10, 0x8035_431C) != 0 {
                factor *= platform::read_f32(crate::platform::rel(0x807C_9808));
            } else {
                factor *= platform::read_f32(crate::platform::rel(0x807C_9860));
            }
        }
    }
    call_f32_u32(crate::platform::rel(0x8068_5050), factor, this as u32);
}
