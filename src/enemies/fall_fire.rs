//! `daFallFire_c`: 16 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;


/// Raises the timeout descriptor when the `+0x460` timer has expired.
///
/// # Original
/// - Ghidra: `FUN_8067A7E0` at `0x8067A7E0` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a7e0_FUN_8067a7e0.c`
///
/// # Arguments
/// * `this` - live actor; timer `+0x460`, interface `+0x394`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `0x801C14C0(+0x460)` exceeds the constant at `0x807C9408`, raises
/// `0x8082A2D8` on the `+0x394` interface.
///
/// # Safety
/// The `+0x394` interface must be live.
///
/// # Confidence
/// high - the comparison, the descriptor and the virtual call are literal.
pub unsafe fn fn_8067a7e0(this: usize) {
    let elapsed = call_f32_1(0x801C_14C0, (this + 0x460) as u32);
    if platform::read_f32(crate::platform::rel(0x807C_9408)) < elapsed {
        vmethod1(this + 0x394, 0x18, crate::platform::rel(0x8082_A2D8));
    }
}

/// Runs the polar placement body and queues sound `0x51D`.
///
/// # Original
/// - Ghidra: `FUN_8067A840` at `0x8067A840` (92 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a840_FUN_8067a840.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the paired-single body `0x8067A520`, then queues sound `0x51D` at the
/// actor position.
///
/// # Safety
/// `this` must be live and the sound manager at `0x80429D60` initialised.
///
/// # Confidence
/// medium - the effect and sound calls are literal; `0x8067A520` is left as an
/// address-only call because its paired-single lanes are not recoverable, and
/// the export drops its `this` argument.
pub unsafe fn fn_8067a840(this: usize) {
    // unknown: paired-single receiver; the export body reads param_1.
    abi_call1!(crate::platform::rel(0x8067_A520), this);
    let sound_owner = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        sound_owner,
        0x51D,
        position.as_mut_ptr() as u32,
        0
    );
}

/// Advances the `+0x434` animation and re-emits the magic-attack effect.
///
/// # Original
/// - Ghidra: `FUN_8067A8B0` at `0x8067A8B0` (76 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a8b0_FUN_8067a8b0.c`
///
/// # Arguments
/// * `this` - live actor; animation `+0x434`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs virtual `+0x14` on `+0x434`, calls `0x8006CD40(this)` and
/// [`fn_8067a750`].
///
/// # Safety
/// The `+0x434` animation and the effect interface must be live.
///
/// # Confidence
/// high - the slot, the helper and the dispatch are literal.
pub unsafe fn fn_8067a8b0(this: usize) {
    vmethod0(this + 0x434, 0x14);
    abi_call1!(0x8006_CD40, this);
    fn_8067a750(this);
}

/// Plays the `+0x478` motion sound and releases the object.
///
/// # Original
/// - Ghidra: `FUN_8067a900` at `0x8067A900` (100 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a900_FUN_8067a900.c`
///
/// # Arguments
/// * `this` - object with the `+0x478` table index and the `+0xAC` position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs [`fn_8067a790`] (which loads `table[+0x478]` through `0x8016C890`),
/// converts `this + 0xAC` with `0x8006_A4B0`, queues sound `0x51E` through
/// `0x8019_8C30` with the manager word at `0x80429D60`, and finally calls
/// `0x8016_2510(this)`.
///
/// # Safety
/// `this` must be live; the audio manager at `0x80429D60` must be initialised.
///
/// # Confidence
/// high - every call, the `li r4,1310` sound id and the stack scratch block
/// (declared 16 bytes by the C) are literal; the shape matches the translated
/// [`fn_806b2930`].
pub unsafe fn fn_8067a900(this: usize) {
    fn_8067a790(this);

    // observed: the C declares a 16-byte scratch block; only the sample the
    // sound call reads is written by 0x8006_A4B0.
    let mut sample = crate::platform::GuestLocal::new( [0u32; 4]);
    abi_call2!(0x8006_A4B0, sample.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        platform::read_u32(0x8042_9D60),
        0x51E,
        sample.as_ptr() as u32,
        0
    );
    abi_call1!(0x8016_2510, this);
}


