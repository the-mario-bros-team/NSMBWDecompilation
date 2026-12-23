//! `dScMovie_c`: 8 functions.
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::{DScMovie, DScene};
use crate::game::layouts::{UirScMovieSound};
use crate::game::layouts::{UirScMovieScene};


/// Constructs the movie-scene screen in place.
///
/// # Original
/// - Ghidra: `FUN_807b4de0` at `0x807b4de0` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4de0_FUN_807b4de0.c`
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800E19B0`, installs vtable `0x8081FC90` at
/// `+0x60`, registers the eight-entry parameter table `0x8081FB00` at `+0x74`,
/// publishes `+0x7C` in `0x8042A008`, builds the `0xCC` member with
/// `0x80197300`, replaces its vtable with `0x8081FD40`/`0x8081FCE0`, builds the
/// four-entry, seven-slot callback array at `+0x130` with `0x802DC9A0`, calls
/// `0x80275570`, writes `7`/`1` at `+0x120`/`+0x124`, publishes the object in
/// `0x8042A1B8` and stores `actor + 0x74` at `+0x70`.
///
/// # Safety
/// `actor` must point to at least `0x138` writable bytes and the NW4R/resource
/// managers must be initialised.
///
/// # Confidence
/// medium - every store and call argument is literal; the class identity is
/// `// unknown:` (the nearest strings are `Env_movie` and `MovieScene` in
/// [`start_movie_scene_807b5c60`], which calls this constructor's neighbours), and the meaning
/// of `0x802DC9A0` (callback-array builder) is `// inferred:`.
pub unsafe fn sc_movie_construct(actor: usize) -> usize {
    let movie = DScMovie::at(actor);
    let scene_base = DScene::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(0x800E_19B0, actor);
    platform::write_u32(actor + DScene::OFFSET_VPTR, crate::platform::rel(0x8081_FC90));
    abi_call3!(0x8015_F600, actor + 0x74, crate::platform::rel(0x8081_FB00u32), 8);
    platform::write_u32(0x8042_A008, (actor + 0x7C) as u32);

    let sound = platform::read_u32(0x8042_A488) as usize;
    let sound_fields = UirScMovieSound::at(sound);
    abi_call3!(
        0x8019_7300,
        actor + 0xCC,
        1,
        sound_fields.unk_5bc()
    );
    movie.set_unk_cc(crate::platform::rel(0x8081_FD40));
    abi_call5!(
        0x802D_C9A0,
        actor + 0x130,
        crate::platform::rel(0x807B_4ED0u32),
        crate::platform::rel(0x807B_4EE0u32),
        4,
        7
    );
    abi_call3!(0x8027_5570, actor + 0xCC, 0, 5);
    movie.set_unk_120(7);
    movie.set_unk_124(1);
    movie.set_unk_cc(crate::platform::rel(0x8081_FCE0));
    platform::write_u32(0x8042_A1B8, actor as u32);
    scene_base.set_unk_70((actor + 0x74) as u32);
    actor
}


/// Destroys the movie-scene screen object.
///
/// # Original
/// - Ghidra: `FUN_807b4ee0` at `0x807b4ee0` (88 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4ee0_FUN_807b4ee0.c`
///
/// # Arguments
/// * `obj` - the object built by [`sc_movie_construct`], or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `obj` unchanged.
///
/// # Side effects
/// When `obj != 0`, calls `0x8027A200` (the object's own teardown) and, when
/// `free > 0`, `0x802B9280(obj)`.
///
/// # Safety
/// `obj` must be null or a live [`sc_movie_construct`] object.
///
/// # Confidence
/// high - the guard, the unconditional teardown and the free are literal.
pub unsafe fn destroy_sc_movie_screen_807b4ee0(obj: usize, free: i32) -> usize {
    if obj != 0 {
        platform::call1(0x8027_A200, obj as u32);
        if free > 0 {
            abi_call1!(0x802B_9280, obj);
        }
    }
    obj
}

