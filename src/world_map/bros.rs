//! `daWmBros_c`: the roaming enemy group of the world map (`bros` model), 12
//! functions.
//!
//! Start at [`da_wm_bros_create_model`] (it loads the model and its clips). The fields are
//! typed by the [`DaWmBros`] view of guest memory
//! (`layouts/worldmap/daWmBros_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecReplayOffsetEffectBase;
use crate::game::layouts::{DBaseActor, DaWmBros, FBase, SceneA18C};
use super::engine::*;

/// Data table at `0x8031_BEFC`, indexed by `find_node_name_index_for_class_8078c840`.
const TBL_8031BEFC: usize = 0x8031_BEFC;

/// Data table at `0x8081_A1E8`, indexed by `find_node_name_index_for_class_8078c840`.
const TBL_8081A1E8: usize = 0x8081_A1E8;

/// `"bros"`
const STR_BROS: usize = 0x8081_A274;
/// `"g3d/bros.brres"`
const STR_G3D_BROS_BRRES: usize = 0x8081_A264;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_A27C;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_A290;


/// Constructs an actor in place, installing two vtables and two sub-objects.
///
/// Installs vtable `0x8031BF68` at `+0x60`, initialises the object at `+0x184`,
/// replaces the vtable with `0x8081A2A0`, initialises the animation holder at
/// `+0x6E8` and the motion holder at `+0x704`, sets the interface vtable
/// `0x803295D8` at `+0x744` (with two zeroed words at `+0x748`/`+0x74C`),
/// initialises `+0x750`, replaces the interface vtable with `0x80329548`,
/// clears `+0x76C`, and builds one `0x38`-byte element at `+0x770`.
///
/// # Original
/// - Ghidra: `FUN_8078c260` at `0x8078C260` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c260_FUN_8078c260.c`
///
/// # Arguments
/// * `object` - pre-allocated actor object.
///
/// # Returns
/// `object`.
///
/// # Side effects
/// Writes the object fields and runs five embedded constructors.
///
/// # Safety
/// `object` must point to a writable object of this class and every called
/// constructor must be initialised.
///
/// # Confidence
/// medium - every store and call is literal; the base constructor
/// `0x800F5FD0` is printed without its `this` argument, which is re-supplied
/// from the call site.
pub unsafe fn da_wm_bros_ctor(object: usize) -> usize {
    let bros = DaWmBros::at(object);
    // observed: Ghidra drops the `this` argument of 0x800F5FD0.
    abi_call1!(D_WM_DEMO_ACTOR_CT, object);
    platform::write_u32(object + DaWmBros::OFFSET_VPTR, 0x8031_BF68);
    // unknown: 0x800F6F40 initialises the +0x184 sub-object.
    abi_call1!(0x800F_6F40, object + 0x184);
    platform::write_u32(object + DaWmBros::OFFSET_VPTR, crate::platform::rel(0x8081_A2A0));
    // unknown: 0x80069020 initialises the +0x6E8 animation holder.
    abi_call1!(D_HEAP_ALLOCATOR_CT, bros.heap_allocator_addr());
    // unknown: 0x80169CD0 initialises the +0x704 motion holder.
    abi_call1!(MDL_CT, bros.model_addr());
    bros.set_unk_744(0x8032_95D8);
    bros.set_unk_748(0);
    bros.set_unk_74c(0);
    // unknown: 0x8016A5E0 initialises the +0x750 interface object.
    abi_call1!(M_ALLOCATOR_CT, object + 0x750);
    bros.set_unk_744(0x8032_9548);
    bros.set_unk_76c(0);
    // unknown: 0x802DC9A0 builds one 0x38-byte element using the element
    // constructor 0x806F0060 and destructor 0x8064B270.
    abi_call5!(CONSTRUCT_ARRAY, object + 0x770, crate::platform::rel(0x806F_0060u32), crate::platform::rel(0x8064_B270u32), 0x38, 1);
    object
}