/// Allocates `0x5A8` bytes and constructs the Larry magic-attack effect actor.
///
/// Installs vtable `0x807EBF48` at `+0x60`, creates the `+0x3D0` archive
/// wrapper, the `+0x3F0` model and the three animation/interface blocks at
/// `+0x434`, `+0x440` and `+0x47C`, and clears the `+0x590..+0x5A0` runtime
/// fields with the `0x807C9408` seed at `+0x460..+0x468`.
///
/// # Original
/// - Ghidra: `FUN_8067A000` at `0x8067A000` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a000_FUN_8067a000.c`
///
/// # Arguments
/// None; the export prints a `void` prototype.
///
/// # Returns
/// The new object, or zero when `0x801628C0` fails.
///
/// # Side effects
/// Allocates `0x5A8` bytes and initialises six sub-objects.
///
/// # Safety
/// The allocator, base constructor and NW4R constructors must be ready.
///
/// # Confidence
/// high - the size, the vtable and every offset are literal; the class
/// attribution is `// inferred:` from the `larry_attack` strings used by
/// [`fn_8067a1e0`].
pub unsafe fn fn_8067a000() -> usize {
    let object = abi_call1!(0x8016_28C0, 0x5A8) as usize;
    if object != 0 {
        // observed: Ghidra drops the `this` argument of 0x80066FC0.
        abi_call1!(0x8006_6FC0, object);
        platform::write_u32(object + 0x60, crate::platform::rel(0x807E_BF48));
        abi_call1!(0x8006_9020, object + 0x3D0);
        platform::write_u32(object + 0x3EC, 0);
        abi_call1!(0x8016_9CD0, object + 0x3F0);
        platform::write_u32(object + 0x430, 0);
        platform::write_u32(object + 0x434, 0x8032_95D8);
        platform::write_u32(object + 0x438, 0);
        platform::write_u32(object + 0x43C, 0);
        abi_call1!(0x8016_A5E0, object + 0x440);
        platform::write_u32(object + 0x434, 0x8032_9578);
        platform::write_u32(object + 0x45C, 0);
        abi_call1!(0x802D_7AA0, object + 0x47C);
        platform::write_u32(object + 0x47C, 0x8032_9958);
        platform::write_u32(object + 0x590, 0);
        platform::write_u32(object + 0x594, 0);
        platform::write_u8(object + 0x598, 0);
        platform::write_u8(object + 0x599, 0);
        platform::write_u32(object + 0x59C, 0);
        platform::write_u32(object + 0x5A0, 0);
        let seed = platform::read_u32(crate::platform::rel(0x807C_9408));
        platform::write_u32(object + 0x460, seed);
        platform::write_u32(object + 0x464, seed);
        platform::write_u32(object + 0x468, seed);
    }
    object
}

