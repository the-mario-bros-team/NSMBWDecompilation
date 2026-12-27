//! `daWmHanachan_c`: the Wiggler on the world map (`hanachan` model, head and
//! four body segments), 22 functions.
//!
//! Start at [`da_wm_hanachan_create_model`] (it loads the body segments and head). The fields
//! are typed by the [`DaWmHanachan`] view of guest memory
//! (`layouts/worldmap/daWmHanachan_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::WmFloatCell;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{DBaseActor, DWmDemoActor, DaWmHanachan, Rec80764e00Entry, Rec80765ba0Slot, RecDaWmHanachanCalcModel80764c80Element, RecDaWmHanachanCalcModel80765a90Record};
use super::engine::*;

/// `"hanachan_body"`
const STR_HANACHAN_BODY: usize = 0x8081_59E8;
/// `"g3d/hanachan_body.brres"`
const STR_G3D_HANACHAN_BODY_BRRES: usize = 0x8081_59D0;
/// `"hanachan_head"`
const STR_HANACHAN_HEAD: usize = 0x8081_5A10;
/// `"g3d/hanachan_head.brres"`
const STR_G3D_HANACHAN_HEAD_BRRES: usize = 0x8081_59F8;
/// `"character_SV"`
const STR_CHARACTER_SV: usize = 0x8081_5A38;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_5A28;


/// Constructs the `0xDE8`-byte object: base, five array blocks and the
/// `0x807E3E98` sub-object.
///
/// # Original
/// - Ghidra: `FUN_80764550` at `0x80764550` (292 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80764550_FUN_80764550.c`
///
/// # Arguments
/// * `this` - storage to construct in place.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs `0x800F5FD0` and `0x80169CD0`, installs vtable `0x80815A48` at
/// `+0x60` and `0x807E3E98` at `+0x3CC`, and builds the array blocks at
/// `+0x1A8`, `+0x2A8`, `+0x404`, `+0x484` and `+0xDE8` through `0x802DC9A0`.
///
/// # Safety
/// `this` must point to `0xDE8` writable bytes and all constructors must be
/// available.
///
/// # Confidence
/// high - every call address, element size and element count is explicit.
pub unsafe fn da_wm_hanachan_ctor(this: usize) -> usize {
    let hanachan = DaWmHanachan::at(this);
    abi_call1!(D_WM_DEMO_ACTOR_CT, this);
    platform::write_u32(this + DaWmHanachan::OFFSET_VPTR, crate::platform::rel(0x8081_5A48));
    abi_call1!(D_HEAP_ALLOCATOR_CT, this + 0x188);
    hanachan.set_unk_1a4(0);
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x1A8,
        0x8016_9CD0,
        0x8016_9D20,
        0x40,
        4
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x2A8,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        4
    );
    hanachan.set_unk_388(0);
    abi_call1!(MDL_CT, this + 0x38C);
    abi_call1!(FANM_CT, this + 0x3CC);
    hanachan.set_unk_3cc(crate::platform::rel(0x807E_3E98));
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x404,
        0x8016_A2F0,
        0x8016_A340,
        0x0C,
        5
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0x484,
        crate::platform::rel(0x8060_1E60u32),
        crate::platform::rel(0x8060_1CD0u32),
        0x0C,
        200
    );
    hanachan.set_unk_de4(0);
    abi_call5!(
        CONSTRUCT_ARRAY,
        this + 0xDE8,
        crate::platform::rel(0x8076_4680u32),
        crate::platform::rel(0x8076_4690u32),
        0x38,
        5
    );
    this
}


/// Registers an unnamed class object with a conditional default block.
///
/// After the node link, the body copies seven class words and a block of
/// twelve parameter words only when the guard byte at `0x808326F0` is zero,
/// then sets the guard to one.
///
/// # Original
/// `FUN_80765C10`, `0x80765C10`, 296 bytes,
/// `work/ghidra/rel-d_basesNP/export/80765c10_FUN_80765c10.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x8081593C..0x808159A4` and `0x808326EC/0x808326F0`; calls
/// [`push_registry_node_80600160`].
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn register_class_object_with_defaults_80765c10() {
    platform::write_u32(crate::platform::rel(0x8081_593C), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_5948), platform::read_u32(crate::platform::rel(0x807C_EF24)));
    platform::write_u32(crate::platform::rel(0x8081_594C), platform::read_u32(crate::platform::rel(0x807C_EF28)));
    platform::write_u32(crate::platform::rel(0x8081_5950), platform::read_u32(crate::platform::rel(0x807C_EF2C)));
    push_registry_node_80600160(0, crate::platform::rel(0x8076_5D40), crate::platform::rel(0x8083_26E0));
    platform::write_u32(crate::platform::rel(0x8083_26EC), platform::read_u32(0x8042_CF84));
    if platform::read_u8(crate::platform::rel(0x8083_26F0)) == 0 {
        platform::write_u32(crate::platform::rel(0x8081_5964), platform::read_u32(crate::platform::rel(0x807C_EF30)));
        platform::write_u32(crate::platform::rel(0x8081_5968), platform::read_u32(crate::platform::rel(0x807C_EF0C)));
        platform::write_u32(crate::platform::rel(0x8081_596C), platform::read_u32(crate::platform::rel(0x807C_EF34)));
        platform::write_u32(crate::platform::rel(0x8081_5970), platform::read_u32(crate::platform::rel(0x807C_EF38)));
        platform::write_u32(crate::platform::rel(0x8081_5974), platform::read_u32(crate::platform::rel(0x807C_EF0C)));
        platform::write_u32(crate::platform::rel(0x8081_5978), platform::read_u32(crate::platform::rel(0x807C_EF0C)));
        platform::write_u32(crate::platform::rel(0x8081_597C), platform::read_u32(crate::platform::rel(0x807C_EF3C)));
        platform::write_u32(crate::platform::rel(0x8081_5980), platform::read_u32(crate::platform::rel(0x807C_EF0C)));
        platform::write_u32(crate::platform::rel(0x8081_5984), platform::read_u32(crate::platform::rel(0x807C_EF0C)));
        platform::write_u32(crate::platform::rel(0x8081_599C), platform::read_u32(crate::platform::rel(0x807C_EF0C)));
        platform::write_u32(crate::platform::rel(0x8081_59A0), platform::read_u32(crate::platform::rel(0x807C_EF0C)));
        platform::write_u32(crate::platform::rel(0x8081_59A4), platform::read_u32(crate::platform::rel(0x807C_EF40)));
        platform::write_u8(crate::platform::rel(0x8083_26F0), 1);
    }
}

