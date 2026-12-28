//! `daSinkDokan_c`: 5 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;
use crate::game::layouts::{DBaseActor};
use crate::game::layouts::{DaSinkDokan};
use crate::game::layouts::{FBase};


// ---------------------------------------------------------------------------
// 0x80062F00 - spawn/init: decode the parameters and build the model set
// ---------------------------------------------------------------------------

/// Decodes the spawn parameter word, builds the `obj_dokan` model set, copies
/// the heading, projects the position and starts the spawn sound.
///
/// Sequence (observed):
/// 1. `+0x640 = (params >> 4) & 3` (mode) and `+0x63C = (params >> 8) & 3`;
/// 2. [`create_mdl_800630b0`] loads the BRRES and creates the 34 models;
/// 3. the scale triple `+0xDC/+0xE0/+0xE4` becomes `1.0f` and
///    `+0x644 = 16.0f * (float)((params >> 16) & 0xFF)`;
/// 4. `+0x38D = params & 3` (the owning-player byte);
/// 5. the class vtable slots `+0xE4`, `+0xDC`, `+0xE0`, `+0xE8`, `+0xD8` run in
///    that order, each with `this`;
/// 6. `0x8007F900(this + 0x558)`;
/// 7. both heading copies are written: `+0x650 = angle`, and `+0x652` is the
///    angle mirrored by half a turn (`+0x8000`) when the mode is `2`;
/// 8. `0x8006A4B0` projects `+0xAC` to screen space and `0x80198C30` starts
///    sound `0x70E` with the `0x80429D60` sound-system handle;
/// 9. the scale triple `+0xE8/+0xEC/+0xF0` becomes `0.0f` and the position is
///    copied to `+0x54C/+0x550/+0x554`; returns `1`.
///
/// # Original
/// - Ghidra: `FUN_80062F00` at `0x80062F00` (368 bytes)
/// - Symbol: `daSinkDokan_c::create( void )`
/// - Evidence: `work/ghidra/main-gb/export/80062f00_FUN_80062f00.c`
/// - observed: `blr` at `0x8006306C`, so the 368-byte size is the real extent.
/// - observed: the export's `unaff_r2`/`unaff_r13` bases are `r2 = 0x80433080`
///   and `r13 = 0x8042F680`; the four `r2`-relative constants resolve to
///   `0x8042BAC4 = 1.0f`, `0x8042BAC8 = 16.0f`, `0x8042BACC = 0.0f` and
///   `0x8042BAD0 = 2^52` (the unsigned-to-double bias).
///
/// # Arguments
/// - `this`: actor. `+0x04` is the spawn parameter word; the rest of the fields
///   are listed in the sequence above.
///
/// # Returns
/// `1` (success), the C's constant.
///
/// # Side effects
/// One model build, five virtual calls, two model resets, one screen
/// projection, one sound start and twelve scalar stores.
///
/// # Safety
/// `this` must be a live actor with valid `+0x60` vtable and `+0x394` context;
/// the sound system and the archive manager must be live.
///
/// # Confidence
/// medium - the masks, the five slot offsets, the mirror arithmetic and the
/// four float constants are literal; the meanings of `mode`, `kind` and the
/// three scale slots are `// inferred:` from their use.
pub unsafe fn create_80062f00(this: usize) -> u32 {
    let params = FBase::at(this).params();
    let mode = (params >> 4) & 3;
    DaSinkDokan::at(this).set_unk_640(mode);
    DaSinkDokan::at(this).set_unk_63c((params >> 8) & 3);

    crate::platform::in_frame(0x8006_30B0, || create_mdl_800630b0(this));

    // observed: 0x80062F30 reads the parameter word again.
    let params = FBase::at(this).params();
    // observed: 0x8042BAC4 = 1.0f, written to the scale triple.
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(1.0);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(1.0);
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(1.0);
    // observed: 16.0f (0x8042BAC8) times the converted kind byte.
    let kind = (params >> 16) & 0xFF;
    DaSinkDokan::at(this).set_unk_644(16.0 * kind as f32);
    // observed: the owning-player byte is `params & 3` in this copy (the
    // neighbouring dokan spawn uses `(params >> 12) & 3` instead).
    crate::game::layouts::DActor::at(this as usize).set_owner_player(((params & 3) as u8) as i8);

    // observed: the vtable is reloaded before every slot, in this order.
    for slot in [0xE4usize, 0xDC, 0xE0, 0xE8, 0xD8] {
        let vtable = platform::read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
        let method = platform::read_u32(vtable + slot) as usize;
        platform::call1(method, this as u32);
    }

    platform::call1(W97_TRACK_RESET_8007F900, (this + DaSinkDokan::OFFSET_UNK_558) as u32);

    let angle = (crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16;
    DaSinkDokan::at(this).set_unk_650(angle as u16);
    // observed: 0x80062FE0 reads the mode again.
    if DaSinkDokan::at(this).unk_640() == 2 {
        // observed: `addis +1` then `addi -0x8000`, i.e. `+0x8000` before the
        // 16-bit store; the two spellings are the same angle.
        DaSinkDokan::at(this).set_unk_652((angle as u16).wrapping_add(0x8000));
    } else {
        DaSinkDokan::at(this).set_unk_652(angle as u16);
    }

    // observed: 0x80063008 loads the owner before the conversion.
    let owner = platform::read_u32(W97_EFFECT_OWNER_80429D60);
    let mut screen = crate::platform::GuestLocal::new( [0.0f32; 4]);
    platform::call2(
        W97_POSITION_COPY_8006A4B0,
        screen.as_mut_ptr() as u32,
        (this + DBaseActor::OFFSET_POS) as u32,
    );
    platform::call4(
        W97_DESCRIPTOR_BIND_80198C30,
        owner,
        0x70E, // observed: sound id; the sample is not resolved
        screen.as_ptr() as u32,
        0,
    );

    // observed: 0x8042BACC = 0.0f.
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(0.0);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(0.0);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(0.0);
    DaSinkDokan::at(this).set_unk_54c(crate::game::layouts::DBaseActor::at(this as usize).pos().x());
    DaSinkDokan::at(this).set_unk_550(crate::game::layouts::DBaseActor::at(this as usize).pos().y());
    DaSinkDokan::at(this).set_unk_554(crate::game::layouts::DBaseActor::at(this as usize).pos().z());

    1
}

// ---------------------------------------------------------------------------
// 0x800630B0 - load the dokan BRRES and create its models
// ---------------------------------------------------------------------------

/// Loads `g3d/obj_dokan.brres`, creates the main model, 32 `B` segments and the
/// mode-selected cap model, then detaches the model context.
///
/// The main-model name is `table[+0x640]` of `0x80309C54`
/// (`obj_dokan_A`, `obj_dokan_CU`, `obj_dokan_A`), the cap-model name is
/// `table[+0x640]` of `0x80309C6C` (`obj_dokan_B`, `obj_dokan_B`,
/// `obj_dokan_A`), and every one of the 32 segments uses `obj_dokan_B`.
///
/// # Original
/// - Ghidra: `FUN_800630B0` at `0x800630B0` (336 bytes)
/// - Symbol: `daSinkDokan_c::createMdl( void )`
/// - Evidence: `work/ghidra/main-gb/export/800630b0_FUN_800630b0.c`
/// - observed: `blr` at `0x800631FC`, so the 336-byte size is the real extent.
/// - observed: the string base `0x80309C38` is built by
///   `lis r31,0x8031; addi r31,r31,-0x63C8`.
///
/// # Arguments
/// - `this`: actor. Reads `+0x640` (mode); writes `+0x3B0` (BRRES), `+0x3B4`
///   (main model), `+0x3C0..+0x53C` (32 segments) and `+0x540` (cap model).
///
/// # Returns
/// Nothing (`void`).
///
/// # Side effects
/// - `0x800690C0` prepares the model context (`0x80377C48`, flags `-1`/`0x20`).
/// - `0x800DF180` opens the BRRES through the archive manager at `0x8042A038`.
/// - `0x80239E30` resolves each name in that BRRES.
/// - `0x8016A3A0` creates each model at flag `0x20`, then `0x80064BF0`
///   finalises it.
/// - `0x8016A8E0` (through the `0x800690E0` thunk) detaches the context.
///
/// # Safety
/// `this` must be a valid actor and the archive manager at `0x8042A038` must be
/// live; the function performs many indirect calls.
///
/// # Confidence
/// medium - every call, count, stride and string address is literal; the roles
/// of the `0x20` model flag and of the two name tables are `// inferred:` from
/// the `obj_dokan` string set and the twin builder `da_fly_dokan_create_mdl`. Mode `3`
/// would read one entry past each table and is not special-cased, exactly as in
/// the original.
pub unsafe fn create_mdl_800630b0(this: usize) {
    platform::call5(
        W92_SCRATCH_INIT_800690C0,
        (this + 0x394) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W92_GAME_HEAP_80377C48),
        0,
        0x20,
    );

    // observed: archive = *0x8042A038 + 4; name "obj_dokan"; path
    // "g3d/obj_dokan.brres".
    let archive = platform::read_u32(W92_FILE_HEAP_8042A038).wrapping_add(4);
    let brres = platform::call3(
        W92_MODEL_LOOKUP_800DF180,
        archive,
        DOKAN_MAIN_NAME_80309C8C_F as u32,
        DOKAN_BRRES_80309C78_F as u32,
    );
    DaSinkDokan::at(this).set_unk_3b0(brres);

    let mode = DaSinkDokan::at(this).unk_640() as usize;

    // observed: main model from table[0x80309C54 + mode * 4].
    let mut main_name = crate::platform::GuestLocal::new( platform::call2(
        W92_ANIM_RESOLVE_80239E30,
        (this + DaSinkDokan::OFFSET_UNK_3B0) as u32,
        crate::game::layouts::DokanATable80309c54FRecord::at(DOKAN_A_TABLE_80309C54_F).entry(mode),
    ));
    platform::call6(
        W92_MODEL_BUILD_8016A3A0,
        (this + 0x3B4) as u32,
        (main_name.as_mut_ptr() as *mut u32) as u32,
        (this + 0x394) as u32,
        0x20,
        1,
        0,
    );
    platform::call1(W92_SHAPE_COMMIT_80064BF0, (this + 0x3B4) as u32);

    // observed: 32 segments, stride 0xC, all named "obj_dokan_B".
    let mut part = this + 0x3C0;
    let mut index = 0u32;
    while index < 0x20 {
        let mut part_name = crate::platform::GuestLocal::new( platform::call2(
            W92_ANIM_RESOLVE_80239E30,
            (this + DaSinkDokan::OFFSET_UNK_3B0) as u32,
            // observed: `r31 + 0x60`, the second `obj_dokan_B` string.
            0x8030_9C98,
        ));
        platform::call6(
            W92_MODEL_BUILD_8016A3A0,
            part as u32,
            (part_name.as_mut_ptr() as *mut u32) as u32,
            (this + 0x394) as u32,
            0x20,
            1,
            0,
        );
        platform::call1(W92_SHAPE_COMMIT_80064BF0, part as u32);

        part += 0x0C;
        index += 1;
    }

    // observed: cap model from table[0x80309C6C + mode * 4].
    let mut cap_name = crate::platform::GuestLocal::new( platform::call2(
        W92_ANIM_RESOLVE_80239E30,
        (this + DaSinkDokan::OFFSET_UNK_3B0) as u32,
        crate::game::layouts::DokanCapTable80309c6cFRecord::at(DOKAN_CAP_TABLE_80309C6C_F).entry(mode),
    ));
    platform::call6(
        W92_MODEL_BUILD_8016A3A0,
        (this + 0x540) as u32,
        (cap_name.as_mut_ptr() as *mut u32) as u32,
        (this + 0x394) as u32,
        0x20,
        1,
        0,
    );
    platform::call1(W92_SHAPE_COMMIT_80064BF0, (this + 0x540) as u32);

    // observed: `bl 0x800690E0`, the six-byte thunk to `0x8016A8E0`.
    platform::call1(W92_MODEL_FLUSH_8016A8E0, (this + 0x394) as u32);
}