/// Loads the `boss_ef_attack` archive and binds the `larry_attack` clips.
///
/// The variant index at `+0x478` selects entries from four parallel tables:
/// the model name (`0x807EBDA8`), the `g3d/boss_ef_attack.brres` path
/// (`0x807EBDD8`), the animation name (`0x807EBE10`) and the pane name
/// (`0x807EBE20`). The archive handle goes to `+0x3EC`, the model to `+0x3F0`,
/// the pane to `+0x430` and its activation to `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_8067A1E0` at `0x8067A1E0` (336 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a1e0_FUN_8067a1e0.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_8067a000`]; variant `+0x478`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Mounts the archive, creates the model, binds the animation and pane, and
/// destroys the temporary archive wrapper.
///
/// # Safety
/// The actor's `+0x3D0` wrapper and the `0x807EBDA8` tables must be valid.
///
/// # Confidence
/// high - all four tables, the archive path and every call argument are literal.
pub unsafe fn fn_8067a1e0(this: usize) {
    let index = platform::read_i32(this + 0x478) as u32;
    abi_call5!(
        0x8006_90C0,
        this + 0x3D0,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let archive = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(crate::platform::rel(0x807E_BDA8u32).wrapping_add(index.wrapping_mul(4)) as usize),
        platform::read_u32(crate::platform::rel(0x807E_BDD8u32).wrapping_add(index.wrapping_mul(4)) as usize)
    );
    platform::write_u32(this + 0x3EC, archive);
    let model = abi_call2!(
        0x8023_9E30,
        this + 0x3EC,
        platform::read_u32(crate::platform::rel(0x807E_BE10u32).wrapping_add(index.wrapping_mul(4)) as usize)
    );
    let mut model_binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        0x8016_9D90,
        this + 0x3F0,
        model_binding.as_mut_ptr() as u32,
        this + 0x3D0,
        0x224,
        1,
        0
    );
    abi_call1!(0x8006_4BE0, this + 0x3F0);
    let pane = abi_call2!(
        0x8023_A270,
        this + 0x3EC,
        platform::read_u32(crate::platform::rel(0x807E_BE20u32).wrapping_add(index.wrapping_mul(4)) as usize)
    );
    platform::write_u32(this + 0x430, pane);
    let mut model_argument = crate::platform::GuestLocal::new( [model]);
    let mut pane_argument = crate::platform::GuestLocal::new( [pane]);
    abi_call6!(
        0x8016_7420,
        this + 0x434,
        model_argument.as_mut_ptr() as u32,
        pane_argument.as_mut_ptr() as u32,
        this + 0x3D0,
        0,
        1
    );
    let mut attach = crate::platform::GuestLocal::new( [platform::read_u32(this + 0x430)]);
    abi_call5!(
        0x8016_7800,
        this + 0x434,
        this + 0x3F0,
        attach.as_mut_ptr() as u32,
        0,
        0
    );
    abi_call3!(0x8016_7B60, this + 0x434, 0, 0);
    call_f32_u32x2(
        0x8016_9F80,
        platform::read_f32(crate::platform::rel(0x807C_9454)),
        (this + 0x3F0) as u32,
        (this + 0x434) as u32,
    );
    abi_call1!(0x8006_90E0, this + 0x3D0);
}

/// Resets the effect actor, runs the transform writer and returns `1`.
///
/// # Original
/// - Ghidra: `FUN_8067A330` at `0x8067A330` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a330_FUN_8067a330.c`
///
/// # Arguments
/// * `this` - live actor from [`fn_8067a000`].
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Runs interface slot `+0x10` on `+0x394`, calls [`fn_8067a3e0`] and
/// `0x80064F50(this, 0)`.
///
/// # Safety
/// The `+0x394` interface must be live.
///
/// # Confidence
/// high - the slot, the helper call and the constant return are literal.
pub unsafe fn fn_8067a330(this: usize) -> u32 {
    vmethod0(this + 0x394, 0x10);
    platform::in_frame(crate::platform::rel(0x8067_A3E0u32), || fn_8067a3e0(this));
    abi_call2!(0x8006_4F50, this, 0);
    1
}

