//! `daWmDokanRoute_c`: the pipe route actor (`cobDokanRoute`) that draws a
//! warp-pipe connection, 12 functions.
//!
//! Start at [`da_wm_dokan_route_create_model`] (it loads the model and builds its two clips). The
//! fields are typed by the [`DaWmDokanRoute`] view of guest memory
//! (`layouts/worldmap/daWmDokanRoute_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecAdvanceAppearWaitFadeRecord;
use crate::game::layouts::RecDispatchStateInterfaceDescriptor;
use crate::game::layouts::RecPlaceSpawnedActorFromRecordRecord;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::Rec80762890Target;
use crate::game::layouts::Rec80762890Slots;
use crate::game::layouts::{DBaseActor, DCsSeqMng, DInfo, DaWmDokanRoute, FBase};
use super::engine::*;

/// Data table at `0x807C_EE40`, indexed by `arm_route_timer_if_course_cleared_80762fe0`.
const TBL_807CEE40: usize = 0x807C_EE40;

/// Data table at `0x8081_5470`, indexed by `arm_route_timer_if_course_cleared_80762fe0`.
const TBL_80815470: usize = 0x8081_5470;

/// Data table at `0x8081_5494`, indexed by `arm_route_timer_if_course_cleared_80762fe0`.
const TBL_80815494: usize = 0x8081_5494;

/// `"cobDokanRoute"`
const STR_COBDOKANROUTE: usize = 0x8081_5550;
/// `"g3d/model.brres"`
const STR_G3D_MODEL_BRRES: usize = 0x8081_5540;
/// `daWmDokanRoute_c`'s vtable.
const VTABLE: u32 = 0x8081_5560;


/// Constructs the two-array variant of the course actor.
///
/// # Original
/// - Ghidra: `FUN_807626A0` at `0x807626A0` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807626a0_FUN_807626a0.c`
///
/// # Arguments
/// - `actor`: storage for the object; the caller allocates it.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Runs the base constructor, installs vtable `0x80815560` at `+0x60`,
/// initialises the holder `+0x18C`, the part `+0x1AC` and the two inline arrays
/// at `+0x1EC` (`0x38` bytes, `0x806F0060`/`0x8064B270`) and `+0x224`
/// (`0x2C` bytes, `0x806F3010`/`0x801676A0`).
///
/// # Safety
/// `actor` must point to at least `0x250` writable bytes.
///
/// # Confidence
/// high - both array descriptors and every store are literal.
pub unsafe fn da_wm_dokan_route_ctor(actor: usize) -> usize {
    let dokan_route = DaWmDokanRoute::at(actor);
    abi_call1!(D_WM_DEMO_ACTOR_CT, actor);
    dokan_route.set_unk_184(0xFFFF_FFFF);
    platform::write_u32(actor + DaWmDokanRoute::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(D_HEAP_ALLOCATOR_CT, dokan_route.heap_allocator_addr());
    dokan_route.set_unk_1a8(0);
    abi_call1!(MDL_CT, dokan_route.model_addr());
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x1EC,
        crate::platform::rel(0x806F_0060u32),
        crate::platform::rel(0x8064_B270u32),
        0x38,
        1
    );
    abi_call5!(
        CONSTRUCT_ARRAY,
        actor + 0x224,
        crate::platform::rel(0x806F_3010u32),
        0x8016_76A0,
        0x2C,
        1
    );
    actor
}