// ---------------------------------------------------------------------------
// World-select map screen (0x807B5BF0..0x807BF560)
//
// The screen owns nine pane pointers at `+0x248` (stride 4, count at `+0x294`)
// and one per-world object at `+0x268`. The state machine talks to its
// interface object at `+0x20C` (vtable slot `+0x18` takes a state
// descriptor) and to the NW4R layout at `+0x74`.
// ---------------------------------------------------------------------------

/// Submits the world-select material record and runs the screen continuation
/// `0x807B5C60`.
///
/// # Original
/// - Ghidra: `FUN_807b5bf0` at `0x807b5bf0` (84 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b5bf0_FUN_807b5bf0.c`
///
/// # Arguments
/// * `screen` - world-select screen object; the material resource comes from
///   the global pointer at `0x8042AE10`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Registers the six-word material key `(0x24, 8, 2, 1, 0)` through
/// `0x80007610` (`render::geometry::d3d_create_light_mgr`) and then tail-runs
/// `0x807B5C60(screen, 0)`.
///
/// # Safety
/// The render resource at `0x8042AE10` and `screen` must both be live.
///
/// # Confidence
/// medium - the call, the six key words and the continuation are literal; the
/// meaning of the key words is `// inferred:` from the material helper.
pub unsafe fn call_80007610_then_807b5c60_807b5bf0(screen: usize) {
    // inferred: (resource, 0x24, 8, 2, 1, 0) is a named-material key.
    abi_call6!(0x8000_7610, platform::read_u32(0x8042_AE10), 0x24, 8, 2, 1, 0);
    abi_call2!(crate::platform::rel(0x807B_5C60), screen, 0);
}

/// Forwards `r4` to `0x801648B0`, ignoring `r3`.
///
/// # Original
/// - Ghidra: `FUN_807b5c50` at `0x807B5C50` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b5c50_FUN_807b5c50.c`
///
/// # Arguments
/// * `_this` - ignored first argument.
/// * `value` - copied into `r3` by `mr r3,r4`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// The callee's effects.
///
/// # Safety
/// `value` must be valid for `0x801648B0`.
///
/// # Confidence
/// high - `mr r3,r4` and the tail `b` are literal; this is one of seven
/// identical forwarders.
pub unsafe fn forward_to_release_table_entry_807b5c50(_this: usize, value: u32) -> u32 {
    abi_call1!(0x8016_48B0, value)
}

/// Loads `MovieScene` from `scene/scene.brres` and starts the movie scene.
///
/// # Original
/// - Ghidra: `FUN_807b5c60` at `0x807B5C60` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b5c60_FUN_807b5c60.c`
/// - Raw words: `bl 0x802DCD74`/`0x802DCDC0` (dropped); `mr r27,r3`/`mr r28,r4`;
///   `bl 0x80164B70` + `bl 0x80164B80` on `r28`;
///   `bl 0x800DF180(r30+4,"Env_movie","scene/scene.brres")`;
///   `bl 0x8023A2E0(&file,"MovieScene")`; `bl 0x802426D0(&a,&b)`;
///   `lfs f1,0x7E8(0x807D)` + `bl 0x802C8840`; `bl 0x807B5D20(r27,r28)`.
///
/// # Arguments
/// * `this` - incoming `r3`; forwarded unchanged to `0x807B5D20`.
/// * `index` - incoming `r4`; used by both `0x80164B70`/`0x80164B80` and the
///   trailing `0x807B5D20`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Resolves the `MovieScene` resource into a local pair, starts the movie
/// animation through `0x802C8840(0.0, holder, &entry, -1, 3)` and then runs
/// `0x807B5D20`.
///
/// # Safety
/// The `Env_movie` archive group must be present and the movie scene live.
///
/// # Confidence
/// high - every string, both `0x80164B70`/`0x80164B80` calls, the `-1`/`3`
/// arguments and the trailing call are literal; `0x807D07E8` is `0.0f32`.
pub unsafe fn start_movie_scene_807b5c60(this: usize, index: u32) {
    let archive = platform::read_u32(0x8042_A038) as usize;
    let holder = abi_call1!(0x8016_4B70, index) as usize;
    abi_call1!(0x8016_4B80, index);
    let mut file = crate::platform::GuestLocal::new( [abi_call3!(
        0x800D_F180,
        archive + 4,
        crate::platform::rel(0x8081_FBE0u32),
        crate::platform::rel(0x8081_FBCCu32)
    )]);
    let handle = abi_call2!(0x8023_A2E0, file.as_mut_ptr() as u32, crate::platform::rel(0x8081_FBECu32));
    let mut first = crate::platform::GuestLocal::new( handle);
    let mut second = crate::platform::GuestLocal::new( handle);
    abi_call2!(
        0x8024_26D0,
        (first.as_mut_ptr() as *mut u32) as u32,
        (second.as_mut_ptr() as *mut u32) as u32
    );
    // unknown: 0x802C8840 starts one scene animation; f1 carries the rate.
    call_f32_u32x4(
        0x802C_8840,
        platform::read_f32(crate::platform::rel(0x807D_07E8)),
        holder as u32,
        (first.as_ptr() as *const u32) as u32,
        0xFFFF_FFFF,
        3,
    );
    abi_call2!(crate::platform::rel(0x807B_5D20), this, index);
}

