//! `dCollectionCoinBase_c`: 4 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DCollectionCoinBaseContainerUnk248, DCollectionCoinBaseUnk23c};
use crate::game::bases::*;
use crate::game::layouts::{DCollectionCoinBase};
use crate::game::layouts::{DCollectionCoinBaseContainer, DCollectionCoinBaseRender, DCollectionCoinBaseSource, LytPane};


/// Constructs a `dCollectionCoin_c` collection-coin actor in place.
///
/// Runs the base constructor `0x8006C420` (Ghidra drops its `this` argument),
/// installs class vtable `0x807D28E0` at `+0x60`, constructs the NW4R layout at
/// `+0xA0` with `0x800C8950`, and clears the byte at `+0x270`.
///
/// # Original
/// `FUN_80608b00`, `0x80608B00`, 76 bytes,
/// `work/ghidra/rel-d_basesNP/export/80608b00_FUN_80608b00.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `actor` - pre-allocated collection-coin actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Writes the vtable/layout fields and clears the completion flag.
///
/// # Safety
/// `actor` must be a live object with the fields listed above.
///
/// # Confidence
/// medium - the body is explicit; the class name is `// inferred:` from the
/// adjacent `dCollectionCoin_c` state table.
pub unsafe fn d_collection_coin_base_c(actor: usize) -> usize {
    // observed: Ghidra drops the `this` argument of 0x8006C420.
    abi_call1!(0x8006_C420, actor);
    platform::write_u32(actor + crate::game::layouts::DActor::OFFSET_VPTR, crate::platform::rel(0x807D_28E0));
    // unknown: 0x800C8950 is the NW4R layout constructor.
    abi_call1!(0x800C_8950, actor + 0xA0);
    DCollectionCoinBase::at(actor).set_unk_270(0);
    actor
}


/// Copies twelve source records into their per-slot render records.
///
/// For `i` in `0..12` the actor's `+0x240` array supplies a source record and
/// its `+0x70` array a container whose `+0x244` word is the destination render
/// record. Five floats are copied (the destination `+0x34` receives the literal
/// `0.0`), and one orientation byte from the actor's `+0x23C` record is copied
/// into each render record's `+0xB8`.
///
/// # Original
/// - Ghidra: `FUN_80608df0` at `0x80608DF0` (248 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80608df0_FUN_80608df0.c`
///
/// # Arguments
/// * `this` - actor: source array `+0x240`, containers `+0x70` and orientation
///   source `+0x23C`, all stride 4 and twelve entries long.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes five floats and one byte per render record; the body makes no call.
///
/// # Safety
/// `this` must be a live actor and every pointer in the three arrays must be
/// readable for the offsets used.
///
/// # Confidence
/// high - all 62 words decode, there is no callee, and the export agrees field
/// for field.
pub unsafe fn copy_coin_render_records_80608df0(this: usize) {
    let zero = platform::read_f32(crate::platform::rel(0x807C_6730)); // observed: 0.0
    // observed: the orientation source is re-loaded every iteration but cannot
    // change, because the body contains no call.
    let orientation = DCollectionCoinBaseUnk23c::at(DCollectionCoinBase::at(this).unk_23c() as usize).unk_b8();

    for i in 0..12usize {
        let source = platform::read_u32(this + DCollectionCoinBase::OFFSET_UNK_240 + 4 * i) as usize;
        let container = platform::read_u32(this + DCollectionCoinBase::OFFSET_UNK_70 + 4 * i) as usize;
        let render = DCollectionCoinBaseContainer::at(container).unk_244() as usize;

        // observed: the source words pass through `stw`/`lfs` scratch, so each
        // copy is bit-identical for single-precision values.
        platform::write_f32(render + DCollectionCoinBaseRender::OFFSET_UNK_2C, DCollectionCoinBaseSource::at(source).unk_90());
        platform::write_f32(render + DCollectionCoinBaseRender::OFFSET_UNK_30, DCollectionCoinBaseSource::at(source).unk_a0());
        DCollectionCoinBaseRender::at(render).set_unk_34(zero);
        platform::write_f32(render + DCollectionCoinBaseRender::OFFSET_UNK_44, DCollectionCoinBaseSource::at(source).unk_84());
        platform::write_f32(render + DCollectionCoinBaseRender::OFFSET_UNK_48, DCollectionCoinBaseSource::at(source).unk_98());

        DCollectionCoinBaseContainerUnk248::at(DCollectionCoinBaseContainer::at(container).unk_248() as usize).set_unk_b8(orientation);
    }
}