/// Dispatches the state-indexed interface descriptor at `0x807CEE4C` and
/// publishes the actor transform.
///
/// # Original
/// - Ghidra: `FUN_80762890` at `0x80762890` (156 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762890_FUN_80762890.c`
///
/// Raw words for the dispatcher call:
///
/// ```text
/// 807628d4  lwz  r0,0x254(r30)  ; state word from the actor
/// 807628d8  lis  r4,0x807d
/// 807628dc  addi r4,r4,-4532    ; 0x807CEE4C descriptor table base
/// 807628e0  mr   r3,r30         ; receiver = actor
/// 807628e4  mulli r0,r0,12      ; 12-byte descriptor stride
/// 807628e8  add  r12,r4,r0      ; r12 = 0x807CEE4C + 12 * state
/// 807628ec  bl   0x802dcbfc
/// ```
///
/// So the literal `0x807CEE4C` in the Ghidra pseudo-argument list is **not** an
/// `r4` payload: it is the base of the descriptor table from which `r12` is
/// formed, and `r4` at the `bl` is dead. The table is indexed by the actor's
/// `+0x254` word (the same word the neighbour `0x80762C40` clears to zero),
/// with a 12-byte stride.
///
/// Shipped dispatcher `0x802DCBFC` (re-read from `work/dol/main.elf`):
///
/// ```text
/// 802dcbfc  lwz   r0,0x0(r12)   ; self_adjust
/// 802dcc00  lwz   r11,0x4(r12)  ; index (signed)
/// 802dcc04  lwz   r12,0x8(r12)  ; table offset, or fn address when index < 0
/// 802dcc08  add   r3,r3,r0
/// 802dcc0c  cmpwi cr0,r11,0
/// 802dcc10  bt    0x802dcc1c    ; BT BI=0 -> branch if index < 0
/// 802dcc14  lwzx  r12,r3,r12
/// 802dcc18  lwzx  r12,r12,r11
/// 802dcc1c  mtspr 288,r12
/// 802dcc20  bcctr
/// ```
///
/// The guard is a signed `index < 0` test, not `index != 0`: a negative entry
/// uses `[r12+8]` as the function address itself. The single populated entry
/// (`state == 0`) is `{self_adjust = 0, index = -1, table = 0x80762C50}`
/// (`0x807CEE4C = 0`, `0x807CEE50 = 0xFFFFFFFF`,
/// `0x807CEE54 = 0x80762C50`), i.e. a direct call to the `blr` stub at
/// `0x80762C50`. That is why this body models the dispatcher with the signed
/// test instead of [`interface_call_desc`], whose `index == 0` shortcut does
/// not match the shipped branch.
///
/// # Arguments
/// * `actor` - the object; its vtable pointer is at `+0x60`, its state word at
///   `+0x254`, its position at `+0xAC..+0xB4` and its part at `+0x1AC`.
///
/// # Returns
/// Always `1`.
///
/// # Side effects
/// Dispatches the class callback `+0x60` with the current player and its
/// character byte, calls the state interface handler once, then runs the
/// position update `0x80762CE0`, the part tick `0x80762B20` and the transform
/// writer [`da_wm_dokan_route_calc_model`].
///
/// # Safety
/// `actor` must be live; the player manager `0x8042A1AC` must be initialised and
/// the descriptor at `0x807CEE4C + 12 * [actor+0x254]` must be readable.
///
/// # Confidence
/// high - `mulli r0,r0,12` / `add r12,r4,r0` with `r4 = 0x807CEE4C` and
/// `r3 = actor` are literal, the signed `bt` guard was re-read from
/// `main.elf`, and the `state == 0` entry at `0x807CEE4C` decodes to
/// `{0, -1, 0x80762C50}`, which is consistent with that guard.
pub unsafe fn dispatch_state_interface_80762890(actor: usize) -> u32 {
    let dokan_route = DaWmDokanRoute::at(actor);
    let players = platform::read_u32(0x8042_A1AC) as usize;
    let seq_mng = DCsSeqMng::at(players);
    let current = abi_call1!(D_CS_SEQ_MNG_GET_CUT_NAME, players as u32);
    let dispatch = ptr_at(ptr_at(actor + DaWmDokanRoute::OFFSET_VPTR) + 0x60);
    abi_call3!(
        dispatch,
        actor as u32,
        current,
        seq_mng.unk_164() as u32
    );

    // 0x802DCBFC: r12 = 0x807CEE4C + 12 * [actor+0x254], r3 = actor.
    let state = dokan_route.unk_254();
    let descriptor = crate::platform::rel(0x807C_EE4Cusize).wrapping_add(state.wrapping_mul(12) as usize);
    let self_adjust = platform::read_u32(descriptor);
    let index = RecDispatchStateInterfaceDescriptor::at(descriptor).unk_4();
    let table = RecDispatchStateInterfaceDescriptor::at(descriptor).unk_8();
    let target = (actor as u32).wrapping_add(self_adjust);
    let function = if index < 0 {
        table as usize
    } else {
        let slots = WmWordCell::at(target as usize + Rec80762890Target::OFFSET_UNK_0 + table as usize).value() as usize;
        WmWordCell::at(slots + Rec80762890Slots::OFFSET_UNK_0 + index as usize).value() as usize
    };
    abi_call1!(function, target);

    abi_call1!(crate::platform::rel(0x8076_2CE0), actor);
    abi_call1!(crate::platform::rel(0x8076_2B20), actor);
    platform::in_frame(crate::platform::rel(0x8076_2B30u32), || {
        da_wm_dokan_route_calc_model(actor, actor + 0x1AC)
    });
    1
}