/// Rebuilds the four randomised transforms of the large course object.
///
/// Each of the four generator calls fills a three-float vector, which is then
/// copied verbatim into the live position `+0xAC` and the three bookkeeping
/// transforms at `+0x454`, `+0x460` and `+0x46C`.
///
/// # Original
/// - Ghidra: `FUN_807656b0` at `0x807656B0` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807656b0_FUN_807656b0.c`
///
/// # Arguments
/// * `actor` - the course object; the record array is described in
///   [`fill_offset_array_80765770`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes twelve float words: `+0xAC..+0xB4`, `+0x454..+0x45C`,
/// `+0x460..+0x468` and `+0x46C..+0x474`.
///
/// # Safety
/// `actor` must be live storage for the object.
///
/// # Confidence
/// high - the four generator calls and the twelve copies are literal; only the
/// meaning of the four transforms is `// unknown:`.
pub unsafe fn rebuild_random_transforms_807656b0(actor: usize) {
    let hanachan = DaWmHanachan::at(actor);
    let body = DBaseActor::at(actor);
    // unknown: 0x807658D0 samples a random three-float vector from the range
    // constants at 0x80815964..0x8081596C. It is a paired-single body and is
    // not translated in this lane, so the call stays address-only.
    let mut vector = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(crate::platform::rel(0x8076_58D0), vector.as_mut_ptr() as u32, actor);
    body.pos().set_x(vector[0]);
    body.pos().set_y(vector[1]);
    body.pos().set_z(vector[2]);

    crate::platform::in_frame(crate::platform::rel(0x8076_5860u32), || offset_scene_point_set_b_80765860(vector.as_mut_ptr() as usize, actor));
    hanachan.set_unk_460(vector[0]);
    hanachan.set_unk_464(vector[1]);
    hanachan.set_unk_468(vector[2]);

    crate::platform::in_frame(crate::platform::rel(0x8076_57F0u32), || sample_random_offset_bias_set_a_807657f0(vector.as_mut_ptr() as usize, actor));
    hanachan.set_unk_46c(vector[0]);
    hanachan.set_unk_470(vector[1]);
    hanachan.set_unk_474(vector[2]);

    abi_call2!(crate::platform::rel(0x8076_58D0), vector.as_mut_ptr() as u32, actor);
    hanachan.set_unk_454(vector[0]);
    hanachan.set_unk_458(vector[1]);
    hanachan.set_unk_45c(vector[2]);
}

/// Fills the 200-entry offset array at `+0x484`.
///
/// The same generator [`sample_random_offset_bias_set_a_807657f0`] runs 200 times and each result is stored
/// into the next `0x0C`-stride record, giving a 2,400-byte table of
/// randomised three-float offsets.
///
/// # Original
/// - Ghidra: `FUN_80765770` at `0x80765770` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765770_FUN_80765770.c`
///
/// # Arguments
/// * `actor` - the course object that owns the array.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `actor + 0x484 + index * 0x0C` for `index` in `0..200`.
///
/// # Safety
/// `actor` must have the 2,400-byte array at `+0x484`.
///
/// # Confidence
/// high - the loop bound, the stride and the three stores are literal.
pub unsafe fn fill_offset_array_80765770(actor: usize) {
    let mut record = 0usize;
    let mut index = 0;
    loop {
        let vector = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
        let out = vector.as_mut_ptr() as usize;
        crate::platform::in_frame(crate::platform::rel(0x8076_57F0u32), || sample_random_offset_bias_set_a_807657f0(out, actor));
        WmFloatCell::at(actor + DaWmHanachan::OFFSET_UNK_484 + record).set_value(vector[0]);
        WmFloatCell::at(actor + DaWmHanachan::OFFSET_UNK_488 + record).set_value(vector[1]);
        WmFloatCell::at(actor + DaWmHanachan::OFFSET_UNK_48C + record).set_value(vector[2]);
        index += 1;
        if index >= 200 {
            break;
        }
        record += 0xC;
    }
}

/// Samples one randomised offset with the `0x8081597C` biases.
///
/// The base vector comes from `0x807658D0`; the three per-axis biases at
/// `0x8081597C`, `0x80815980` and `0x80815984` are added in place.
///
/// # Original
/// - Ghidra: `FUN_807657f0` at `0x807657F0` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807657f0_FUN_807657f0.c`
///
/// # Arguments
/// * `out` - receives three `f32` words.
/// * `actor` - forwarded to `0x807658D0`; the export drops the argument because
///   the sampler's prototype is unknown.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`.
///
/// # Safety
/// `out` must hold three floats and `actor` must be live.
///
/// # Confidence
/// medium - the three biased stores are literal; the second argument of
/// `0x807658D0` is recovered from the caller [`rebuild_random_transforms_807656b0`].
pub unsafe fn sample_random_offset_bias_set_a_807657f0(out: usize, actor: usize) {
    let base = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 3]);
    abi_call2!(crate::platform::rel(0x8076_58D0), base.as_mut_ptr() as u32, actor);
    platform::write_f32(out, base[0] + platform::read_f32(crate::platform::rel(0x8081_597C)));
    platform::write_f32(out + 4, base[1] + platform::read_f32(crate::platform::rel(0x8081_5980)));
    platform::write_f32(out + 8, base[2] + platform::read_f32(crate::platform::rel(0x8081_5984)));
}

