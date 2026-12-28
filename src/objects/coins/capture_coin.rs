//! `dCaptureCoin_c`: 7 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DCaptureCoinCTriple, DCaptureCoinCViewport};
use crate::game::stage::*;
use crate::game::layouts::{DBaseActor, DCaptureCoinScreen};
use crate::game::layouts::{DCaptureCoin};


/// Copies the drawn coin out of the picture into the coin texture
/// (`dCaptureCoin_c::capture`).
///
/// Despite the function's name nothing is filled: `0x801C5960`
/// (`GXSetTexCopySrc`) takes the square of side `+0x18` at `+0x1C`/`+0x20`,
/// `0x801C59D0` (`GXSetTexCopyDst`) keeps that size in format `5`, and
/// `0x801C6290` (`GXCopyTex`) writes it to the image at `[+0x14] + 0x20` and
/// clears the source.
///
/// # Original
/// - Ghidra: `FUN_8008a8e0` at `0x8008A8E0` (224 bytes)
/// - Symbol: `dCaptureCoin_c::capture( void )`
/// - Evidence: `work/ghidra/main-gb/export/8008a8e0_FUN_8008a8e0.c`
/// - observed: texture handle `+0x14`; `u16` size `+0x18`; float x/y at
///   `+0x1C`/`+0x20` truncated to 16-bit; calls `0x801C8E70`, `0x801C5960`,
///   `0x801C59D0`, `0x801C5F40`, `0x800E48A0`, `0x801C5EC0`, `0x801C6290`,
///   `0x801C4F70`, `0x801C76C0`.
///
/// # Arguments
/// - `this`: the `dCaptureCoin_c`.
///
/// # Safety
/// The object must be readable and the GX pipeline in a drawable state.
///
/// # Confidence
/// high - every call and every field load is explicit; only the two unused
/// stack copies of the x/y values are omitted.
pub unsafe fn stage_block_fill_rect(this: usize) {
    let texture = DCaptureCoin::at(this).unk_14() as usize;
    platform::call3(0x801C_8E70, 1, 7, 1);
    let size = DCaptureCoin::at(this).unk_18() & 0xffff;
    let x = DCaptureCoin::at(this).unk_1c() as i32 as u32 & 0xffff;
    let y = DCaptureCoin::at(this).unk_20() as i32 as u32 & 0xffff;
    platform::call4(0x801C_5960, x, y, size, size);
    let size_again = DCaptureCoin::at(this).unk_18() & 0xffff;
    platform::call4(0x801C_59D0, size_again, size_again, 5, 0);
    platform::call4(0x801C_5F40, 0, 0, 0, 0);
    let mut colour = crate::platform::GuestLocal::<u32>::new( 0u32);
    platform::call1(0x800E_48A0, (colour.as_mut_ptr() as *mut u32) as u32);
    let colour_copy = crate::platform::GuestLocal::new( *colour);
    platform::call2(
        0x801C_5EC0,
        (colour_copy.as_ptr() as *const u32) as u32,
        0x00ff_ffff,
    );
    platform::call2(0x801C_6290, (texture + 0x20) as u32, 1);
    platform::call0(0x801C_4F70);
    platform::call0(0x801C_76C0);
}

/// Allocates and initialises the coin texture of a `dCaptureCoin_c`.
///
/// The size comes from the `u16` at `+0x18`: `0x801C6BA0(size, size, 5, 0, 0)`
/// returns a texture object, a 0x20-byte descriptor is allocated at its
/// `+0x20`, stored at `+0x14`, and initialised by `0x8000EFC0` with the same
/// size.
///
/// # Original
/// - Ghidra: `FUN_8008af10` at `0x8008AF10` (108 bytes)
/// - Symbol: `dCaptureCoin_c::CreateTexBuffer( void )`
/// - Evidence: `work/ghidra/main-gb/export/8008af10_FUN_8008af10.c`
/// - observed: the two `+0x18` size loads and the three calls below.
///
/// # Arguments
/// - `this`: stage block object.
///
/// # Side effects
/// Writes the texture pointer at `+0x14`.
///
/// # Safety
/// `this..this+0x1C` must be writable; the allocator must be live.
///
/// # Confidence
/// medium - call roles are inferred from the GX texture-object shape.
pub unsafe fn stage_block_texture_init(this: usize) {
    let size = DCaptureCoin::at(this).unk_18() & 0xffff;
    let texture = platform::call5(GX_TEX_ALLOC, size, size, 5, 0, 0);
    let descriptor = platform::call2(GX_TEX_DESCRIPTOR_ALLOC, texture + 0x20, 0x20);
    DCaptureCoin::at(this).set_unk_14(descriptor);
    let size_again = DCaptureCoin::at(this).unk_18() & 0xffff;
    platform::call5(GX_TEX_INIT, descriptor, 5, 0, size_again, size_again);
}