/// Copies an actor's position and three angles onto one body part.
///
/// # Original
/// - Ghidra: `FUN_80762b30` at `0x80762B30` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762b30_FUN_80762b30.c`
///
/// # Arguments
/// * `actor` - source actor with `+0xAC..+0xB4` and `+0x100..+0x104`.
/// * `part` - destination body-part object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the copied transform words and rebuilds the part matrix.
///
/// # Safety
/// Both objects must be live.
///
/// # Confidence
/// high - every offset and store is literal; the transform builders are the
/// family used by the neighbouring bodies.
pub unsafe fn da_wm_dokan_route_calc_model(actor: usize, part: usize) {
    let body = DBaseActor::at(actor);
    let x = body.pos().x();
    let y = body.pos().y();
    let z = body.pos().z();
    let mut angle_x = crate::platform::GuestLocal::new(body.angle().x() as u16);
    let mut angle_y = crate::platform::GuestLocal::new(body.angle().y() as u16);
    let mut angle_z = crate::platform::GuestLocal::new(body.angle().z() as u16);

    call_f32x3_u32(PSMTX_TRANS, x, y, z, body.matrix_addr());
    abi_call4!(
        M_MTX_ZX_YROT_M,
        body.matrix_addr(),
        (angle_x.as_mut_ptr() as *mut u16) as u32,
        (angle_y.as_mut_ptr() as *mut u16) as u32,
        (angle_z.as_mut_ptr() as *mut u16) as u32
    );

    abi_call2!(SCN_LEAF_SET_LOCAL_MTX, part as u32, body.matrix_addr());
    abi_call2!(SCN_LEAF_SET_SCALE, part as u32, body.scale().addr);
    abi_call2!(SCN_LEAF_CALC, part as u32, 0);
}

/// Places a spawned actor from the 24-byte record table and installs its facing.
///
/// The record index is the low byte of `*(u32*)(this+4)`; its `+4`/`+8`/`+0xC`
/// floats offset the spawn position, and its `+0x1A` halfword selects one of four
/// facing pairs. The pair is converted to a 16-bit angle through `0x801611C0`
/// and stored to `+0x102` and `+0x108`, and the `+0x224` pane receives the start
/// rate from `0x80167B20`.
///
/// # Original
/// - Ghidra: `FUN_80762ce0` at `0x80762CE0` (440 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762ce0_FUN_80762ce0.c`
///
/// # Arguments
/// * `this` - spawn: record index `+4`, source position `+0x260`, position
///   `+0xAC`, pane `+0x224`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the three position lanes, both angle halfwords, and the pane's start
/// rate.
///
/// # Safety
/// `this` must be a live spawn and the record table at `0x80815494` readable for
/// `24 * index + 26` bytes.
///
/// # Confidence
/// medium - every store, branch and callee is explicit; the six facing floats at
/// `0x80377DD4..0x80377DF4` live in `main.dol`'s zero-fill segment, so only their
/// addresses are known, and the record's `+0x1A` field overlaps the next 24-byte
/// entry.
pub unsafe fn place_spawned_actor_from_record_80762ce0(this: usize) {
    let dokan_route = DaWmDokanRoute::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let zero = platform::read_f32(crate::platform::rel(0x807C_EE5C)); // 0.0
    let index = (fbase.params() & 0xFF) as usize;
    let record = crate::platform::rel(0x8081_5494) + index * 24;
    body.pos().set_z(dokan_route.unk_268() + RecPlaceSpawnedActorFromRecordRecord::at(record).unk_c());
    body.pos().set_x(dokan_route.unk_260() + RecPlaceSpawnedActorFromRecordRecord::at(record).unk_4());
    body.pos().set_y(dokan_route.unk_264() + RecPlaceSpawnedActorFromRecordRecord::at(record).unk_8());

    // observed: the record's halfword lies 2 bytes past a 24-byte entry, so the
    // read overlaps the next record's `+2` field; reproduced literally.
    let facing = RecPlaceSpawnedActorFromRecordRecord::at(record).unk_1a() as i16;
    // unknown: the middle lane of the pair at 0x80377DF0 is loaded and stored
    // but never read by 0x801611C0, which takes only x and z.
    let mut x = platform::read_f32(0x8037_7DEC);
    let mut z = platform::read_f32(0x8037_7DF4);
    let mut rate = zero;
    match facing {
        0 => {
            rate = platform::read_f32(crate::platform::rel(0x807C_EE60)); // 2.0
        }
        1 => {
            x = -x;
            z = -z;
            rate = platform::read_f32(crate::platform::rel(0x807C_EE64)); // 1.0
        }
        2 => {
            x = platform::read_f32(0x8037_7DD4);
            z = platform::read_f32(0x8037_7DDC);
        }
        3 => {
            x = -platform::read_f32(0x8037_7DD4);
            z = -platform::read_f32(0x8037_7DDC);
        }
        _ => {}
    }

    let angle = call_f32x2(C_M_ATAN2S, x, z) as u16;
    body.angle().set_y((angle) as i16);
    body.move_angle().set_y((angle) as i16);
    call_f32_u32x2(ANM_TEX_SRT_SET_FRAME, rate, (this + 0x224) as u32, 0);
}