/// Samples one randomised offset with the `0x80815970` biases.
///
/// Identical to [`sample_random_offset_bias_set_a_807657f0`] with the bias triple at `0x80815970`,
/// `0x80815974` and `0x80815978`.
///
/// # Original
/// - Ghidra: `FUN_80765860` at `0x80765860` (104 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765860_FUN_80765860.c`
///
/// # Arguments
/// * `out` - receives three `f32` words.
/// * `actor` - forwarded to `0x807658D0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`.
///
/// # Safety
/// `out` must hold three floats and `actor` must be live.
///
/// # Confidence
/// medium - the stores are literal; the sampler argument is recovered from the
/// caller as in [`sample_random_offset_bias_set_a_807657f0`].
pub unsafe fn offset_scene_point_set_b_80765860(out: usize, actor: usize) {
    let mut base = crate::platform::GuestLocal::new( [0f32; 3]);
    abi_call2!(crate::platform::rel(0x8076_58D0), base.as_mut_ptr() as u32, actor);
    platform::write_f32(out, base[0] + platform::read_f32(crate::platform::rel(0x8081_5970)));
    platform::write_f32(out + 4, base[1] + platform::read_f32(crate::platform::rel(0x8081_5974)));
    platform::write_f32(out + 8, base[2] + platform::read_f32(crate::platform::rel(0x8081_5978)));
}

/// Copies the cached transform `+0xDF8` into the live position.
///
/// # Original
/// - Ghidra: `FUN_80765960` at `0x80765960` (28 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765960_FUN_80765960.c`
///
/// # Arguments
/// * `actor` - the course object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three words `+0xDF8..+0xE00` to `+0xAC..+0xB4`.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - three loads and three stores, no control flow.
pub unsafe fn restore_cached_position_80765960(actor: usize) {
    let hanachan = DaWmHanachan::at(actor);
    let body = DBaseActor::at(actor);
    body.pos().set_x(f32::from_bits(hanachan.unk_df8()));
    body.pos().set_y(f32::from_bits(hanachan.unk_dfc()));
    body.pos().set_z(f32::from_bits(hanachan.unk_e00()));
}

/// Releases the five panes owned by the `WS` actor.
///
/// Each of the five `+0x440 + index * 4` pointers is stopped with the
/// `0x81`/`0x7F` pane call and then released through vtable slot `+0x14`.
///
/// # Original
/// - Ghidra: `FUN_80765ba0` at `0x80765BA0` (112 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765ba0_FUN_80765ba0.c`
///
/// # Arguments
/// * `actor` - the `WS` actor built by [`da_wm_island_ctor`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8016A2A0` five times and then vtable slot `+0x14` on each pane.
///
/// # Safety
/// Every non-null pane pointer must still hold a live vtable.
///
/// # Confidence
/// high - the loop bound, the two constants and the slot offset are literal.
pub unsafe fn draw_five_hanachan_parts_80765ba0(actor: usize) {
    let mut index = 0;
    let mut slot = actor;
    loop {
        let pane = Rec80765ba0Slot::at(slot).unk_440() as usize;
        abi_call3!(SCN_LEAF_SET_PRIORITY_DRAW, pane, 0x81, 0x7F);
        if pane != 0 {
            vmethod0(pane, 0x14);
        }
        index += 1;
        if index >= 5 {
            break;
        }
        slot += 4;
    }
}

/// Sets the `+0x47C` mode word to `2`.
///
/// # Original
/// - Ghidra: `FUN_80765200` at `0x80765200` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765200_FUN_80765200.c`
///
/// # Arguments
/// * `this` - record; written word `+0x47C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `this` must be writable at `+0x47C`.
///
/// # Confidence
/// high - `li r0,2; stw r0,0x47C(r3); blr`.
pub unsafe fn set_unk_47c_80765200(this: usize) {
    let hanachan = DaWmHanachan::at(this);
    hanachan.set_unk_47c(2);
}

/// Sets the `+0x47C` mode word to `3`.
///
/// # Original
/// - Ghidra: `FUN_80765290` at `0x80765290` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765290_FUN_80765290.c`
///
/// # Arguments
/// * `this` - record; written word `+0x47C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `this` must be writable at `+0x47C`.
///
/// # Confidence
/// high - `li r0,3; stw r0,0x47C(r3); blr`.
pub unsafe fn set_unk_47c_80765290(this: usize) {
    let hanachan = DaWmHanachan::at(this);
    hanachan.set_unk_47c(3);
}

