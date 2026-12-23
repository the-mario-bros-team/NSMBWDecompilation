//! `daEnBigPile_c`: 11 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


use super::common_ag::*;
use crate::game::layouts::{DBaseActor, DaEnBigPile, FBase};

/// Copies the eight constant fields selected by `+0x5E4`.
///
/// The index word at `+0x5E4` selects one 4-word value from each of
/// [`TABLE_SCENE_WORDS_A`] and [`TABLE_SCENE_WORDS_B`] (stored at
/// `+0x5F8`/`+0x5FC`) and one three-word block from each of
/// [`TABLE_SCENE_PRIMARY`] and [`TABLE_SCENE_SECONDARY`] (stored at
/// `+0x6AC..+0x6B4` and `+0x6B8..+0x6C0`). No bounds check is performed, exactly
/// as in the original.
///
/// # Original
/// - Ghidra: `FUN_8001ff90` at `0x8001FF90` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001ff90_FUN_8001ff90.c`
///
/// # Arguments
/// - `this`: scene record with the index at `+0x5E4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight word stores through `+0x5F8..+0x6C0`.
///
/// # Safety
/// `+0x5E4` must be a valid index into the four-entry tables.
///
/// # Confidence
/// medium - every load and store is literal; the roles of the two blocks and of
/// the index are unknown.
pub unsafe fn da_en_big_pile_init_move(this: usize) {
    let index = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5e4() as usize;
    let primary = TABLE_SCENE_PRIMARY + index * 0xC;
    let secondary = TABLE_SCENE_SECONDARY + index * 0xC;

    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_5f8(platform::read_u32(TABLE_SCENE_WORDS_A + index * 4));
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_5fc(platform::read_u32(TABLE_SCENE_WORDS_B + index * 4));
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_6ac(platform::read_u32(primary));
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_6b0(platform::read_u32(primary + 4));
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_6b4(platform::read_u32(primary + 8));
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_6b8(platform::read_u32(secondary));
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_6bc(platform::read_u32(secondary + 4));
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_6c0(platform::read_u32(secondary + 8));
}

