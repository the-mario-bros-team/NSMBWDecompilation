//! `daWmIsland_c`: the floating island that carries a world's map (models
//! `WS_W1` to `WS_W9`), 15 functions.
//!
//! Start at [`da_wm_island_create_model`] (resource loading) and [`da_wm_island_calc_model`] (the
//! placement pass); the layout is [`DaWmIsland`]
//! (`layouts/worldmap/daWmIsland_c.json`). The actor derives from
//! `dBaseActor_c` directly. Its `create` (`0x80765F40`), `execute`
//! (`0x807660C0`), draw (`0x807661E0`), `doDelete` (`0x80766240`) and
//! destructor (`0x80765E90`), all in vtable `0x80815BB8`, have no Rust body
//! yet.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below. Engine callees are named from the symbol map.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecDaWmIslandCtorMatClr;
use crate::game::layouts::RecDaWmIslandCtorTexPat;
use crate::game::layouts::RecDaWmIslandCtorTexSrt;
use crate::game::layouts::{RecDaWmIslandCtorActor};
use crate::game::layouts::DaWmIsland;

/// `daWmIsland_c`'s vtable.
const VTABLE: u32 = 0x8081_5BB8;
/// `"WS_W%X"`: the model name, formatted with `island_index + 1`.
const NAME_FORMAT: usize = 0x8081_5B1C;
/// `"g3d/model.brres"`.
const ARCHIVE_PATH: usize = 0x8081_5B28;
/// The resource archive holding the clips.
const CLIP_ARCHIVE_NAME: usize = 0x8081_5B38;
/// `"WS_Select"`, the clip loaded at start.
const CLIP_SELECT_NAME: usize = 0x8081_5B40;
/// Table of clip names (`WS_Select`, `WS_Disappear`, `WS_Decide`, `WS_Open9`).
const CLIP_NAMES: usize = 0x8081_5BA4;
/// Table of play modes, indexed by `anim_id`.
const CLIP_PLAY_MODES: usize = 0x807C_EF60;

/// `0.0f`.
const FLOAT_ZERO: usize = 0x807C_EF50;
/// `1.0f`.
const FLOAT_ONE: usize = 0x807C_EF54;
/// `1 / 256`: turns a 16-bit angle into the 256-step unit of `SinFIdx`.
const FLOAT_ANGLE_TO_FIDX: usize = 0x807C_EF74;
/// `-1.0f`.
const FLOAT_MINUS_ONE: usize = 0x807C_EF78;
/// `2.0f`.
const FLOAT_TWO: usize = 0x807C_EF7C;
/// `1000.0f`: the depth added when `draw_in_front` is set.
const FLOAT_FRONT_Z: usize = 0x807C_EF80;

/// The island that hovers (`WS_W9`, the ninth world) places itself without the
/// depth ratio.
const ISLAND_WORLD9: i32 = 8;

/// `yaw_mode` values.
const YAW_STILL: i32 = 0;
const YAW_SPIN: i32 = 1;
const YAW_PLAN_RETURN: i32 = 2;
const YAW_RETURN: i32 = 3;

/// Formats the island's model name into `name`.
macro_rules! format_name {
    ($name:ident, $island:expr) => {
        abi_call4!(
            0x802E_16E8, // snprintf
            $name.as_mut_ptr() as u32,
            6,
            crate::platform::rel(NAME_FORMAT),
            $island + 1
        );
    };
}

/// Opens the model archive named after the island.
macro_rules! model_archive {
    ($name:ident) => {
        crate::platform::GuestLocal::new([abi_call3!(
            0x800D_F180, // dRes_c::getRes
            platform::read_u32(0x8042_A038) + 4,
            $name.as_mut_ptr() as u32,
            crate::platform::rel(ARCHIVE_PATH)
        )])
    };
}