/// Clears the `+0x254` word of a menu/actor record.
///
/// # Original
/// - Ghidra: `FUN_80762c40` at `0x80762C40` (12 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762c40_FUN_80762c40.c`
///
/// # Arguments
/// * `this` - record; written word `+0x254`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One store.
///
/// # Safety
/// `this` must be writable at `+0x254`.
///
/// # Confidence
/// high - `li r0,0; stw r0,0x254(r3); blr`.
pub unsafe fn set_unk_254_80762c40(this: usize) {
    let dokan_route = DaWmDokanRoute::at(this);
    dokan_route.set_unk_254(0);
}

/// Returns the World-6 course node's scaled ramp mean.
///
/// The record table is the four-entry World-6 set at `0x80815494` (stride
/// `0x18`): `1.0` scale with the ramps `60..98/30`, `30..75/15`, `90..160/15`
/// and `120..155/15`. The caller `0x80762EA0` writes the result into the node's
/// animation element at `+0x1EC` through `0x80168FE0`.
///
/// # Original
/// - Ghidra: `FUN_80763290` at `0x80763290` (780 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80763290_FUN_80763290.c`
///
/// # Arguments
/// * `this` - course node; the low byte of the kind word at `+0x04` selects the
///   record.
///
/// # Returns
/// The mean of the ramp in `f1` (Ghidra types it `double` because each step is
/// an `f32` widened by the decompiler).
///
/// # Side effects
/// None; leaf body, no globals written.
///
/// # Safety
/// `this + 4` must be readable. The record index is masked to one byte, so the
/// table read stays inside the four records.
///
/// # Confidence
/// high - the table base, the `0x18` stride, the four `lha` offsets and both
/// constants (`1.0f` at `0x807CEE64`, the `2^52 + 2^31` double at `0x807CEE68`)
/// were read from the image.
pub unsafe fn forward_to_course_ramp_mean_80763290(this: usize) -> f32 {
    let fbase = FBase::at(this);
    course_ramp_mean(fbase.params(), crate::platform::rel(0x8081_5494), 0x18, 0x14)
}

/// Tail-calls slot `+0x1C` on the `+0x1AC` interface.
///
/// # Original
/// - Ghidra: `FUN_80762b20` at `0x80762B20` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762b20_FUN_80762b20.c`
///
/// # Arguments
/// * `this` - object with the interface at `+0x1AC`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// Whatever slot `+0x1C` does.
///
/// # Safety
/// `+0x1AC` must hold a live vtable with a valid `+0x1C` slot.
///
/// # Confidence
/// high - `lwzu r12,0x1AC(r3)`, the `+0x1C` slot load and `bctr` are literal.
pub unsafe fn call_member_1ac_slot_1c_80762b20(this: usize) -> u32 {
    vmethod0(this + 0x1AC, 0x1C)
}