/// Registers an unnamed class object.
///
/// # Original
/// `FUN_8078D1B0`, `0x8078D1B0`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/8078d1b0_FUN_8078d1b0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x8081A11C..0x8081A130` and `0x80832DEC`; calls [`push_registry_node_80600160`]
/// with node `0x80832DE0`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn register_class_object_8078d1b0() {
    platform::write_u32(crate::platform::rel(0x8081_A11C), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_A128), platform::read_u32(crate::platform::rel(0x807C_FD40)));
    platform::write_u32(crate::platform::rel(0x8081_A12C), platform::read_u32(crate::platform::rel(0x807C_FD44)));
    platform::write_u32(crate::platform::rel(0x8081_A130), platform::read_u32(crate::platform::rel(0x807C_FD48)));
    push_registry_node_80600160(0, crate::platform::rel(0x8078_D240), crate::platform::rel(0x8083_2DE0));
    platform::write_u32(crate::platform::rel(0x8083_2DEC), platform::read_u32(0x8042_CF84));
}

/// Starts the object's animation only while its class index is below two.
///
/// The low nibble of the type word at `+0x04` is the class index; when it is
/// `0` or `1` the function plays the `0x16`-entry animation table
/// `0x8081A1E8` and then advances the animation at `+0x00`.
///
/// # Original
/// - Ghidra: `FUN_8078c6d0` at `0x8078C6D0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c6d0_FUN_8078c6d0.c`
///
/// # Arguments
/// * `this` - actor whose `+0x04` word selects the animation set.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May bind and start an animation, then steps the animation frame.
///
/// # Safety
/// `this` must point to a live object with the animation fields.
///
/// # Confidence
/// medium - the guard, table and call arguments are literal; the two callees
/// are unnamed NW4R animation helpers.
pub unsafe fn init_bros_enemy_8078c6d0(this: usize) {
    let fbase = FBase::at(this);
    if (fbase.params() & 0xF) < 2 {
        // unknown: 0x800F7560 binds the animation table 0x8081A1E8.
        abi_call4!(0x800F_7560, this, crate::platform::rel(0x8081_A1E8u32), 0x16, 1);
    }
    // unknown: 0x800F78E0 advances the bound animation.
    abi_call1!(D_WM_ENEMY_INIT_EXEC, this);
}

/// Creates/attaches the object's animation, returning whether it succeeded.
///
/// # Original
/// - Ghidra: `FUN_8078c790` at `0x8078C790` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c790_FUN_8078c790.c`
///
/// # Arguments
/// * `object` - object that owns the animation.
///
/// # Returns
/// The nonzero handle produced by `0x800F7DA0`, or zero.
///
/// # Side effects
/// On success calls `0x800F8AD0` and `0x800F8A80` with `object`.
///
/// # Safety
/// `object` must be a live object of this class.
///
/// # Confidence
/// medium - the guard and both follow-up calls are literal; `0x800F7DA0` is
/// printed without arguments, so its argument list is not recoverable.
pub unsafe fn d_mini_game_cannon_do_walk(object: usize) -> i32 {
    // r3 = object (0x8078C7A8).
    let handle = platform::call1(D_WM_ENEMY_DO_WALK, object as u32) as i32;
    if handle != 0 {
        // unknown: 0x800F8AD0 / 0x800F8A80 configure the new animation.
        abi_call1!(0x800F_8AD0, object);
        abi_call1!(D_WM_ENEMY_DELETE_SOUND, object);
    }
    handle
}