/// Loads the coin model selected by `+0x24` and binds its animation.
///
/// `+0x24` indexes the overlapping `0x802F00D0` pointer triples; the three
/// words are the resource name, the BRRES name and the model name. The model
/// is created at `+0x0C` and finished at `+0x08`.
///
/// # Original
/// - Ghidra: `FUN_8008af80` at `0x8008AF80` (168 bytes)
/// - Symbol: `dCaptureCoin_c::CreateModel( mAllocator_c* )`
/// - Evidence: `work/ghidra/main-gb/export/8008af80_FUN_8008af80.c`
/// - observed: `0x800DF180(archive+4, triple[0], triple[1])`,
///   `0x80239E30(&resource, triple[2])`, `0x8016A3A0(this+8, &model, arg2,
///   0x20, 1, 0)`, `0x80064BF0(this+8)`.
///
/// # Arguments
/// - `this`: stage block object.
/// - `arg2`: animation/object argument forwarded to `0x8016A3A0`.
///
/// # Safety
/// The archive manager must be mounted and the triple table readable.
///
/// # Confidence
/// high - the triple indexing and all four calls are explicit.
pub unsafe fn stage_block_coin_models_load(this: usize, arg2: u32) {
    let index = DCaptureCoin::at(this).unk_24() as usize;
    let triple = COIN_RESOURCE_TRIPLES + index * 0xc;
    let archive = read_u32(G_ARC_MANAGER) as usize + 4;
    // observed: the C local is `undefined4 local_14[2]`, passed by address.
    let mut resource = crate::platform::GuestLocal::new( [0u32;
 2]);
    resource[0] = platform::call3(
        ARC_LOAD_SUB_18,
        archive as u32,
        DCaptureCoinCTriple::at(triple as usize).unk_0(),
        DCaptureCoinCTriple::at(triple as usize).unk_4(),
    );
    // observed: 0x8008AFD0 reads the index again.
    let triple = COIN_RESOURCE_TRIPLES + DCaptureCoin::at(this).unk_24() as usize * 0xc;
    let mut model = crate::platform::GuestLocal::new( [0u32;
 1]);
    model[0] = platform::call2(
        J3D_MODEL_CREATE_18,
        resource.as_ptr() as u32,
        DCaptureCoinCTriple::at(triple as usize).unk_8(),
    );
    platform::call6(
        J3D_SETUP_18,
        (this + DCaptureCoin::OFFSET_UNK_8) as u32,
        model.as_ptr() as u32,
        arg2,
        0x20,
        1,
        0,
    );
    platform::call1(J3D_FINISH_18, (this + DCaptureCoin::OFFSET_UNK_8) as u32);
}