/// Loads the demo movie's light, light-map and fog files for the current mode.
///
/// `[this+0x198]` equal to `2` or `3` selects the `..._end` variants, otherwise
/// the looping `demomovie` variants are used. Each name is copied into a stack
/// buffer (`0x802E17DC`), resolved through `0x800DF180(archive+4,"Env_movie",
/// name)` and handed to the movie scene: light to `0x807AC270`, the light-map
/// to the object at `[scene+0x14]` via `0x807AC260`, and the fog string to the
/// `0x80164B80` result via `0x807AC280`.
///
/// # Original
/// - Ghidra: `FUN_807b5d20` at `0x807B5D20` (268 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b5d20_FUN_807b5d20.c`
/// - Raw words: `bl 0x802DCD74` (save helper, dropped); `lwz r3,0x198(r3)`;
///   `addi r0,r3,-2` + `cmpli 1`; `addi r28,r31,1344` default fog; the two
///   `bl 0x802E17DC` copies; `lwz r30,-0x5FC8(0x8043)`; `bl 0x80164B70`;
///   three `bl 0x800DF180(...,"Env_movie",...)`; `bl 0x807AC270/260/280`;
///   `lwz r29,0x14(r29)`; `bl 0x80164B80`.
///
/// # Arguments
/// * `this` - movie-scene owner; the mode word is at `+0x198`.
/// * `index` - movie index forwarded to `0x80164B70`/`0x80164B80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills two stack buffers and rewrites the movie scene's light, light-map and
/// fog resources.
///
/// # Safety
/// The `Env_movie` archive group must be present and the scene live.
///
/// # Confidence
/// high - the mode test, the six string addresses (`0x8081FBE0` `"Env_movie"`,
/// `0x8081FBF8` `"fog/demomovie.bfog"`, `0x8081FC0C`/`0x8081FC28` the `_end`
/// light pair, `0x8081FC44` `"fog/demomovie_end.bfog"`, `0x8081FC5C`/
/// `0x8081FC74` the looping light pair) and the `+0x14` sub-object are
/// literal. The 64-byte buffer sizes are generous upper bounds; the longest
/// shipped name is 27 bytes. The export drops `param_2`; the raw `mr r27,r4`
/// and the two `mr r3,r27` prove the second argument is the movie index.
pub unsafe fn load_demo_movie_env_files_807b5d20(this: usize, index: u32) {
    let movie = DScMovie::at(this);
    let mut light = crate::platform::GuestLocal::new( [0u8; 64]);
    let mut light_map = crate::platform::GuestLocal::new( [0u8; 64]);

    let mode = movie.mode();
    let fog = if mode.wrapping_sub(2) < 2 {
        abi_call2!(0x802E_17DC, light.as_mut_ptr() as u32, crate::platform::rel(0x8081_FC0Cu32));
        abi_call2!(0x802E_17DC, light_map.as_mut_ptr() as u32, crate::platform::rel(0x8081_FC28u32));
        crate::platform::rel(0x8081_FC44u32)
    } else {
        abi_call2!(0x802E_17DC, light.as_mut_ptr() as u32, crate::platform::rel(0x8081_FC5Cu32));
        abi_call2!(0x802E_17DC, light_map.as_mut_ptr() as u32, crate::platform::rel(0x8081_FC74u32));
        crate::platform::rel(0x8081_FBF8u32)
    };

    let archive = platform::read_u32(0x8042_A038) as usize;
    let scene = abi_call1!(0x8016_4B70, index) as usize;
    let scene_fields = UirScMovieScene::at(scene);

    let handle = abi_call3!(
        0x800D_F180,
        archive + 4,
        crate::platform::rel(0x8081_FBE0u32),
        light.as_ptr() as u32
    );
    abi_call2!(crate::platform::rel(0x807A_C270), scene, handle);

    let sub = scene_fields.unk_14();
    let handle = abi_call3!(
        0x800D_F180,
        archive + 4,
        crate::platform::rel(0x8081_FBE0u32),
        light_map.as_ptr() as u32
    );
    abi_call2!(crate::platform::rel(0x807A_C260), sub, handle);

    let owner = abi_call1!(0x8016_4B80, index);
    let handle = abi_call3!(0x800D_F180, archive + 4, crate::platform::rel(0x8081_FBE0u32), fog);
    abi_call2!(crate::platform::rel(0x807A_C280), owner, handle);
}


