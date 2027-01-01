//! `daEnNetNoko_c`: 11 functions.
//!
//! Moved from `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::ui::hud::*;


use super::common_ag::*;
use crate::game::layouts::{AgContactRecord, ClimbingKoopaChild, ClimbingKoopaNode, ClimbingKoopaOther, ClimbingKoopaSpawned, DActor, DEn, DaEnNetNoko, FBase};

/// Builds the `nokonokoB` actor: model and animation records first, then the
/// per-variant field set-up.
///
/// Sequence (observed):
/// 1. [`da_en_net_noko_create_mdl`] loads the archive and binds all four records;
/// 2. `+0x5F0 = *(this + 4) & 1`, the variant word used by [`da_en_net_noko_set_color`];
/// 3. `0x800B86F0(this + 0x484, 0, 3, 3)` resets the sub-record;
/// 4. six float writes: `+0xDC/+0xE0/+0xE4 = 1.0f`, `+0xD0/+0xD8/+0x320 =
///    0.0f`, `+0xD4/+0x324 = 16.0f`;
/// 5. `0x8006D090(+0x1EC, this, +0x802EE6E8, +0x802EE6DC, +0x802EE6F4)`
///    installs the physics/contact descriptor;
/// 6. `0x8008C3E0(+0x148, this, 0x802EE6B8)` then `0x8008C330(+0x148)`
///    install and apply the model group;
/// 7. from the same flags word: `+0x518 = 3`, `+0x391 = (flags >> 4) & 1`,
///    `+0x102 = s16[0x8042B540 + ((flags >> 3) & 2)]` (i.e. `0x8000` or `0`),
///    `+0x4FC |= 2`, `+0x36D = 1`;
/// 8. [`da_en_net_noko_set_color`] initialises the clip and rate;
/// 9. virtual slots `+0x2A0` and `+0x2A4` of the `+0x60` owner run with
///    `+0x4FC = 6` set between them, and `1` is returned.
///
/// # Original
/// - Ghidra: `FUN_800356d0` at `0x800356D0` (300 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800356d0_FUN_800356d0.c`
/// - observed: the only `blr` is at `0x800357F8`, so the real extent is
///   `0x128` (296 bytes); `functions.tsv` counts four alignment bytes before
///   the four-byte `blr` stub at `0x80035800`.
///
/// # Arguments
/// - `this`: the actor; `+0x04` is its flags/variant word.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Builds the archive and four records, writes twelve fields and runs four
/// sub-record initialisers plus two virtual slots.
///
/// # Safety
/// `this` must be a live actor with a valid `+0x60` vtable and writable
/// model/physics storage; the archive root must be loaded.
///
/// # Confidence
/// medium - every offset, immediate and call is literal; the roles of the
/// `0x802EE6B8` descriptor and of the two virtual slots are inferred from the
/// data-block shape and from the neighbouring actor bodies.
pub unsafe fn da_en_net_noko_create(this: usize) -> u32 {
    let act = DActor::at(this);
    let en = DEn::at(this);
    let fbase = FBase::at(this);
    let net_noko = DaEnNetNoko::at(this);
    platform::in_frame(0x8003_5820u32, || da_en_net_noko_create_mdl(this));

    let flags = fbase.params();
    crate::game::layouts::DaEnNetNoko::at(this as usize).set_unk_5f0(flags & 1);

    platform::call4(FN_800B86F0_F, p32(net_noko.unk_484_addr() as usize), 0, 3, 3);

    crate::game::layouts::DBaseActor::at(this as usize).scale().set_x(read_f32(F32_8042B544_F));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_y(read_f32(F32_8042B544_F));
    crate::game::layouts::DBaseActor::at(this as usize).scale().set_z(read_f32(F32_8042B544_F));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_x(read_f32(F32_8042B548_F));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_z(read_f32(F32_8042B548_F));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(read_f32(F32_8042B548_F));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_y(read_f32(F32_8042B54C_F));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(F32_8042B54C_F));

    platform::call5(
        D_BC_SET,
        p32(act.bc().addr as usize),
        p32(this),
        p32(DAT_802EE6E8_F),
        p32(DAT_802EE6DC_F),
        p32(DAT_802EE6F4_F),
    );

    platform::call3(FN_8008C3E0_F, p32(act.cc().addr as usize), p32(this), p32(DAT_802EE6B8_F));
    platform::call1(FN_8008C330_F, p32(act.cc().addr as usize));

    // observed: the flags word is loaded a second time here (`lwz r6,0x4`),
    // after the two model-group calls.
    let flags = fbase.params();
    // observed: `rlwinm r5,r6,29,30,30` keeps bit 4 as the value `2`, and
    // `lhax` sign-extends the `s16` before the 16-bit store.
    let limit = platform::read_u16(TABLE_TURN_LIMIT_F + (flags >> 3 & 2) as usize);
    en.set_unk_518(3);
    platform::write_u8(this + DActor::OFFSET_UNK_391, ((flags >> 4) & 1) as u8);
    crate::game::layouts::DBaseActor::at(this as usize).angle().set_y((limit) as i16);
    en.set_unk_4fc(en.unk_4fc() | 2);
    crate::game::layouts::DActor::at(this as usize).set_unk_36d(1);

    platform::in_frame(0x8003_5B10u32, || da_en_net_noko_set_color(this));

    let first = vtable_method(this, 0x60, 0x2A0);
    platform::call1(first, p32(this));
    en.set_unk_4fc(6);
    let second = vtable_method(this, 0x60, 0x2A4);
    platform::call1(second, p32(this));

    1
}