/// Loads the `cobDokanRoute` model and builds its two animation clips.
///
/// Creates the `0x800690C0` sub-object at `+0x18C`, loads `g3d/model.brres`
/// through `0x800DF180` into the holder at `+0x1A8`, binds the
/// `cobDokanRoute` resource at `+0x1AC` (size `0x224`), then builds the model
/// clip at `+0x1EC` (`cobDokanRoute` pane) and the animation clip at `+0x224`
/// (the `PTR_s_cobDokanRoute` pane slot), seeds both with `0.0` and pushes them
/// through the `+0x1AC` interface slot `+0x18`.
///
/// # Original
/// - Ghidra: `FUN_80762970` at `0x80762970` (420 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/80762970_FUN_80762970.c`
///
/// # Arguments
/// * `actor` - live actor; `+0x18C` sub-object, `+0x1A8` resource holder,
///   `+0x1AC` model-part adapter, `+0x1EC`/`+0x224` clips.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800690C0`, `0x800DF180`, `0x80239E30`, `0x80169D90`,
/// `0x8023A0B0`/`0x8023A270`, `0x801650D0`, `0x801680E0`, `0x80168FE0`,
/// `0x80167420`, `0x80167B60`/`0x80167B40`/`0x80167B20`, the `+0x1AC` vtable
/// slot `+0x18` twice, `0x800F2A10` and `0x800690E0`. Writes `+0x1A8`,
/// `+0x220` and both clips.
///
/// # Safety
/// `actor` and the main.dol resource manager at `G_RES_MNG` must be live; the
/// NW4R/animation constructors must be initialised.
///
/// # Confidence
/// high - every string address (`0x80815540` `g3d/model.brres`, `0x80815550`
/// `cobDokanRoute`, the `0x80815538` pointer slot), every offset and every call
/// target comes from the raw words. `0x807CEE58` is the word `1` (low byte is
/// the `+0x220` flag, the whole word is the `0x80167B60` argument) and
/// `0x807CEE5C` is `0.0`; both were read from the ELF. The class name is
/// `// inferred:` from the loaded resource.
pub unsafe fn da_wm_dokan_route_create_model(actor: usize) {
    let dokan_route = DaWmDokanRoute::at(actor);
    abi_call5!(
        D_HEAP_ALLOCATOR_CREATE_FRM_HEAP,
        dokan_route.heap_allocator_addr(),
        0xFFFF_FFFF,
        platform::read_u32(G_GAME_HEAP),
        0,
        0x20
    );

    // unknown: 0x800DF180 loads a BRRES from the current stage archive.
    let resource = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_COBDOKANROUTE),
        crate::platform::rel(STR_G3D_MODEL_BRRES)
    );
    dokan_route.set_unk_1a8(resource);

    let model = abi_call2!(RES_FILE_GET_RES_MDL, actor + 0x1A8, crate::platform::rel(STR_COBDOKANROUTE));
    let mut binding = crate::platform::GuestLocal::new( [model]);
    abi_call6!(
        MDL_CREATE,
        dokan_route.model_addr(),
        binding.as_mut_ptr() as u32,
        dokan_route.heap_allocator_addr(),
        0x224,
        1,
        0
    );

    let pane = abi_call2!(
        RES_FILE_GET_RES_ANM_CHR,
        actor + 0x1A8,
        platform::read_u32(crate::platform::rel(0x8081_5538))
    );
    let mut model_word = crate::platform::GuestLocal::new( [model]);
    let mut pane_word = crate::platform::GuestLocal::new( [pane]);
    abi_call5!(
        ANM_CHR_CREATE,
        actor + 0x1EC,
        model_word.as_mut_ptr() as u32,
        pane_word.as_mut_ptr() as u32,
        dokan_route.heap_allocator_addr(),
        0
    );

    // observed: 0x801680E0/0x80168FE0 are the two-argument form (f1, object);
    // 0x80167B40/0x80167B20 take (f1, object, 0).
    let flag = platform::read_u32(crate::platform::rel(0x807C_EE58));
    dokan_route.set_unk_220(flag as u8);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_EE5C)),
        (actor + 0x1EC) as u32,
    );
    call_f32_u32(
        FANM_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_EE5C)),
        (actor + 0x1EC) as u32,
    );

    let pane2 = abi_call2!(
        RES_FILE_GET_RES_ANM_TEX_SRT,
        actor + 0x1A8,
        platform::read_u32(crate::platform::rel(0x8081_5538))
    );
    let mut model_word2 = crate::platform::GuestLocal::new( [model]);
    let mut pane_word2 = crate::platform::GuestLocal::new( [pane2]);
    abi_call6!(
        ANM_TEX_SRT_CREATE,
        actor + 0x224,
        model_word2.as_mut_ptr() as u32,
        pane_word2.as_mut_ptr() as u32,
        dokan_route.heap_allocator_addr(),
        0,
        1
    );

    abi_call3!(ANM_TEX_SRT_SET_PLAY_MODE, actor + 0x224, flag, 0);
    call_f32_u32x2(
        ANM_TEX_SRT_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_EE5C)),
        (actor + 0x224) as u32,
        0,
    );
    call_f32_u32x2(
        ANM_TEX_SRT_SET_FRAME,
        platform::read_f32(crate::platform::rel(0x807C_EE5C)),
        (actor + 0x224) as u32,
        0,
    );

    vmethod1(actor + 0x1AC, 0x18, (actor + 0x1EC) as u32);
    vmethod1(actor + 0x1AC, 0x18, (actor + 0x224) as u32);
    abi_call1!(0x800F_2A10, dokan_route.model_addr());
    abi_call1!(D_HEAP_ALLOCATOR_ADJUST_FRM_HEAP, dokan_route.heap_allocator_addr());
}