/// Finds the animation-table entry that matches the object's class index.
///
/// Walks the `0x16`-entry pointer table `0x8081A1E8`. For each entry it takes
/// the length from `0x802DC69C` and compares the name with `0x802E1BD0`
/// against the per-class table at `0x8031BEFC + ((+0x04 >> 2) & 0x3C)`.
///
/// # Original
/// - Ghidra: `FUN_8078c840` at `0x8078C840` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c840_FUN_8078c840.c`
///
/// # Arguments
/// * `this` - object whose `+0x04` word selects the class table.
///
/// # Returns
/// The matching table index, or `-1` when no entry matches.
///
/// # Side effects
/// None beyond the two string helpers.
///
/// # Safety
/// `this` must be readable at `+0x04` and the two tables must be readable.
///
/// # Confidence
/// high - the loop bound, table address, mask and comparison are literal.
pub unsafe fn find_node_name_index_for_class_8078c840(this: usize) -> i32 {
    let fbase = FBase::at(this);
    let class_word = fbase.params();
    let names = platform::read_u32(TBL_8031BEFC + (((class_word >> 2) & 0x3C) as usize));
    let mut index = 0u32;
    while index < 0x16 {
        let name = platform::read_u32(crate::platform::rel(TBL_8081A1E8) + (index as usize) * 4);
        let length = abi_call1!(0x802D_C69C, name);
        if abi_call3!(0x802E_1BD0, names, name, length) == 0 {
            return index as i32;
        }
        index += 1;
    }
    -1
}

/// Re-plays an effect offset by a fixed vector and latches the `+0x7B0` flag.
///
/// Builds a three-word vector from the object position at `+0xAC..+0xB4` with
/// the constants `0x807CFD10` and `0x807CFD3C` added to the two horizontal
/// components, then calls the effect helper `0x800F85F0` with the constant
/// `0x807CFCC4` and the table `0x807CFCF8`.
///
/// # Original
/// - Ghidra: `FUN_8078c990` at `0x8078C990` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c990_FUN_8078c990.c`
///
/// # Arguments
/// * `this` - object holding the source position at `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Spawns one effect and writes byte 1 to `+0x7B0`.
///
/// # Safety
/// `this` must point to a live object with the position fields.
///
/// # Confidence
/// medium - the vector build and stores are literal; the `(double)` cast is
/// Ghidra's rendering of a single-precision `lfs`, and the callee is unnamed.
pub unsafe fn replay_offset_effect_8078c990(this: usize) {
    let bros = DaWmBros::at(this);
    let body = DBaseActor::at(this);
    let mut offset = crate::platform::GuestLocal::new( [0u32; 3]);
    let base = offset.as_mut_ptr() as usize;
    platform::write_f32(
        base,
        body.pos().x() + platform::read_f32(crate::platform::rel(0x807C_FD10)),
    );
    RecReplayOffsetEffectBase::at(base).set_unk_4(body.pos().y() + platform::read_f32(crate::platform::rel(0x807C_FD3C)));
    RecReplayOffsetEffectBase::at(base).set_unk_8(body.pos().z().to_bits());
    // unknown: 0x800F85F0 spawns the effect at the offset vector.
    call_f32_u32x3(
        0x800F_85F0,
        platform::read_f32(crate::platform::rel(0x807C_FCC4)),
        this as u32,
        base as u32,
        crate::platform::rel(0x807C_FCF8),
    );
    bros.set_unk_7b0(1);
}

/// Feeds the `0x8078CFA0(this)` result into the `0x8042A18C` global call.
///
/// # Original
/// - Ghidra: `FUN_8078d0a0` at `0x8078D0A0` (60 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078d0a0_FUN_8078d0a0.c`
///
/// # Arguments
/// * `this` - first argument for `0x8078CFA0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801002C0(*(0x8042A18C), 0x8078CFA0(this))`.
///
/// # Safety
/// The global must hold a live object and `this` must be valid.
///
/// # Confidence
/// high - the recomputed `-0x5E74` global, the `mr r4,r3` result forward and
/// both direct calls are literal.
pub unsafe fn call_8078cfa0_then_wm_map_get_index_8078d0a0(this: usize) {
    let result = abi_call1!(crate::platform::rel(0x8078_CFA0), this);
    abi_call2!(DA_WM_MAP_GET_INDEX, platform::read_u32(0x8042_A18C), result);
}