/// Rebuilds the effect actor's NW4R transform from its position and rotation.
///
/// Copies the position (`+0xAC..+0xB4`) and the three rotation halfwords
/// (`+0x100`, `+0x102`, `+0x104`), runs `0x80064AF0`, builds the matrix at
/// `+0x7C` with `0x801C0BD0`, installs yaw/pitch/roll through
/// `0x8016EDD0`/`0x8016ECB0`/`0x8016EEF0`, attaches the matrix and the
/// `+0xDC` block, and rebinds the animation sample.
///
/// # Original
/// - Ghidra: `FUN_8067A3E0` at `0x8067A3E0` (228 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a3e0_FUN_8067a3e0.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`, rotation `+0x100`, matrix `+0x7C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the matrix and rotation blocks and the model transform at `+0x3F0`.
///
/// # Safety
/// The actor and its `+0x3F0` model must be live.
///
/// # Confidence
/// high - the sequence matches [`fn_80674e50`] field for field.
pub unsafe fn fn_8067a3e0(this: usize) {
    let mut position = crate::platform::GuestLocal::new( [
        platform::read_f32(this + 0xAC),
        platform::read_f32(this + 0xB0),
        platform::read_f32(this + 0xB4),
    ]);
    let rotation = crate::platform::GuestLocal::new( [
        platform::read_u16(this + 0x100),
        platform::read_u16(this + 0x102),
        platform::read_u16(this + 0x104),
    ]);
    abi_call3!(
        0x8006_4AF0,
        position.as_mut_ptr() as u32,
        rotation.as_ptr() as u32,
        1
    );
    call_f32x3_u32(
        0x801C_0BD0,
        position[0],
        position[1],
        position[2],
        (this + 0x7C) as u32,
    );
    let yaw = crate::platform::GuestLocal::new( [rotation[1]]);
    abi_call2!(0x8016_EDD0, this + 0x7C, yaw.as_ptr() as u32);
    let pitch = crate::platform::GuestLocal::new( [rotation[0]]);
    abi_call2!(0x8016_ECB0, this + 0x7C, pitch.as_ptr() as u32);
    let roll = crate::platform::GuestLocal::new( [rotation[2]]);
    abi_call2!(0x8016_EEF0, this + 0x7C, roll.as_ptr() as u32);
    abi_call2!(0x8016_A170, this + 0x3F0, this + 0x7C);
    abi_call2!(0x8016_A150, this + 0x3F0, this + 0xDC);
    abi_call2!(0x8016_A1A0, this + 0x3F0, 0);
    platform::in_frame(crate::platform::rel(0x8067_A4D0u32), || fn_8067a4d0(this));
}

/// Samples animation frame `0` and copies it into the `+0x46C` clip state.
///
/// # Original
/// - Ghidra: `FUN_8067A4D0` at `0x8067A4D0` (68 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a4d0_FUN_8067a4d0.c`
///
/// # Arguments
/// * `this` - live actor whose `+0x3F0` model is initialised.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the 52-byte stack sample into `+0x46C`.
///
/// # Safety
/// `this + 0x3F0` and `this + 0x46C` must be valid.
///
/// # Confidence
/// high - the frame index and both call arguments are literal.
pub unsafe fn fn_8067a4d0(this: usize) {
    let mut sample = crate::platform::GuestLocal::new( [0u32; 13]); // 52-byte animation sample
    abi_call3!(
        0x8016_8180,
        this + 0x3F0,
        0,
        sample.as_mut_ptr() as u32
    );
    abi_call2!(0x8016_F130, sample.as_mut_ptr() as u32, this + 0x46C);
}

/// Emits the two ice-hit bursts and queues sound `0x51F`.
///
/// # Original
/// - Ghidra: `FUN_8067A6B0` at `0x8067A6B0` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a6b0_FUN_8067a6b0.c`
///
/// # Arguments
/// * `this` - live actor; position `+0xAC`, rotation `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits `Wm_en_burst_m` (`0x807EBE30`) and
/// `Wm_en_firesnk_icehitsmk_h` (`0x807EBE40`), queues sound `0x51F` and releases
/// the actor through `0x80162510`.
///
/// # Safety
/// `this` must be live and the effect manager initialised.
///
/// # Confidence
/// high - both effect names, the sound id and the release call are explicit.
pub unsafe fn fn_8067a6b0(this: usize) {
    abi_call5!(0x8016_C890, crate::platform::rel(0x807E_BE30u32), 0, this + 0xAC, 0, this + 0xDC);
    abi_call5!(0x8016_C890, crate::platform::rel(0x807E_BE40u32), 0, this + 0xAC, 0, this + 0xDC);
    let sound_owner = platform::read_u32(0x8042_9D60);
    let mut position = crate::platform::GuestLocal::new( [0u8; 16]);
    abi_call2!(0x8006_A4B0, position.as_mut_ptr() as u32, this + 0xAC);
    abi_call4!(
        0x8019_8C30,
        sound_owner,
        0x51F,
        position.as_mut_ptr() as u32,
        0
    );
    abi_call1!(0x8016_2510, this);
}