/// Advances the five-state appear/wait/fade machine of the current slot.
///
/// # Original
/// - Ghidra: `FUN_807630c0` at `0x807630C0` (456 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807630c0_FUN_807630c0.c`
///
/// The per-slot record table is `0x80815494`, stride `0x18`: `+0x10` is the
/// `f32` amplitude, `+0x14`/`+0x16` the `s16` counter bounds and `+0x18` the
/// `s16` fade length. The table is this REL's own data (`0x8081_5494`), and the
/// six entries read
/// `+0x10 = 1.0` for every slot with `(60, 98, 30)`, `(30, 75, 15)`,
/// `(90, 160, 15)`, `(120, 155, 15)`, `(110, 150, 15)`, `(155, 175, 15)`.
///
/// # Arguments
/// * `this` - screen object; state word `+0x25C`, timer `+0x258`, slot byte
///   `+0x4` (low eight bits), animation handle `+0x1EC`, position `+0xAC`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Dispatches virtual `+0x68` in states `0` and `4`, emits sound `0x2D` at
/// `+0xAC` through `0x80105240` in state `2`, and writes the amplitude through
/// `0x801680E0` on `+0x1EC` in states `2`, `3` and `4`.
///
/// # Safety
/// `this` must be live, `+0x4` must index one of the six table records, and the
/// `+0x60` vtable must be valid.
///
/// # Confidence
/// medium - the five-way dispatch, the `(hi - lo)` counter seed, the
/// `counter - 1 <= fade` gate and the int-to-double magic pair at
/// `0x807CEE68` were all re-read from the words. The case-`3` ramp is
/// `(1.0 - ratio) * amplitude`: `0x807631F4 lfs f1,-0x119C(r4)` with
/// `r4 = 0x807D0000` loads `0x807CEE64`, which is `1.0` (`3F800000`).
pub unsafe fn advance_appear_wait_fade_807630c0(this: usize) {
    let dokan_route = DaWmDokanRoute::at(this);
    let body = DBaseActor::at(this);
    let fbase = FBase::at(this);
    let index = (fbase.params() & 0xFF) as usize;
    let record = crate::platform::rel(0x8081_5494) + index * 0x18;

    match dokan_route.unk_25c() {
        0 => {
            actor_method0(this, 0x68);
        }
        1 => {
            let timer = dokan_route.unk_258() as i32;
            if timer < 1 {
                dokan_route.set_unk_25c(2);
            } else {
                dokan_route.set_unk_258((timer - 1) as u32);
            }
        }
        2 => {
            abi_call4!(
                D_WM_SE_MANAGER_PLAY_SOUND,
                platform::read_u32(0x8042_A27C),
                0x2D,
                body.pos().addr,
                1
            );
            let amplitude = RecAdvanceAppearWaitFadeRecord::at(record).unk_10();
            call_f32_u32(BANM_SET_RATE, amplitude, (this + 0x1EC) as u32);

            let low = RecAdvanceAppearWaitFadeRecord::at(record).unk_14() as i16 as i32;
            let high = RecAdvanceAppearWaitFadeRecord::at(record).unk_16() as i16 as i32;
            dokan_route.set_unk_258((high - low) as u32);
            dokan_route.set_unk_25c(3);
        }
        3 => {
            let timer = dokan_route.unk_258() as i32;
            if timer < 1 {
                dokan_route.set_unk_25c(4);
            } else {
                let next = timer - 1;
                dokan_route.set_unk_258(next as u32);
                let fade = RecAdvanceAppearWaitFadeRecord::at(record).unk_18() as i16 as i32;
                if next <= fade {
                    // observed 0x807631F4: `lfs f1,-0x119C(r4)` with r4 = 0x807D0000
                    // is 0x807CEE64 = 1.0, and 0x80763228 `fdivs` is single precision.
                    let ratio = (fade - next) as f32 / fade as f32;
                    let one = platform::read_f32(crate::platform::rel(0x807C_EE64)); // 1.0
                    let amplitude = RecAdvanceAppearWaitFadeRecord::at(record).unk_10();
                    call_f32_u32(
                        BANM_SET_RATE,
                        (one - ratio) * amplitude,
                        (this + 0x1EC) as u32,
                    );
                }
            }
        }
        4 => {
            call_f32_u32(
                BANM_SET_RATE,
                platform::read_f32(crate::platform::rel(0x807C_EE5C)), // 0.0
                (this + 0x1EC) as u32,
            );
            actor_method0(this, 0x68);
        }
        _ => {}
    }
}