/// Sets or clears bit 0 of a render flag and re-stamps the child records.
///
/// When both flag bytes `+0x270` and `+0x271` are set, sets bit 0 of the render
/// record's `+0xBB` byte, fires virtual slot `0x10` on the receiver at `+0xA0`
/// and re-runs [`copy_coin_render_records_80608df0`]. Otherwise it only clears that bit. Returns `1` on
/// both paths.
///
/// # Original
/// - Ghidra: `FUN_80608d10` at `0x80608D10` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80608d10_FUN_80608d10.c`
///
/// # Arguments
/// * `this` - actor: flags `+0x270`/`+0x271`, render record `+0x238`, vtable
///   `+0xA8`, receiver `+0xA0`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// One byte store on both paths, plus the virtual call and [`copy_coin_render_records_80608df0`] on
/// the set path (which writes twelve render records).
///
/// # Safety
/// `this` must be a live actor and the render record must be writable.
///
/// # Confidence
/// high - all 34 words decode, both arms are literal, and the export matches
/// including the receiver at `this+0xA0` and the `& 0xFE | 1` bit dance.
pub unsafe fn set_coin_render_flag_80608d10(this: usize) -> u32 {
    if DCollectionCoinBase::at(this).unk_270() != 0 && DCollectionCoinBase::at(this).unk_271() != 0 {
        // observed: the record pointer is read before the virtual call on this
        // path (`lwz r4,568(r3)` at 0x80608D3C).
        let record = DCollectionCoinBase::at(this).unk_238() as usize;
        platform::write_u8(record + LytPane::OFFSET_FLAGS_BB, (LytPane::at(record).flags_bb() & 0xFE) | 1);

        // observed: `lwz r12,168(r3)` / `lwz r12,16(r12)` / `bcctr` with the
        // receiver at `this+0xA0`.
        let vtable = DCollectionCoinBase::at(this).unk_a8() as usize;
        abi_call1!(platform::read_u32(vtable + 0x10) as usize, this + 0xA0);
        crate::platform::in_frame(crate::platform::rel(0x8060_8DF0u32), || copy_coin_render_records_80608df0(this));
    } else {
        // observed: the clear arm re-reads `+0x238` after the branch.
        let record = DCollectionCoinBase::at(this).unk_238() as usize;
        platform::write_u8(record + LytPane::OFFSET_FLAGS_BB, LytPane::at(record).flags_bb() & 0xFE);
    }
    1
}

/// Loads the collection-coin layout and allocates its date object.
///
/// Returns `0` when the actor has no `+0x124` word. Otherwise it asks virtual
/// slot `0x14` to load `"worldCollectionCoinBase_01.brlyt"`, stores the object
/// returned by `0x80007220` at `+0x238`, and binds `"N_coinDateAll_00"` to
/// `+0x23C` through `0x800C8D60`.
///
/// # Original
/// - Ghidra: `FUN_80608c40` at `0x80608C40` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80608c40_FUN_80608c40.c`
///
/// # Arguments
/// * `this` - screen: layout handle `+0x124`, NW4R interface `+0xA0`, vtable
///   `+0xA8`, outputs `+0x238` and `+0x23C`.
///
/// # Returns
/// `1` when the layout was loaded, `0` when `+0x124` is clear.
///
/// # Side effects
/// One virtual layout load, one allocation and one binding call.
///
/// # Safety
/// `this` must be a live screen object with a valid vtable at `+0xA8`.
///
/// # Confidence
/// high - the guard, both strings, the slot and all three arguments are literal
/// in the export and the raw stream.
pub unsafe fn load_coin_base_layout_80608c40(this: usize) -> u32 {
    if DCollectionCoinBase::at(this).unk_124() == 0 {
        return 0;
    }

    // unknown: virtual slot 0x14(layout, layout_name, 0) loads the BRRES layout.
    let vtable = DCollectionCoinBase::at(this).unk_a8() as usize;
    abi_call3!(
        platform::read_u32(vtable + 0x14) as usize,
        this + 0xA0,
        crate::platform::rel(0x807D_28BCu32), // observed: "worldCollectionCoinBase_01.brlyt"
        0
    );

    // unknown: 0x80007220(layout) allocates the object stored at this+0x238.
    let record = abi_call1!(0x8000_7220, this + 0xA0);
    DCollectionCoinBase::at(this).set_unk_238(record);

    // unknown: 0x800C8D60(layout, "N_coinDateAll_00", this+0x23C, 13) binds the
    // layout pane array.
    abi_call4!(
        0x800C_8D60,
        this + 0xA0,
        crate::platform::rel(0x807D_2888u32), // observed: "N_coinDateAll_00"
        this + DCollectionCoinBase::OFFSET_UNK_23C,
        13
    );
    1
}