/// Loads the `hanachan` four body segments and the head, and binds their
/// `walk_normal` animations.
///
/// Builds the per-actor allocator, loads `g3d/hanachan_body.brres`, creates the
/// four body models (`+0x1A8 + i*0x40`) with their animations
/// (`+0x2A8 + i*0x38`) at rates `4, 8, 12, 16`, then loads
/// `g3d/hanachan_head.brres` for the head at `+0x38C`/`+0x3CC` at rate `0.0`
/// and finishes with `0x80765980`, which builds the five blend wrappers.
///
/// # Original
/// - Ghidra: `FUN_807649b0` at `0x807649B0` (580 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807649b0_FUN_807649b0.c`
///
/// # Arguments
/// * `actor` - the caterpillar; allocator `+0x188`, body model data `+0x1A4`,
///   parts `+0x1A8 + i*0x40`, part animations `+0x2A8 + i*0x38`, part bytes
///   `+0x2DC + i*0x38`, head model data `+0x388`, head holder `+0x38C`,
///   head animation `+0x3CC`, head byte `+0x400`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates and destroys the allocator, loads two BRRES archives, writes the two
/// model-data words and the nine holder/animation blocks, and leaves the five
/// `+0x404 + i*0xC` wrappers built by `0x80765980`.
///
/// # Safety
/// `+0x1A4` and `+0x388` must be writable, every holder must be live, and
/// `G_RES_MNG` must hold a live archive table.
///
/// # Confidence
/// medium - all 145 words decode, every string/float is read and the loop
/// strides are literal; medium because `0x80169D90`, `0x800F2A30` and
/// `0x80765980` are address-only helpers.
pub unsafe fn da_wm_hanachan_create_model(actor: usize) {
    let hanachan = DaWmHanachan::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        actor + 0x188,
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );
    let archive = platform::read_u32(G_RES_MNG);
    hanachan.set_unk_1a4(abi_call3!(D_RES_GET_RES, archive + 4, crate::platform::rel(STR_HANACHAN_BODY), crate::platform::rel(STR_G3D_HANACHAN_BODY_BRRES)));

    for i in 0..4usize {
        // observed: the model factory is re-run on every iteration from the
        // same `+0x1A4` model-data word.
        let mut model = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x1A4, crate::platform::rel(STR_HANACHAN_BODY)));
        abi_call6!(
            MDL_CREATE,
            actor + 0x1A8 + i * 0x40,
            (model.as_mut_ptr() as *mut u32) as u32,
            actor + 0x188,
            0x20,
            1,
            0
        );

        // observed: `0x808159C8` is a word pointing at `"walk_normal"`.
        let mut clip = crate::platform::GuestLocal::new( abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            actor + 0x1A4,
            platform::read_u32(crate::platform::rel(0x8081_59C8))
        ));
        let mut model_copy = crate::platform::GuestLocal::new( *model);
        abi_call5!(
            ANM_CHR_CREATE,
            actor + 0x2A8 + i * 0x38,
            (model_copy.as_mut_ptr() as *mut u32) as u32,
            (clip.as_mut_ptr() as *mut u32) as u32,
            actor + 0x188,
            0
        );

        WmByteCell::at(actor + DaWmHanachan::OFFSET_UNK_2DC + i * 0x38).set_value(0);
        call_f32_u32(
            BANM_SET_RATE,
            platform::read_f32(crate::platform::rel(0x807C_EF08)),
            (actor + 0x2A8 + i * 0x38) as u32,
        );
        // observed: `0x80815994` is 4.0f, so part `i` runs at `(i + 1) * 4`.
        call_f32_u32(
            FANM_SET_FRAME,
            (i + 1) as f32 * platform::read_f32(crate::platform::rel(0x8081_5994)),
            (actor + 0x2A8 + i * 0x38) as u32,
        );
        vmethod1(
            actor + 0x1A8 + i * 0x40,
            0x18,
            (actor + 0x2A8 + i * 0x38) as u32,
        );
        abi_call1!(0x800F_2A30, actor + 0x1A8 + i * 0x40);
    }

    hanachan.set_unk_388(abi_call3!(D_RES_GET_RES, archive + 4, crate::platform::rel(STR_HANACHAN_HEAD), crate::platform::rel(STR_G3D_HANACHAN_HEAD_BRRES)));
    let mut head = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x388, crate::platform::rel(STR_HANACHAN_HEAD)));
    abi_call6!(
        MDL_CREATE,
        actor + 0x38C,
        (head.as_mut_ptr() as *mut u32) as u32,
        actor + 0x188,
        0x20,
        1,
        0
    );

    let mut head_clip = crate::platform::GuestLocal::new( abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        actor + 0x388,
        platform::read_u32(crate::platform::rel(0x8081_59CC))
    ));
    let mut head_copy = crate::platform::GuestLocal::new( *head);
    abi_call5!(
        ANM_CHR_CREATE,
        actor + 0x3CC,
        (head_copy.as_mut_ptr() as *mut u32) as u32,
        (head_clip.as_mut_ptr() as *mut u32) as u32,
        actor + 0x188,
        0
    );

    hanachan.set_unk_400(0);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_EF08)),
        (actor + 0x3CC) as u32,
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_EF0C)),
        (actor + 0x3CC) as u32,
    );
    vmethod1(actor + 0x38C, 0x18, (actor + 0x3CC) as u32);
    abi_call1!(0x800F_2A30, actor + 0x38C);
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, actor + 0x188);
    // observed: `0x80765980` is the 272-byte blend-wrapper builder; it has no
    // ledger row and is not translated, so the call stays address-only.
    abi_call1!(crate::platform::rel(0x8076_5980), actor);
}

/// Sets the `+0x47C` latch and runs `0x800F6CB0`.
///
/// # Original
/// - Ghidra: `FUN_80765180` at `0x80765180` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765180_FUN_80765180.c`
///
/// # Arguments
/// * `this` - object with the latch at `+0x47C`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Writes `+0x47C = 1` then tail-calls `0x800F6CB0(this)`.
///
/// # Safety
/// `this` must be a live object accepted by `0x800F6CB0`.
///
/// # Confidence
/// high - the store, the literal `1` and the tail branch are literal; the
/// export's `halt_baddata` is the tail branch.
pub unsafe fn set_unk_47c_and_call_800f6cb0_80765180(this: usize) -> u32 {
    let hanachan = DaWmHanachan::at(this);
    hanachan.set_unk_47c(1);
    abi_call1!(0x800F_6CB0, this)
}

