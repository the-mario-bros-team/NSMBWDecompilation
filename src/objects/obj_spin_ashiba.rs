//! `daObjSpinAshiba_c`: 3 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8071b8e0};
use crate::game::bases::*;
use crate::game::layouts::{DActor, DBaseActor};
use crate::game::layouts::{DaObjSpinAshiba};
use crate::game::layouts::{FBase};


/// Loads `g3d/lift_turi_ashiba.brres` and binds its three cable panes.
///
/// # Original
/// - Ghidra: `FUN_8071b8e0` at `0x8071B8E0` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b8e0_FUN_8071b8e0.c`
///
/// # Arguments
/// * `this` - cable actor; accessor `+0x4C4`, model holder `+0x4E0`, binding
///   `+0x4E4`.
/// * `rate` - forwarded as the first float of the binder call.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Opens the BRRES through `0x800DF180` (storing the resource at `+0x4E0`),
/// binds `lift_turi_ashiba_L/M/R` at `0x807CCF50` through `0x800BC5D0` with
/// `1.0` (`0x807CCF60`) as its second float, then releases the accessor.
///
/// # Safety
/// `this` must be live and the NW4R resource manager initialised.
///
/// # Confidence
/// high - both strings, the pane table, the `1.0` constant and all four calls
/// are explicit; `observed:` Ghidra's two parameters are really the `f1` value
/// and the object, the raw `r4` is never read. The `GQR0` guards in the export
/// are compiler noise.
pub unsafe fn load_spin_ashiba_model_8071b8e0(this: usize, rate: f32) {
    abi_call5!(
        0x8006_90C0,
        this + 0x4C4,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );

    // unknown: 0x800DF180 is the main.dol BRRES loader; r4 is the model name
    // and r5 the archive path.
    let resource = abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(0x8080_9244u32),
        crate::platform::rel(0x8080_9228u32)
    );
    DaObjSpinAshiba::at(this).set_unk_4e0(resource);

    call_f32x2_u32x4(
        0x800B_C5D0,
        rate,
        platform::read_f32(crate::platform::rel(0x807C_CF60)),
        (this + 0x4E4) as u32,
        (this + 0x4C4) as u32,
        (this + DaObjSpinAshiba::OFFSET_UNK_4E0) as u32,
        crate::platform::rel(0x807C_CF50),
    );
    abi_call1!(0x8006_90E0, this + 0x4C4);
}

/// Copies the four floats at `0x807CCF68..0x807CCF78` into `this`.
///
/// # Original
/// - Ghidra: `FUN_8071b990` at `0x8071B990` (44 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071b990_FUN_8071b990.c`
///
/// # Arguments
/// * `this` - object receiving the record at `+0x318..+0x324`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x320`, `+0x324`, `+0x318` and `+0x31C` from the table words at
/// `+0x14`, `+0x18`, `+0x1C` and `+0x20`.
///
/// # Safety
/// `this + 0x318..+0x327` must be writable.
///
/// # Confidence
/// high - every `lfs`/`stfs` offset and the recomputed `0x807CCF50` base are
/// literal.
pub unsafe fn load_visible_bounds_8071b990(this: usize) {
    let base = crate::platform::rel(0x807C_CF50);
    platform::write_f32(this + DActor::OFFSET_VISIBLE_OFFSET, platform::read_f32(base + 0x14));
    ActUnk8071b8e0::at(this).set_unk_324(platform::read_f32(base + 0x18));
    platform::write_f32(this + DActor::OFFSET_VISIBLE_SIZE, platform::read_f32(base + 0x1C));
    ActUnk8071b8e0::at(this).set_unk_31c(platform::read_f32(base + 0x20));
}

/// Initialises the four `+0xB4`/`+0xD0..+0xD8` shaping fields from the `+4`
/// player nibbles.
///
/// # Original
/// - Ghidra: `FUN_8071ba20` at `0x8071_BA20` (236 bytes)
/// - Synthetic base: `0x8060_0000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8071ba20_FUN_8071ba20.c`
///
/// # Arguments
/// * `this` - actor: id word `+4`, output words `+0xB4`/`+0xD0..+0xD8`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Writes `+0xB4`, `+0xD0`, `+0xD4`, `+0xD8`, calls [`load_spin_ashiba_model_8071b8e0`] and
/// [`load_visible_bounds_8071b990`], then applies two stack vectors through `0x8004_5F40`.
///
/// # Safety
/// `this` must be live and `0x8004_5F40` must take `(this, f32*, f32*)`.
///
/// # Confidence
/// high - the `&0xF` mask with the `<<3`/`<<4` shifts, `420.0`/`-8.0`/`0.0`
/// fields and the two `0x43300000` magic-double conversions are literal; the
/// `*16` vector element is written through `stw` of a GPR, not the `lfd`
/// destination.
pub unsafe fn init_spin_ashiba_fields_8071ba20(this: usize) -> u32 {
    let id = platform::read_u32(this + FBase::OFFSET_PARAMS);
    let low = id & 0xF;

    DBaseActor::at(this).pos().set_z(platform::read_f32(crate::platform::rel(0x807C_CF78))); // 420.0
    crate::platform::in_frame(crate::platform::rel(0x8071_B8E0u32), || load_spin_ashiba_model_8071b8e0(this, (low * 8) as f32));
    load_visible_bounds_8071b990(this);

    DBaseActor::at(this).center_offset().set_x(((low + 2) * 8) as f32);
    DBaseActor::at(this).center_offset().set_y(platform::read_f32(crate::platform::rel(0x807C_CF68))); // -8.0
    DBaseActor::at(this).center_offset().set_z(platform::read_f32(crate::platform::rel(0x807C_CF74))); // 0.0

    let mut zeros = crate::platform::GuestLocal::new( [0.0f32; 2]);
    let mut vector = crate::platform::GuestLocal::new( [((low + 2) * 16) as f32, platform::read_f32(crate::platform::rel(0x807C_CF7C))]);
    abi_call3!(
        0x8004_5F40,
        this,
        zeros.as_mut_ptr() as u32,
        vector.as_mut_ptr() as u32
    );
    1
}