// ---------------------------------------------------------------------------
// 0x80063200 - per-frame gate: despawn or advance the track
// ---------------------------------------------------------------------------

/// Runs one frame of the actor's outward state: either the despawn path or the
/// `+0x558` kinematic track step.
///
/// The condition is
/// `this+0x648 == 0.0f || class_slot(+0xD4) != 0` (the export compares against
/// the SDA constant `0x8042BACC`, which `work/dol/main.elf` holds as
/// `0x00000000` = `0.0f`). When it holds, [`set_dokan_unit`] dispatches the mode
/// and `0x80162510` marks the actor dead (`+0x0B = 1`, class slot `+0x38`, then
/// the same on every `+0x14` child). Otherwise `0x8007FDA0` steps the track
/// object at `+0x558`.
///
/// # Original
/// - Ghidra: `FUN_80063200` at `0x80063200` (112 bytes)
/// - Symbol: `daSinkDokan_c::execute( void )`
/// - Evidence: `work/ghidra/main-gb/export/80063200_FUN_80063200.c`
/// - observed: `blr` at `0x8006326C`, so the 112-byte size is the real extent.
///
/// # Arguments
/// - `this`: actor. Reads the timer `+0x648`, the class vtable at `+0x60` and
///   the track record at `+0x558`.
///
/// # Returns
/// `1`, the C constant; the caller ignores it.
///
/// # Side effects
/// Either two calls (mode dispatch and despawn) or one track step.
///
/// # Safety
/// `this` must be a live actor with a valid `+0x60` vtable and a live `+0x558`
/// track object.
///
/// # Confidence
/// high - the float compare, the `+0xD4` slot, both call targets and the two
/// branches are literal; `// inferred:` the despawn reading of `0x80162510`
/// comes from that callee's body (`+0x0B` flag plus the recursive `+0x14`
/// walk), not from this call site.
pub unsafe fn execute_80063200(this: usize) -> u32 {
    if DaSinkDokan::at(this).unk_648() == 0.0 || w211a_class_slot(this, 0xD4) != 0 {
        set_dokan_unit(this);
        platform::call1(FN_80162510_B, this as u32);
    } else {
        platform::call1(W92_TRACK_RELEASE_8007FDA0, (this + 0x558) as u32);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80063270 - lay the main model, the parts and the cap along the heading
// ---------------------------------------------------------------------------

/// Rebuilds every model transform of the body for the current frame.
///
/// The body length comes from the spawn word, not from `+0x644`:
/// `count = (*(this + 4) >> 16) & 0xFF` and `length = 16.0f * count`, which is
/// the value `create_80062f00` stored at `+0x644`. The direction is the actor's
/// heading plus a quarter turn, `angle = (i16)(this+0x104 + 0x4000)`, scaled by
/// `1/256` into the `0x80237C40` cosine / `0x80237BD0` sine pair.
///
/// Writing `half = 0.5f * length`, `pivot = (x - half*cos, y - half*sin)` and
/// `z` unchanged, every sample sits at `pivot + dir * (offset - half)`:
///
/// 1. the main model `+0x3B4` at `offset = length - 16.0`, angle `+0x650`;
/// 2. the `count - 2` part adapters `+0x3C0 + i*0xC` at
///    `offset = length - 24.0 - 16.0*i`, angle `+0x104`;
/// 3. the cap `+0x540` at `offset = table[+0x640]` (`8.0`, `8.0` or `16.0` from
///    `0x802EF318`), angle `+0x652`.
///
/// Each sample runs the [`w211a_bind_part`] tail. The loop is signed
/// (`i < count - 2`), so a `count` of `0` or `1` simply skips the parts.
///
/// # Original
/// - Ghidra: `FUN_80063270` at `0x80063270` (932 bytes)
/// - Symbol: `daSinkDokan_c::draw( void )`
/// - Evidence: `work/ghidra/main-gb/export/80063270_FUN_80063270.c`
/// - observed: `blr` at `0x80063610`, so the 932-byte size is the real extent.
/// - size note: the lane target list quoted 20 bytes for this address; the
///   prologue and the `blr` confirm the `functions.tsv` extent
///   `0x80063270..0x80063614` = 932 bytes, and this body follows it.
/// - observed: the export's `unaff_r2` constants resolve (with `r2 =
///   0x80433080`) to `0x8042BAD8 = 1/256`, `0x8042BADC = 0.5f`,
///   `0x8042BAC8 = 16.0f`, `0x8042BAE0 = 8.0f` and `0x8042BAE8 = 2^52` (the
///   unsigned-to-double bias). The `psq_l ...,1,3` / `ldexpf` noise is the
///   signed-16-bit sample of the wrapped angle; with a 256-units-per-turn
///   helper the sign of that sample cannot change the result.
///
/// # Arguments
/// - `this`: actor with the model set, `+0x04` spawn word, `+0x100..+0x104`
///   angles, `+0x650`/`+0x652` heading copies, `+0x640` mode and `+0xAC..+0xB4`
///   position.
///
/// # Returns
/// `1`, the C constant.
///
/// # Side effects
/// `count + 1` pose builds (one matrix, one angle bind, one adapter copy, one
/// scale copy, one draw-state set and one adapter virtual each), so
/// `7 * (count + 1)` calls plus the `count - 2` loop.
///
/// # Safety
/// `this` must be a live actor whose `+0x3B4`, `+0x3C0..` and `+0x540` adapters
/// are live, and `+0x640` must be in `0..=2` (the original indexes
/// `0x802EF318` unchecked).
///
/// # Confidence
/// medium - every offset, the two `0x80237C40`/`0x80237BD0` calls, the `+0x4000`
/// quarter turn, the three offsets and the `8.0`/`8.0`/`16.0` cap table are
/// literal; the exact floating-point association
/// (`pivot + dir*(offset - half)`) is preserved from the raw
/// `fsubs`/`fmuls`/`fadds` chain. `// inferred:` "count" is the segment count
/// because `length = 16.0 * count` matches `+0x644` and the 32-part loop bound,
/// and the model role names come from wave 210 lane F.
pub unsafe fn draw_80063270(this: usize) -> u32 {
    let params = FBase::at(this).params();
    let count = ((params >> 16) & 0xFF) as i32;
    let length = 16.0f32 * count as f32;

    let heading = ((crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16) as i16).wrapping_add(0x4000);
    // `sth` then `psq_l ..,1,3`: the heading is widened unsigned.
    let angle = heading as u16 as f32 * platform::read_f32(F32_ANGLE_UNIT_8042BAD8_A);
    let cos = call_f64_E(FN_COS_80237C40_E, angle as f64) as f32;
    let sin = call_f64_E(FN_SIN_80237BD0_E, angle as f64) as f32;

    let half = 0.5f32 * length;
    let pivot_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x() - half * cos;
    let pivot_y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() - half * sin;
    let z = crate::game::layouts::DBaseActor::at(this as usize).pos().z();

    // 1. main model: `offset = length - 16.0`.
    let first = length - 16.0f32;
    w211a_bind_part(
        this,
        this + W211A_MAIN_MODEL,
        pivot_x + cos * (first - half),
        pivot_y + sin * (first - half),
        z,
        DaSinkDokan::at(this).unk_650(),
    );

    // 2. parts: `offset = length - 24.0 - 16.0*i`, `i < count - 2` (signed).
    let mut part = this + W211A_PART_BASE;
    let mut offset = (length - 16.0f32) - 8.0f32; // observed: two separate `fsubs`
    let loop_count = count - 2;
    let mut index = 0i32;
    while index < loop_count {
        w211a_bind_part(
            this,
            part,
            pivot_x + cos * (offset - half),
            pivot_y + sin * (offset - half),
            z,
            crate::game::layouts::DBaseActor::at(this as usize).angle().z() as u16,
        );
        offset -= 16.0f32; // observed: 0x8042BAC8 = 16.0f
        part += 0x0C;
        index += 1;
    }

    // 3. cap: `offset = table[mode]`.
    let mode = DaSinkDokan::at(this).unk_640() as usize;
    let cap_offset = crate::game::layouts::W211aCapOffsetTable802ef318ARecord::at(W211A_CAP_OFFSET_TABLE_802EF318_A).entry(mode);
    w211a_bind_part(
        this,
        this + W211A_CAP_MODEL,
        pivot_x + cos * (cap_offset - half),
        pivot_y + sin * (cap_offset - half),
        z,
        DaSinkDokan::at(this).unk_652(),
    );

    1
}

// ---------------------------------------------------------------------------
// 0x800636E0 - dispatch the mode word to a class slot
// ---------------------------------------------------------------------------

/// Dispatches the mode word `+0x640` to one of three class slots.
///
/// `0` calls slot `+0xEC`, `1` calls `+0xF0`, `2` calls `+0xF4`, and any other
/// value returns without a call. The vtable is `*(this + 0x60)` and the
/// receiver is `this`.
///
/// # Original
/// - Ghidra: `FUN_800636e0` at `0x800636E0` (80 bytes)
/// - Symbol: `daSinkDokan_c::setDokanUnit( void )`
/// - Evidence: `work/ghidra/main-gb/export/800636e0_FUN_800636e0.c`
/// - observed: `blr` at `0x80063730`, so the 80-byte size is the real extent.
///
/// # Arguments
/// - `this`: actor whose `+0x640` mode selects the slot.
///
/// # Returns
/// Nothing (the original tail-jumps with `bcctr`, so the callee's result would
/// be the caller's; the three slots are declared `void` by the export).
///
/// # Side effects
/// At most one virtual call on `this`.
///
/// # Safety
/// `this` must be live with a valid `+0x60` vtable whenever `+0x640 <= 2`.
///
/// # Confidence
/// high - the three compares and three `lwz r12,0x60(r3)` /
/// `lwz r12,slot(r12)` / `bcctr` sequences are literal.
pub unsafe fn set_dokan_unit(this: usize) {
    match DaSinkDokan::at(this).unk_640() {
        0 => {
            w211a_class_slot(this, 0xEC);
        }
        1 => {
            w211a_class_slot(this, 0xF0);
        }
        2 => {
            w211a_class_slot(this, 0xF4);
        }
        _ => {}
    }
}