/// A-type destructor: releases `this` through `0x802B9280` when
/// `this` is non-null and the signed count is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_80764690` at `0x80764690` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80764690_FUN_80764690.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count in r4.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - the body is byte-identical to the other twenty members of this
/// family: the two `cmpi` guards, the frame save/restore, the single
/// `bl 0x802B9280` and the `mr r3,r31` return.
pub unsafe fn free_object_if_present_80764690(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Builds five `0x38`-stride element transforms and copies them into their panes.
///
/// For each of the five elements the body builds the position
/// `element[+0xDF8..+0xE00]` plus the three biases `0x8081_599C`/`0x8081_59A0`/
/// `0x8081_59A4` scaled by `1.0` for element `0` and `0.0` for the rest, writes
/// the transform at `+0x7C` with `0x801C0BD0`, applies the two `+0x100`/`+0x104`
/// angles and the low halfword of `element[+0xE08]` with `0x8016EF50`, then
/// copies the transform and the `+0xDC` colour into pane `+0x38C`
/// (element `0`) or `+0x1A8 + (i-1) * 0x40` with `0x8016A170`/`0x8016A150` and
/// commits it with `0x8016A1A0`.
///
/// # Original
/// - Ghidra: `FUN_80764c80` at `0x80764C80` (380 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80764c80_FUN_80764c80.c`
///
/// # Arguments
/// * `this` - owner object: transform `+0x7C`, colour `+0xDC`, angles
///   `+0x100`/`+0x104`, first pane `+0x38C`, element array `+0x1A8` (stride
///   `0x40`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x7C` and the five pane objects; reads five `0x38`-stride elements.
///
/// # Safety
/// `this` and its element array must be live.
///
/// # Confidence
/// high - the five-iteration bound, the `0x38`/`0x40` strides and every call
/// were checked against the raw words. The `0x807C_EF18` `2^52` load is the
/// int-to-double magic used for the `i == 0` selector (`cntlzw`/`rlwinm`); the
/// three `0x8081_59xx` biases are zero in the REL image. `0x802DCD70`/
/// `0x802DCDBC` are the `_savegpr`/`_restgpr` helpers and are not emitted.
pub unsafe fn da_wm_hanachan_calc_model_80764c80(this: usize) {
    let body = DBaseActor::at(this);
    let mut index = 0u32;
    let mut element = this;
    while index < 5 {
        // observed: `cntlzw`/`rlwinm` yields 1 for index 0 and 0 otherwise.
        let first = if index == 0 { 1.0f32 } else { 0.0f32 };

        let angle_x = body.angle().x() as u16;
        let angle_y = RecDaWmHanachanCalcModel80764c80Element::at(element).unk_e08() as u16;
        let angle_z = body.angle().z() as u16;

        let x = RecDaWmHanachanCalcModel80764c80Element::at(element).unk_df8() + platform::read_f32(crate::platform::rel(0x8081_599C)) * first;
        let y = RecDaWmHanachanCalcModel80764c80Element::at(element).unk_dfc() + platform::read_f32(crate::platform::rel(0x8081_59A0)) * first;
        let z = RecDaWmHanachanCalcModel80764c80Element::at(element).unk_e00() + platform::read_f32(crate::platform::rel(0x8081_59A4)) * first;

        call_f32x3_u32(PSMTX_TRANS, x, y, z, body.matrix_addr());

        let mut px = crate::platform::GuestLocal::new( [0u16; 2]);
        let mut py = crate::platform::GuestLocal::new( [0u16; 2]);
        let mut pz = crate::platform::GuestLocal::new( [0u16; 2]);
        px[0] = angle_x;
        py[0] = angle_y;
        pz[0] = angle_z;
        abi_call4!(
            M_MTX_ZX_YROT_M,
            body.matrix_addr(),
            px.as_mut_ptr() as u32,
            py.as_mut_ptr() as u32,
            pz.as_mut_ptr() as u32
        );

        let pane = if index == 0 {
            this + 0x38C
        } else {
            this + (index as usize - 1) * 0x40 + 0x1A8
        };
        abi_call2!(SCN_LEAF_SET_LOCAL_MTX, pane, body.matrix_addr());
        abi_call2!(SCN_LEAF_SET_SCALE, pane, body.scale().addr);
        abi_call2!(SCN_LEAF_CALC, pane, 0);

        index += 1;
        element += 0x38;
    }
}

/// Destroys the four `+0x1A8` sub-objects and the `+0x38C` pane.
///
/// # Original
/// - Ghidra: `FUN_80764c00` at `0x80764C00` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80764c00_FUN_80764c00.c`
///
/// # Arguments
/// * `this` - object whose four sub-objects start at `+0x1A8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// For `i` in `0..4`, dispatches virtual slot `+0x1C` on the sub-object at
/// `this + 0x1A8 + i * 0x40` with itself as `this`; then does the same for the
/// pane at `this + 0x38C`. Neighbour [`da_wm_hanachan_calc_model_80764c80`] re-uses the same two
/// address families.
///
/// # Safety
/// Every sub-object must hold a vtable with a valid `+0x1C` destructor slot.
///
/// # Confidence
/// high - `r31` starts at `this + 0x1A8`, advances by `0x40` per iteration for
/// four iterations, and the final dispatch uses `this + 0x38C`; the slot
/// offset `0x1C` is read from the raw `lwz r12,0x1c(r12)`.
pub unsafe fn play_hanachan_models_80764c00(this: usize) {
    let mut index = 0usize;
    while index < 4 {
        vmethod0(this + 0x1A8 + index * 0x40, 0x1C);
        index += 1;
    }
    vmethod0(this + 0x38C, 0x1C);
}

/// Releases the embedded `+0x38C` object and the four `0x40`-stride panes.
///
/// The object at `+0x38C` gets vtable slot `+0x14` first, then the four
/// animation records at `+0x1A8 + index * 0x40` are released through their own
/// slot `+0x14`, and finally the five `+0x440` panes are released by
/// [`draw_five_hanachan_parts_80765ba0`].
///
/// # Original
/// - Ghidra: `FUN_80764910` at `0x80764910` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80764910_FUN_80764910.c`
/// - Raw words: `lwz r12,0x38C(r3)` + `lwz r12,0x14(r12)` + `addi r3,r3,0x38C`
///   + `bcctr`; then a four-iteration loop over `r31 = +0x1A8` stepping `+0x40`
///   with `lwz r12,0(r31)` / `lwz r12,0x14(r12)` / `mr r3,r31` / `bcctr`;
///   `bl 0x80765BA0`; `li r3,1`.
///
/// # Arguments
/// * `this` - the actor that owns the embedded object and the four panes.
///
/// # Returns
/// `1`, loaded by `li r3,1` after the release loop.
///
/// # Side effects
/// Five virtual destructor-slot calls plus [`draw_five_hanachan_parts_80765ba0`].
///
/// # Safety
/// The vtable pointer at `+0x38C` and each pane's vtable must still be live;
/// the code has no null guard.
///
/// # Confidence
/// high - slot `+0x14`, the `0x40` stride and the count `4` are literal.
pub unsafe fn draw_hanachan_models_80764910(this: usize) -> u32 {
    vmethod0(this + 0x38C, 0x14);
    let mut slot = this + 0x1A8;
    let mut index = 0;
    loop {
        vmethod0(slot, 0x14);
        index += 1;
        if index >= 4 {
            break;
        }
        slot += 0x40;
    }
    crate::platform::in_frame(crate::platform::rel(0x8076_5BA0u32), || draw_five_hanachan_parts_80765ba0(this));
    1
}

/// Re-anchors the actor on the sampled `W502` point and resets its timers.
///
/// Clears `+0x47C`, runs `0x800F6CB0`, writes the `2.5` scale at `+0x10C`,
/// samples the `W502` position through [`offset_scene_point_set_b_80765860`], forms the three-word
/// delta against the live position `+0xAC..+0xB4` and hands it to
/// `0x800F6410`, then clears `+0x480`.
///
/// # Original
/// - Ghidra: `FUN_80764f00` at `0x80764F00` (152 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80764f00_FUN_80764f00.c`
/// - Raw words: `stw r31,0x47C(r3)`; `bl 0x800F6CB0`; `lfs r0,0x30(r5)` with
///   `r5 = 0x80815960` (`0x80815990` = `2.5`) stored at `0x10C`;
///   `bl 0x80765860(r1+0x14, r30)`; three `fsubs` against `0xAC`/`0xB0`/`0xB4`
///   stored at `r1+0x8`/`+0xC`/`+0x10`; `bl 0x800F6410(r30, r1+8)`;
///   `stw r31,0x480(r30)`.
///
/// # Arguments
/// * `this` - the actor: position `+0xAC`, scale `+0x10C`, cleared words
///   `+0x47C`/`+0x480`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800F6CB0`, [`offset_scene_point_set_b_80765860`] and `0x800F6410`, and writes three
/// floats plus the two cleared words.
///
/// # Safety
/// `this` must be live and the `0x800F6410` target callable.
///
/// # Confidence
/// high - the local layout (`r1+0x14` sample, `r1+0x8` delta), the three
/// subtractions and the `2.5` constant re-read from `0x80815990` are literal.
pub unsafe fn aim_toward_sampled_point_80764f00(this: usize) {
    let hanachan = DaWmHanachan::at(this);
    let body = DBaseActor::at(this);
    hanachan.set_unk_47c(0);
    abi_call1!(0x800F_6CB0, this);
    body.set_forward_speed(platform::read_f32(crate::platform::rel(0x8081_5990))); // 2.5
    let mut sample = crate::platform::GuestLocal::new( [0f32; 3]);
    crate::platform::in_frame(crate::platform::rel(0x8076_5860u32), || offset_scene_point_set_b_80765860(sample.as_mut_ptr() as usize, this));
    let mut delta = crate::platform::GuestLocal::new( [0f32; 3]);
    delta[0] = sample[0] - body.pos().x();
    delta[1] = sample[1] - body.pos().y();
    delta[2] = sample[2] - body.pos().z();
    abi_call2!(0x800F_6410, this, delta.as_mut_ptr() as u32);
    hanachan.set_unk_480(0);
}

/// Samples the `W502` scene point and adds the three range constants.
///
/// Looks the scene object up at `0x8042A18C`, asks `0x80100270` for the
/// position of the `W502` entry (three floats), and adds the offsets at
/// `0x80815964`, `0x80815968` and `0x8081596C` into `out[0..3]`.
///
/// # Original
/// - Ghidra: `FUN_807658d0` at `0x807658D0` (144 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807658d0_FUN_807658d0.c`
/// - Raw words: `lwz r4,-0x5e74(r4)` with `r4 = 0x80430000` (`0x8042A18C`,
///   the scene) and `r5 = 0x80815A20` (`"W502"`) passed to `0x80100270` with
///   the destination `r1+8`; `psq_l`/`ps_add`/`psq_st` on `qr0` add the pairs
///   at `0x80815964`/`0x80815968` and `0x8081596C`/`0x80815970`; the three
///   results land in `r1+0x14`, `+0x18`, `+0x1C` and are copied to `out`.
/// - The caller-visible second argument (`r4` on entry) is overwritten at
///   `0x807658D8` and is therefore not a parameter.
///
/// # Arguments
/// * `out` - receives three `f32` words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80100270` and writes `out[0..3]`.
///
/// # Safety
/// `out` must hold three floats and the scene pointer must be live.
///
/// # Confidence
/// high - the pair offsets `0x0`/`0x8` and `0x4`/`0xC` show the two `qr0`
/// doubleword accesses, and the three stores land at `+0x14`/`+0x18`/`+0x1C`
/// exactly as `lfs` reads them back. All three offsets are `0.0` in the shipped
/// REL, so this currently reduces to the `W502` point itself.
pub unsafe fn sample_scene_point_with_offset_807658d0(out: usize) {
    let scene = platform::read_u32(0x8042_A18C);
    let mut base = crate::platform::GuestLocal::new( [0f32; 4]);
    abi_call3!(
        DA_WM_MAP_GET_POS,
        base.as_mut_ptr() as u32,
        scene,
        crate::platform::rel(0x8081_5A20u32)
    );
    platform::write_f32(out, base[0] + platform::read_f32(crate::platform::rel(0x8081_5964)));
    platform::write_f32(out + 4, base[1] + platform::read_f32(crate::platform::rel(0x8081_5968)));
    platform::write_f32(out + 8, base[2] + platform::read_f32(crate::platform::rel(0x8081_596C)));
}

/// Initialises the five 0x38-byte wave records and the three scale words.
///
/// # Original
/// - Ghidra: `FUN_80764e00` at `0x80764E00` (252 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80764e00_FUN_80764e00.c`
///
/// # Arguments
/// * `this` - object whose `+0x102` yaw is forced to `0xC000`, and whose
///   `+0x460..+0x468` and `+0xAC..+0xB4` seeds feed the records at `+0xDE8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80765770(this)`, `0x807656b0(this)` and `0x80765290(this)`; writes
/// each record's position, anim id `1` at `+0xE04` and zeroed counters, and
/// stores `0x80815960` (4.0) to `+0xDC..+0xE4`.
///
/// # Safety
/// `this` must be writable for at least `0xEF0` bytes.
///
/// # Confidence
/// high - the loop count, the `0x38` stride, the unsigned-int-to-float magic
/// at `0x807CEF10`, the `45.0` step at `0x80815988` and the `4.0` fill are
/// literal.
pub unsafe fn init_position_records_80764e00(this: usize) {
    let hanachan = DaWmHanachan::at(this);
    let body = DBaseActor::at(this);
    body.angle().set_y(-0x4000);
    abi_call1!(crate::platform::rel(0x8076_5770), this);
    abi_call1!(crate::platform::rel(0x8076_56B0), this);
    let step = platform::read_f32(crate::platform::rel(0x8081_5988));
    for i in 0..5usize {
        let entry = this + 0xDE8 + i * 0x38;
        platform::write_u32(entry, 0);
        Rec80764e00Entry::at(entry).set_unk_4(hanachan.unk_460());
        Rec80764e00Entry::at(entry).set_unk_8(hanachan.unk_464());
        Rec80764e00Entry::at(entry).set_unk_c(hanachan.unk_468());
        let y = body.pos().x() + i as f32 * step;
        Rec80764e00Entry::at(entry).set_unk_10(y);
        Rec80764e00Entry::at(entry).set_unk_14(body.pos().y());
        Rec80764e00Entry::at(entry).set_unk_18(body.pos().z());
        Rec80764e00Entry::at(entry).set_unk_1c(1);
        Rec80764e00Entry::at(entry).set_unk_20(0);
        Rec80764e00Entry::at(entry).set_unk_24(0);
        Rec80764e00Entry::at(entry).set_unk_28(0);
    }
    let default = platform::read_f32(crate::platform::rel(0x8081_5960));
    body.scale().set_x(default);
    body.scale().set_y(default);
    body.scale().set_z(default);
    abi_call1!(crate::platform::rel(0x8076_5290), this);
}

/// Tears down the object built by `da_wm_hanachan_ctor` and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_807646D0` at `0x807646D0` (284 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807646d0_FUN_807646d0.c`
///
/// # Arguments
/// * `this` - object to destroy.
/// * `free` - the original `param_2`; a positive value frees `this`.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Destroys the five array blocks through `0x802DCA98`, releases
/// `+0x3CC`/`+0x38C`/`+0x188`/`+0x158`/`+0x13C`, calls `0x800F2770` and, when
/// `free > 0`, `0x80162920`.
///
/// # Safety
/// `this` must be null or a live object from `da_wm_hanachan_ctor`.
///
/// # Confidence
/// high - the null gate, teardown order and free condition are explicit.
pub unsafe fn da_wm_hanachan_dtor(this: usize, free: i32) -> usize {
    let demo = DWmDemoActor::at(this);
    if this != 0 {
        abi_call4!(0x802D_CA98, this + 0xDE8, crate::platform::rel(0x8076_4690u32), 0x38, 5);
        abi_call4!(0x802D_CA98, this + 0x484, crate::platform::rel(0x8060_1CD0u32), 0x0C, 200);
        abi_call4!(0x802D_CA98, this + 0x404, 0x8016_A340, 0x0C, 5);
        if (this as u32).wrapping_add(0x3CC) != 0 {
            abi_call2!(FANM_DT, this + 0x3CC, 0);
        }
        abi_call2!(MDL_DT, this + 0x38C, 0xFFFF_FFFF);
        abi_call4!(0x802D_CA98, this + 0x2A8, crate::platform::rel(0x8064_B270u32), 0x38, 4);
        abi_call4!(0x802D_CA98, this + 0x1A8, 0x8016_9D20, 0x40, 4);
        abi_call2!(D_HEAP_ALLOCATOR_DT, this + 0x188, 0xFFFF_FFFF);
        if this != 0 {
            abi_call2!(SMDL_DT, demo.model_smdl_addr(), 0xFFFF_FFFF);
            abi_call2!(M_HEAP_ALLOCATOR_DT, demo.heap_view_addr(), 0xFFFF_FFFF);
            abi_call2!(D_WM_ACTOR_DT, this, 0);
        }
        if free > 0 {
            abi_call1!(F_BASE_DL, this);
        }
    }
    this
}

/// Loads the `character/SV` model archive and binds five animation slots.
///
/// # Original
/// - Ghidra: `FUN_80765980` at `0x80765980` (272 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765980_FUN_80765980.c`
///
/// # Arguments
/// * `this` - object; animation `+0x13C`, five slots `+0x404`, model pointers
///   `+0x440`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens `G_RES_MNG + 4`, resolves `character/SV` and `g3d/model.brres`,
/// builds five `0x8016A3A0` bindings, allocates five `0xC`-byte objects with
/// `0x802B9210`, and releases `+0x13C`.
///
/// # Safety
/// `this` must be live, the resource manager initialised and the animation
/// subsystem ready.
///
/// # Confidence
/// medium - the loop count, offsets, resource strings and call addresses are
/// literal; the `0x8016A010`/vtable `+0x20` object protocol is
/// `// inferred:` from the stores.
pub unsafe fn load_character_model_archive_80765980(this: usize) {
    let demo = DWmDemoActor::at(this);
    abi_call6!(
        M_HEAP_ALLOCATOR_CREATE_FRM_HEAP_TO_CURRENT,
        demo.heap_view_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20,
        0
    );

    let mut archive = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_CHARACTER_SV),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    )]);
    let model = abi_call2!(RES_FILE_GET_RES_MDL, archive.as_mut_ptr(), crate::platform::rel(STR_CHARACTER_SV));

    let mut slot = 0usize;
    while slot < 5 {
        let binding = this + 0x404 + slot * 0xC;
        let mut model_ref = crate::platform::GuestLocal::new( [model]);
        abi_call6!(
            SMDL_CREATE,
            binding,
            model_ref.as_mut_ptr(),
            demo.heap_view_addr(),
            0x20,
            1,
            0
        );

        let object = abi_call1!(0x802B_9210, 0x0C) as usize;
        if object != 0 {
            abi_call1!(SCN_LEAF_CT, object);
            platform::write_u32(object, 0x8031_BC14);
        }
        WmWordCell::at(this + DWmDemoActor::OFFSET_UNK_440 + slot * 4).set_value(object as u32);

        let vtable = platform::read_u32(object) as usize;
        let function = platform::read_u32(vtable + 0x20) as usize;
        abi_call3!(function, object, demo.heap_view_addr(), binding);

        slot += 1;
    }

    abi_call1!(M_HEAP_ALLOCATOR_ADJUST_FRM_HEAP_RESTORE_CURRENT, demo.heap_view_addr());
}

