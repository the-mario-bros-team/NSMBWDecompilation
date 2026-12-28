//! `daWmItem_c`: the item that sits on the world map (mushroom, fire flower,
//! propeller, ice flower, penguin suit, star, ...), 7 functions.
//!
//! Start at [`da_wm_item_create`] (the actor's `create`); the layout is
//! [`DaWmItem`] (`layouts/worldmap/daWmItem_c.json`). The actor derives from
//! `dBaseActor_c` directly. Its `execute` (`0x80767440`), `doDelete`
//! (`0x80767590`) and two draw methods (`0x807674B0`, `0x80767520`, vtable
//! `0x80815DB8`) have no Rust body yet.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below. Engine callees are named from the symbol map.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::RecDaWmItemCtorTexPat;
use crate::game::layouts::{RecDaWmItemCtorActor};
use crate::game::layouts::DaWmItem;

/// `daWmItem_c`'s vtable.
const VTABLE: u32 = 0x8081_5DB8;
/// `item_type` 0: the Super Mushroom (`I_kinoko`).
const ITEM_KINOKO: i32 = 0;
/// `item_type` 5: the star (`I_star`), the only tinted one.
const ITEM_STAR: i32 = 5;

/// Table of model names (`I_kinoko`, `I_fireflower`, ...), indexed by `item_type`.
const MODEL_NAMES: usize = 0x8081_5C98;
/// Table of model resource names passed to `ResFile::GetResMdl`.
const MDL_NAMES: usize = 0x8081_5CC8;
/// Table of shadow-model names (`SI_kinoko`, `SI_firefower`, ...).
const ANIM_ARCHIVE_NAMES: usize = 0x8081_5D38;
/// Table of clip names (`stok_wait`, `stok_wait2`), indexed by `anim_request`.
const CLIP_NAMES: usize = 0x8081_5DB0;

/// `0.0f`; also the x and z of the start position.
const FLOAT_ZERO: usize = 0x807C_EF98;
/// `1000.0f`: the y of the start position.
const FLOAT_START_Y: usize = 0x807C_EF9C;
/// `1.0f`.
const FLOAT_ONE: usize = 0x807C_EFA0;
/// `0.65f`: the star's scale tint.
const FLOAT_STAR_SCALE: usize = 0x807C_EFA4;
/// `2.0f`: the star's texture animation frame.
const FLOAT_STAR_FRAME: usize = 0x807C_EFA8;
/// `3.2f`: the model scale.
const FLOAT_MODEL_SCALE: usize = 0x807C_EFAC;
/// `-32.0f`: how far below the position the model is drawn, times `scale_rate.y`.
const FLOAT_Y_OFFSET: usize = 0x807C_EFB0;
/// `200.0f`: the draw depth of a `draw_in_front` item.
const FLOAT_FRONT_Z: usize = 0x807C_EFB4;