/// Builds the `daikonbou` model and its two animation records.
///
/// Loads `g3d_daikonbou.brres` from the archive root at `SDA_BASE - 0x5648`,
/// resolves the `daikonbou` model and animation, binds the model into the
/// `+0x544` record and the animations into `+0x588`/`+0x5B8`, applies the
/// `SDA2_BASE - 0x7E28` scale (or `-0x7E18` when bit 17 of `+0x04` is clear)
/// and finally detaches the buffer at `+0x524`.
///
/// # Original
/// - Ghidra: `FUN_8001fa70` at `0x8001FA70` (468 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001fa70_FUN_8001fa70.c`
///
/// # Arguments
/// - `this`: model scene; buffer at `+0x524`, archive at `+0x540`, model at
///   `+0x544`, first animation at `+0x588`, second at `+0x5B8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads a BRRES archive, allocates the model and two animation records,
/// writes `+0x540`, `+0x584` and `+0x5B4`, and calls the audio/sprite helpers.
///
/// # Safety
/// `+0x524` must be the cleared buffer and the archive root must be loaded;
/// the model and animation records must accept the six-operand bindings.
///
/// # Confidence
/// medium - the names, the loads and every operand are literal, but the two
/// `f32` scales are unnamed SDA2 words and the roles of the two animation
/// records are inferred from their identical binding shape.
pub unsafe fn da_en_big_pile_create_mdl(this: usize) {
    let big_pile = DaEnBigPile::at(this);
    let fbase = FBase::at(this);
    platform::call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        p32(big_pile.unk_524_addr() as usize),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );
    let archive = platform::call3(
        D_RES_GET_RES,
        platform::read_u32(SDA_BASE - 0x5648).wrapping_add(4),
        p32(S_DAIKONBOU),
        p32(S_G3D_DAIKONBOU_BRRES),
    );
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_540(archive);

    let mut model = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_MDL, p32(this + DaEnBigPile::OFFSET_UNK_540), p32(S_DAIKONBOU)));
    platform::call6(
        MDL_CREATE,
        p32(big_pile.unk_544_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(big_pile.unk_524_addr() as usize),
        0x227,
        1,
        0,
    );
    platform::call1(D_ACTOR_SET_SOFT_LIGHT_MAP_OBJ, p32(big_pile.unk_544_addr() as usize));

    let mut animation = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_TEX_PAT, p32(this + DaEnBigPile::OFFSET_UNK_540), p32(S_DAIKONBOU)));
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_584(*animation);
    platform::call6(
        ANM_TEX_PAT_CREATE,
        p32(big_pile.unk_588_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(animation.as_mut_ptr() as usize),
        p32(big_pile.unk_524_addr() as usize),
        0,
        1,
    );
    call_f32_2u(
        MDL_SET_ANM,
        platform::read_f32(F32_SDA2_7E28),
        p32(big_pile.unk_544_addr() as usize),
        p32(big_pile.unk_588_addr() as usize),
    );

    let mut handle = crate::platform::GuestLocal::new(crate::game::layouts::DaEnBigPile::at(this as usize).unk_584());
    platform::call5(
        ANM_TEX_PAT_SET_ANM,
        p32(big_pile.unk_588_addr() as usize),
        p32(big_pile.unk_544_addr() as usize),
        p32(handle.as_mut_ptr() as usize),
        0,
        1,
    );
    let rate = if (fbase.params() >> 0x11) & 1 == 1 {
        platform::read_f32(F32_SDA2_7E28)
    } else {
        platform::read_f32(F32_SDA2_7E18)
    };
    call_f32_2u(ANM_TEX_PAT_SET_FRAME, rate, p32(big_pile.unk_588_addr() as usize), 0);

    let mut second = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_TEX_SRT, p32(this + DaEnBigPile::OFFSET_UNK_540), p32(S_DAIKONBOU)));
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_5b4(*second);
    platform::call6(
        ANM_TEX_SRT_CREATE,
        p32(big_pile.unk_5b8_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(second.as_mut_ptr() as usize),
        p32(big_pile.unk_524_addr() as usize),
        0,
        1,
    );
    platform::call3(ANM_TEX_SRT_SET_PLAY_MODE, p32(big_pile.unk_5b8_addr() as usize), 0, 0);
    call_f32_2u(
        MDL_SET_ANM,
        platform::read_f32(F32_SDA2_7E28),
        p32(big_pile.unk_544_addr() as usize),
        p32(big_pile.unk_5b8_addr() as usize),
    );

    let mut second_handle = crate::platform::GuestLocal::new(crate::game::layouts::DaEnBigPile::at(this as usize).unk_5b4());
    platform::call5(
        ANM_TEX_SRT_SET_ANM,
        p32(big_pile.unk_5b8_addr() as usize),
        p32(big_pile.unk_544_addr() as usize),
        p32(second_handle.as_mut_ptr() as usize),
        0,
        1,
    );
    call_f32_2u(
        ANM_TEX_SRT_SET_FRAME,
        platform::read_f32(F32_SDA2_7E18),
        p32(big_pile.unk_5b8_addr() as usize),
        0,
    );
    platform::call1(THUNK_8016A8E0, p32(big_pile.unk_524_addr() as usize));
}