/// Resets the animation state, pose and timers of a ride/base object.
///
/// # Original
/// - Ghidra: `FUN_80762bf0` at `0x80762BF0` (80 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762bf0_FUN_80762bf0.c`
///
/// # Arguments
/// * `this` - object with the model/animation block used by [`place_spawned_actor_from_record_80762ce0`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls [`place_spawned_actor_from_record_80762ce0`], then the untranslated `0x80762EA0(this)`, clears the
/// three timer floats `+0xDC/+0xE0/+0xE4` to `1.0` (`0x8081_5494`) and finally
/// calls [`set_unk_254_80762c40`], which zeroes `+0x254`.
///
/// # Safety
/// `this` must be a live object of the class owning [`place_spawned_actor_from_record_80762ce0`].
///
/// # Confidence
/// high - the call order, the three identical `stfs` of the `1.0` constant and
/// the final call are literal; `0x80762EA0` has no Rust body yet, so it is
/// called by address.
pub unsafe fn init_dokan_route_state_80762bf0(this: usize) {
    let body = DBaseActor::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8076_2CE0u32), || place_spawned_actor_from_record_80762ce0(this));
    crate::platform::in_frame(crate::platform::rel(0x8076_2EA0u32), || apply_variant_vine_value_80762ea0(this));
    let one = platform::read_f32(crate::platform::rel(0x8081_5494)); // 1.0
    body.scale().set_x(one);
    body.scale().set_y(one);
    body.scale().set_z(one);
    set_unk_254_80762c40(this);
}

/// Selects the per-stage sound bank entry into `+0x258`/`+0x25C`.
///
/// The low byte of the word at `+4` is a table index. `0x80815470[index]` is
/// resolved through `0x800F9530`, then one of the two mode-dependent queries
/// decides whether the entry is accepted; on a hit the 24-byte record at
/// `0x80815494 + index*0x18` supplies its signed `+0x14` halfword.
///
/// # Original
/// - Ghidra: `FUN_80762fe0` at `0x80762FE0` (212 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762fe0_FUN_80762fe0.c`
///
/// # Arguments
/// * `this` - actor whose `+4` word carries the bank index in its low byte and
///   whose `+0x258`/`+0x25C` receive the selected entry.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears `+0x25C`, runs `0x800FAE80` (index `+0x4` byte table `0x807CEE40`
/// nonzero) or `0x800FAF70` (that byte zero), and on success writes the
/// record's signed halfword to `+0x258` and `1` to `+0x25C`.
///
/// # Safety
/// `this` must be live, the byte at `+4` must index the `0x80815470` table and
/// `[0x80429F7C]` must point to the live sound owner.
///
/// # Confidence
/// high - the `rlwinm` byte extraction, both query branches, the `0x18` stride
/// and the sign-extending `lha` are all literal.
pub unsafe fn arm_route_timer_if_course_cleared_80762fe0(this: usize) {
    let dokan_route = DaWmDokanRoute::at(this);
    let fbase = FBase::at(this);
    let state = fbase.params();
    let index = state as u8;
    let name = platform::read_u32(crate::platform::rel(TBL_80815470) + index as usize * 4);
    let resolved = abi_call1!(D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME, name);
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(manager);
    let owner = info.unk_44();
    let flag = platform::read_u8(crate::platform::rel(TBL_807CEE40) + index as usize);
    let mode = platform::read_u8(0x8042_A24D);
    dokan_route.set_unk_25c(0);
    let matched = if flag != 0 {
        abi_call3!(D_WM_LIB_IS_COURSE_FIRST_OMOTE_CLEAR, mode, resolved, owner) != 0
    } else {
        abi_call3!(D_WM_LIB_IS_COURSE_FIRST_URA_CLEAR, mode, resolved, owner) != 0
    };
    if matched {
        let value = platform::read_u16(crate::platform::rel(TBL_80815494) + index as usize * 0x18 + 0x14) as i16;
        dokan_route.set_unk_258(value as i32 as u32);
        dokan_route.set_unk_25c(1);
    }
}