/// Constructs a world-map island: the engine members.
///
/// The three texture and colour animations have their constructors inlined.
///
/// # Original
/// - `daWmIsland_c::daWmIsland_c` at `0x80765D90` (252 bytes), `d_basesNP`.
///
/// # Arguments
/// * `actor` - storage for the `0x2D4`-byte actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls the `dBaseActor_c` constructor, installs the vtable and constructs the
/// heap allocator, model and animation members.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, offset and callee address is literal.
pub unsafe fn da_wm_island_ctor(actor: usize) -> usize {
    let island = DaWmIsland::at(actor);
    abi_call1!(0x8006_C6D0, actor); // dBaseActor_c::dBaseActor_c
    platform::write_u32(actor + DaWmIsland::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(0x8006_9020, island.heap_allocator_addr()); // dHeapAllocator_c ctor
    abi_call1!(0x8016_9CD0, island.model_addr()); // m3d::mdl_c ctor
    abi_call1!(0x8016_8D10, island.chr_anim_addr()); // m3d::fanm_c ctor
    RecDaWmIslandCtorActor::at(actor).set_unk_1c0(0);
    platform::write_u32(island.chr_anim_addr() as usize, crate::platform::rel(0x807E_3E98));
    // Each animation: base vtable, cleared members, its mAllocator_c at +0x0C,
    // then the derived vtable.
    let tex_srt = island.tex_srt_anim_addr() as usize;
    platform::write_u32(tex_srt, 0x8032_95D8);
    RecDaWmIslandCtorTexSrt::at(tex_srt).set_unk_8(0);
    abi_call1!(0x8016_A5E0, tex_srt + 0x0C); // mAllocator_c ctor
    RecDaWmIslandCtorTexSrt::at(tex_srt).set_unk_28(0);
    platform::write_u32(tex_srt, 0x8032_9578);
    let mat_clr = island.mat_clr_anim_addr() as usize;
    platform::write_u32(mat_clr, 0x8032_95D8);
    RecDaWmIslandCtorMatClr::at(mat_clr).set_unk_4(0);
    RecDaWmIslandCtorMatClr::at(mat_clr).set_unk_8(0);
    abi_call1!(0x8016_A5E0, mat_clr + 0x0C);
    RecDaWmIslandCtorMatClr::at(mat_clr).set_unk_28(0);
    platform::write_u32(mat_clr, 0x8032_9518);
    let tex_pat = island.tex_pat_anim_addr() as usize;
    platform::write_u32(tex_pat, 0x8032_95D8);
    RecDaWmIslandCtorTexPat::at(tex_pat).set_unk_4(0);
    RecDaWmIslandCtorTexPat::at(tex_pat).set_unk_8(0);
    abi_call1!(0x8016_A5E0, tex_pat + 0x0C);
    RecDaWmIslandCtorTexPat::at(tex_pat).set_unk_28(0);
    platform::write_u32(tex_pat, 0x8032_9548);
    island.set_anim_res(0);
    island.set_unk_274(0);
    actor
}


/// Loads the island's texture-scroll (SRT) animation and binds it to the model.
///
/// # Original
/// - `0x80766250` (240 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor with its model created.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates and starts `tex_srt_anim` and attaches it to the model at rate 1.
///
/// # Safety
/// The island's archive must be loaded and `actor` live.
///
/// # Confidence
/// high - the calls are literal and named by the symbol map.
pub unsafe fn da_wm_island_create_tex_srt_anim(actor: usize) {
    let island = DaWmIsland::at(actor);
    let world = island.island_index() as u32;
    let mut name = crate::platform::GuestLocal::new([0u8; 16]);
    format_name!(name, world);
    let mut file = model_archive!(name);
    let res_anim = abi_call2!(
        0x8023_A270, // ResFile::GetResAnmTexSrt
        file.as_mut_ptr() as u32,
        name.as_mut_ptr() as u32
    );
    let mut res_mdl = crate::platform::GuestLocal::new([abi_call1!(0x8016_8400, island.model_addr())]);
    let mut res_holder = crate::platform::GuestLocal::new([res_anim]);
    abi_call6!(
        0x8016_7420, // m3d::anmTexSrt_c::create
        island.tex_srt_anim_addr(),
        res_mdl.as_mut_ptr() as u32,
        res_holder.as_mut_ptr() as u32,
        island.heap_allocator_addr(),
        0,
        1
    );
    abi_call5!(
        0x8016_7800, // m3d::anmTexSrt_c::setAnm
        island.tex_srt_anim_addr(),
        island.model_addr(),
        res_holder.as_mut_ptr() as u32,
        0,
        4
    );
    call_f32_u32x2(
        0x8016_9F80, // m3d::mdl_c::setAnm
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        island.model_addr(),
        island.tex_srt_anim_addr(),
    );
    call_f32_u32x2(
        0x8016_7B40, // m3d::anmTexSrt_c::setRate
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        island.tex_srt_anim_addr(),
        0,
    );
}

/// Loads the island's material-colour animation and binds it to the model.
///
/// # Original
/// - `0x80766340` (240 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor with its model created.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates and starts `mat_clr_anim` and attaches it to the model at rate 1.
///
/// # Safety
/// The island's archive must be loaded and `actor` live.
///
/// # Confidence
/// high - the calls are literal and named by the symbol map.
pub unsafe fn da_wm_island_create_mat_clr_anim(actor: usize) {
    let island = DaWmIsland::at(actor);
    let world = island.island_index() as u32;
    let mut name = crate::platform::GuestLocal::new([0u8; 16]);
    format_name!(name, world);
    let mut file = model_archive!(name);
    let res_anim = abi_call2!(
        0x8023_A190, // ResFile::GetResAnmClr
        file.as_mut_ptr() as u32,
        name.as_mut_ptr() as u32
    );
    let mut res_mdl = crate::platform::GuestLocal::new([abi_call1!(0x8016_8400, island.model_addr())]);
    let mut res_holder = crate::platform::GuestLocal::new([res_anim]);
    abi_call6!(
        0x8016_5C30, // m3d::anmMatClr_c::create
        island.mat_clr_anim_addr(),
        res_mdl.as_mut_ptr() as u32,
        res_holder.as_mut_ptr() as u32,
        island.heap_allocator_addr(),
        0,
        1
    );
    abi_call5!(
        0x8016_5FD0, // m3d::anmMatClr_c::setAnm
        island.mat_clr_anim_addr(),
        island.model_addr(),
        res_holder.as_mut_ptr() as u32,
        0,
        4
    );
    call_f32_u32x2(
        0x8016_9F80, // m3d::mdl_c::setAnm
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        island.model_addr(),
        island.mat_clr_anim_addr(),
    );
    call_f32_u32x2(
        0x8016_6310, // m3d::anmMatClr_c::setRate
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        island.mat_clr_anim_addr(),
        0,
    );
}

/// Loads the island's texture-pattern animation, stopped at the frame for the
/// console language.
///
/// # Original
/// - `0x80766430` (368 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor with its model created.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates `tex_pat_anim`, attaches it with rate 0 and picks its frame from
/// `dGameCom::GetLanguage6` (so the pattern holds language-specific art).
///
/// # Safety
/// The island's archive must be loaded and `actor` live.
///
/// # Confidence
/// high - the calls and the language-to-frame table are literal.
pub unsafe fn da_wm_island_create_tex_pat_anim(actor: usize) {
    let island = DaWmIsland::at(actor);
    let world = island.island_index() as u32;
    let mut name = crate::platform::GuestLocal::new([0u8; 16]);
    format_name!(name, world);
    let mut file = model_archive!(name);
    let res_anim = abi_call2!(
        0x8023_A200, // ResFile::GetResAnmTexPat
        file.as_mut_ptr() as u32,
        name.as_mut_ptr() as u32
    );
    let mut res_mdl = crate::platform::GuestLocal::new([abi_call1!(0x8016_8400, island.model_addr())]);
    let mut res_holder = crate::platform::GuestLocal::new([res_anim]);
    abi_call6!(
        0x8016_6830, // m3d::anmTexPat_c::create
        island.tex_pat_anim_addr(),
        res_mdl.as_mut_ptr() as u32,
        res_holder.as_mut_ptr() as u32,
        island.heap_allocator_addr(),
        0,
        1
    );
    abi_call5!(
        0x8016_6BD0, // m3d::anmTexPat_c::setAnm
        island.tex_pat_anim_addr(),
        island.model_addr(),
        res_holder.as_mut_ptr() as u32,
        0,
        4
    );
    call_f32_u32x2(
        0x8016_9F80, // m3d::mdl_c::setAnm
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        island.model_addr(),
        island.tex_pat_anim_addr(),
    );
    call_f32_u32x2(
        0x8016_6F10, // m3d::anmTexPat_c::setRate
        platform::read_f32(crate::platform::rel(FLOAT_ZERO)),
        island.tex_pat_anim_addr(),
        0,
    );

    let language = call0_ret(0x800B_4600) as u8; // dGameCom::GetLanguage6
    let frame = match language {
        3 => 2f32,
        2 => 7f32,
        5 => 8f32,
        4 => 3f32,
        _ => 1f32,
    };
    call_f32_u32x2(0x8016_6EF0, frame, island.tex_pat_anim_addr(), 0); // setFrame
}

/// Loads the island's model, its select clip and the animations that world has.
///
/// # Original
/// - `0x807665A0` (536 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor, with `island_index` set.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the frame heap, the model and `chr_anim`, then the texture-pattern
/// animation (every world), the SRT animation (worlds 2, 6, 7 and 9) and the
/// colour animation (world 8), and shrinks the heap.
///
/// # Safety
/// `actor` must be live and the resources must exist.
///
/// # Confidence
/// high - the calls and the dispatch are literal.
pub unsafe fn da_wm_island_create_model(actor: usize) {
    let island = DaWmIsland::at(actor);
    let allocator = island.heap_allocator_addr();
    // dHeapAllocator_c::createFrmHeap(-1, game heap, 0, 0x20)
    abi_call5!(
        0x8006_90C0,
        allocator,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let world = island.island_index() as u32;
    let mut name = crate::platform::GuestLocal::new([0u8; 24]);
    format_name!(name, world);
    let mut file = model_archive!(name);
    let res_mdl = abi_call2!(
        0x8023_9E30, // ResFile::GetResMdl
        file.as_mut_ptr() as u32,
        name.as_mut_ptr() as u32
    );
    let mut model_slot = crate::platform::GuestLocal::new([res_mdl]);
    abi_call6!(
        0x8016_9D90, // m3d::mdl_c::create
        island.model_addr(),
        model_slot.as_mut_ptr() as u32,
        allocator,
        0x32F,
        1,
        0
    );

    let clip_file = abi_call3!(
        0x800D_F180, // dRes_c::getRes
        platform::read_u32(0x8042_A038) + 4,
        crate::platform::rel(CLIP_ARCHIVE_NAME),
        crate::platform::rel(ARCHIVE_PATH)
    );
    island.set_anim_res(clip_file);
    let clip = abi_call2!(
        0x8023_A0B0, // ResFile::GetResAnmChr
        actor + DaWmIsland::OFFSET_ANIM_RES,
        crate::platform::rel(CLIP_SELECT_NAME)
    );
    let mut model_holder = crate::platform::GuestLocal::new([res_mdl]);
    let mut clip_holder = crate::platform::GuestLocal::new([clip]);
    abi_call5!(
        0x8016_50D0, // m3d::anmChr_c::create
        island.chr_anim_addr(),
        model_holder.as_mut_ptr() as u32,
        clip_holder.as_mut_ptr() as u32,
        allocator,
        0
    );
    // observed 0x80766694: the clip word is stored again in a slot of its own.
    let mut set_clip_holder = crate::platform::GuestLocal::new([clip]);
    abi_call4!(
        0x8016_51F0, // m3d::anmChr_c::setAnm
        island.chr_anim_addr(),
        island.model_addr(),
        set_clip_holder.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80, // m3d::mdl_c::setAnm
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        island.model_addr(),
        island.chr_anim_addr(),
    );
    call_f32_u32x2(
        0x8016_80E0, // m3d::banm_c::setRate
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        island.chr_anim_addr(),
        0,
    );

    let tex_pat = || crate::platform::in_frame(crate::platform::rel(0x8076_6430u32), || da_wm_island_create_tex_pat_anim(actor));
    let tex_srt = || crate::platform::in_frame(crate::platform::rel(0x8076_6250u32), || da_wm_island_create_tex_srt_anim(actor));
    let mat_clr = || crate::platform::in_frame(crate::platform::rel(0x8076_6340u32), || da_wm_island_create_mat_clr_anim(actor));
    // observed 0x807666CC: the island index is loaded again for the switch.
    match island.island_index() as u32 {
        0 | 2 | 3 | 4 => tex_pat(),
        1 | 5 | 6 | 8 => {
            tex_srt();
            tex_pat();
        }
        7 => {
            mat_clr();
            tex_pat();
        }
        _ => {}
    }

    abi_call2!(0x800B_3F50, island.model_addr(), 1); // dGameCom::SetSoftLight_Map
    abi_call1!(0x8006_90E0, allocator); // adjustFrmHeap
}

/// Switches to the requested clip if it is not already playing, and sets how
/// the island turns while it plays.
///
/// # Original
/// - `0x807667C0` (240 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `anim_request` into `anim_id`. Clip 0 only rewinds the current clip
/// and starts turning the island back (`yaw_mode` 2). Other clips are loaded
/// and played; clip 4 stops the turning and freezes the clip, the rest spin.
///
/// # Safety
/// `actor` must be live with its resources loaded.
///
/// # Confidence
/// high - every load, store and call is literal.
pub unsafe fn da_wm_island_update_anim(actor: usize) {
    let island = DaWmIsland::at(actor);
    let request = island.anim_request();
    if island.anim_id() == request {
        return;
    }
    island.set_anim_id(request);
    if request == 0 {
        call_f32_u32(
            0x8016_8FE0, // m3d::fanm_c::setFrame
            platform::read_f32(crate::platform::rel(FLOAT_ZERO)),
            island.chr_anim_addr(),
        );
        island.set_yaw_mode(YAW_PLAN_RETURN);
        return;
    }

    let clip = abi_call2!(
        0x8023_A0B0, // ResFile::GetResAnmChr
        actor + DaWmIsland::OFFSET_ANIM_RES,
        platform::read_u32(crate::platform::rel(CLIP_NAMES) + (request as usize) * 4)
    );
    let mut clip_slot = crate::platform::GuestLocal::new([clip]);
    abi_call4!(
        0x8016_51F0, // m3d::anmChr_c::setAnm
        island.chr_anim_addr(),
        island.model_addr(),
        clip_slot.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(CLIP_PLAY_MODES) + island.anim_id() as usize * 4)
    );
    call_f32_u32x2(
        0x8016_9F80, // m3d::mdl_c::setAnm
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        island.model_addr(),
        island.chr_anim_addr(),
    );
    if island.anim_id() == 4 {
        call_f32_u32(
            0x8016_80E0, // m3d::banm_c::setRate
            platform::read_f32(crate::platform::rel(FLOAT_ZERO)),
            island.chr_anim_addr(),
        );
        island.set_yaw_mode(YAW_STILL);
    } else {
        call_f32_u32(
            0x8016_80E0,
            platform::read_f32(crate::platform::rel(FLOAT_ONE)),
            island.chr_anim_addr(),
        );
        island.set_yaw_mode(YAW_SPIN);
    }
}

/// Applies a newly requested fog index to every material of the island model.
///
/// # Original
/// - `0x807668B0` (256 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When `fog_index_request` differs from `fog_index`, stores it and writes it
/// into each material's `ResMatMisc` through a `CopiedMatAccess`.
///
/// # Safety
/// `actor` must be live with its model created.
///
/// # Confidence
/// medium - `0x8023D170` is unnamed; it is taken to be `SetFogIdx` because
/// the guard above it calls `GetFogIdx`.
pub unsafe fn da_wm_island_update_fog(actor: usize) {
    let island = DaWmIsland::at(actor);
    if island.fog_index() == island.fog_index_request() {
        return;
    }
    island.set_fog_index(island.fog_index_request());
    let mut res_mdl = crate::platform::GuestLocal::new([abi_call1!(0x8016_8400, island.model_addr())]);
    let mut index = 0u32;
    // 0x8076698C: GetResMatNumEntries is asked before every round.
    while index < abi_call1!(0x8023_B8C0, res_mdl.as_mut_ptr() as u32) {
        // The model's scene object (`mdl_c + 4`), used only if it is a ScnMdl.
        let scene_object = platform::read_u32(island.model_addr() as usize + 4) as usize;
        let mut scene_model = 0usize;
        if scene_object != 0 {
            // ScnMdl's type object; vtable +8 is `IsDerivedFrom`.
            let mut type_object = crate::platform::GuestLocal::new([0x802F_8FF0u32]);
            if vmethod1(scene_object, 8, type_object.as_mut_ptr() as u32) != 0 {
                scene_model = scene_object;
            }
        }
        // 0x8025C660 fills a 76-byte CopiedMatAccess for material `index`.
        let mut access = crate::platform::GuestLocal::new([0u32; 19]);
        abi_call3!(0x8025_C660, access.as_mut_ptr() as u32, scene_model as u32, index);
        let mut misc = crate::platform::GuestLocal::new([abi_call2!(
            0x8025_C510, // CopiedMatAccess::GetResMatMisc
            access.as_mut_ptr() as u32,
            0
        )]);
        if misc[0] != 0 && abi_call1!(0x8023_D190, misc.as_mut_ptr() as u32) != 0xFFFF_FFFF {
            // ResMatMisc::GetFogIdx returned a set index: replace it.
            abi_call2!(0x8023_D170, misc.as_mut_ptr() as u32, island.fog_index() as u32);
        }
        index += 1;
    }
}

/// The horizontal circle offset: `(scale * sin, 0, scale * cos)`.
///
/// # Original
/// - `0x807669B0` (192 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `scale` - the radius.
/// * `_actor` - unused.
/// * `out` - three `f32`s to write.
/// * `angle` - 16-bit angle; the listing converts it unsigned.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`.
///
/// # Safety
/// `out` must hold 12 writable bytes.
///
/// # Confidence
/// high - the two math calls and three stores are literal.
pub unsafe fn da_wm_island_calc_sway_offset(scale: f32, _actor: usize, out: usize, angle: i16) {
    let angle_index = platform::read_f32(crate::platform::rel(FLOAT_ANGLE_TO_FIDX)) * angle as u16 as f32;
    let sine = f32_of_f32(0x8023_7BD0, angle_index); // SinFIdx
    let cosine = f32_of_f32(0x8023_7C40, angle_index); // CosFIdx
    platform::write_f32(out, scale * sine);
    platform::write_f32(out + 4, platform::read_f32(crate::platform::rel(FLOAT_ZERO)));
    platform::write_f32(out + 8, scale * cosine);
}

/// The vertical circle offset: `(0, -scale * sin, scale * cos)`.
///
/// # Original
/// - `0x80766A70` (192 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// As [`da_wm_island_calc_sway_offset`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `out[0..3]`.
///
/// # Safety
/// `out` must hold 12 writable bytes.
///
/// # Confidence
/// high - the two math calls and three stores are literal.
pub unsafe fn da_wm_island_calc_bob_offset(scale: f32, _actor: usize, out: usize, angle: i16) {
    let angle_index = platform::read_f32(crate::platform::rel(FLOAT_ANGLE_TO_FIDX)) * angle as u16 as f32;
    let sine = f32_of_f32(0x8023_7BD0, angle_index); // SinFIdx
    let cosine = f32_of_f32(0x8023_7C40, angle_index); // CosFIdx
    platform::write_f32(out, platform::read_f32(crate::platform::rel(FLOAT_ZERO)));
    platform::write_f32(out + 4, platform::read_f32(crate::platform::rel(FLOAT_MINUS_ONE)) * (scale * sine));
    platform::write_f32(out + 8, scale * cosine);
}

/// The model's scale factor from its depth: a line through `unk_290` with
/// slope set by `unk_28c`, `unk_294` and `unk_298`.
///
/// # Original
/// - `0x80766B30` (64 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor.
///
/// # Returns
/// `unk_290 + (unk_298 + unk_294) * (unk_28c - unk_290) / (2.0 * unk_298)`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - five loads and the arithmetic are literal.
pub unsafe fn da_wm_island_calc_depth_scale(actor: usize) -> f32 {
    let island = DaWmIsland::at(actor);
    let at_start = island.unk_290();
    let half_span = island.unk_298();
    let depth = island.unk_294();
    let at_end = island.unk_28c();
    at_start + (half_span + depth) * ((at_end - at_start) / (platform::read_f32(crate::platform::rel(FLOAT_TWO)) * half_span))
}

/// How much to shrink the x offset for the current bob angle:
/// `(unk_29c - scale * sin(bob_angle)) / unk_29c`.
///
/// # Original
/// - `0x80766B70` (112 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `scale` - the height being bobbed.
/// * `actor` - the island actor.
///
/// # Returns
/// The ratio.
///
/// # Side effects
/// None.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the loads, the call and the arithmetic are literal.
pub unsafe fn da_wm_island_calc_x_ratio(scale: f32, actor: usize) -> f32 {
    let island = DaWmIsland::at(actor);
    let angle = island.bob_angle();
    let angle_index = platform::read_f32(crate::platform::rel(FLOAT_ANGLE_TO_FIDX)) * angle as u16 as f32;
    let sine = f32_of_f32(0x8023_7BD0, angle_index); // SinFIdx
    let height = island.unk_29c();
    (height - scale * sine) / height
}

/// Freezes the island's animations, remembering their rates.
///
/// # Original
/// - `0x80766BE0` (320 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Saves and zeroes the rate of the SRT animation (worlds 2, 6, 7, 9) or the
/// colour animation (world 8), and of `chr_anim`.
///
/// # Safety
/// `actor` must be live with those animations created.
///
/// # Confidence
/// high - the dispatch and the calls are literal.
pub unsafe fn da_wm_island_stop_anims(actor: usize) {
    let island = DaWmIsland::at(actor);
    match island.island_index() {
        1 | 5 | 6 | 8 => {
            let rate = call_u32x2_f32(0x8016_7B30, island.tex_srt_anim_addr(), 0); // getRate
            island.set_saved_tex_srt_rate(rate);
            call_f32_u32x2(
                0x8016_7B40, // setRate
                platform::read_f32(crate::platform::rel(FLOAT_ZERO)),
                island.tex_srt_anim_addr(),
                0,
            );
        }
        7 => {
            let rate = call_u32x2_f32(0x8016_6300, island.mat_clr_anim_addr(), 0); // getRate
            island.set_saved_mat_clr_rate(rate);
            call_f32_u32x2(
                0x8016_6310, // setRate
                platform::read_f32(crate::platform::rel(FLOAT_ZERO)),
                island.mat_clr_anim_addr(),
                0,
            );
        }
        _ => {}
    }
    let rate = call_f32_1(0x8016_80C0, island.chr_anim_addr()); // banm_c::getRate
    island.set_saved_chr_rate(rate);
    call_f32_u32x2(
        0x8016_80E0, // banm_c::setRate
        platform::read_f32(crate::platform::rel(FLOAT_ZERO)),
        island.chr_anim_addr(),
        0,
    );
}

/// Restores the animation rates saved by [`da_wm_island_stop_anims`].
///
/// # Original
/// - `0x80766D20` (208 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the rate of the same animations as [`da_wm_island_stop_anims`] stopped.
///
/// # Safety
/// `actor` must be live with those animations created.
///
/// # Confidence
/// high - the dispatch and the calls are literal.
pub unsafe fn da_wm_island_resume_anims(actor: usize) {
    let island = DaWmIsland::at(actor);
    match island.island_index() {
        1 | 5 | 6 | 8 => {
            call_f32_u32x2(0x8016_7B40, island.saved_tex_srt_rate(), island.tex_srt_anim_addr(), 0);
        }
        7 => {
            call_f32_u32x2(0x8016_6310, island.saved_mat_clr_rate(), island.mat_clr_anim_addr(), 0);
        }
        _ => {}
    }
    call_f32_u32x2(0x8016_80E0, island.saved_chr_rate(), island.chr_anim_addr(), 0);
}

/// Once per frame: freezes or thaws the animations with the global gate, and
/// turns the island according to `yaw_mode`.
///
/// # Original
/// - `0x80766DF0` (304 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// While `0x80600510` (role unknown) returns non-zero the animations stay
/// frozen. Otherwise updates `yaw_mode`, `yaw_return_step` and the yaw.
///
/// # Safety
/// `actor` must be live.
///
/// # Confidence
/// high - the gate, the modes and the stores are literal.
pub unsafe fn da_wm_island_update_motion(actor: usize) {
    let island = DaWmIsland::at(actor);
    if call0_ret(crate::platform::rel(0x8060_0510)) == 0 {
        if island.anims_frozen() {
            island.set_anims_frozen(false);
            crate::platform::in_frame(crate::platform::rel(0x8076_6D20u32), || da_wm_island_resume_anims(actor));
        }
        let mode = island.yaw_mode();
        if mode != YAW_STILL {
            let angle = island.as_d_base_actor().angle();
            let mut yaw = angle.y() as i32;
            match mode {
                YAW_SPIN => {
                    yaw += island.yaw_speed() as i32;
                }
                YAW_PLAN_RETURN => {
                    island.set_yaw_mode(YAW_RETURN);
                    // `divw` by zero gives -1 for a negative dividend, 0 otherwise.
                    let step = yaw
                        .checked_div(island.yaw_return_frames())
                        .unwrap_or(if yaw < 0 { -1 } else { 0 }) as i16;
                    island.set_yaw_return_step((-step) as i16);
                }
                YAW_RETURN => {
                    let step = island.yaw_return_step() as i32;
                    if yaw < 0 {
                        yaw += step;
                        if yaw >= 0 {
                            yaw = 0;
                            island.set_yaw_mode(YAW_STILL);
                        }
                    } else {
                        yaw += step;
                        if yaw < 1 {
                            yaw = 0;
                            island.set_yaw_mode(YAW_STILL);
                        }
                    }
                }
                _ => {}
            }
            // The original stores all three angle halfwords, x and z unchanged.
            angle.set_x(angle.x());
            angle.set_y(yaw as i16);
            angle.set_z(angle.z());
        }
    } else if !island.anims_frozen() {
        island.set_anims_frozen(true);
        crate::platform::in_frame(crate::platform::rel(0x8076_6BE0u32), || da_wm_island_stop_anims(actor));
    }
}

/// Places and draws the island for this frame.
///
/// Two circle offsets (the horizontal sway and the vertical bob) are added to
/// the actor position, the model is scaled by its depth, the lift accumulates
/// toward its limit, and the model matrix is rebuilt with the actor's angles.
///
/// # Original
/// - `0x80766F20` (888 bytes), `d_basesNP`; no community name.
///
/// # Arguments
/// * `actor` - the island actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `unk_294`, `draw_scale`, `draw_pos`, `lift`, the actor matrix and
/// the model's scale and matrix.
///
/// # Safety
/// `actor` must be live with its model created.
///
/// # Confidence
/// medium - stores and calls are literal; the field roles come from this use.
pub unsafe fn da_wm_island_calc_model(actor: usize) {
    let island = DaWmIsland::at(actor);
    let base = island.as_d_base_actor();
    let offset = island.offset();
    let angle = base.angle();
    let angle_x = angle.x() as u16;
    let angle_y = angle.y() as u16;
    let angle_z = angle.z() as u16;

    let mut sway = crate::platform::GuestLocal::new([0f32; 3]);
    crate::platform::in_frame(crate::platform::rel(0x8076_69B0u32), || da_wm_island_calc_sway_offset(
        island.sway_radius(),
        actor,
        sway.as_mut_ptr() as usize,
        (island.sway_angle() as i32 + island.sway_angle_offset() as i32) as i16,
    ));

    let mut bob = crate::platform::GuestLocal::new([0f32; 3]);
    crate::platform::in_frame(crate::platform::rel(0x8076_6A70u32), || da_wm_island_calc_bob_offset(
        sway[2],
        actor,
        bob.as_mut_ptr() as usize,
        island.bob_angle(),
    ));

    let base_y = offset.y() + base.pos().y();
    let base_z = offset.z() + base.pos().z();

    let mut x;
    let mut y = base_y + bob[1];
    let mut z = base_z + bob[2];

    island.set_unk_294(z);
    if island.island_index() == ISLAND_WORLD9 {
        island.set_unk_294(platform::read_f32(crate::platform::rel(FLOAT_ZERO)));
    }

    let depth_scale = da_wm_island_calc_depth_scale(actor);
    let factor = island.scale_factor();
    let actor_scale = base.scale();
    let scaled = |axis: f32| {
        let depth = platform::fmuls(axis as f64, depth_scale as f64);
        platform::fmuls(depth as f64, factor as f64)
    };
    let mut scale = crate::platform::GuestLocal::new([
        scaled(actor_scale.x()),
        scaled(actor_scale.y()),
        scaled(actor_scale.z()),
    ]);
    abi_call2!(0x8016_A150, island.model_addr(), scale.as_mut_ptr() as u32); // scnLeaf_c::setScale
    let draw_scale = island.draw_scale();
    draw_scale.set_x(scale[0]);
    draw_scale.set_y(scale[1]);
    draw_scale.set_z(scale[2]);

    let ratio = crate::platform::in_frame(crate::platform::rel(0x8076_6B70u32), || da_wm_island_calc_x_ratio(
        // `fadds f1,f2,f1` (offset.y + bob) then `fadds f1,f0,f1` (sway.y + that).
        sway[1] + (offset.y() + bob[1]),
        actor,
    ));
    if island.island_index() == ISLAND_WORLD9 {
        x = offset.x() + base.pos().x();
        z = offset.z() + base.pos().z();
        y = offset.y() + base.pos().y() + island.unk_2a4();
    } else {
        x = base.pos().x() + ratio * (sway[0] + (offset.x() + bob[0]));
    }

    let limit = island.lift_limit();
    if limit != platform::read_f32(crate::platform::rel(FLOAT_ZERO)) {
        let lift = island.lift() + island.lift_speed();
        island.set_lift(lift);
        if platform::read_f32(crate::platform::rel(FLOAT_ZERO)) <= limit {
            if lift > limit {
                island.set_lift(limit);
            }
        } else if lift < limit {
            island.set_lift(limit);
        }
        y += island.lift();
    }
    y += island.unk_2c0();
    if island.draw_in_front() {
        z += platform::read_f32(crate::platform::rel(FLOAT_FRONT_Z));
    }

    let matrix = base.matrix_addr();
    call_f32x3_u32(0x801C_0BD0, x, y, z, matrix); // PSMTXTrans
    let draw_pos = island.draw_pos();
    draw_pos.set_x(x);
    draw_pos.set_y(y);
    draw_pos.set_z(z);

    let mut angle_slot = crate::platform::GuestLocal::new([angle_x]);
    abi_call2!(0x8016_ECB0, matrix, angle_slot.as_mut_ptr() as u32); // mMtx_c::XrotM
    *angle_slot = [angle_y];
    abi_call2!(0x8016_EDD0, matrix, angle_slot.as_mut_ptr() as u32); // mMtx_c::YrotM
    *angle_slot = [angle_z];
    abi_call2!(0x8016_EEF0, matrix, angle_slot.as_mut_ptr() as u32); // mMtx_c::ZrotM
    abi_call2!(0x8016_A170, island.model_addr(), matrix); // scnLeaf_c::setLocalMtx
    abi_call2!(0x8016_A1A0, island.model_addr(), 0); // scnLeaf_c::calc
}