/// Copies the scene position and angle triple into the sprite record.
///
/// The `f32` triple at `+0xAC..+0xB4` and the three `u16` angles at
/// `+0x100..+0x104` are copied to the stack, offered to virtual slot `+0x298`,
/// normalised in place by `0x80064af0`, emitted through `0x801c0bd0`, then
/// written into the sprite record at `+0x7C` as three single-angle words. The
/// `+0x544` record finally receives the sprite record and the `+0xDC` source.
///
/// # Original
/// - Ghidra: `FUN_8001fd40` at `0x8001FD40` (244 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8001fd40_FUN_8001fd40.c`
///
/// # Arguments
/// - `this`: scene with the sprite record at `+0x7C`, the emitter at `+0x544`
///   and the source record at `+0xDC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three angles of the sprite record and rebinds `+0x544` twice.
///
/// # Safety
/// `+0x60` must hold a live vtable with a `+0x298` slot and `+0x544` a live
/// sprite-emitter record.
///
/// # Confidence
/// medium - every load, store and operand is literal, including the reversed
/// angle order; the virtual slot's role and the sprite records are inferred.
pub unsafe fn da_en_big_pile_calc_mdl(this: usize) {
    let big_pile = DaEnBigPile::at(this);
    let body = DBaseActor::at(this);
    let mut position = crate::platform::GuestLocal::new([
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let mut angles = crate::platform::GuestLocal::new([
        (crate::game::layouts::DBaseActor::at(this as usize).angle().x() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16),
        (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16),
    ]);
    let position_ptr = position.as_mut_ptr() as usize;
    let angles_ptr = angles.as_mut_ptr() as usize;

    let method = vtable_method(this, 0x60, 0x298);
    platform::call3(method, p32(this), p32(position_ptr), p32(angles_ptr));
    platform::call3(D_ACTOR_CHANGE_POS_ANGLE, p32(position_ptr), p32(angles_ptr), 1);
    call_3f_1u(
        PSMTX_TRANS,
        position[0],
        position[1],
        position[2],
        p32(body.matrix_addr() as usize),
    );

    // observed: the angles are read back after `0x80064af0`, and the three
    // single-angle calls take them in reverse order (`+0x104`, `+0x102`,
    // `+0x100`).
    let mut third = crate::platform::GuestLocal::new([0u16; 2]);
    third[0] = angles[2];
    platform::call2(
        M_MTX_ZROT_M,
        p32(body.matrix_addr() as usize),
        p32(third.as_mut_ptr() as usize),
    );
    let mut second = crate::platform::GuestLocal::new([0u16; 2]);
    second[0] = angles[1];
    platform::call2(
        M_MTX_YROT_M,
        p32(body.matrix_addr() as usize),
        p32(second.as_mut_ptr() as usize),
    );
    let mut first = crate::platform::GuestLocal::new([0u16; 2]);
    first[0] = angles[0];
    platform::call2(
        M_MTX_XROT_M,
        p32(body.matrix_addr() as usize),
        p32(first.as_mut_ptr() as usize),
    );

    platform::call2(SCN_LEAF_SET_LOCAL_MTX, p32(big_pile.unk_544_addr() as usize), p32(body.matrix_addr() as usize));
    platform::call2(SCN_LEAF_SET_SCALE, p32(big_pile.unk_544_addr() as usize), p32(body.scale().addr as usize));
    platform::call2(SCN_LEAF_CALC, p32(big_pile.unk_544_addr() as usize), 0);
}

/// Returns the summed live count of the three twelve-slot scene tables.
///
/// The three `+0x04` counters of [`TABLE_SCENE_REGISTRY`] are added without any
/// guard, so the result is the number of live scene objects across the three
/// tables.
///
/// # Original
/// - Ghidra: `FUN_80020000` at `0x80020000` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020000_FUN_80020000.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// `count0 + count1 + count2`.
///
/// # Side effects
/// None; read-only.
///
/// # Safety
/// `TABLE_SCENE_REGISTRY .. +0x7C + 4` must be readable.
///
/// # Confidence
/// high - the three `lwz`/`add` pairs and the stride `0x3C` are literal, and
/// [`da_en_big_pile_move_proc`] walks the same three records with the same stride.
pub unsafe fn da_en_big_pile_get_all_pile_num() -> u32 {
    let mut total = 0u32;
    for index in 0..3usize {
        total = total.wrapping_add(crate::game::layouts::AgTblTableSceneRegistry::at(TABLE_SCENE_REGISTRY).item_4_by3c(index));
    }
    total
}

/// Seeds the two `+0x600`/`+0x604` segment cursors from the scene state.
///
/// Bits `24..25` of the `+0x04` flags select the path: value `2` stores the
/// first two segment lengths summed into `+0x600`, bit `27` zeroes both cursors,
/// and every other value copies the first segment length into both.
///
/// # Original
/// - Ghidra: `FUN_80020020` at `0x80020020` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020020_FUN_80020020.c`
///
/// # Arguments
/// - `this`: scene record; flags at `+0x04`, segments at `+0x5F4`/`+0x5F8`,
///   cursors at `+0x600`/`+0x604`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x600` and, on two of the three paths, `+0x604`.
///
/// # Safety
/// `this + 0x04 .. this + 0x608` must be readable and the cursor words writable.
///
/// # Confidence
/// high - the `rlwinm` bit tests, the add and every store are literal.
pub unsafe fn da_en_big_pile_init_cnt(this: usize) {
    let fbase = FBase::at(this);
    let flags = fbase.params();
    if (flags >> 0x18) & 3 == 2 {
        let sum = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f4().wrapping_add(crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f8());
        crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_600(sum);
        return;
    }
    if (flags >> 0x1B) & 1 == 1 {
        crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_600(0);
        crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_604(0);
        return;
    }
    let base = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f4();
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_600(base);
    crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_604(base);
}

/// Re-probes or releases every populated slot when the manager word changes.
///
/// The word at `SDA_BASE - 0x5480` is compared with the cache at
/// [`G_SDA_7E70`]; when they differ, each of the three
/// [`TABLE_SCENE_REGISTRY`] records with a positive `+0x04` count is handed to
/// [`big_pile_mng_wait`] (record byte `+0x00` zero) or [`big_pile_mng_move`] (non-zero),
/// and the new word is cached.
///
/// # Original
/// - Ghidra: `FUN_80020070` at `0x80020070` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020070_FUN_80020070.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to three probe/release passes over twelve slots each; writes
/// [`G_SDA_7E70`].
///
/// # Safety
/// The three registry records must hold live scene objects in their twelve
/// slots, and `SDA_BASE - 0x5480` a readable word.
///
/// # Confidence
/// high - the guarded cache, the `0x3C` stride and both call targets are
/// literal. Ghidra prints the record base as the literal `""` because the
/// `0x80352974` base is materialised with `lis`/`addi`; the body uses the
/// absolute address.
pub unsafe fn da_en_big_pile_move_proc() {
    let published = platform::read_u32(SDA_BASE - 0x5480);
    if published == platform::read_u32(G_SDA_7E70) {
        return;
    }
    for index in 0..3usize {
        let table = TABLE_SCENE_REGISTRY + index * 0x3C;
        if platform::read_i32(table + 4) > 0 {
            if platform::read_u8(table) == 0 {
                platform::in_frame(0x8001_F800u32, || big_pile_mng_wait(table));
            } else {
                platform::in_frame(0x8001_F8A0u32, || big_pile_mng_move(table));
            }
        }
    }
    platform::write_u32(G_SDA_7E70, published);
}

/// Advances one twelve-slot scene object by one step of its segment cycle.
///
/// Bits `24..25` of `+0x04` choose how the cursor is derived. Value `0`
/// recomputes it from the wall clock: `(+0x604 + *(SDA_BASE - 0x5480) -
/// table[+0x5E4].+0x08) % total`, where `total` is the sum of the four segment
/// lengths. Any other value increments `+0x600` and stores the wrapping
/// remainder. Hitting the end of segment `1` (`+0x5F4 + +0x5F8`) runs
/// [`da_en_big_pile_call_quake`], spawns `"Wm_ob_cmnspark"` at `(+0xAC, +0xB0, 5500.0)` when
/// bit `16` is set, and triggers sound id `0x2DD` from the position when bit
/// `18` is clear.
///
/// The segment selector from [`da_en_big_pile_chk_proc_frame`] then picks the speed: mode `0` is
/// `SDA2_BASE - 0x7E18`, `2` is `256.0`, and modes `1`/`3` sample the segment
/// table at `+0x6AC`/`+0x6B8` through the unresolved stub `0x802DCBFC`. The
/// speed is scaled by [`da_en_big_pile_adjust_offset`], pushed through virtual slot `+0x288`,
/// and the absolute value of slot `+0x29C` is multiplied by `512.0`, truncated,
/// clamped to `0x800` and added to (mode `1`) or subtracted from (mode `3`) the
/// signed angle at `+0x102`. Virtual slot `+0x290` closes the frame.
///
/// # Original
/// - Ghidra: `FUN_80020100` at `0x80020100` (652 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020100_FUN_80020100.c`
///
/// # Arguments
/// - `this`: scene object; flags at `+0x04`, angle at `+0x102`, position at
///   `+0xAC..+0xB4`, segments at `+0x5F0..+0x5FC`, cursors at `+0x600`/`+0x604`,
///   table index at `+0x5E4`, segment tables at `+0x6AC`/`+0x6B8`.
///
/// # Returns
/// `1` on every path.
///
/// # Side effects
/// One cursor store, up to two effect/sound submissions, three virtual calls,
/// one stub call and one angle store.
///
/// # Safety
/// `+0x60` must hold a live vtable with slots `+0x288`/`+0x290`/`+0x29C`, the
/// segment tables are assumed non-empty, and `+0x5E4` must index the three
/// `0x3C`-byte registry records.
///
/// # Confidence
/// high - every load, mask, store and call operand is literal; the `+0x04`
/// bit roles, the two stack-slot samples and the unit of `+0x102` are inferred.
/// The two samples resolve the `+0x6AC`/`+0x6B8` descriptor and forward the
/// segment offset in `r4` through [`interface_call2`], which matches the
/// `lwz r4,8(r1)` / `addi r12,r30,0x6AC` sequence; `local_34` is left unwritten
/// when the selector is outside `0..3` (unreachable for a four-entry table), so
/// it is modelled as `0.0`.
pub unsafe fn da_en_big_pile_move(this: usize) -> u32 {
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let step;
    if (fbase.params() >> 0x18) & 3 == 0 {
        let total = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5fc()
            .wrapping_add(crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f8())
            .wrapping_add(crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f0())
            .wrapping_add(crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f4());
        let index = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5e4() as usize;
        let elapsed = crate::game::layouts::DaEnBigPile::at(this as usize).unk_604()
            .wrapping_add(platform::read_u32(SDA_BASE - 0x5480))
            .wrapping_sub(platform::read_u32(TABLE_SCENE_REGISTRY + index * 0x3C + 8));
        // `divwu` by a zero total leaves the dividend as the remainder.
        step = elapsed.checked_rem(total).unwrap_or(elapsed);
    } else {
        let total = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5fc()
            .wrapping_add(crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f8())
            .wrapping_add(crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f0())
            .wrapping_add(crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f4());
        let advanced = crate::game::layouts::DaEnBigPile::at(this as usize).unk_600().wrapping_add(1);
        step = advanced.checked_rem(total).unwrap_or(advanced);
        crate::game::layouts::DaEnBigPile::at(this as usize).set_unk_600(step);
    }

    // observed: the segment boundary is tested against the first two lengths,
    // not against the total, so the effect fires at the start of segment 2.
    if step == crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f4().wrapping_add(crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f8()) {
        da_en_big_pile_call_quake();

        if (fbase.params() >> 0x10) & 1 != 0 {
            let mut spark = crate::platform::GuestLocal::new([
                crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
                crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
                read_f32(F32_SDA2_7E14),
            ]);
            let spark_ptr = spark.as_mut_ptr() as usize;
            platform::call5(M_EF_CREATE_EFFECT, S_WM_OB_CMNSPARK as u32, 0, p32(spark_ptr), 0, 0);
        }

        if (fbase.params() >> 0x12) & 1 == 0 {
            let mut record = crate::platform::GuestLocal::new([0u32; 2]);
            let record_ptr = record.as_mut_ptr() as usize;
            platform::call2(D_AUDIO_CVT_SND_OBJCT_POS, p32(record_ptr), p32(body.pos().addr as usize));
            platform::call4(
                SND_OBJCT_CMN_MAP_START_SOUND,
                platform::read_u32(SDA_BASE - 0x5920),
                0x2DD,
                p32(record_ptr),
                0,
            );
        }
    }

    let mut offset = crate::platform::GuestLocal::new(0u32);
    let selector = da_en_big_pile_chk_proc_frame(this, offset.as_mut_ptr() as usize, step);

    // observed: the slot is only written inside the four selector arms.
    let mut speed = crate::platform::GuestLocal::new(0.0f32);
    if selector == 0 {
        *speed = read_f32(F32_SDA2_7E18);
    } else if selector == 1 {
        // observed 0x80020288..0x80020294: `lwz r4,8(r1)` / `mr r3,r30` /
        // `addi r12,r30,0x6AC` / `bl 0x802DCBFC`, result in `f1`.
        *speed = interface_call2::<f32>(this, p32(this), 0x6AC, *offset);
    } else if selector == 2 {
        *speed = read_f32(F32_SDA2_7E10);
    } else if selector == 3 {
        // observed 0x800202B0..0x800202BC: the same shape with `+0x6B8`.
        *speed = interface_call2::<f32>(this, p32(this), 0x6B8, *offset);
    }

    da_en_big_pile_adjust_offset(this, speed.as_mut_ptr() as usize);

    let set_speed = crate::platform::guest_fn!(vtable_method(this, 0x60, 0x288), fn(f32, usize) -> u32);
    set_speed(*speed, this);

    let query = crate::platform::guest_fn!(vtable_method(this, 0x60, 0x29C), fn(usize) -> f32);
    // observed: `fctiwz` truncates toward zero, then `extsh` keeps the low
    // halfword before the signed `0x800` clamp.
    let mut amount = (read_f32(F32_SDA2_7E0C) * query(this).abs()) as i32 as i16;
    if amount > 0x800 {
        amount = 0x800;
    }

    if selector == 1 {
        // observed: `lha`/`sth`, so the angle at `+0x102` is signed.
        let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_add(amount) as u16) as i16);
    } else if selector == 3 {
        let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().y() as u16) as i16;
        crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((angle.wrapping_sub(amount) as u16) as i16);
    }

    platform::call1(vtable_method(this, 0x60, 0x290), p32(this));
    1
}