/// Builds the `bros` archive model, its clip pair and the class animation.
///
/// Opens the render block at `+0x6E8`, loads `g3d/bros.brres` through the
/// `bros` sub-archive, binds the model pane at `+0x704` with size `0x224`,
/// attaches the `walk` clip at `+0x770` and the second clip at `+0x744`
/// (`0x8023A200` on the pointer at `0x8081A260`), applies `1.0`/`0.0`/`3.0`
/// timings, then runs both panes through virtual slot `+0x18` and finishes with
/// the `character_SV` / `g3d/model.brres` model.
///
/// # Original
/// - Ghidra: `FUN_8078c500` at `0x8078_C500` (424 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078c500_FUN_8078c500.c`
///
/// # Arguments
/// * `this` - live object; Ghidra prints no parameters and recovers the
///   receiver through the `0x802DCD6C` register-save thunk (`mr r25,r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x6E8`, `+0x704`, `+0x744`, `+0x770`, `+0x7A4` and the model at
/// `+0x00`; no allocation of its own.
///
/// # Safety
/// `this` must be a constructed object of this class and the resource manager
/// at `G_RES_MNG` must be up.
///
/// # Confidence
/// high - same call sequence and argument order as [`da_wm_jugem_create_model`]; all four
/// strings (`0x8081A264 = "g3d/bros.brres"`, `0x8081A274 = "bros"`,
/// `0x8081A27C = "character_SV"`, `0x8081A290 = "g3d/model.brres"`), the two
/// loaded pointer words (`0x8081A254 -> "walk"`, `0x8081A260 -> "bros"`) and
/// the float constants `1.0`/`0.0`/`3.0` were read out of the REL.
pub unsafe fn da_wm_bros_create_model(this: usize) {
    let bros = DaWmBros::at(this);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        bros.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    // observed: r1+0x1C is the one-word archive holder.
    let mut archive = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_BROS), // "bros"
        crate::platform::rel(STR_G3D_BROS_BRRES)  // "g3d/bros.brres"
    )]);
    let mut model = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_MDL,
        archive.as_mut_ptr() as u32,
        crate::platform::rel(STR_BROS)
    ));
    abi_call6!(
        MDL_CREATE,
        bros.model_addr(),
        (model.as_mut_ptr() as *mut u32) as u32,
        bros.heap_allocator_addr(),
        0x224,
        1,
        0
    );

    let walk = abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        archive.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_A254)) // "walk"
    );
    // observed: the two arguments are the adjacent words at r1+0x18 (model) and
    // r1+0x14 (clip), i.e. one two-word stack pair.
    let mut pair = crate::platform::GuestLocal::new( [walk, *model]);
    abi_call5!(
        ANM_CHR_CREATE,
        this + 0x770,
        (pair.as_mut_ptr().add(1) as *mut u32) as u32,
        (pair.as_mut_ptr().add(0) as *mut u32) as u32,
        bros.heap_allocator_addr(),
        0
    );
    bros.set_unk_7a4(0);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_FD24)),
        (this + 0x770) as u32,
    );

    let clip = abi_call2!(
        RES_FILE_GET_RES_ANM_TEX_PAT,
        archive.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(0x8081_A260)) // "bros"
    );
    // observed: r1+0x10 holds the model and r1+0x0C this clip, again adjacent.
    let mut second = crate::platform::GuestLocal::new( [clip, *model]);
    abi_call6!(
        ANM_TEX_PAT_CREATE,
        this + 0x744,
        (second.as_mut_ptr().add(1) as *mut u32) as u32,
        (second.as_mut_ptr().add(0) as *mut u32) as u32,
        bros.heap_allocator_addr(),
        0,
        1
    );
    abi_call3!(ANM_TEX_PAT_SET_PLAY_MODE, this + 0x744, 1, 0);
    call_f32_u32x2(
        ANM_TEX_PAT_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_FD30)),
        (this + 0x744) as u32,
        0,
    );
    call_f32_u32x2(
        ANM_TEX_PAT_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_FD34)),
        (this + 0x744) as u32,
        0,
    );

    vmethod1(this + 0x704, 0x18, (this + 0x770) as u32);
    vmethod1(this + 0x704, 0x18, (this + 0x744) as u32);
    abi_call1!(0x800F_2A30, bros.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, bros.heap_allocator_addr());
    abi_call5!(
        0x800F_6710,
        this,
        crate::platform::rel(STR_CHARACTER_SV), // "character_SV"
        crate::platform::rel(STR_G3D_MODEL_BRRES), // "g3d/model.brres"
        crate::platform::rel(STR_CHARACTER_SV),
        1
    );
}