/// Unmounts the archives and layers of the movie-scene screen.
///
/// # Original
/// - Ghidra: `FUN_807b4a10` at `0x807b4a10` (116 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4a10_FUN_807b4a10.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80164C10(0)`, `0x80164CD0(0)`, `0x80164D60(0)`, `0x802D2F80(0)`,
/// `0x80164E30`, `0x80164E40`, `0x80093F10(0, 1)`, `0x80093F10(0, 0)`,
/// `0x80093F10(0, 4)`, `0x800067A0` and `0x80164B90(0)` in that order.
///
/// # Safety
/// The main.dol archive, layer and camera managers must be initialised.
///
/// # Confidence
/// high - every call, argument and the order are literal.
pub unsafe fn draw_movie_scene_807b4a10() {
    abi_call1!(0x8016_4C10, 0);
    abi_call1!(0x8016_4CD0, 0);
    abi_call1!(0x8016_4D60, 0);
    abi_call1!(0x802D_2F80, 0);
    call0_ret(0x8016_4E30);
    call0_ret(0x8016_4E40);
    abi_call2!(0x8009_3F10, 0, 1);
    abi_call2!(0x8009_3F10, 0, 0);
    abi_call2!(0x8009_3F10, 0, 4);
    call0_ret(0x8000_67A0);
    abi_call1!(0x8016_4B90, 0);
}

/// Opens and sizes archive `0xD`.
///
/// # Original
/// - Ghidra: `FUN_807b4cd0` at `0x807b4cd0` (136 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b4cd0_FUN_807b4cd0.c`
///
/// # Arguments
/// None; the mount context is the global `0x8042A44C`.
///
/// # Returns
/// `1` when both probes succeed, otherwise `0`.
///
/// # Side effects
/// Calls `0x80092FD0(0xD, 0, context)` and `0x800930A0(0xD, 0, context)`; when
/// both are non-zero, passes them to `0x80093440(0xD, opened, sized)`.
///
/// # Safety
/// Archive `0xD` must be present in the main.dol mount context.
///
/// # Confidence
/// medium - the id, the short-circuit order and the success value are literal;
/// the probe roles are `// inferred:` from the identical triple in
/// [`sc_crsin_execute_state_effect_res_wait_proc`].
pub unsafe fn open_and_size_movie_archive_807b4cd0() -> u32 {
    let opened = abi_call3!(0x8009_2FD0, 0xD, 0, platform::read_u32(0x8042_A44C));
    if opened == 0 {
        return 0;
    }
    let sized = abi_call3!(0x8009_30A0, 0xD, 0, platform::read_u32(0x8042_A44C));
    if sized == 0 {
        return 0;
    }
    abi_call3!(0x8009_3440, 0xD, opened, sized);
    1
}