/// Scales a speed value by the mode selected in bits `20..23` of `+0x04`.
///
/// Mode `1` multiplies by `7.0`, mode `2` by `14.0` and mode `3` by `10.0`;
/// every mode then applies the shared `0.0625` factor. Mode `0` and every value
/// above `3` leave the value untouched. The two multiplications are kept in the
/// original order (`(value * mode) * 0.0625`).
///
/// # Original
/// - Ghidra: `FUN_800203c0` at `0x800203C0` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800203c0_FUN_800203c0.c`
///
/// # Arguments
/// - `this`: scene record whose `+0x04` flags carry the mode.
/// - `value`: address of the `f32` speed to scale in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `*value` on three of the four paths.
///
/// # Safety
/// `value` must be a writable `f32`; `this + 4` must be readable.
///
/// # Confidence
/// high - the mask, the three `fmuls` pairs and the early returns are literal,
/// and the six `f32` words were read from the image (`7.0`, `14.0`, `10.0`,
/// `0.0625`).
pub unsafe fn da_en_big_pile_adjust_offset(this: usize, value: usize) {
    let fbase = FBase::at(this);
    let mode = (fbase.params() >> 0x14) & 0xF;
    let first = if mode == 1 {
        read_f32(F32_SDA2_7E08)
    } else if mode == 2 {
        read_f32(F32_SDA2_7E00)
    } else if mode == 3 {
        read_f32(F32_SDA2_7DFC)
    } else {
        return;
    };
    let scaled = read_f32(value) * first;
    write_f32(value, scaled * read_f32(F32_SDA2_7E04));
}