/// Runs the blink/oscillation step machine driven by the `+0x6BC`/`+0x7AC` counters.
///
/// # Original
/// - Ghidra: `FUN_8078cd10` at `0x8078CD10` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078cd10_FUN_8078cd10.c`
///
/// # Arguments
/// * `this` - object with the hold counter `+0x6BC`, the lifetime timer
///   `+0x7AC` and the signed step `+0x7A8`.
///
/// # Returns
/// `1` when the lifetime timer reached zero, otherwise `0`.
///
/// # Side effects
/// While the hold counter is positive it plays `0x800F64C0(this, step, 1)` and
/// decrements `+0x6BC`; when it is exhausted the timer is decremented and, if
/// still positive, `+0x6BC` resets to `10` and the step is negated in place.
///
/// # Safety
/// `this` must be a live object of this class.
///
/// # Confidence
/// high - the `ble`/`bne` guards, the `lha` sign extension, the `10` reload and
/// the `neg`/`sth` pair are literal.
pub unsafe fn run_oscillation_step_8078cd10(this: usize) -> u32 {
    let bros = DaWmBros::at(this);
    if bros.unk_6bc() <= 0 {
        let timer = bros.unk_7ac() - 1;
        bros.set_unk_7ac(timer);
        if timer == 0 {
            return 1;
        }
        bros.set_unk_6bc(10);
        // observed: `lha` then `neg` then `sth` negates the signed 16-bit step.
        let step = (bros.unk_7a8() as i16).wrapping_neg();
        bros.set_unk_7a8(step as u16);
    } else {
        abi_call3!(
            0x800F_64C0,
            this,
            (bros.unk_7a8() as i16) as i32 as u32,
            1
        );
        bros.set_unk_6bc(bros.unk_6bc() - 1);
    }
    0
}

/// Returns the entry of the `0x8081A1E8` name table selected by skipping `F` names.
///
/// # Original
/// - Ghidra: `FUN_8078cfa0` at `0x8078CFA0` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078cfa0_FUN_8078cfa0.c`
///
/// # Arguments
/// * `index` - zero-based rank counted only over names that do **not** start
///   with `'F'`.
///
/// # Returns
/// The pointer word at `0x8081A1E8 + i * 4`, where `i` is the table position
/// reached when `index` went negative (or `22` when the scan ran out).
///
/// # Side effects
/// None.
///
/// # Safety
/// The table read walks up to index `22`; the shipped table has 22 entries and
/// the word at index `22` is the first word past it.
///
/// # Confidence
/// high - the 11-iteration `bdnz` loop, the `'F'` (`0x46`) compares, the
/// `-1` decrements and the final `lwzx r3,table,r6*4` are literal; the table is
/// a flat array of 22 name pointers (`Fa00`, `K201`, ... `K301`).
pub unsafe fn select_name_entry_by_skip_8078cfa0(index: i32) -> usize {
    let mut remaining = index;
    let mut i = 0usize;
    let mut pairs = 11i32;
    loop {
        if platform::read_u8(ptr_at(crate::platform::rel(0x8081_A1E8) + i * 4)) == b'F' {
            remaining -= 1;
        }
        if remaining < 0 {
            break;
        }
        i += 1;
        if platform::read_u8(ptr_at(crate::platform::rel(0x8081_A1E8) + i * 4)) == b'F' {
            remaining -= 1;
        }
        if remaining < 0 {
            break;
        }
        i += 1;
        pairs -= 1;
        if pairs == 0 {
            break;
        }
    }
    ptr_at(crate::platform::rel(0x8081_A1E8) + i * 4)
}