/// Rebuilds and scales the five model panes of a rotating part.
///
/// For each of five `0x38`-stride records at `+0xDF8` the body places a matrix
/// at `+0x7C` from `record[0]`, `record[4] + offset`, `record[8]`, sets the
/// halfword rotation triple `(0, record[+0x12], 0)`, copies the matrix into the
/// `0x0C`-stride pane at `+0x404`, scales it by `(scale, 1.0, scale)` and
/// clears its enable word.
///
/// # Original
/// - Ghidra: `FUN_80765a90` at `0x80765a90` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80765a90_FUN_80765a90.c`
///
/// # Arguments
/// * `_offset` - vertical offset added to each record's `+4` (arrives in `f1`).
/// * `scale` - scale applied to the x/z axes (arrives in `f2`).
/// * `this` - owner; matrices `+0x7C`, panes `+0x404`, records `+0xDF8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Five matrix builds (`0x801C0BD0`), five rotation binds (`0x8016EF50`), five
/// matrix copies (`0x8016A170`), five scale calls (`0x8016A130`) and five
/// `0x8016A1A0` clears.
///
/// # Safety
/// `this` must be live through `+0xE20` and the model nodes at `+0x404`.
///
/// # Confidence
/// medium-high - the stride, the five-element count, `0x807CEF08` = 1.0 and the
/// `(0, value, 0)` rotation triple are literal. Ghidra prints the position
/// locals as dead stores, but the raw keeps `f1..f3` live into `0x801C0BD0`,
/// which the established `position_lift_dokan_parts_806c86b0`/`da_wm_anchor_calc_model` shape confirms takes
/// `(x, y, z, matrix)`. The value is `record[+0x10]` truncated by `sth`, i.e.
/// the second halfword at `+0x12`.
pub unsafe fn da_wm_hanachan_calc_model_80765a90(_offset: f32, scale: f32, this: usize) {
    let mut node = this + 0x404;
    let mut record = this + 0xDF8;
    for _ in 0..5 {
        let x = platform::read_f32(record);
        let y = RecDaWmHanachanCalcModel80765a90Record::at(record).unk_4() + _offset;
        let z = RecDaWmHanachanCalcModel80765a90Record::at(record).unk_8();
        call_f32x3_u32(PSMTX_TRANS, x, y, z, (this + 0x7C) as u32);

        let mut first = crate::platform::GuestLocal::new( [0u16; 2]);
        let mut second = crate::platform::GuestLocal::new( [0u16; 2]);
        let mut third = crate::platform::GuestLocal::new( [0u16; 2]);
        second[0] = RecDaWmHanachanCalcModel80765a90Record::at(record).unk_12();
        abi_call4!(
            M_MTX_ZX_YROT_M,
            (this + 0x7C) as u32,
            first.as_mut_ptr() as u32,
            second.as_mut_ptr() as u32,
            third.as_mut_ptr() as u32
        );

        abi_call2!(SCN_LEAF_SET_LOCAL_MTX, node as u32, (this + 0x7C) as u32);
        call_f32x3_u32(
            SCN_LEAF_SET_SCALE_8016A130,
            scale,
            platform::read_f32(crate::platform::rel(0x807C_EF08)),
            scale,
            node as u32,
        );
        abi_call2!(SCN_LEAF_CALC, node as u32, 0);

        node += 0x0C;
        record += 0x38;
    }
}