/// Dispatches the `Wm_la_magicattack` effect for the current variant.
///
/// Calls virtual slot `+0xA0` on the `+0x47C` effect interface with the name
/// selected by `+0x478` from the table at `0x807EBEE8`, the transform block at
/// `+0x46C` and the rotation block at `+0xDC`.
///
/// # Original
/// - Ghidra: `FUN_8067A750` at `0x8067A750` (56 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a750_FUN_8067a750.c`
///
/// # Arguments
/// * `this` - live actor; effect interface `+0x47C`, variant `+0x478`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one `Wm_la_magicattack` variant through the effect interface.
///
/// # Safety
/// The `+0x47C` interface and the `0x807EBEE8` table must be valid.
///
/// # Confidence
/// high - the table, the slot and the five arguments are literal; Ghidra's
/// jump-table warning comes from the indirect call itself.
pub unsafe fn fn_8067a750(this: usize) {
    let index = platform::read_i32(this + 0x478) as u32;
    let vtable = platform::read_u32(this + 0x47C) as usize;
    let function = platform::read_u32(vtable + 0xA0) as usize;
    abi_call6!(
        function,
        this + 0x47C,
        platform::read_u32(crate::platform::rel(0x807E_BEE8u32).wrapping_add(index.wrapping_mul(4)) as usize),
        0,
        this + 0x46C,
        0,
        this + 0xDC
    );
}

/// Dispatches through the `0x807FBF38` table selected by `this + 0x478`.
///
/// # Original
/// - Ghidra: `FUN_8067a790` at `0x8067A790` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a790_FUN_8067a790.c`
///
/// # Arguments
/// * `this` - object holding the table index at `+0x478` and the `+0xAC`
///   three-float position passed as the third argument.
///
/// # Returns
/// The `0x8016C890` result.
///
/// # Side effects
/// Runs the five-argument `0x8016C890` loader using `table[index]` as its path
/// id.
///
/// # Safety
/// `this + 0x478` must be a valid index into the `0x807FBF38` word table.
///
/// # Confidence
/// high - the `lwzx` table load, the `+0x478` index, the `+0xAC` position and
/// the five `r3..r7` arguments are literal.
pub unsafe fn fn_8067a790(this: usize) -> u32 {
    let index = platform::read_u32(this + 0x478) as usize;
    let entry = platform::read_u32(crate::platform::rel(0x807F_BF38) + index * 4);
    abi_call5!(0x8016_C890, entry, 0, this + 0xAC, 0, 0)
}

/// Deleting destructor: runs the `0x8015_F800` teardown and optionally frees.
///
/// # Original
/// - Ghidra: `FUN_8067acd0` at `0x8067ACD0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067acd0_FUN_8067acd0.c`
///
/// # Arguments
/// * `this` - object with the `0x8015_F800` base, or `0`.
/// * `free` - positive when the caller owns the storage.
///
/// # Returns
/// `this` unchanged.
///
/// # Side effects
/// `0x8015_F800(this, 0)` when `this != 0` and `0x802B_9280(this)` when
/// `free > 0`.
///
/// # Safety
/// `this` must be null or a live object with a `0x8015_F800`-compatible base.
///
/// # Confidence
/// high - byte-identical twin of [`fn_80674840`]; the guard, `li r4,0` and the
/// `ble` free test are literal.
pub unsafe fn fn_8067acd0(this: usize, free: i32) -> usize {
    if this != 0 {
        abi_call2!(0x8015_F800, this, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, this);
        }
    }
    this
}