/// Constructs a map item: the engine members and the item type.
///
/// # Original
/// - `daWmItem_c::daWmItem_c` at `0x80767240` (192 bytes), `d_basesNP`.
///
/// # Arguments
/// * `actor` - storage for the `0x210`-byte actor.
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Calls the `dBaseActor_c` constructor, installs the vtable, constructs the
/// heap allocator, model, animation and allocator members, and takes
/// `item_type` from the low nibble of the spawn parameter.
///
/// # Safety
/// `actor` must be writable storage for the object.
///
/// # Confidence
/// high - every vtable, offset and callee address is literal.
pub unsafe fn da_wm_item_ctor(actor: usize) -> usize {
    let item = DaWmItem::at(actor);
    abi_call1!(0x8006_C6D0, actor); // dBaseActor_c::dBaseActor_c
    platform::write_u32(actor + DaWmItem::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(0x8006_9020, item.heap_allocator_addr()); // dHeapAllocator_c ctor
    abi_call1!(0x8016_9CD0, item.model_addr()); // m3d::mdl_c ctor
    abi_call1!(0x8016_8D10, item.chr_anim_addr()); // m3d::fanm_c ctor
    RecDaWmItemCtorActor::at(actor).set_unk_1bc(0); // model_res
    platform::write_u32(item.chr_anim_addr() as usize, crate::platform::rel(0x807E_3E98));
    item.set_anim_res(0);
    item.set_tex_pat_res(0);
    // The texture animation's constructor is inlined here: base vtable, the
    // cleared members, the allocator at +0x0C, then the derived vtable.
    let tex_pat = item.tex_pat_anim_addr() as usize;
    platform::write_u32(tex_pat, 0x8032_95D8);
    RecDaWmItemCtorTexPat::at(tex_pat).set_unk_4(0);
    RecDaWmItemCtorTexPat::at(tex_pat).set_unk_8(0);
    abi_call1!(0x8016_A5E0, tex_pat + 0x0C); // mAllocator_c ctor
    platform::write_u32(tex_pat, 0x8032_9548);
    RecDaWmItemCtorTexPat::at(tex_pat).set_unk_28(0);
    item.set_unk_208(false);
    item.set_item_type((item.as_d_base_actor().as_d_base().as_f_base().params() & 0xF) as i32);
    actor
}

/// Destroys a map item, freeing its storage when asked.
///
/// # Original
/// - `daWmItem_c`'s destructor at `0x80767300` (144 bytes), `d_basesNP`.
///
/// # Arguments
/// * `actor` - the actor, or `0`.
/// * `free` - positive to release the storage (`operator delete`).
///
/// # Returns
/// `actor`.
///
/// # Side effects
/// Destroys the texture animation, model animation, model, heap allocator and
/// the `dBaseActor_c` base, in that order.
///
/// # Safety
/// `actor` must be a live actor when non-zero.
///
/// # Confidence
/// high - the null guard, the five releases and the free gate are literal.
pub unsafe fn da_wm_item_dtor(actor: usize, free: i32) -> usize {
    if actor != 0 {
        let item = DaWmItem::at(actor);
        abi_call2!(0x8016_6A70, item.tex_pat_anim_addr(), 0xFFFF_FFFF); // ~anmTexPat_c
        if item.chr_anim_addr() != 0 {
            abi_call2!(0x8016_8D80, item.chr_anim_addr(), 0); // ~fanm_c
        }
        abi_call2!(0x8016_9D20, item.model_addr(), 0xFFFF_FFFF); // ~mdl_c
        abi_call2!(0x8006_9060, item.heap_allocator_addr(), 0xFFFF_FFFF); // ~dHeapAllocator_c
        abi_call2!(0x8006_C7F0, actor, 0); // ~dBaseActor_c
        if free > 0 {
            abi_call1!(0x8016_2920, actor); // fBase_c::operator delete
        }
    }
    actor
}

/// The actor's `create`: places it, loads its model and arms its flags.
///
/// # Original
/// - `daWmItem_c::create` at `0x80767390` (164 bytes), vtable slot 0.
///
/// # Arguments
/// * `actor` - the actor built by [`da_wm_item_ctor`].
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Sets the position to `(0, 1000, 0)`, the scale rate to 1, loads the model
/// ([`da_wm_item_create_model`]), pre-tints a star's scale, and sets the state flags and
/// clip ids.
///
/// # Safety
/// `actor` must be live and the model resources loadable.
///
/// # Confidence
/// high - every constant, store and call is literal.
pub unsafe fn da_wm_item_create(actor: usize) -> u32 {
    let item = DaWmItem::at(actor);
    let pos = item.as_d_base_actor().pos();
    pos.set_x(platform::read_f32(crate::platform::rel(FLOAT_ZERO)));
    pos.set_y(platform::read_f32(crate::platform::rel(FLOAT_START_Y)));
    pos.set_z(platform::read_f32(crate::platform::rel(FLOAT_ZERO)));
    let rate = item.scale_rate();
    rate.set_x(platform::read_f32(crate::platform::rel(FLOAT_ONE)));
    rate.set_y(platform::read_f32(crate::platform::rel(FLOAT_ONE)));
    rate.set_z(platform::read_f32(crate::platform::rel(FLOAT_ONE)));
    crate::platform::in_frame(crate::platform::rel(0x8076_75A0u32), || da_wm_item_create_model(actor));
    if item.item_type() == ITEM_STAR {
        let tint = platform::read_f32(crate::platform::rel(FLOAT_STAR_SCALE));
        let scale = item.as_d_base_actor().scale();
        scale.set_x(tint);
        scale.set_y(tint);
        scale.set_z(tint);
    }
    item.set_unk_208(true);
    item.set_unk_209(false);
    item.set_draw_pending(false);
    item.set_draw_in_front(false);
    item.set_anim_id(2);
    item.set_anim_request(2);
    1
}

/// Loads the item's model, clip and (mushroom and star) texture animation.
///
/// The model archive path is `g3d/` + the name from [`MODEL_NAMES`] + `.brres`.
///
/// # Original
/// - `0x807675A0` (664 bytes), `d_basesNP`; no community name.
/// - The `_savegpr_27` / `_restgpr_27` prologue and epilogue calls are not
///   modelled.
///
/// # Arguments
/// - `actor`: the item actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the frame heap, loads the resources, creates and attaches the model
/// and animations, and shrinks the heap.
///
/// # Safety
/// `actor` must be live and the resources must exist.
///
/// # Confidence
/// medium - the tables and calls are literal; the 100-byte path buffer is
/// rebuilt from `0x800046B4` (`memset`) and three `0x802E1A68` appends.
pub unsafe fn da_wm_item_create_model(actor: usize) {
    let item = DaWmItem::at(actor);
    let item_type = item.item_type();
    let kind = item_type as usize;
    let allocator = item.heap_allocator_addr();
    let model = item.model_addr();

    // dHeapAllocator_c::createFrmHeap(-1, game heap, 0, 0x20)
    abi_call5!(
        0x8006_90C0,
        allocator,
        0xFFFF_FFFF,
        platform::read_u32(0x8037_7C48),
        0,
        0x20
    );
    let mut path = crate::platform::GuestLocal::new([0u8; 100]);
    abi_call3!(0x8000_46B4, path.as_mut_ptr() as u32, 0, 100); // memset
    abi_call3!(0x802E_1A68, path.as_mut_ptr() as u32, crate::platform::rel(0x8081_5D54u32), 99); // "g3d/"
    abi_call3!(
        0x802E_1A68,
        path.as_mut_ptr() as u32,
        platform::read_u32(crate::platform::rel(MODEL_NAMES) + kind * 4),
        99
    );
    abi_call3!(0x802E_1A68, path.as_mut_ptr() as u32, crate::platform::rel(0x8081_5D5Cu32), 99); // ".brres"

    // dRes_c::getRes on the resource manager's `dRes_c` member (+4).
    item.set_model_res(abi_call3!(
        0x800D_F180,
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(crate::platform::rel(MODEL_NAMES) + kind * 4),
        path.as_mut_ptr() as u32
    ));

    let res_mdl = abi_call2!(
        0x8023_9E30, // ResFile::GetResMdl
        // observed 0x80767664: `addi r3,r29,444`, the member itself.
        actor + DaWmItem::OFFSET_MODEL_RES,
        platform::read_u32(crate::platform::rel(MDL_NAMES) + kind * 4)
    );
    let mut model_holder = crate::platform::GuestLocal::new([res_mdl]);
    // The buffer-option word passed to mdl_c::create: larger for the two item
    // types that also get a texture animation.
    let buffer_option = if item_type == ITEM_KINOKO || item_type == ITEM_STAR { 0x23 } else { 0x20 };
    abi_call6!(
        0x8016_9D90, // m3d::mdl_c::create
        model,
        model_holder.as_mut_ptr() as u32,
        allocator,
        buffer_option,
        1,
        0
    );

    item.set_anim_res(abi_call3!(
        0x800D_F180, // dRes_c::getRes
        platform::read_u32(0x8042_A038) + 4,
        platform::read_u32(crate::platform::rel(ANIM_ARCHIVE_NAMES) + kind * 4),
        crate::platform::rel(0x8081_5D68u32) // "g3d/model.brres"
    ));
    let clip = abi_call2!(
        0x8023_A0B0, // ResFile::GetResAnmChr
        actor + DaWmItem::OFFSET_ANIM_RES,
        crate::platform::rel(0x8081_5D78u32) // "stok_wait"
    );
    let mut clip_holder = crate::platform::GuestLocal::new([clip]);
    abi_call5!(
        0x8016_50D0, // m3d::anmChr_c::create
        item.chr_anim_addr(),
        model_holder.as_mut_ptr() as u32,
        clip_holder.as_mut_ptr() as u32,
        allocator,
        0
    );
    abi_call4!(
        0x8016_51F0, // m3d::anmChr_c::setAnm
        item.chr_anim_addr(),
        model,
        clip_holder.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80, // m3d::mdl_c::setAnm
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        model,
        item.chr_anim_addr(),
    );

    if item_type == ITEM_KINOKO || item_type == ITEM_STAR {
        let res_tex_pat = abi_call2!(
            0x8023_A200, // ResFile::GetResAnmTexPat
            actor + DaWmItem::OFFSET_MODEL_RES,
            crate::platform::rel(0x8081_5D88u32) // "I_kinoko_switch"
        );
        item.set_tex_pat_res(res_tex_pat);
        let mut tex_pat_holder = crate::platform::GuestLocal::new([res_tex_pat]);
        abi_call6!(
            0x8016_6830, // m3d::anmTexPat_c::create
            item.tex_pat_anim_addr(),
            model_holder.as_mut_ptr() as u32,
            tex_pat_holder.as_mut_ptr() as u32,
            allocator,
            0,
            1
        );
        let frame = if item_type == ITEM_STAR {
            platform::read_f32(crate::platform::rel(FLOAT_STAR_FRAME))
        } else {
            platform::read_f32(crate::platform::rel(FLOAT_ZERO))
        };
        abi_call5!(
            0x8016_6BD0, // m3d::anmTexPat_c::setAnm
            item.tex_pat_anim_addr(),
            model,
            tex_pat_holder.as_mut_ptr() as u32,
            0,
            1
        );
        // mdl_c vtable +0x18: attach the animation to the model.
        vmethod1(model as usize, 0x18, item.tex_pat_anim_addr());
        call_f32_u32x2(0x8016_6EF0, frame, item.tex_pat_anim_addr(), 0); // setFrame
        call_f32_u32x2(
            0x8016_6F10, // setRate
            platform::read_f32(crate::platform::rel(FLOAT_ZERO)),
            item.tex_pat_anim_addr(),
            0,
        );
    }

    abi_call2!(0x800B_43D0, model, 1);
    abi_call1!(0x8006_90E0, allocator); // adjustFrmHeap
}

/// Switches the model to the requested clip if it is not already playing it.
///
/// # Original
/// - `0x80767840` (128 bytes), called by `execute` (`0x80767440`).
///
/// # Arguments
/// - `actor`: the item actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Copies `anim_request` into `anim_id`, looks the clip up in the animation
/// archive and restarts the model animation at rate 1.
///
/// # Safety
/// `actor` must be live with its resources loaded.
///
/// # Confidence
/// high - every load, store and call is literal.
pub unsafe fn da_wm_item_update_anim(actor: usize) {
    let item = DaWmItem::at(actor);
    let request = item.anim_request();
    if item.anim_id() == request {
        return;
    }
    item.set_anim_id(request);
    let clip = abi_call2!(
        0x8023_A0B0, // ResFile::GetResAnmChr
        actor + DaWmItem::OFFSET_ANIM_RES,
        platform::read_u32(crate::platform::rel(CLIP_NAMES) + (request as usize) * 4)
    );
    let mut clip_holder = crate::platform::GuestLocal::new([clip]);
    abi_call4!(
        0x8016_51F0, // m3d::anmChr_c::setAnm
        item.chr_anim_addr(),
        item.model_addr(),
        clip_holder.as_mut_ptr() as u32,
        0
    );
    call_f32_u32x2(
        0x8016_9F80, // m3d::mdl_c::setAnm
        platform::read_f32(crate::platform::rel(FLOAT_ONE)),
        item.model_addr(),
        item.chr_anim_addr(),
    );
}

/// Rebuilds the model's scale and transform before a draw.
///
/// # Original
/// - `daWmItem_c::updateVisiblity` (the symbol's spelling) at `0x807678C0`.
///
/// # Arguments
/// - `actor`: the item actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets the actor scale to 3.2 (times 0.65 for a star) times `scale_rate`,
/// builds the translation matrix at the position (moved down by 32 times the y
/// rate, depth 200 when drawn in front) and recalculates the model.
///
/// # Safety
/// `actor` must be live with its model created.
///
/// # Confidence
/// high - every constant, store and call is literal.
pub unsafe fn da_wm_item_update_visiblity(actor: usize) {
    let item = DaWmItem::at(actor);
    let scale = item.as_d_base_actor().scale();
    let rate = item.scale_rate();
    let base = platform::read_f32(crate::platform::rel(FLOAT_MODEL_SCALE));
    scale.set_x(base);
    scale.set_y(base);
    scale.set_z(base);
    if item.item_type() == ITEM_STAR {
        let tinted = base * platform::read_f32(crate::platform::rel(FLOAT_STAR_SCALE));
        scale.set_x(tinted);
        scale.set_y(tinted);
        scale.set_z(tinted);
    }
    scale.set_x(scale.x() * rate.x());
    scale.set_y(scale.y() * rate.y());
    scale.set_z(scale.z() * rate.z());
    abi_call2!(0x8016_A150, item.model_addr(), scale.addr); // scnLeaf_c::setScale

    let pos = item.as_d_base_actor().pos();
    let matrix = item.as_d_base_actor().matrix_addr();
    let mut z = pos.z();
    if item.draw_in_front() {
        z = platform::read_f32(crate::platform::rel(FLOAT_FRONT_Z));
    }
    call_f32x3_u32(
        0x801C_0BD0, // PSMTXTrans
        pos.x(),
        pos.y() + platform::read_f32(crate::platform::rel(FLOAT_Y_OFFSET)) * rate.y(),
        z,
        matrix,
    );
    abi_call2!(0x8016_A170, item.model_addr(), matrix); // scnLeaf_c::setLocalMtx
    abi_call2!(0x8016_A1A0, item.model_addr(), 0); // scnLeaf_c::calc
}


/// The profile's factory: allocates and constructs a map item.
///
/// # Original
/// - `daWmItem_c_classInit` at `0x80767210` (48 bytes).
///
/// # Returns
/// The new actor, or `0` if the allocation failed.
///
/// # Side effects
/// `fBase_c::operator new` of `0x210` bytes, then [`da_wm_item_ctor`].
///
/// # Safety
/// Must run inside the game's actor creation.
///
/// # Confidence
/// high - the size and both calls are literal.
pub unsafe fn da_wm_item_class_init() -> usize {
    let object = abi_call1!(0x8016_28C0, DaWmItem::SIZE) as usize; // fBase_c::operator new
    if object != 0 {
        crate::platform::in_frame(crate::platform::rel(0x8076_7240u32), || da_wm_item_ctor(object));
    }
    object // r3: the new actor (the constructor returns it), or 0
}