/// Applies the per-variant vine interface value to `+0x1EC`.
///
/// The low byte of `+0x04` selects a record in the class-name table
/// `0x80815470`; the matching byte in `0x807CEE40` picks one of the two
/// course-query pairs. On a hit the World-6 vine mean [`forward_to_course_ramp_mean_80763290`] replaces
/// the default `0.0`, and the result is pushed into the `+0x1EC` pane.
///
/// # Original
/// - Ghidra: `FUN_80762ea0` at `0x80762EA0` (312 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80762ea0_FUN_80762ea0.c`
/// - Raw words: `rlwinm r0,r5,2,22,29` + `lwzx r3,r4,r0` over `0x80815470`;
///   `lbzx r0,r4,r31` over `0x807CEE40`; `lfs f31,0xEE5C(0x807D)` (the `0.0`
///   default); the two `0x800FADxx`/`0x800FAExx` query pairs; then
///   `bl 0x80168FE0` and `bl 0x801680E0` with `r3 = this + 0x1EC`.
///
/// # Arguments
/// * `this` - live vine actor; `+0x04` selects the variant, `+0x1EC` is the
///   interface pane.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the class-name resolver and up to four course queries, then writes the
/// `+0x1EC` pane twice (value, then the `0.0` default).
///
/// # Safety
/// `this` must be constructed; the two REL tables, `+0x1EC` and the board
/// object at `0x80429F7C` must be live.
///
/// # Confidence
/// high - the variant index, both tables, the two query pairs and the pane
/// writes were checked against the raw words. Ghidra's `ldexpf`/`unaff_GQR0`
/// noise is absent from the machine code (the `psq_st` pair is a plain `f32`
/// spill).
pub unsafe fn apply_variant_vine_value_80762ea0(this: usize) {
    let fbase = FBase::at(this);
    let variant = (fbase.params() & 0xFF) as usize;
    let name = abi_call1!(
        D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME,
        platform::read_u32(crate::platform::rel(TBL_80815470) + variant * 4)
    );
    let mut value = platform::read_f32(crate::platform::rel(0x807C_EE5C));
    let board = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(board);
    let player = platform::read_u8(0x8042_A24D) as u32;
    let kind = platform::read_u8(crate::platform::rel(TBL_807CEE40) + variant);
    if kind == 1 {
        if abi_call2!(D_WM_LIB_IS_COURSE_OMOTE_CLEAR, player, name) != 0
            && abi_call3!(D_WM_LIB_IS_COURSE_FIRST_OMOTE_CLEAR, player, name, info.unk_44()) == 0
        {
            value = crate::platform::in_frame(crate::platform::rel(0x8076_3290u32), || forward_to_course_ramp_mean_80763290(this));
        }
    } else if kind == 0
        && abi_call2!(D_WM_LIB_IS_COURSE_URA_CLEAR, player, name) != 0
        && abi_call3!(D_WM_LIB_IS_COURSE_FIRST_URA_CLEAR, player, name, info.unk_44()) == 0
    {
        value = crate::platform::in_frame(crate::platform::rel(0x8076_3290u32), || forward_to_course_ramp_mean_80763290(this));
    }
    call_f32_u32(FANM_SET_FRAME, value, (this + 0x1EC) as u32);
    call_f32_u32(
        BANM_SET_RATE,
        platform::read_f32(crate::platform::rel(0x807C_EE5C)),
        (this + 0x1EC) as u32,
    );
}