/// Counts the leading `'F'` names of the `0x8081A1E8` table that match a prefix.
///
/// # Original
/// - Ghidra: `FUN_8078d020` at `0x8078D020` (128 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078d020_FUN_8078d020.c`
///
/// # Arguments
/// * `name` - 4-character key compared against each table name with
///   `0x802E1BD0(entry, name, 4)`.
///
/// # Returns
/// The number of matching entries whose first byte is `'F'` (`0x46`), counted
/// before the scan stops.
///
/// # Side effects
/// None. The `0x802DCD74`/`0x802DCDC0` calls in the export are the compiler's
/// `_savegpr_27`/`_restgpr_27` thunks, not semantic calls; `r3` carries the
/// count out through the restore.
///
/// # Safety
/// `name` must point to at least 4 readable bytes; the table read stops at 22
/// entries.
///
/// # Confidence
/// high - the compare-and-break loop, the `0x46` compare, the two counters and
/// the `0x16` bound are literal; the `bl`/`blr` save/restore pair is the
/// documented non-semantic thunk family.
pub unsafe fn count_matching_f_names_8078d020(name: u32) -> u32 {
    let mut found = 0u32;
    let mut i = 0usize;
    loop {
        let entry = ptr_at(crate::platform::rel(0x8081_A1E8) + i * 4);
        if abi_call3!(0x802E_1BD0, entry, name, 4) == 0 {
            break;
        }
        if platform::read_u8(entry) == b'F' {
            found += 1;
        }
        i += 1;
        if i >= 22 {
            break;
        }
    }
    found
}

/// Tests an id against the current object and the scene's actor-name table.
///
/// # Original
/// - Ghidra: `FUN_8078d0e0` at `0x8078D0E0` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078d0e0_FUN_8078d0e0.c`
///
/// # Arguments
/// * `this` - value subtracted from the resolved table index.
/// * `id` - id compared with the `0x8078D0A0` result and looked up in the scene.
///
/// # Returns
/// `1` when the `0x8078D0A0` result equals `id`, or when the table resolves to
/// `6`, or when the resolved difference is `< 2` or `== 5`; otherwise `0`.
///
/// # Side effects
/// Calls `0x8078D0A0`, `0x800F56B0` and `0x8078D020`, then normalises the
/// difference with `0x802DE514`.
///
/// # Safety
/// `*(0x8042A18C)` must be the live scene object with a valid `+0x338C` index.
///
/// # Confidence
/// high - the `0x16518` stride (`0x10000 + 25880`), the `+0x3394` slot and the
/// signed `cmpi ...,2` / `cmpi ...,5` pair are literal; the value returned by
/// `0x8078D0A0` is the `r3` its final `bl 0x801002C0` leaves behind, which is why
/// it is called through `abi_call1!`.
pub unsafe fn check_id_matches_object_8078d0e0(this: usize, id: u32) -> u32 {
    if abi_call1!(crate::platform::rel(0x8078_D0A0), this) == id {
        return 1;
    }
    let scene = platform::read_u32(0x8042_A18C) as usize;
    let world_scene = SceneA18C::at(scene);
    let slot = scene + (world_scene.unk_338c() as u32) as usize * 0x16518 + 0x3394;
    let name = abi_call2!(D_CSV_DATA_GET_POINT_NAME, slot, id);
    let state = abi_call1!(crate::platform::rel(0x8078_D020), name);
    if state == 6 {
        return 0;
    }
    let delta = abi_call1!(0x802D_E514, state.wrapping_sub(this as u32)) as i32;
    if delta < 2 || delta == 5 {
        1
    } else {
        0
    }
}