/// Turns the offset from the current position to the point at `+0x460` into a
/// facing angle and a two-component polar velocity.
///
/// The raw body computes `delta = target - position`, feeds `(dy, dx)` to the
/// `atan2`-style helper at `0x801611C0`, stores `angle - 0x4000` at `+0x104`,
/// and then writes `radius * cos(angle)` to `+0xE8` and `radius * sin(angle)`
/// to `+0xEC`, where the radius is `1.333333..` or `2.0` selected by bit 0 of
/// `this + 4`.
///
/// # Original
/// - Ghidra: `FUN_8067a520` at `0x8067_A520` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067a520_FUN_8067a520.c`
///
/// # Arguments
/// * `this` - live actor; position at `+0xAC..+0xB4`, destination at
///   `+0x460..+0x468`, flag word at `+4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the `i16` angle `+0x104`, the two `f32` velocity words `+0xE8` and
/// `+0xEC`, and the `f32` zero at `+0xF0`. Calls `0x801611C0`, `0x80237C40` and
/// `0x80237BD0`.
///
/// # Safety
/// `this` must be live and the three float helpers callable. `+0x104`,
/// `+0xE8`, `+0xEC` and `+0xF0` must belong to the object.
///
/// # Confidence
/// high - the two `GQR3` loads are the established unsigned-16-bit sample form
/// (`value as u16 as f32`), every offset and constant is read out of the ELF,
/// and the `+0x468 - +0xB4` delta is provably dead (it is only spilled). The
/// only inference is which of `0x80237C40`/`0x80237BD0` is sine and which is
/// cosine; the calls themselves are literal.
pub unsafe fn fn_8067a520(this: usize) {
    let delta_x = platform::read_f32(this + 0x460) - platform::read_f32(this + 0xAC);
    // observed: f1 = dy (source - 0xB0), f2 = dx (source - 0xAC) at the call.
    let delta_y = platform::read_f32(this + 0x464) - platform::read_f32(this + 0xB0);
    // observed: the +0x468 - +0xB4 delta is computed and spilled but never read.
    let _delta_z = platform::read_f32(this + 0x468) - platform::read_f32(this + 0xB4);

    // unknown: 0x801611C0 is the atan2-style (y, x) -> s16 angle helper. Its
    // result arrives in r3; the export's `extsh` renders it as a short.
    let angle = call_f32x2_u32(0x8016_11C0, delta_y, delta_x, 0) as u16 as i16;
    platform::write_u16(this + 0x104, angle.wrapping_sub(0x4000) as u16);

    // observed: `lfsx f31, r4, r0` with `r4 = 0x807C9460 + (flags & 1) * 4`.
    let selector = (platform::read_u32(this + 4) & 1) as usize * 4;
    let radius = platform::read_f32(crate::platform::rel(0x807C_9460) + selector);
    let turn = (angle as u16) as f32 * platform::read_f32(crate::platform::rel(0x807C_9468));

    platform::write_f32(this + 0xE8, radius * f32_of_f32(0x8023_7C40, turn));
    platform::write_f32(this + 0xF0, platform::read_f32(crate::platform::rel(0x807C_9408)));
    platform::write_f32(this + 0xEC, radius * f32_of_f32(0x8023_7BD0, turn));
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_8067adf0` at `0x8067ADF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067adf0_FUN_8067adf0.c`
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
/// - Ghidra: `FUN_8067adf0` at `0x8067ADF0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067adf0_FUN_8067adf0.c`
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
pub unsafe fn fn_8067adf0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x24`.
///
/// # Original
/// - Ghidra: `FUN_8067ae20` at `0x8067AE20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067ae20_FUN_8067ae20.c`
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
/// - Ghidra: `FUN_8067ae20` at `0x8067AE20` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8067ae20_FUN_8067ae20.c`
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
pub unsafe fn fn_8067ae20(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x24)
}