/// Initialises a `dCaptureCoin_c`: its 32 x 32 texture and its coin model.
///
/// # Original
/// - Ghidra: `FUN_8008a6d0` at `0x8008A6D0` (156 bytes)
/// - Symbol: `dCaptureCoin_c::create( mAllocator_c*, dCaptureCoin_c::ModelType_e )`
/// - Evidence: `work/ghidra/main-gb/export/8008a6d0_FUN_8008a6d0.c`
/// - observed: on success writes `+0x24 = param_3`, `+0x18 = 0x20`, calls
///   `0x8008AF10(this)`, `0x8008AF80(this,param_2)`,
///   `FUN_8016a2a0(this,0,0x7F)` and `FUN_8016a0f0(this,7,1)`.
///
/// # Arguments
/// - `this`: block object.
/// - `resource`: resource handle passed to the model loader.
/// - `model_index`: coin/block model selector stored at `+0x24`.
///
/// # Returns
/// `1` on success.
///
/// # Safety
/// `this..this+0x28` writable; the texture/model loaders live.
///
/// # Confidence
/// high - the in-batch callees are known and all stores are literal.
pub unsafe fn stage_block_init(this: usize, resource: u32, model_index: u32) -> u32 {
    let created = platform::call3(TILEMAP_CREATE_BUFFER, this as u32, resource, 0);
    if created != 0 {
        DCaptureCoin::at(this).set_unk_24(model_index);
        DCaptureCoin::at(this).set_unk_18(0x20);
        stage_block_texture_init(this);
        stage_block_coin_models_load(this, resource);
        platform::call3(0x8016_A2A0, this as u32, 0, 0x7f);
        platform::call3(0x8016_A0F0, this as u32, 7, 1);
    }
    (created != 0) as u32
}

/// Draws the coin model at the coins' current turning angle
/// (`dCaptureCoin_c::drawCoin`).
///
/// The function's name is misleading: no stage block or actor is involved.
/// The model matrix is a translation to `z = -128` turned by the angle at
/// `0x80429E82` (`r13-0x57FE`, advanced by `dCoin_c::execute` `0x8008DED0`),
/// and the scale is `1.5`. The object at `+0x0C` is checked to be an
/// `nw4r::g3d::ScnMdl` (the `TYPE_NAME` at `0x802F8FF0`). Its four slot
/// `+0x0C` calls with `1`, `4`, `2`, `6` are nw4r's drawing steps: world
/// matrices, view matrices (this one takes `arg`), materials, opaque draw.
///
/// # Original
/// - Ghidra: `FUN_8008a780` at `0x8008A780` (344 bytes)
/// - Symbol: `dCaptureCoin_c::drawCoin( mMtx_c )`
/// - Evidence: `work/ghidra/main-gb/export/8008a780_FUN_8008a780.c`
/// - observed: `FUN_801c0bd0(0.0f,0.0f,-128.0f,&matrix)`;
///   `FUN_8016edd0(&matrix,&angle)` with the `u16` from `r13-0x57FE`;
///   interface test through slot `+8` with `&DAT_802f8ff0`; then
///   `FUN_802574e0(object,0,&matrix)`, three `+0xDC..+0xE4` writes of
///   `1.5f`, and four `+0xC` virtual calls with selectors `1,4,2,6`.
///
/// # Arguments
/// - `this`: the `dCaptureCoin_c`; `+0x0C` holds the model.
/// - `arg`: the view matrix, the fourth argument of the step-`4` call.
///
/// # Safety
/// `this+0x0C` must point at a live object and the vtable slots callable.
///
/// # Confidence
/// medium - the matrix calls and stores are observed; the step meanings follow
/// nw4r's `G3dProc` task numbers.
pub unsafe fn stage_block_actor_setup(this: usize, arg: u32) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32;
 12]);
    call3_f32_ptr(
        0x801C_0BD0,
        0.0,
        0.0,
        read_f32(W23_F_MINUS_128),
        matrix.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [0u16;
 2]);
    angle[0] = read_u16(W23_G_BLOCK_ANGLE);
    platform::call2(0x8016_EDD0, matrix.as_mut_ptr() as u32, angle.as_ptr() as u32);
    let object = DCaptureCoin::at(this).unk_c() as usize;
    let mut found = false;
    if object != 0 {
        let mut descriptor = crate::platform::GuestLocal::new( W23_TYPE_DESC_B as u32);
        let result = call_vtable_slot2(
            object,
            8,
            (descriptor.as_mut_ptr() as *mut u32) as u32,
        );
        if result != 0 {
            found = true;
        }
    }
    let target = if found { object } else { 0 };
    platform::call3(0x8025_74E0, target as u32, 0, matrix.as_ptr() as u32);
    let scale = read_u32(W23_F_ONE_AND_HALF);
    DBaseActor::at(target as usize).scale().set_x(f32::from_bits(scale));
    DBaseActor::at(target as usize).scale().set_y(f32::from_bits(scale));
    DBaseActor::at(target as usize).scale().set_z(f32::from_bits(scale));
    let vtable = read_u32(target) as usize;
    let setter = read_u32(vtable + 0x0c) as usize;
    platform::call4(setter, target as u32, 1, 0, 0);
    platform::call4(setter, target as u32, 4, 0, arg);
    platform::call4(setter, target as u32, 2, 0, 0);
    platform::call4(setter, target as u32, 6, 0, 0);
}