/// Finds the segment that contains `value` and returns the offset inside it.
///
/// Five ascending bounds are built on the stack - `0`, `+0x5F4`,
/// `+0x5F4 + +0x5F8`, that plus `+0x5F0`, that plus `+0x5FC` - and the first
/// half-open interval `[bound[i], bound[i + 1])` that contains `value` wins.
/// The remaining offset is written to `out`.
///
/// # Original
/// - Ghidra: `FUN_80020440` at `0x80020440` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020440_FUN_80020440.c`
///
/// # Arguments
/// - `this`: scene record with the four segment lengths.
/// - `out`: receives `value - bound[index]`.
/// - `value`: cursor position inside the segment cycle.
///
/// # Returns
/// The segment index `0..3`, or `-1` when no interval matches.
///
/// # Side effects
/// One word store to `out` on success.
///
/// # Safety
/// `out` must be a writable word.
///
/// # Confidence
/// high - the stack table, the four unsigned `cmpl` interval tests and the `-1`
/// fallback are literal.
pub unsafe fn da_en_big_pile_chk_proc_frame(this: usize, out: usize, value: u32) -> i32 {
    let first = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f4();
    let second = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f8();
    let third = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5f0();
    let fourth = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5fc();

    let mut bounds = [0u32; 5];
    bounds[1] = first;
    bounds[2] = first.wrapping_add(second);
    bounds[3] = bounds[2].wrapping_add(third);
    bounds[4] = bounds[3].wrapping_add(fourth);

    for index in 0..4usize {
        if bounds[index] <= value && value < bounds[index + 1] {
            platform::write_u32(out, value.wrapping_sub(bounds[index]));
            return index as i32;
        }
    }
    -1
}