/// Loads `g3d/nokonokoB.brres` into `+0x544` and binds all four animation
/// records of the actor.
///
/// Sequence, in original order:
/// 1. `0x800690C0(+0x528, -1, *(0x80377C48), 0, 0x20)` initialises the model
///    buffer;
/// 2. `0x800DF180(*(r13 - 0x5648) + 4, "nokonokoB", "g3d/nokonokoB.brres")`
///    loads the archive; the handle is stored to `+0x544`;
/// 3. `0x80239E30(+0x544, "nokonokoB")` resolves the model;
/// 4. `0x80169D90(+0x548, &model, +0x528, 0x23, 1, 0)` binds the model into
///    the primary record, then `0x80064BD0(+0x548)` applies it;
/// 5. `0x8023A0B0(+0x544, "net_walk1")` resolves the walk clip and
///    `0x801650D0(+0x588, &model, &clip, +0x528, 0)` binds both;
/// 6. `0x8023A200(+0x544, "nokonokoB")` resolves the damage clip into
///    `+0x5C0`, and `0x80166830(+0x5C4, &model, &damage, +0x528, 0, 1)`
///    binds it into the damage record;
/// 7. `0x80166BD0(+0x5C4, +0x548, &(damage word), 0, 1)` starts the pair;
/// 8. `0x800690E0(+0x528)` closes the buffer.
///
/// # Original
/// - Ghidra: `FUN_80035820` at `0x80035820` (308 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80035820_FUN_80035820.c`
/// - observed: the only `blr` is at `0x80035950`, so the real extent is
///   `0x130` (304 bytes); `functions.tsv` counts four alignment bytes before
///   the eight zero bytes at `0x80035954`. The export's closing call is
///   printed as `thunk_FUN_8016a8e0`, but the raw `bl` targets `0x800690E0`,
///   the one-instruction thunk to `0x8016A8E0`.
///
/// # Arguments
/// - `this`: the actor; `+0x528` the model buffer, `+0x544` the archive,
///   `+0x548`/`+0x588` the two animation records and `+0x5C0`/`+0x5C4` the
///   damage pair.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Loads one BRRES archive and fills four records plus the damage word.
///
/// # Safety
/// `+0x528` must be cleared writable storage, the archive root
/// (`SDA_BASE - 0x5648`) must be loaded and the records must accept the
/// six-/five-operand bindings.
///
/// # Confidence
/// high - the two name strings, the archive path, the four ids
/// (`0x23`/`1`/`0`, `0`/`1`) and every call argument are literal.
pub unsafe fn da_en_net_noko_create_mdl(this: usize) {
    let net_noko = DaEnNetNoko::at(this);
    platform::call5(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        p32(net_noko.unk_528_addr() as usize),
        0xFFFF_FFFF,
        platform::read_u32(DAT_80377C48 as usize),
        0,
        0x20,
    );

    let archive = platform::call3(
        D_RES_GET_RES,
        platform::read_u32(G_SDA_5648_D).wrapping_add(4),
        p32(S_NOKONOKO_B_F),
        p32(S_NOKONOKO_B_BRRES_F),
    );
    crate::game::layouts::DaEnNetNoko::at(this as usize).set_unk_544(archive);

    let mut model = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_MDL, p32(this + DaEnNetNoko::OFFSET_UNK_544), p32(S_NOKONOKO_B_F)));
    platform::call6(
        MDL_CREATE,
        p32(net_noko.unk_548_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(net_noko.unk_528_addr() as usize),
        0x23,
        1,
        0,
    );
    platform::call1(D_ACTOR_SET_SOFT_LIGHT_ENEMY, p32(net_noko.unk_548_addr() as usize));

    let mut clip = crate::platform::GuestLocal::new(platform::call2(RES_FILE_GET_RES_ANM_CHR, p32(this + DaEnNetNoko::OFFSET_UNK_544), p32(S_NET_WALK1_F)));
    platform::call5(
        ANM_CHR_CREATE,
        p32(net_noko.unk_588_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(clip.as_mut_ptr() as usize),
        p32(net_noko.unk_528_addr() as usize),
        0,
    );

    let damage = platform::call2(RES_FILE_GET_RES_ANM_TEX_PAT, p32(this + DaEnNetNoko::OFFSET_UNK_544), p32(S_NOKONOKO_B_F));
    crate::game::layouts::DaEnNetNoko::at(this as usize).set_unk_5c0(damage);
    let mut damage_word = crate::platform::GuestLocal::new( [damage]);
    platform::call6(
        ANM_TEX_PAT_CREATE,
        p32(net_noko.unk_5c4_addr() as usize),
        p32(model.as_mut_ptr() as usize),
        p32(damage_word.as_mut_ptr() as usize),
        p32(net_noko.unk_528_addr() as usize),
        0,
        1,
    );

    let mut start_word = crate::platform::GuestLocal::new( [crate::game::layouts::DaEnNetNoko::at(this as usize).unk_5c0()]);
    platform::call5(
        ANM_TEX_PAT_SET_ANM,
        p32(net_noko.unk_5c4_addr() as usize),
        p32(net_noko.unk_548_addr() as usize),
        p32(start_word.as_mut_ptr() as usize),
        0,
        1,
    );

    platform::call1(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, p32(net_noko.unk_528_addr() as usize));
}

/// Initialises the `+0x5C4` damage record from the `+0x5F0` variant word.
///
/// Sequence (observed):
/// 1. the variant word is converted to `f32` with the `2^52` bias trick
///    (`xoris r0,r4,0x8000` + `lfd` from the `0x43300000` seed + `fsubs`);
/// 2. `0x80166F40(+0x5C4, 1, 0)` stores status byte `1` into item `0`;
/// 3. `0x80169F80(0.0f, +0x548, +0x5C4)` pairs the primary record with the
///    damage record at scale `0.0f`;
/// 4. `0x80166EF0(rate, +0x5C4, 0)` writes the converted variant as the
///    playback rate;
/// 5. `0x80166F10(0.0f, +0x5C4, 0)` writes `0.0f` into the second track.
///
/// # Original
/// - Ghidra: `FUN_80035b10` at `0x80035B10` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80035b10_FUN_80035b10.c`
/// - observed: the only `blr` is at `0x80035BA4`, so the real extent is
///   `0x94` (148 bytes) and `functions.tsv` counts four alignment bytes. The
///   task list's `28` is wrong; the prologue saves `f31` through `stfd` /
///   `psq_st` and the body runs five calls.
///
/// # Arguments
/// - `this`: the actor; `+0x5F0` the variant, `+0x548`/`+0x5C4` the two
///   animation records.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes one status byte, the record rate and two record values.
///
/// # Safety
/// `+0x5C4` must be a live animation record and `+0x548` the record it is
/// paired with.
///
/// # Confidence
/// medium - the conversion, the constants (`0.0f` from `r2 - 0x7B38`) and the
/// four call shapes are literal; the meaning of each track and the roles of
/// `0x80166F40`/`0x80166F10` come from the neighbouring track setters
/// already documented in `crate::engine::dsys`.
pub unsafe fn da_en_net_noko_set_color(this: usize) {
    let net_noko = DaEnNetNoko::at(this);
    let rate = crate::game::layouts::DaEnNetNoko::at(this as usize).unk_5f0() as i32 as f32;

    platform::call3(FN_80166F40_F, p32(net_noko.unk_5c4_addr() as usize), 1, 0);
    call_f32_2u(
        MDL_SET_ANM,
        read_f32(F32_8042B548_F),
        p32(net_noko.unk_548_addr() as usize),
        p32(net_noko.unk_5c4_addr() as usize),
    );
    call_f32_2u(ANM_TEX_PAT_SET_FRAME, rate, p32(net_noko.unk_5c4_addr() as usize), 0);
    call_f32_2u(FN_80166F10_F, read_f32(F32_8042B548_F), p32(net_noko.unk_5c4_addr() as usize), 0);
}

// ---------------------------------------------------------------------------
// Bodies
// ---------------------------------------------------------------------------

/// Collision reply: runs virtual `+0xA4` of this scene, reads the contact
/// object's class byte, spawns the contact effect through `0x80064610` and
/// activates the scene.
///
/// Sequence (observed):
/// 1. virtual `+0xA4` of `*(this + 0x60)`, with `this` in `r3` and the contact
///    record still in `r4`;
/// 2. `byte = *(u8 *)virtual +0x6C of *(other + 0x60)` (`mr r3,r31` first, so
///    `other` is the receiver);
/// 3. `packed = ((u32)byte << 24) | 0x20000000`;
/// 4. `position = (+0xAC, +0xB0, +0xB4)` of `this`;
/// 5. `spawned = 0x80064610(0x36, packed, position, 0, 0)`;
/// 6. when `spawned != 0`: `spawned + 0x348 = *(u8 *)(other + 0x348)` and
///    `spawned + 0x368 = *(u32 *)(this + 0x368)`;
/// 7. `0x80162510(this)`, return `1`.
///
/// # Original
/// - Ghidra: `FUN_80035ca0` at `0x80035CA0` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80035ca0_FUN_80035ca0.c`
/// - observed: the only `blr` is at `0x80035D50`, so the real extent is `0xB4`
///   (180 bytes) and matches `functions.tsv`; no alignment bytes follow.
///
/// # Arguments
/// - `this`: the reply scene; `+0xAC..+0xB4` is the position, `+0x368` the
///   shared effect handle.
/// - `other`: the contact record; its virtual `+0x6C` returns the class-byte
///   pointer and `+0x348` its owner byte.
///
/// # Returns
/// `1`, always.
///
/// # Side effects
/// Two virtual calls, at most one `0x80064610` spawn, two stores into the
/// spawned actor and one `0x80162510` activation walk.
///
/// # Safety
/// Both records need a live `+0x60` vtable with the used slots; the spawned
/// actor must be writable at `+0x348`/`+0x368`.
///
/// # Confidence
/// high - the two `bcctr` sites, the `lbz`/`rlwinm 24,0,7`/`oris 0x2000` pack,
/// the three position `lfs`/`stfs` pairs, the `cmpi`/`bc` guard and the final
/// `li r3,1` are literal. Ghidra printed the three position words as
/// `undefined4` copies of the `stfs` results, which is one and the same store.
///
/// Ghidra: 80035ca0 80035ca0_FUN_80035ca0.c
pub unsafe fn da_en_net_noko_set_eat_spit_out(this: usize, other: usize) -> u32 {
    let other_obj = ClimbingKoopaOther::at(other);
    // observed: `r3 = this`, `r4 = other` are both still live at the `bcctr`,
    // so the slot is invoked with the contact record in `r4`, not dropped.
    let reply = vtable_method(this, 0x60, 0xA4);
    platform::call2(reply, p32(this), p32(other));

    let class_ptr = platform::call1(vtable_method(other, 0x60, 0x6C), p32(other));
    let class_byte = platform::read_u8(class_ptr as usize);

    let mut position = crate::platform::GuestLocal::at_frame(8, [
        crate::game::layouts::DBaseActor::at(this as usize).pos().x(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().y(),
        crate::game::layouts::DBaseActor::at(this as usize).pos().z(),
    ]);
    let packed = ((class_byte as u32) << 24) | 0x2000_0000;
    let spawned = platform::call5(
        D_ACTOR_CONSTRUCT,
        0x36,
        packed,
        p32(position.as_mut_ptr() as usize),
        0,
        0,
    ) as usize;
    let spawned_obj = ClimbingKoopaSpawned::at(spawned as usize);

    if spawned != 0 {
        spawned_obj.set_unk_348(other_obj.unk_348());
        spawned_obj.set_unk_368(crate::game::layouts::DActor::at(this as usize).unk_368());
    }

    platform::call1(F_BASE_DELETE_REQUEST, p32(this));
    1
}

/// Collision-mode dispatcher: asks the four-argument predicate `0x800964A0`
/// which reply applies and runs one of three arms.
///
/// Sequence (observed):
/// 1. `object = *(u32 *)(contact + 4)`;
/// 2. `mode = 0x800964A0(this, arg2, contact, 0)`;
/// 3. mode `0`: `0x80095C20(this, arg2, contact)`;
/// 4. mode `1`: `0x800A0EA0(this, object, {0.0f, 0.0f}, 0x80357BB4, 1)`;
/// 5. mode `3`: `0x800A1190(this, object, 1)`;
/// 6. any other mode: nothing.
///
/// # Original
/// - Ghidra: `FUN_80035dc0` at `0x80035DC0` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80035dc0_FUN_80035dc0.c`
/// - observed: the only `blr` is at `0x80035E78`, so the real extent is `0xBC`
///   (188 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: the scene; forwarded unchanged to every callee.
/// - `arg2`: opaque word forwarded as the predicate's and `0x80095C20`'s
///   second operand.
/// - `contact`: the collision record; word `+0x04` is the contact object.
///
/// # Returns
/// Nothing; the predicate's result is only branched on.
///
/// # Side effects
/// One predicate call plus exactly one of the three reply calls.
///
/// # Safety
/// `contact + 4` must hold a live object, and `0x80357BB4` must address the
/// shared BSS record the effect entry point expects.
///
/// # Confidence
/// high - the three `cmpi` arms, the `lwz r31,0x4(r5)` contact load and every
/// operand are literal. Ghidra prints `local_18 = *(undefined4 *)(unaff_r2 +
/// -0x7b38)` because it lost track of `r2`; the disassembly is
/// `c00284c8 lfs f0,0xffff84c8(r2)` with `r2 = 0x80433080`, i.e.
/// `0x8042B548`, which the ELF holds as `0.0f`, and both halves of the
/// eight-byte record receive it.
///
/// Ghidra: 80035dc0 80035dc0_FUN_80035dc0.c
pub unsafe fn da_en_net_noko_normal_vs_pl_hit_check(this: usize, arg2: u32, contact: usize) {
    let contact_record = AgContactRecord::at(contact);
    let object = contact_record.owner();
    let mode = platform::call4(FN_800964A0_D, p32(this), arg2, p32(contact), 0);

    if mode == 0 {
        platform::call3(FN_80095C20_D, p32(this), arg2, p32(contact));
    } else if mode == 1 {
        let zero = read_f32(F32_8042B548_F);
        let mut record = crate::platform::GuestLocal::new( [zero, zero]);
        platform::call5(
            FN_800A0EA0_A,
            p32(this),
            object,
            p32(record.as_mut_ptr() as usize),
            DAT_80357BB4,
            1,
        );
    } else if mode == 3 {
        platform::call3(FN_800A1190_A, p32(this), object, 1);
    }
}

/// Releases a record: the embedded destructor `0x8015F800(this, 0)` runs for a
/// non-null pointer, and the storage is freed through `0x802B9280` only when
/// the caller's flag is strictly positive.
///
/// Byte-for-byte the same body as [`s_f_state_virtual_id_da_en_jimen_pakkun_base_destruct`] at `0x80030E90`.
///
/// # Original
/// - Ghidra: `FUN_80036570` at `0x80036570` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036570_FUN_80036570.c`
/// - observed: the only `blr` is at `0x800365C4`, so the real extent is `0x58`
///   (88 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: record to release; `0` is accepted and skipped.
/// - `free`: when greater than zero the storage is deallocated.
///
/// # Returns
/// `this`, so the caller can keep using the pointer value.
///
/// # Side effects
/// One `0x8015F800` destruction for a non-null record and at most one
/// `0x802B9280` release.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - `cmpi cr0,3,r3,0` / `beq` / `li r4,0` / `bl 0x8015f800` /
/// `cmpi cr0,31,r31,0` / `ble` / `bl 0x802b9280` / `mr r3,r30` reproduce the
/// body exactly, and the same shape is already documented for
/// [`s_f_state_virtual_id_da_en_jimen_pakkun_base_destruct`].
///
/// Ghidra: 80036570 80036570_FUN_80036570.c
pub unsafe fn s_f_state_id_da_en_net_noko_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if free > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Same release as [`s_f_state_id_da_en_net_noko_destruct`], but the compiler kept a second, redundant
/// null test in front of the destructor call.
///
/// The original branches twice on the same `cr0` bits (`41820020` at
/// `0x800365F0`, then `4182000C` at `0x800365F4`); the second branch can only
/// be taken when the first already returned, so it is dead. The observable
/// behaviour is identical to [`s_f_state_id_da_en_net_noko_destruct`].
///
/// # Original
/// - Ghidra: `FUN_800365d0` at `0x800365D0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800365d0_FUN_800365d0.c`
/// - observed: the only `blr` is at `0x80036628`, so the real extent is
///   `0x5C` (92 bytes) and matches `functions.tsv`. The four extra bytes over
///   [`s_f_state_id_da_en_net_noko_destruct`] are the duplicated `bc 12,2`.
///
/// # Arguments
/// - `this`: record to release; `0` is accepted and skipped.
/// - `free`: when greater than zero the storage is deallocated.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// One `0x8015F800` destruction for a non-null record and at most one
/// `0x802B9280` release.
///
/// # Safety
/// A non-null `this` must be a live record accepted by `0x8015F800`.
///
/// # Confidence
/// high - the two `41820020`/`4182000C` branches share `cr0` from the single
/// `cmpi cr0,3,r3,0`, so the nested test is unreachable; every remaining
/// instruction matches [`s_f_state_id_da_en_net_noko_destruct`].
///
/// Ghidra: 800365d0 800365d0_FUN_800365d0.c
pub unsafe fn s_f_state_virtual_id_da_en_net_noko_destruct(this: usize, free: i32) -> usize {
    if this != 0 {
        // observed: the original re-tests `this` here (`bc 12,2`) although the
        // enclosing branch already proved it non-zero; not reproduced.
        platform::call2(S_STATE_ID_DT, p32(this), 0);
        if free > 0 {
            platform::call1(DL, p32(this));
        }
    }
    this
}

/// Walks up to five levels of the `+0x30` child chain through virtual slot
/// `+0x0C`, then recurses on the child of the fifth tested node.
///
/// The tested object at each level is `*(node + 0x30)`, and slot `+0x0C` of its
/// own vtable (pointer at `+0x00`) is called with the object in `r3`. The first
/// call whose result is non-zero ends the walk and the node whose child was
/// just tested is returned. When all five calls return `0`, the walk advances
/// once more (`r31 = *(r31 + 0x30)`) and tail-calls itself with **that node's
/// child**, returning the recursive result.
///
/// Same shape as [`s_f_state_virtual_id_da_en_jimen_pakkun_base_super_id`] at `0x80030FE0`, byte for byte.
///
/// # Original
/// - Ghidra: `FUN_80036730` at `0x80036730` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036730_FUN_80036730.c`
/// - observed: the only `blr` is at `0x8003680C`, so the real extent is `0xE0`
///   (224 bytes) and matches `functions.tsv`. The recursive call is the
///   `bl 0x80036730` at `0x800367E8`; both return paths (`0x800367F0` and
///   `0x800367F8`) load `r3` from `r31`.
///
/// # Arguments
/// - `this`: the node whose child chain is probed.
///
/// # Returns
/// The node whose child test reported non-zero, or the recursive result once
/// five consecutive tests have failed.
///
/// # Side effects
/// Up to five virtual calls through slot `+0x0C` per level.
///
/// # Safety
/// Every `+0x30` link must point to a readable object with a readable vtable
/// and a valid `+0x0C` slot.
///
/// # Confidence
/// high - the five `lwz r3,0x30(...)` / `lwz r12,0x0(r3)` /
/// `lwz r12,0xc(r12)` / `bcctr` groups, the four `lwz r31,0x30(r31)` advances
/// and the `bl` at `0x800367E8` map one-to-one onto the loop below, which
/// keeps `node` at the parent of the child being tested so the failure return
/// is exact. Note that the recursion argument is the fifth tested child; the
/// callee goes on with that node's own child, exactly as the original does.
///
/// Ghidra: 80036730 80036730_FUN_80036730.c
pub unsafe fn s_f_state_virtual_id_da_en_net_noko_super_id(this: usize) -> usize {
    let mut node = this;
    let mut level = 0u32;
    loop {
        let child = ClimbingKoopaNode::at(node as usize).unk_30() as usize;
        let matched = platform::call1(vtable_method(child, 0x00, 0x0C), p32(child));
        if matched != 0 {
            return node;
        }
        if level == 4 {
            // 0x800367E4: `lwz r3,0x30(r31)` with r31 = the parent of the
            // fifth tested child - the recursion gets that child.
            let next = ClimbingKoopaNode::at(node as usize).unk_30() as usize;
            return platform::in_frame(0x8003_6730u32, || s_f_state_virtual_id_da_en_net_noko_super_id(next));
        }
        // 0x80036760: `+0x30` is loaded again after the probe.
        node = ClimbingKoopaNode::at(node as usize).unk_30() as usize;
        level += 1;
    }
}

/// Compares the tail of `this`'s name after the first `:` with the tail of
/// `key` after its first `:`.
///
/// The name comes from virtual slot `+0x20` of `this`'s own vtable. Both tails
/// are located with `0x802E1C40` (search for `':'`), advanced by one and then
/// compared with the string comparison `0x802E1AB4`.
///
/// Byte-for-byte the same body as [`s_f_state_id_da_en_jimen_pakkun_base_is_same_name`] at `0x800310C0`.
///
/// # Original
/// - Ghidra: `FUN_80036810` at `0x80036810` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036810_FUN_80036810.c`
/// - observed: the only `blr` is at `0x80036894`, so the real extent is `0x88`
///   (136 bytes) and matches `functions.tsv`.
///
/// # Arguments
/// - `this`: object whose virtual slot `+0x20` returns the name string.
/// - `key`: reference name string.
///
/// # Returns
/// `true` when `0x802E1AB4` reports the two tails equal.
///
/// # Side effects
/// One virtual call and two string scans; no writes.
///
/// # Safety
/// `this` must hold a readable vtable with a valid `+0x20` slot, and `key` must
/// be a valid NUL-terminated string.
///
/// # Confidence
/// high - `li r4,58` / `bl 0x802e1c40` / `cmpi` / `addi r31,r3,1` /
/// `lwz r12,0x20(r12)` / `mr r3,r30` / `bl 0x802e1c40` / `addi r3,r3,1` /
/// `bl 0x802e1ab4` / `li r3,1` / `li r3,0` map one-to-one.
///
/// # Note
/// When the first search finds no separator the key pointer stays at `key`
/// (`addi r31,r3,1` is skipped by the `beq`), while the name tail is advanced
/// unconditionally (`addi r3,r3,1` is not guarded); the reconstruction keeps
/// both behaviours.
///
/// Ghidra: 80036810 80036810_FUN_80036810.c
pub unsafe fn s_f_state_id_da_en_net_noko_is_same_name(this: usize, key: u32) -> bool {
    let hit = platform::call2(STRRCHR, key, 0x3A);
    let key_tail = if hit != 0 { hit.wrapping_add(1) } else { key };

    let name = platform::call1(vtable_method(this, 0, 0x20), p32(this));
    let tail = platform::call2(STRRCHR, name, 0x3A);

    platform::call2(STRCMP, tail.wrapping_add(1), key_tail) == 0
}

/// Forwards `(b, b, a)` to the unresolved dispatch stub `0x802DCBFC`, with the
/// embedded interface at `a + 0x18` in `r12`.
///
/// Byte-for-byte the same body as [`s_f_state_id_da_en_lkuribo_base_execute_state`] at `0x80035670`.
///
/// # Original
/// - Ghidra: `FUN_800368d0` at `0x800368D0` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800368d0_FUN_800368d0.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` /
///   `bl 0x802dcbfc` / `ori r0,r0,0` (no-op) / epilogue; the only `blr` is at
///   `0x800368FC`, so the real extent is `0x30` (48 bytes) and matches
///   `functions.tsv`.
///
/// # Arguments
/// - `a`: object whose embedded descriptor supplies the `r12` interface; used as the
///   `+0x18` interface selector.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; its jump table is not recovered.
///
/// # Safety
/// `a + 0x18` must address a live three-word interface descriptor.
///
/// # Confidence
/// high - twelve literal instructions, and the `r12` selector matches the
/// trampoline body at `0x802DCBFC`, and `interface_call` models the `r12`
/// selector directly.
///
/// Ghidra: 800368d0 800368d0_FUN_800368d0.c
pub unsafe fn s_f_state_id_da_en_net_noko_execute_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x18);
}

/// Same forward as [`s_f_state_id_da_en_net_noko_execute_state`] with the embedded interface at `a + 0x24`.
///
/// Byte-for-byte the same body as [`s_f_state_id_da_en_lkuribo_base_finalize_state`] at `0x800356A0`.
///
/// # Original
/// - Ghidra: `FUN_80036900` at `0x80036900` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80036900_FUN_80036900.c`
/// - observed: `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x24` /
///   `bl 0x802dcbfc` / `ori r0,r0,0` / epilogue; the only `blr` is at
///   `0x8003692C`, so the real extent is `0x30` (48 bytes) and matches
///   `functions.tsv`.
///
/// # Arguments
/// - `a`: source object; `a + 0x24` is the interface selector.
/// - `b`: receiver forwarded to the dispatched method.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// `a + 0x24` must address a live three-word interface descriptor.
///
/// # Confidence
/// high - identical to [`s_f_state_id_da_en_net_noko_execute_state`] apart from `addi r12,r5,0x24`.
///
/// Ghidra: 80036900 80036900_FUN_80036900.c
pub unsafe fn s_f_state_id_da_en_net_noko_finalize_state(a: u32, b: u32) {
    crate::game::bases::interface_call_thunk::<u32>(a as usize, b, 0x24);
}