/// Programs the fixed GX state of `dCaptureCoin_c::drawQuad` and draws its
/// square.
///
/// # Original
/// - Ghidra: `FUN_8008a9c0` at `0x8008A9C0` (672 bytes)
/// - Symbol: `dCaptureCoin_c::drawQuad( _GXColor, mMtx_c )`
/// - Evidence: `work/ghidra/main-gb/export/8008a9c0_FUN_8008a9c0.c`
/// - observed: the long literal call sequence from `0x801C4070` through
///   `0x801C5570(0x80,0,4)`, ending with `_DAT_cc008000 = [r2-0x70B0]`
///   (`-10000.0f`).
///
/// # Arguments
/// - `_this`: unused by the original body.
/// - `viewport`: pointer read once for `0x801C8430(1, *viewport)`.
/// - `layer`: selector passed to `0x801C9940`.
///
/// # Side effects
/// Programs the GX pipeline and writes one float to the FIFO at
/// `0xCC008000`.
///
/// # Safety
/// `viewport` must be readable and the GX device initialised.
///
/// # Confidence
/// high - every call and its literal arguments are visible; only the GX state
/// names are unknown.
pub unsafe fn stage_block_gx_state(_this: usize, viewport: usize, layer: u32) {
    platform::call0(0x801C_4070);
    platform::call2(0x801C_37C0, 9, 1);
    platform::call5(0x801C_40B0, 0, 9, 1, 4, 0);
    platform::call1(0x801C_6AC0, 1);
    platform::call7(0x801C_6AF0, 4, 0, 0, 0, 1, 2, 2);
    platform::call1(0x801C_4A20, 0);
    platform::call1(0x801C_8110, 0);
    platform::call1(0x801C_88F0, 1);
    platform::call1(0x801C_8130, 0);
    platform::call4(0x801C_8790, 0, 0xff, 0xff, 4);
    platform::call5(0x801C_82F0, 0, 0x0f, 0x0c, 2, 0x0f);
    platform::call6(0x801C_8370, 0, 0, 0, 0, 1, 0);
    platform::call5(0x801C_8330, 0, 7, 7, 7, 7);
    platform::call6(0x801C_83D0, 0, 0, 0, 0, 1, 0);
    platform::call1(0x801C_8EB0, 1);
    platform::call4(0x801C_8DC0, 1, 1, 0, 0x0f);
    platform::call3(0x801C_8E70, 1, 7, 1);
    platform::call5(0x801C_86C0, 7, 0, 0, 7, 0);
    platform::call1(0x802D_2F80, 1);
    platform::call1(0x802D_2F20, 1);
    let mut colour = crate::platform::GuestLocal::new( [0u32;
 1]);
    let grey = read_f32(F_GX_SCALE) as f64;
    call4_f64_2(
        0x801C_8920,
        grey,
        grey,
        grey,
        grey,
        0,
        colour.as_mut_ptr() as u32,
    );
    platform::call3(0x801C_8CB0, 0, 0, 0);
    platform::call1(0x801C_5860, 0);
    platform::call1(0x801C_8F90, 1);
    platform::call1(0x801C_9D60, 0);
    platform::call2(0x801C_9940, layer, 0);
    platform::call1(0x801C_9A60, 0);
    let mut word = crate::platform::GuestLocal::new( DCaptureCoinCViewport::at(viewport).unk_0());
    platform::call2(0x801C_8430, 1, (word.as_mut_ptr() as *mut u32) as u32);
    platform::call3(0x801C_5570, 0x80, 0, 4);
    // A square of side `*(int*)(this+0x18)` at depth -10000 (0x8008AC08..).
    let half = 0.5f32 * (read_u32(_this + 0x18) as i32 as f32);
    let depth = f32::from_bits(read_u32(W23_F_MINUS_10000));
    for (x, y) in [(half, -half), (-half, -half), (-half, half), (half, half)] {
        for value in [x, y, depth] {
            write_u32(0xCC00_8000, value.to_bits());
        }
    }
}