/// Requests the per-scene interface event.
///
/// Tail-branches to `0x800D8C60` with `(*(SDA_BASE - 0x5678), 0, 1, 0, 0)`.
///
/// # Original
/// - Ghidra: `FUN_800204d0` at `0x800204D0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800204d0_FUN_800204d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing; the original never returns to its caller.
///
/// # Side effects
/// Whatever `0x800D8C60` does with the five operands.
///
/// # Safety
/// `SDA_BASE - 0x5678` must hold the live handle the callee expects.
///
/// # Confidence
/// high - the handle load and the four immediate operands are literal (the
/// export prints the call without operands because it is a tail branch).
pub unsafe fn da_en_big_pile_call_quake() {
    platform::call5(
        D_QUAKE_START_SHOCK_ALL,
        platform::read_u32(SDA_BASE - 0x5678),
        0,
        1,
        0,
        0,
    );
}

/// Maps a cursor position onto the speed curve of the current cycle.
///
/// Returns `256.0 - (256.0 / total) * value`, where `total` is the fourth
/// segment length at `+0x5FC` and `value` the caller's cursor. The original
/// converts both `u32` operands with the `0x43300000`/`2^52` magic-double
/// idiom, so both become `f32` before the division and the multiply.
///
/// # Original
/// - Ghidra: `FUN_80020640` at `0x80020640` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80020640_FUN_80020640.c`
///
/// # Arguments
/// - `this`: scene record whose `+0x5FC` word is the curve span.
/// - `value`: cursor position.
///
/// # Returns
/// The single-precision curve value.
///
/// # Side effects
/// None; read-only.
///
/// # Safety
/// `this + 0x5FC` must be readable and non-zero.
///
/// # Confidence
/// medium - the two conversions, the divide and the multiply are literal and
/// the `256.0` constant was read from the image, but Ghidra renders the
/// `fsubs`-based magic-double sequence as a `double` subtraction and the
/// truncation order is inferred from that rendering.
pub unsafe fn da_en_big_pile_move_ret_slow(this: usize, value: u32) -> f32 {
    let full = read_f32(F32_SDA2_7E10);
    let span = crate::game::layouts::DaEnBigPile::at(this as usize).unk_5fc() as f32;
    full - (full / span) * (value as f32)
}