// ---------------------------------------------------------------------------
// 0x8008AC60
// ---------------------------------------------------------------------------

/// Renders one turning coin into the coin texture (`dCaptureCoin_c::drawOpa`).
///
/// In order: an orthographic projection and a viewport of side `+0x18` at
/// `(0, screen height + 32)`, below the visible picture; then the background
/// square (`0x8008A9C0`), the coin model (`0x8008A780`) and the copy into the
/// texture (`0x8008A8E0`).
///
///
/// The function snapshots the camera into a 72-byte stack object, builds the
/// projection matrix from the signed size at `+0x18` and the viewport from
/// the screen height plus `32.0f`, submits it through `0x801C9C10`, and then builds the
/// view matrix from the three BSS vectors at `0x80377DC8`/`0x80377DE0`/
/// `0x80377DEC`. One of the two colour words at `0x8042BFE0` is selected by
/// `this+0x24`, the square and the coin are drawn and copied, and the camera
/// is restored.
///
/// # Original
/// - Ghidra: `FUN_8008ac60` at `0x8008AC60` (684 bytes)
/// - Symbol: `dCaptureCoin_c::drawOpa( void )`
/// - Evidence: `work/ghidra/main-gb/export/8008ac60_FUN_8008ac60.c`
/// - observed: `0x801C1350` takes the six doubles
///   `(0.5*x, -0.5*x, -0.5*x, 0.5*x, 0, 20000)`; `0x801C9C10` takes
///   `(0, height+32, x, x, 0, 1)` (the `r2-0x70D8` float is `0.0`); `0x802BE580` is called twice with the
///   same eight colour floats.
///
/// # Arguments
/// - `this`: the `dCaptureCoin_c`; `+0x18` is the signed side of the square,
///   `+0x24` selects the colour word, `+0x1C`/`+0x20` receive the viewport origin.
///
/// # Side effects
/// Writes `+0x1C`/`+0x20`, emits GX state, and draws and copies the coin.
///
/// # Safety
/// `this` must be a live `dCaptureCoin_c`; the camera helper must be callable.
///
/// # Confidence
/// medium - the matrix arguments and the two double conversions are literal;
/// the three BSS colour vectors are initialised elsewhere, so their values
/// are read at runtime.
pub unsafe fn stage_block_render_apply(this: usize) {
    let camera = crate::platform::GuestLocal::at_frame_unwritten(0x120, [0u32; 18]);
    // observed: 0x8008A230 fills the 72-byte camera snapshot.
    crate::platform::call1(0x8008_A230, camera.as_mut_ptr() as u32);
    let screen = call0_ret(0x8024_D5D0) as usize;
    let signed_x = DCaptureCoin::at(this).unk_18() as i32 as f32;
    let height = DCaptureCoinScreen::at(screen).unk_6() as f32;
    DCaptureCoin::at(this).set_unk_1c(read_f32(W31_F_3600_B));
    DCaptureCoin::at(this).set_unk_20(read_f32(W31_F_32) + height);
    let projection = crate::platform::GuestLocal::at_frame_unwritten(0xB0, [0u32; 16]);
    call6_f64_ptr(
        0x801C_1350,
        0.5 * signed_x as f64,
        -(0.5 * signed_x as f64),
        -(0.5 * signed_x as f64),
        0.5 * signed_x as f64,
        read_f32(W31_F_3600_B) as f64,
        read_f32(W31_F_20000) as f64,
        projection.as_mut_ptr() as u32,
    );
    platform::call2(0x801C_9840, projection.as_ptr() as u32, 1);
    call6_f64(
        0x801C_9C10,
        DCaptureCoin::at(this).unk_1c() as f64,
        DCaptureCoin::at(this).unk_20() as f64,
        signed_x as f64,
        signed_x as f64,
        read_f32(W31_F_3600_B) as f64,
        read_f32(W31_F_ONE_C) as f64,
    );
    let word5 = call1_f64_i32(0x802D_CC4C, signed_x as f64);
    let word6 = call1_f64_i32(0x802D_CC4C, signed_x as f64);
    let word7 = call1_f64_i32(0x802D_CC4C, DCaptureCoin::at(this).unk_20() as f64);
    let word8 = call1_f64_i32(0x802D_CC4C, DCaptureCoin::at(this).unk_1c() as f64);
    platform::call4(
        0x801C_9C60,
        word8 as u32,
        word7 as u32,
        word6 as u32,
        word5 as u32,
    );
    // observed 0x8008ADDC..0x8008ADE4: the third source vector is three words
    // (`0x80377DC8/7DCC/7DD0`), so the slot is nine words.
    let vectors = crate::platform::GuestLocal::at_frame(
        0x28,
        [
            read_u32(0x8037_7DC8),
            read_u32(0x8037_7DCC),
            read_u32(0x8037_7DD0),
            read_u32(0x8037_7DE0),
            read_u32(0x8037_7DE4),
            read_u32(0x8037_7DE8),
            read_u32(0x8037_7DEC),
            read_u32(0x8037_7DF0),
            read_u32(0x8037_7DF4),
        ],
    );
    let base = vectors.as_ptr() as u32;
    let result = crate::platform::GuestLocal::at_frame_unwritten(0xF0, [0f32; 12]);
    platform::call4(
        0x801C_0DA0,
        result.as_mut_ptr() as u32,
        base + 24,
        base + 12,
        base,
    );
    // observed: the two words are stored at `r1+0x20` and `lwzx` reads
    // `r1 + 0x20 + (+0x24) * 4` with no bounds check.
    let selector = crate::platform::GuestLocal::at_frame(
        0x20,
        [
            read_u32(W31_COLOUR_WORDS),
            crate::game::layouts::W31ColourWordsRecord::at(W31_COLOUR_WORDS).unk_4(),
        ],
    );
    let chosen = read_u32(
        (selector.as_ptr() as u32).wrapping_add(DCaptureCoin::at(this).unk_24() << 2) as usize,
    );
    // 0x802BE580 takes eight floats in f1..f8 and four more at sp+8..sp+20.
    let copy_matrix = |offset| {
        let matrix = crate::platform::GuestLocal::at_frame_unwritten(offset, [0u32; 12]);
        let tail = crate::platform::GuestLocal::at_frame(
            8,
            [result[8], result[9], result[10], result[11]],
        );
        let _ = tail.as_ptr();
        let copy =
            platform::guest_fn!(0x802B_E580, fn(u32, f32, f32, f32, f32, f32, f32, f32, f32));
        copy(
            matrix.as_mut_ptr() as u32,
            result[0],
            result[1],
            result[2],
            result[3],
            result[4],
            result[5],
            result[6],
            result[7],
        );
        matrix
    };
    let matrix = copy_matrix(0x80);
    let viewport = crate::platform::GuestLocal::at_frame(0x18, [chosen]);
    platform::call3(
        0x8008_A9C0,
        this as u32,
        viewport.as_ptr() as u32,
        matrix.as_ptr() as u32,
    );
    platform::call1(0x8024_D5E0, 0x7FF);
    let second = copy_matrix(0x50);
    platform::call2(0x8008_A780, this as u32, second.as_ptr() as u32);
    platform::call1(0x8008_A8E0, this as u32);
    crate::platform::call1(0x8008_A280, camera.as_mut_ptr() as u32);
    platform::call1(0x802D_2F80, 0);
}
