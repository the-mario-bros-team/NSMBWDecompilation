//! `dScWMap_c`: the world-map scene, 26 functions.
//!
//! Start at [`d_sc_w_map_ctor`] (its first function). The fields are typed by the
//! [`DScWMap`] view of guest memory (`layouts/worldmap/dScWMap_c.json`); engine
//! calls are named in [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

pub use from_bases::*;

/// The functions that came from `src/game/bases.rs`.
mod from_bases {
    use crate::game::bases::*;
    use crate::game::layouts::RecLoadWorldRouteInfo807bac40Data;
    use crate::game::layouts::Obj8042A028;
    use crate::game::layouts::WmWordCell;
use crate::game::layouts::{DInfo, DScWMap, DScene, Rec807b9f40Scene, Rec807b9f40This, Rec807ba750Screen, Rec807ba810Manager, Rec807ba830Manager, Rec807ba850Manager, Rec807bab20Object, Rec807bab20Owner, Rec807bae90Token, Rec807baf50Object, RecWorldMapDrawFuncScreen, RetM3dGetLightMgr};
use crate::world_map::engine::*;

/// `"W%X/pointW%X.csv"`
const STR_WN_POINTWN_CSV: usize = 0x8082_0B90;
/// `"RouteInfo"`
const STR_ROUTEINFO: usize = 0x8082_0BA4;
/// `"W%X/pointW%Xa.csv"`
const STR_WN_POINTWN_A_CSV: usize = 0x8082_0BB0;
/// `"Env_world"`
const STR_ENV_WORLD: usize = 0x8082_0B18;
/// `"light/Layout3D.blight"`
const STR_LIGHT_LAYOUT3D_BLIGHT: usize = 0x8082_0B24;
/// `"light/Layout3D.blmap"`
const STR_LIGHT_LAYOUT3D_BLMAP: usize = 0x8082_0B3C;
/// `"fog/Layout3D.bfog"`
const STR_FOG_LAYOUT3D_BFOG: usize = 0x8082_0B54;
/// `"light/W%X.blight"`
const STR_LIGHT_WN_BLIGHT: usize = 0x8082_0AF0;
/// `"light/W%X.blmap"`
const STR_LIGHT_WN_BLMAP: usize = 0x8082_0B08;
/// `"scene/scene.brres"`
const STR_SCENE_SCENE_BRRES: usize = 0x8082_0B68;
/// `"MainSelect"`
const STR_MAINSELECT: usize = 0x8082_0B7C;
/// `"Stage"`
const STR_STAGE: usize = 0x8082_0B88;


/// Constructs the world-map manager in place and publishes it globally.
///
/// # Original
/// - Ghidra: `FUN_807b9e40` at `0x807b9e40` (108 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b9e40_FUN_807b9e40.c`
///
/// # Arguments
/// * `manager` - storage for the new object.
///
/// # Returns
/// `manager` unchanged.
///
/// # Side effects
/// Runs the base constructor `0x800E19B0`, writes class vtable `0x80820BC8` at
/// `+0x60`, builds the 13-entry array at `+0x74` through `0x8015F600`, stores
/// the manager at `+0x70`, and publishes it through the globals
/// `0x8042A234`/`0x8042A254`.
///
/// # Safety
/// `manager` must point to at least `0x74` writable bytes.
///
/// # Confidence
/// medium - every store and call is literal; the two `_DAT_` globals are
/// printed without a width, so `0x8042A254` is written as a byte (see
/// `src/game/profile.rs` for the same alias) and `0x8042A234` as a pointer
/// word (`// inferred:` from the value stored).
pub unsafe fn d_sc_w_map_ctor(manager: usize) -> usize {
    let scene = DScWMap::at(manager);
    let scene_base = DScene::at(manager);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(D_SCENE_CT, manager);
    platform::write_u32(manager + DScWMap::OFFSET_VPTR, crate::platform::rel(0x8082_0BC8));
    // unknown: 0x8015F600 builds the 13-entry array starting at `+0x74`.
    abi_call3!(FUNCTION_CHAIN_SETUP, manager + 0x74, crate::platform::rel(0x8082_0ABCu32), 0xD);
    // unknown: the export prints overlapping `_DAT_` aliases without a width.
    platform::write_u32(0x8042_A254, 0);
    platform::write_u32(0x8042_A234, manager as u32);
    scene_base.set_unk_70((manager + 0x74) as u32);
    manager
}

/// Runs the world-select material pass twice, once per sub-object selector.
///
/// # Original
/// - Ghidra: `FUN_807ba5d0` at `0x807ba5d0` (132 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba5d0_FUN_807ba5d0.c`
///
/// # Arguments
/// * `screen` - world-select screen object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Registers the material key `(0x24, 8, 2, 0, 0)` then `(0x24, 8, 2, 1, 1)`
/// through `0x80007610`, calling `0x807BA660(screen, selector)` after each.
///
/// # Safety
/// The render resource at `0x8042AE10` and `screen` must both be live.
///
/// # Confidence
/// medium - both calls and all key words are literal; the selector meaning is
/// `// inferred:` from the two-pass shape.
pub unsafe fn create_world_select_light_managers_807ba5d0(screen: usize) {
    let resource = platform::read_u32(0x8042_AE10);
    abi_call6!(D3D_CREATE_LIGHT_MGR, resource, 0x24, 8, 2, 0, 0);
    abi_call2!(crate::platform::rel(0x807B_A660), screen, 0);
    abi_call6!(D3D_CREATE_LIGHT_MGR, resource, 0x24, 8, 2, 1, 1);
    abi_call2!(crate::platform::rel(0x807B_A660), screen, 1);
}

/// Sets the door manager's attached flag at `+0x380`.
///
/// # Original
/// - Ghidra: `FUN_807ba810` at `0x807BA810` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba810_FUN_807ba810.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `1` to `[0x80429F7C] + 0x380`.
///
/// # Safety
/// `[0x80429F7C]` must hold the live door manager.
///
/// # Confidence
/// high - the cell, the offset and the value are literal.
pub unsafe fn set_field_380_807ba810() {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    Rec807ba810Manager::at(manager).set_unk_380(1);
}

/// Clears the door manager's attached flag at `+0x380`.
///
/// # Original
/// - Ghidra: `FUN_807ba830` at `0x807BA830` (20 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba830_FUN_807ba830.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0` to `[0x80429F7C] + 0x380`.
///
/// # Safety
/// `[0x80429F7C]` must hold the live door manager.
///
/// # Confidence
/// high - the cell, the offset and the value are literal.
pub unsafe fn set_field_380_807ba830() {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    Rec807ba830Manager::at(manager).set_unk_380(0);
}

/// Returns the door manager's attached flag at `+0x380`.
///
/// # Original
/// - Ghidra: `FUN_807ba850` at `0x807BA850` (16 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba850_FUN_807ba850.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte at `[0x80429F7C] + 0x380`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `[0x80429F7C]` must hold the live door manager.
///
/// # Confidence
/// high - the cell and the offset are literal.
pub unsafe fn get_field_380_0_807ba850() -> u8 {
    let manager = platform::read_u32(0x8042_9F7C) as usize;
    Rec807ba850Manager::at(manager).unk_380()
}

/// Reads the `RouteInfo` point files of one world and folds their tokens into
/// the per-world flag tables.
///
/// Formats `W%X/pointW%X.csv` from the 1-based world number, falls back to
/// `W%X/pointW%Xa.csv`, then walks `a`, `b`, `c`, ... while each letter file
/// exists. Every field before a `\n` is classified: kind-3 tokens increment a
/// counter, `W?W` records set bit `0x23`/mask `0x40`, and the token code from
/// `0x807BAE90` sets mask `2` at that index unless it is the "not a `W` token"
/// code `0x2A`.
///
/// # Original
/// - Ghidra: `FUN_807bac40` at `0x807BAC40` (584 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bac40_FUN_807bac40.c`
///
/// # Arguments
/// * `owner` - forwarded to `0x807BAE90` as its `r3`; that callee ignores it, so
///   it is a context pointer kept for signature compatibility.
/// * `world` - 0-based world index; the file name uses `world + 1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Bumps the per-world file counter at `0x803748A8`, sets bits in the
/// `0x803741F0` flag rows and writes the kind-3 count at `0x80374880`.
///
/// # Safety
/// `G_RES_MNG` must hold a live archive table, and `0x803741F0`/`0x80374880`/
/// `0x803748A8` (both `main.dol` BSS) must be writable.
///
/// # Confidence
/// medium - all 146 words decode and every table, string and gate is read;
/// medium because four callees are address-only (`0x800F9970`, `0x801026D0`,
/// `0x80102730` and `0x807BAE90`), all four decoded in the spec.
pub unsafe fn load_world_route_info_807bac40(owner: usize, world: u32) {
    let archive = platform::read_u32(G_RES_MNG);
    let mut name = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0u8; 32]);
    let mut size = crate::platform::GuestLocal::<u32>::at_frame_unwritten(8, 0u32);

    abi_call5!(
        SNPRINTF,
        name.as_mut_ptr() as u32,
        0x20,
        crate::platform::rel(STR_WN_POINTWN_CSV),
        world + 1,
        world + 1
    );
    let mut data = abi_call4!(
        D_RES_GET_RES_SILENTLY,
        archive + 4,
        crate::platform::rel(STR_ROUTEINFO),
        name.as_mut_ptr() as u32,
        (size.as_mut_ptr() as *mut u32) as u32
    );
    if data == 0 {
        abi_call5!(
            SNPRINTF,
            name.as_mut_ptr() as u32,
            0x20,
            crate::platform::rel(STR_WN_POINTWN_A_CSV),
            world + 1,
            world + 1
        );
        data = abi_call4!(
            D_RES_GET_RES_800DF1E0,
            archive + 4,
            crate::platform::rel(STR_ROUTEINFO),
            name.as_mut_ptr() as u32,
            (size.as_mut_ptr() as *mut u32) as u32
        );
    }
    if data == 0 {
        return;
    }

    let mut letter = 0u8;
    let mut hits = 0i32;
    while data != 0 {
        let counter = 0x8037_48A8 + world as usize * 4;
        platform::write_u32(counter, platform::read_u32(counter).wrapping_add(1));

        let mut end = false;
        let mut at = 0usize;
        while !end {
            // 1. skip to the next ',' or to the end of the member.
            loop {
                if at >= *size as usize {
                    end = true;
                    break;
                }
                let byte = RecLoadWorldRouteInfo807bac40Data::at(data as usize).unk_0(at);
                at += 1;
                if byte == b',' {
                    break;
                }
            }
            if end {
                break;
            }

            // 2. the four-character token, NUL-terminated (`0x802E19F8`).
            let mut token = crate::platform::GuestLocal::at_frame_unwritten(0xC, [0u8; 5]);
            abi_call3!(0x802E_19F8, token.as_mut_ptr() as u32, data + at as u32, 4);
            token[4] = 0;

            // 3. classification.
            if abi_call1!(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, token.as_ptr() as u32) == 3 {
                hits += 1;
            }
            if token[0] == b'W' && token[2] == b'W' {
                abi_call3!(0x8010_26D0, world, 0x23, 0x40);
            }
            let code = abi_call2!(crate::platform::rel(0x807B_AE90), owner as u32, token.as_ptr() as u32);
            if code != 0x2A {
                abi_call3!(0x8010_26D0, world, code, 2);
            }

            // 4. skip to and over the '\n'. The binary reads the byte before it
            // tests the remaining size, so a member without a trailing newline
            // reads one byte past `size`; the shipped files always end in '\n'.
            loop {
                if RecLoadWorldRouteInfo807bac40Data::at(data as usize).unk_0(at) == b'\n' {
                    break;
                }
                at += 1;
                if *size as usize <= at {
                    end = true;
                }
            }
            at += 1;
        }

        letter = letter.wrapping_add(1);
        // `W1/pointW1.csv` is 14 characters, `W1/pointW1a.csv` is 15: this
        // guard fires exactly when the no-letter file was the one that existed.
        if abi_call1!(0x802D_C69C, name.as_ptr() as u32) == 0xE {
            break;
        }
        abi_call5!(
            SNPRINTF,
            name.as_mut_ptr() as u32,
            0x20,
            crate::platform::rel(STR_WN_POINTWN_A_CSV),
            world + 1,
            world + 1
        );
        name[10] = name[10].wrapping_add(letter);
        data = abi_call4!(
            D_RES_GET_RES_800DF1E0,
            archive + 4,
            crate::platform::rel(STR_ROUTEINFO),
            name.as_mut_ptr() as u32,
            (size.as_mut_ptr() as *mut u32) as u32
        );
    }

    abi_call2!(0x8010_2730, world, hits as u32);
}

/// Forwards `r4` to `0x801648B0`, ignoring `r3`.
///
/// # Original
/// - Ghidra: `FUN_807ba740` at `0x807BA740` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba740_FUN_807ba740.c`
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
pub unsafe fn forward_to_release_table_entry_807ba740(_this: usize, value: u32) -> u32 {
    abi_call1!(0x8016_48B0, value)
}

/// Rebuilds the `0x8042A250` global from `0x800E0380` and `0x800CE190`.
///
/// # Original
/// - Ghidra: `FUN_807baf10` at `0x807BAF10` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807baf10_FUN_807baf10.c`
///
/// # Arguments
/// None; every operand is a global.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `x = 0x800E0380(*(0x8042A040), -1)`, then
/// `*(0x8042A250) = 0x800CE190(x, *(0x8042A24D))`.
///
/// # Safety
/// Both globals must be initialised.
///
/// # Confidence
/// high - the three recomputed globals, the `-1` literal and the byte load into
/// `r4` are literal.
pub unsafe fn d_sc_w_map_set_prev_collection_coin_num() {
    let handle = abi_call2!(D_SAVE_MNG_GET_SAVE_GAME, platform::read_u32(0x8042_A040), 0xFFFF_FFFF);
    let value = abi_call2!(
        D_MJ2D_GAME_GET_TOTAL_WORLD_COLLECT_COIN,
        handle,
        platform::read_u8(0x8042_A24D) as u32
    );
    platform::write_u32(0x8042_A250, value);
}

/// Resets the world-select scene manager for a new world/course request.
///
/// The packed request word at `this + 4` carries the world in bits `0..3`, the
/// course in bits `4..7` and a third selector in bits `8..11` that is forwarded
/// to `0x800B0DB0`. The body publishes the first two into `0x8042A24D`/
/// `0x8042A24E`, clears the scene's `0x7FFFFFFF` flag bit, and when the world
/// changed tears the scene down (`+0x40`, `+0x44`, `+0x48`, `+0x50`, `+0x54`,
/// `+0x60`, `+0x6C`, `+0x6D`, `+0x8042_9045`/`0x8042_9046` remembered ids).
///
/// # Original
/// - Ghidra: `FUN_807b9f40` at `0x807B9F40` (392 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807b9f40_FUN_807b9f40.c`
///
/// # Arguments
/// * `this` - the world-select map screen; only `+4` is read. Recovered from
///   the `0x802DCD74` register-save thunk (Ghidra prints `void`).
///
/// # Returns
/// `1`, the literal `li r3,1` before the `0x802DCDC0` restore thunk.
///
/// # Side effects
/// Writes `0x8042A24D`, `0x8042A24E`, `0x8042_9F80`, `0x8083_2EB0`,
/// `0x8042A259` and the scene words `+0x3B3`, `+0x40..+0x6D`, `+0xAFC`; runs
/// [`d_sc_w_map_set_prev_collection_coin_num`] and [`create_world_select_light_managers_807ba5d0`] and the boot chain `0x800DC990`
/// (four player managers), `0x800E4830`, `0x800E4850`, `0x80102F10`,
/// `0x80103E40`, `0x8019C9F0`, `0x80060EF0`, `0x801BE2F0`.
///
/// # Safety
/// `this` must be readable through `+4`, the player table at `0x8042A028` must
/// be initialised, and the scene pointer at `0x8042_9F7C` must be live.
///
/// # Confidence
/// medium - every load, store, branch and call is literal, but the roles of
/// `0x8042_9F7C` (scene/course manager), `0x8042_9045`/`0x8042_9046`
/// (remembered ids) and `0x8083_2EB0` are `// inferred:` from the surrounding
/// wave-103 bodies; wave 103 deferred this body for exactly that naming pass.
pub unsafe fn create_world_map_scene_807b9f40(this: usize) -> u32 {
    let request = Rec807b9f40This::at(this).unk_4();
    platform::write_u8(0x8042_A24D, (request & 0xF) as u8);
    platform::write_u8(0x8042_A24E, ((request >> 4) & 0xF) as u8);
    platform::write_u32(
        0x8042_9F80,
        platform::read_u32(0x8042_9F80) & 0x7FFF_FFFF,
    );
    abi_call1!(D_FADER_SET_FADER, (request >> 8) & 0xF);

    let scene = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(scene);
    if platform::read_u8(0x8042_A24D) != platform::read_u8(0x8042_9045) {
        if platform::read_u8(0x8042_9045) != 0xFF {
            info.set_unk_40(0);
            info.set_unk_44(0);
        }
        platform::call0(0x800F_CDB0);
        if (info.unk_48() as i32) >= 0 {
            info.set_unk_48(0);
        }
        info.set_unk_60(0);
        info.set_unk_50(0xFF);
        info.set_unk_54(0xFF);
        platform::write_u32(crate::platform::rel(0x8083_2EB0), 0);
        info.set_unk_6c(0);
        crate::platform::in_frame(crate::platform::rel(0x807B_AF10u32), || d_sc_w_map_set_prev_collection_coin_num());
        info.set_unk_6d(0);
    }

    // observed: the export reloads the scene pointer here instead of reusing
    // `r31`; the reload is kept.
    let scene_now = platform::read_u32(0x8042_9F7C) as usize;
    let scene_now_obj = DInfo::at(scene_now);
    scene_now_obj.set_unk_5c(0);
    Rec807b9f40Scene::at(scene).set_unk_3b3(0);

    if platform::read_u8(0x8042_A24E) != platform::read_u8(0x8042_9046) {
        platform::write_u32(crate::platform::rel(0x8083_2EB0), 0);
    }

    for slot in 0..4usize {
        let table = platform::read_u32(0x8042_A028) as usize;
        abi_call1!(D_CONNECT_ON_RUMBLE_ENABLE, WmWordCell::at(table + Obj8042A028::OFFSET_UNK_4 + slot * 4).value());
    }

    info.set_unk_afc(0);
    platform::write_u8(0x8042_A259, call0_ret(0x800F_BDE0) as u8);
    crate::platform::in_frame(crate::platform::rel(0x807B_A5D0u32), || create_world_select_light_managers_807ba5d0(this));
    abi_call1!(D_SYS_SET_FRAME_RATE, 1);
    let mut scratch = crate::platform::GuestLocal::<u32>::new( 0u32);
    abi_call1!(D_SYS_SET_CLEAR_COLOR, (scratch.as_mut_ptr() as *mut u32) as u32);
    platform::call0(0x8010_2F10);
    platform::call0(0x8010_3E40);
    abi_call1!(0x8019_C9F0, platform::read_u32(0x8042_A4A8));
    platform::call0(0x8006_0EF0);
    abi_call1!(0x801B_E2F0, 1);
    1
}

/// Maps a four-character course token to its course code.
///
/// # Original
/// - Ghidra: `FUN_807bae90` at `0x807B_AE90` (120 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807bae90_FUN_807bae90.c`
///
/// # Arguments
/// * `owner` - unused by the body; kept because every caller passes it as `r3`.
/// * `token` - NUL-terminated four-character token, read at `+0`, `+2`, `+3`.
///
/// # Returns
/// `0x2A` (42, "not a `W` token") unless `token[0] == 'W'`; then
/// `(i8)token[3] - 49` when `token[2]` is a digit, or one of
/// `'T' -> 21`, `'C' -> 23`, `'A' -> 37`, `'G' -> 20`, else `0x2A`.
///
/// # Side effects
/// None; leaf, no stores.
///
/// # Safety
/// `token` must point to at least four readable bytes (the shipped route files
/// always carry a NUL-terminated four-byte token).
///
/// # Confidence
/// high - the `lbz`/`cmpi`/`bclr` ladder, the `(u8)(c - '0') <= 9` mask at
/// `rlwinm ...,0,24,31`, the `extsb` before `addi r3,r3,-49`, and the four
/// literal return codes (`0x15`, `0x17`, `0x25`, `0x14`) are literal. The
/// `extsb` before the letter compares is a no-op for the ASCII bytes tested
/// (`u8` and `i8` agree there). The token contract is confirmed by
/// `docs/SPEC_WAVE155_BASES.md` §3.1.
pub unsafe fn map_course_token_to_code_807bae90(owner: usize, token: usize) -> i32 {
    let _ = owner;
    if platform::read_u8(token) != b'W' {
        return 0x2A;
    }
    let letter = Rec807bae90Token::at(token).unk_2();
    if letter.wrapping_sub(b'0') <= 9 {
        // observed: `extsb` then `addi r3,r3,-49`.
        return Rec807bae90Token::at(token).unk_3() as i8 as i32 - 49;
    }
    match letter {
        b'T' => 0x15,
        b'C' => 0x17,
        b'A' => 0x25,
        b'G' => 0x14,
        _ => 0x2A,
    }
}

/// One-shot initialiser for the twenty-word global table at `0x80374880`.
///
/// # Original
/// - Ghidra: `FUN_807ba860` at `0x807BA860` (184 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba860_FUN_807ba860.c`
///
/// # Arguments
/// * `this` - owner passed straight through to [`load_world_route_info_807bac40`] for every index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// When the latch byte `[0x8042A24F]` is still zero, clears the twenty words
/// `0x80374880..0x803748CC` (two `stwu`-based blocks of ten words each: the
/// `0x80374880` block with offsets `0x00..0x24` and the `0x803748A8` block with
/// offsets `0x00..0x24`, which cover the range without a gap) and then calls
/// `load_world_route_info_807bac40(this, i)` for `i = 0..9`. The latch is never set here.
///
/// # Safety
/// `this` must be whatever [`load_world_route_info_807bac40`] expects; the twenty global words must
/// be writable.
///
/// # Confidence
/// high - the guard is `lbz` on `0x8042A24F` plus `bne` past the whole body, the
/// two `stwu` sequences contribute exactly ten `stw` each at `0x4` stride, and
/// the loop bound is the literal `cmpwi 10` / `blt` pair at `0x807BA8F8`.
pub unsafe fn init_world_global_table_807ba860(this: usize) {
    if platform::read_u8(0x8042_A24F) != 0 {
        return;
    }
    // observed: two `stwu` bases, `0x80374880` and `0x803748A8`, each followed by
    // nine `stw` at `0x4` stride; together they cover `0x80374880..0x803748CC`.
    platform::write_u32(0x8037_4880, 0);
    platform::write_u32(0x8037_4884, 0);
    platform::write_u32(0x8037_4888, 0);
    platform::write_u32(0x8037_488C, 0);
    platform::write_u32(0x8037_4890, 0);
    platform::write_u32(0x8037_4894, 0);
    platform::write_u32(0x8037_4898, 0);
    platform::write_u32(0x8037_489C, 0);
    platform::write_u32(0x8037_48A0, 0);
    platform::write_u32(0x8037_48A4, 0);
    platform::write_u32(0x8037_48A8, 0);
    platform::write_u32(0x8037_48AC, 0);
    platform::write_u32(0x8037_48B0, 0);
    platform::write_u32(0x8037_48B4, 0);
    platform::write_u32(0x8037_48B8, 0);
    platform::write_u32(0x8037_48BC, 0);
    platform::write_u32(0x8037_48C0, 0);
    platform::write_u32(0x8037_48C4, 0);
    platform::write_u32(0x8037_48C8, 0);
    platform::write_u32(0x8037_48CC, 0);

    let mut index = 0u32;
    while index < 10 {
        crate::platform::in_frame(crate::platform::rel(0x807B_AC40u32), || load_world_route_info_807bac40(this, index));
        index += 1;
    }
}

/// Binds the three `Layout3D` light/fog resources of the world scene.
///
/// # Original
/// - Ghidra: `FUN_807ba510` at `0x807BA510` (188 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba510_FUN_807ba510.c`
/// - Raw words: `bl 0x802DCD6C`/`0x802DCDB8` (compiler save/restore, dropped);
///   `mr r25,r4`; `bl 0x80164B70`; three times
///   `bl 0x800DF180(r30+4,"Env_world","...")` + `lwz r29,0x14(r26)` +
///   `bl 0x807AC270`/`0x807AC260`/`0x807AC280`.
///
/// # Arguments
/// * `_unused` - incoming `r3`, dead in this body.
/// * `index` - incoming `r4`; used by `0x80164B70` and `0x80164B80`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Binds `light/Layout3D.blight` to the world, `light/Layout3D.blmap` to the
/// world's `+0x14` object, and `fog/Layout3D.bfog` to the `0x80164B80` holder,
/// each through vtable slot `+0x08` of the target object.
///
/// # Safety
/// The `Env_world` archive group must be present and all three target objects
/// must be live with a valid vtable.
///
/// # Confidence
/// high - the three strings, the `+0x14` load, the `0x80164B70`/`0x80164B80`
/// split and the shared slot `+0x08` are literal. It is the twin of
/// [`bind_setup_env_world_resources_807abd60`], whose tail calls are `vmethod1(obj, 0x08, resource)`;
/// `0x807AC270`/`0x807AC260`/`0x807AC280` are exactly that four-instruction
/// dispatcher, so the slot is called directly to keep the forwarded `r4`.
pub unsafe fn bind_world_light_fog_resources_807ba510(_unused: u32, index: u32) {
    let archive = platform::read_u32(G_RES_MNG) as usize;
    let world = abi_call1!(M3D_GET_LIGHT_MGR, index) as usize;
    let world_obj = RetM3dGetLightMgr::at(world);
    let light = abi_call3!(D_RES_GET_RES, archive + 4, crate::platform::rel(STR_ENV_WORLD), crate::platform::rel(STR_LIGHT_LAYOUT3D_BLIGHT));
    vmethod1(world, 0x08, light);
    let map = world_obj.unk_14() as usize;
    let lightmap = abi_call3!(D_RES_GET_RES, archive + 4, crate::platform::rel(STR_ENV_WORLD), crate::platform::rel(STR_LIGHT_LAYOUT3D_BLMAP));
    vmethod1(map, 0x08, lightmap);
    let fog = abi_call1!(0x8016_4B80, index) as usize;
    let fog_res = abi_call3!(D_RES_GET_RES, archive + 4, crate::platform::rel(STR_ENV_WORLD), crate::platform::rel(STR_FOG_LAYOUT3D_BFOG));
    vmethod1(fog, 0x08, fog_res);
}

/// Pushes the screen dimensions into the GX viewport and scissor (second copy).
///
/// # Original
/// - Ghidra: `FUN_807ba750` at `0x807BA750` (192 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba750_FUN_807ba750.c`
/// - Raw words: `bl 0x80164B30` -> `r1+0x10`; `bl 0x80253E60(&r1+0x10,0,0,0,0,
///   &r1+0xC,&r1+0x8)`; `lfs f1,0x950(0x807D)` + `fmr f2,f1`;
///   `lhz 4(r6)`/`lhz 6(r6)` with `lfd 0x958(0x807D)` and `fsubs` (u16 -> f32
///   magic); `bl 0x801C9C10(f1..f6)`; `bl 0x801C9C60(0,0,w,h)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`set_stage_viewport_scissor_807b8b90`]: fills a seven-word frame, converts the two screen
/// halfwords, and rewrites the GX viewport and scissor.
///
/// # Safety
/// `[0x8042A480]` must point at the live screen object and the GX pipeline must
/// be initialised.
///
/// # Confidence
/// medium - byte-for-byte identical to [`set_stage_viewport_scissor_807b8b90`] apart from the two
/// constant slots, which hold the same values (`0x807D0950` is `0.0f32` and
/// `0x807D0958` is the `0x43300000` int-to-double magic). The viewport/scissor
/// reading of `0x801C9C10`/`0x801C9C60` is the same inference as there.
pub unsafe fn apply_screen_viewport_scissor_807ba750() {
    let mut frame = crate::platform::GuestLocal::new( [0u32; 1]);
    frame[0] = call0_ret(0x8016_4B30);
    let mut out_a = crate::platform::GuestLocal::new( [0u32; 1]);
    let mut out_b = crate::platform::GuestLocal::new( [0u32; 1]);
    // unknown: 0x80253E60 fills two float outputs from the frame; the four
    // middle arguments are literal nulls at the call site.
    platform::call7(
        CAMERA_GET_VIEWPORT,
        frame.as_mut_ptr() as u32,
        0,
        0,
        0,
        0,
        out_a.as_mut_ptr() as u32,
        out_b.as_mut_ptr() as u32,
    );

    let screen = platform::read_u32(platform::read_u32(0x8042_A480) as usize) as usize;
    let dim_a = Rec807ba750Screen::at(screen).unk_4() as f32;
    let dim_b = Rec807ba750Screen::at(screen).unk_6() as f32;
    let zero = platform::read_f32(crate::platform::rel(0x807D_0950));

    call_f32x6_u32(
        0x801C_9C10,
        zero,
        zero,
        dim_a,
        dim_b,
        f32::from_bits(out_a[0]),
        f32::from_bits(out_b[0]),
        0,
    );
    platform::call4(0x801C_9C60, 0, 0, dim_a as u32, dim_b as u32);
}

/// Re-applies every world/character unlock after a save reset.
///
/// Guarded by the byte at `0x8042A24F`. For each of the nine worlds and `0x2A`
/// characters it re-enables the entry when `0x800F9930` reports the character
/// exists and `0x807BAB20` confirms it (`0x801026D0(world, character, 1)`);
/// then it stamps all ten world rows with `0x80102750(world, character, 1)`
/// and finally clears each of the nine rows with
/// `0x807BAA30(this, world, character, 0)`.
///
/// # Original
/// - Ghidra: `FUN_807ba920` at `0x807BA920` (260 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba920_FUN_807ba920.c`
/// - Raw words: `lbz r0,-0x5DB1(0x8043)`; `bl 0x800F9930`; `bl 0x807BAB20`
///   with `r4 = r31`/`r5 = r30`; `bl 0x801026D0`; the `0x2A`/`8`/`0xA`/`9`
///   `cmpi` bounds; `bl 0x80102750`; `bl 0x807BAA30(this,world,character,0)`.
///
/// # Arguments
/// * `this` - world-select screen object forwarded to both helpers.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the per-world/per-character unlock tables.
///
/// # Safety
/// The tables behind `0x801026D0`/`0x80102750`/`0x807BAA30` must be live.
///
/// # Confidence
/// high - the three loop nestings, the `0x2A` character bound, the `9`/`10`
/// world bounds and the `1`/`0` mode arguments are literal; the outer register
/// (`r31`) is the world and the inner (`r30`) the character in all three nests.
pub unsafe fn rebuild_world_course_flags_807ba920(this: usize) {
    if platform::read_u8(0x8042_A24F) != 0 {
        return;
    }

    for world in 0..9u32 {
        for character in 0..0x2Au32 {
            if abi_call1!(0x800F_9930, character) != 0
                && crate::platform::in_frame(crate::platform::rel(0x807B_AB20u32), || check_course_has_sprite_1a6_807bab20(this, world, character)) != 0
            {
                abi_call3!(0x8010_26D0, world, character, 1);
            }
        }
    }

    for world in 0..10u32 {
        for character in 0..0x2Au32 {
            abi_call3!(D_SC_W_MAP_IS_COURSE_TYPE, world, character, 1);
        }
    }

    for world in 0..9u32 {
        for character in 0..0x2Au32 {
            crate::platform::in_frame(crate::platform::rel(0x807B_AA30u32), || load_course_stage_file_807baa30(this as u32, world, character, 0));
        }
    }
}

/// Reports whether any of the four player-slot objects carries item `0x1A6`.
///
/// Clears/parses the world/character pair with `0x800FD120`, requires
/// `0x800F9930(character)` and `0x80102750(world, character, 2)`, applies the
/// parsed pair with `0x8008EC90(id, selection, 0x80373D7C)` and refreshes the
/// object list with `0x8008EC40`. It then walks the four `0x3B0`-stride objects
/// from `0x80429E98`, and for each whose `+0x2C` link is non-zero scans its
/// `+0x98` entries at `+0x28` (4-byte stride) for the halfword `0x1A6`.
///
/// # Original
/// - Ghidra: `FUN_807bab20` at `0x807BAB20` (280 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bab20_FUN_807bab20.c`
/// - Raw words: `bl 0x800FD120(world,character,r1+9,r1+8)`;
///   `bl 0x800F9930(character)`; `bl 0x80102750(world,character,2)`;
///   `bl 0x8008EC90(byte9,byte8,0x80373D7C)`; `bl 0x8008EC40`;
///   the four-iteration `r5 += 0x3B0` loop with `lwz r0,0x2C(r5)`,
///   `lwz r0,0x98(r4)`, `lwz r4,0x28(r4)`, `mtspr CTR`, `lhz r0,0(r4)`,
///   `cmpi r0,0x1A6`, `addi r4,r4,4`.
///
/// # Arguments
/// * `_this` - incoming `r3`, overwritten by the prologue and never read.
/// * `world` - incoming `r4`, the world/course index.
/// * `character` - incoming `r5`, the character index.
///
/// # Returns
/// `1` as soon as any entry equals `0x1A6`, otherwise `0`.
///
/// # Side effects
/// Writes through `0x8008EC90`/`0x8008EC40`.
///
/// # Safety
/// The four objects at `0x80429E98` and their entry arrays must be readable.
///
/// # Confidence
/// high - the three gates, the `2` mode, the `0x80373D7C` argument, the four
/// objects, the `0x3B0` stride, the `0x98` count, the `0x28` array, the
/// 4-byte stride and the `0x1A6` constant are literal. The export's
/// `psVar5 + 2` is a `short*` step, i.e. the `addi r4,r4,4` in the raw words.
pub unsafe fn check_course_has_sprite_1a6_807bab20(_this: usize, world: u32, character: u32) -> u32 {
    let mut parsed = crate::platform::GuestLocal::new( [0u8; 2]);
    if abi_call4!(
        0x800F_D120,
        world,
        character,
        (parsed.as_mut_ptr() as usize + 1) as u32,
        parsed.as_ptr() as u32
    ) == 0
    {
        return 0;
    }
    if abi_call1!(0x800F_9930, character) == 0 {
        return 0;
    }
    if abi_call3!(D_SC_W_MAP_IS_COURSE_TYPE, world, character, 2) == 0 {
        return 0;
    }

    let id = parsed[1];
    let selection = parsed[0];
    abi_call3!(0x8008_EC90, id as u32, selection as u32, 0x8037_3D7C);

    let manager = platform::read_u32(0x8042_9E98) as usize;
    abi_call1!(0x8008_EC40, manager as u32);

    let mut found = 0u32;
    let mut object = manager;
    for _ in 0..4usize {
        let owner = if Rec807bab20Object::at(object).unk_2c() != 0 {
            object
        } else {
            0
        };
        if owner != 0 {
            let count = Rec807bab20Owner::at(owner).unk_98() as i32;
            if count > 0 {
                let mut entry = Rec807bab20Owner::at(owner).unk_28() as usize;
                let mut left = count;
                while left > 0 {
                    if platform::read_u16(entry) == 0x1A6 {
                        found = 1;
                    }
                    entry += 4;
                    left -= 1;
                }
            }
        }
        object += 0x3B0;
    }

    found
}

/// Binds the world-specific `light/W<n>.blight` and `.blmap` resources.
///
/// While the world byte `0x8042A24D` is below `9`, the two BRRES names are
/// formatted into stack buffers with `light/W%X.blight` and `light/W%X.blmap`
/// and the index `world + 1`. The world object is resolved with `0x80164B70`,
/// the `Env_world` member with `0x800DF180([G_RES_MNG] + 4, "Env_world", path)`
/// and handed to slot `+0x08` of the world; the lightmap goes to slot `+0x08`
/// of the world's `+0x14` child.
///
/// # Original
/// - Ghidra: `FUN_807ba440` at `0x807B_A440` (204 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba440_FUN_807ba440.c`
/// - Raw words: `lis/addi 0x8082,0x0618` makes the string base `0x80820618`,
///   so the two formats are `+0x4D8` (`0x80820AF0`) and `+0x4F0`
///   (`0x80820B08`), the group is `+0x500` (`0x80820B18`, `"Env_world"`); the
///   buffers are `r1+0x48` and `r1+8`; `bl 0x802E17DC` formats, `bl 0x80164B70`
///   resolves the world, `lwz r29,0x14(r29)` walks to the child, and the two
///   tail calls are `bl 0x807AC270`/`bl 0x807AC260` with `r4` = the resource.
///
/// # Arguments
/// * `_unused` - incoming `r3`, never read.
/// * `index` - world/course index handed to `0x80164B70` and formatted as
///   `index + 1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Formats up to two paths (only when `0x8042A24D < 9`), loads two `Env_world`
/// members and dispatches both vtable slots.
///
/// # Safety
/// The archive, the `Env_world` group and the two virtual objects must be live.
///
/// # Confidence
/// high - both formats, the guard, the two buffer addresses, the resource group
/// and the `+0x14` child are literal. The `0x807AC270`/`0x807AC260` wrappers
/// forward `r4` untouched (see [`bind_world_light_fog_resources_807ba510`]), so the slot is called through
/// [`vmethod1`] to keep the resource argument.
pub unsafe fn bind_world_light_resources_807ba440(_unused: u32, index: u32) {
    let archive = platform::read_u32(G_RES_MNG) as usize;
    let mut blight = crate::platform::GuestLocal::new( [0u8; 0x40]);
    let mut blmap = crate::platform::GuestLocal::new( [0u8; 0x40]);
    if platform::read_u8(0x8042_A24D) < 9 {
        abi_call3!(
            0x802E_17DC,
            blight.as_mut_ptr() as u32,
            crate::platform::rel(STR_LIGHT_WN_BLIGHT),
            platform::read_u8(0x8042_A24D) as u32 + 1
        );
        abi_call3!(
            0x802E_17DC,
            blmap.as_mut_ptr() as u32,
            crate::platform::rel(STR_LIGHT_WN_BLMAP),
            platform::read_u8(0x8042_A24D) as u32 + 1
        );
    }

    let world = abi_call1!(M3D_GET_LIGHT_MGR, index) as usize;
    let world_obj = RetM3dGetLightMgr::at(world);
    let light = abi_call3!(
        D_RES_GET_RES,
        archive + 4,
        crate::platform::rel(STR_ENV_WORLD),
        blight.as_ptr() as u32
    );
    vmethod1(world, 0x08, light);
    let map = world_obj.unk_14() as usize;
    let lightmap = abi_call3!(D_RES_GET_RES, archive + 4, crate::platform::rel(STR_ENV_WORLD), blmap.as_ptr() as u32);
    vmethod1(map, 0x08, lightmap);
}

/// Builds the `MainSelect` scene object and dispatches on the selection.
///
/// Resolves the world with `0x80164B70`, the `Env_world` member
/// `scene/scene.brres` through `0x800DF180`, wraps it with
/// `0x8023A2E0(resource, "MainSelect")`, normalises the handle pair through
/// `0x802426D0`, and re-enters the scene with
/// `0x802C8840(0.0, world, &selection, -1, 3)`. Finally the shared argument is
/// dispatched: `0` runs [`bind_world_light_resources_807ba440`], `1` runs [`bind_world_light_fog_resources_807ba510`]; any other
/// value only runs the epilogue.
///
/// # Original
/// - Ghidra: `FUN_807ba660` at `0x807B_A660` (216 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807ba660_FUN_807ba660.c`
/// - Raw words: `bl 0x802DCD74` is `_savegpr_27_31` (dropped); `mr r27,r3` and
///   `mr r28,r4` preserve both arguments, and `mr r3,r28` feeds `0x80164B70`,
///   so the dispatch key is the second argument. Strings: `+0x500`
///   (`0x80820B18`, `"Env_world"`), `+0x550` (`0x80820B68`,
///   `"scene/scene.brres"`), `+0x564` (`0x80820B7C`, `"MainSelect"`).
///   `lfs f1,0x950(0x807D)` is `0.0`; the final call is `(f1, r4=world,
///   r5=&word, r6=-1, r7=3)`.
///
/// # Arguments
/// * `_unused` - incoming `r3`, forwarded unchanged to the slab helpers.
/// * `index` - second argument; the scene index and the `0`/`1` dispatch key.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Creates the scene object and, for index `0`/`1`, re-binds the light
/// resources through [`bind_world_light_resources_807ba440`] / [`bind_world_light_fog_resources_807ba510`].
///
/// # Safety
/// The `Env_world` group must be mounted and `0x802C8840` must accept the
/// selection word.
///
/// # Confidence
/// high - the three strings, the `_savegpr_27_31` prologue, both saved
/// registers, the handle pair and the final tuple are literal; the export's
/// `void FUN_807ba660(void)` and its `func_0x802dcd74()` "return" are Ghidra
/// misreading the save helper, which is why the dispatch key is recovered from
/// `r28`.
pub unsafe fn load_main_select_scene_lights_807ba660(_unused: u32, index: u32) {
    let archive = platform::read_u32(G_RES_MNG) as usize;
    let world = abi_call1!(M3D_GET_LIGHT_MGR, index) as usize;
    let mut resource = crate::platform::GuestLocal::new( [abi_call3!(
        D_RES_GET_RES,
        archive + 4,
        crate::platform::rel(STR_ENV_WORLD),
        crate::platform::rel(STR_SCENE_SCENE_BRRES)
    )]);
    let handle = abi_call2!(0x8023_A2E0, resource.as_mut_ptr() as u32, crate::platform::rel(STR_MAINSELECT));
    let mut first = crate::platform::GuestLocal::new( handle);
    let mut second = crate::platform::GuestLocal::new( handle);
    abi_call2!(
        0x8024_26D0,
        (first.as_mut_ptr() as *mut u32) as u32,
        (second.as_mut_ptr() as *mut u32) as u32
    );
    call_f32_u32x4(
        LIGHT_MANAGER_LOAD_SCN_LIGHT_INNER,
        platform::read_f32(crate::platform::rel(0x807D_0950)),
        world as u32,
        (first.as_ptr() as *const u32) as u32,
        0xFFFF_FFFF,
        3,
    );

    if index == 0 {
        crate::platform::in_frame(crate::platform::rel(0x807B_A440u32), || bind_world_light_resources_807ba440(_unused, index));
    } else if index == 1 {
        crate::platform::in_frame(crate::platform::rel(0x807B_A510u32), || bind_world_light_fog_resources_807ba510(_unused, index));
    }
}

/// Applies one (world, character) selection to the save tables.
///
/// Returns early unless the world-map override byte `0x8042A24F` is clear, the
/// character `0x800F9930(character)` exists, `0x80102750(world, character, 2)`
/// succeeds and `0x800FD120(world, character, &row, &selection)` parses a pair.
/// The pair is committed with `0x8008EC90(row, selection, 0x80373D7C)` and the
/// holder is refreshed: mode `0` rebinds `[G_RES_MNG] + 4` through
/// `0x800DF130`, any other mode rebuilds the `Stage` member of `[G_RES_MNG]`
/// through `0x800DF840`.
///
/// # Original
/// - Ghidra: `FUN_807baa30` at `0x807B_AA30` (232 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807baa30_FUN_807baa30.c`
/// - Raw words: `mr r31,r5` (character), `mr r30,r6` (mode), `mr r29,r4`
///   (world); `lbz r0,-0x5DB1(0x8043)` is `0x8042A24F`; the three guards are
///   `bl 0x800F9930(character)`, `bl 0x80102750(world,character,2)` and
///   `bl 0x800FD120(world,character,r1+9,r1+8)`; `bl 0x8008EC90(byte9,byte8,
///   0x80373D7C)`; then `mode == 0` selects `bl 0x800DF130(manager+4,
///   0x80373D7C)`, otherwise `bl 0x800DF840(manager,"Stage",0x80373D7C,0)`.
///
/// # Arguments
/// * `_unused` - incoming `r3`, never read.
/// * `world` - world/course index.
/// * `character` - character index.
/// * `mode` - `0` selects the light-holder refresh, anything else the `Stage`
///   rebuild.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes through `0x8008EC90` and one of `0x800DF130`/`0x800DF840`.
///
/// # Safety
/// The save tables behind the four helpers must be live.
///
/// # Confidence
/// high - the guard, the `2` mode, both parse bytes, the `0x80373D7C` name and
/// the `mode == 0` split are literal; the register moves fix the argument
/// order that Ghidra's `param_N` naming left implicit.
pub unsafe fn load_course_stage_file_807baa30(_unused: u32, world: u32, character: u32, mode: u32) {
    if platform::read_u8(0x8042_A24F) != 0 {
        return;
    }
    if abi_call1!(0x800F_9930, character) == 0 {
        return;
    }
    if abi_call3!(D_SC_W_MAP_IS_COURSE_TYPE, world, character, 2) == 0 {
        return;
    }

    let mut row = crate::platform::GuestLocal::new( [0u8; 1]);
    let mut selection = crate::platform::GuestLocal::new( [0u8; 1]);
    if abi_call4!(
        0x800F_D120,
        world,
        character,
        row.as_mut_ptr() as u32,
        selection.as_mut_ptr() as u32
    ) == 0
    {
        return;
    }

    abi_call3!(0x8008_EC90, row[0] as u32, selection[0] as u32, 0x8037_3D7C);

    if mode == 0 {
        abi_call2!(
            0x800D_F130,
            platform::read_u32(G_RES_MNG) + 4,
            0x8037_3D7C
        );
    } else {
        abi_call4!(
            D_RES_MNG_SET_RES,
            platform::read_u32(G_RES_MNG),
            crate::platform::rel(STR_STAGE),
            0x8037_3D7C,
            0
        );
    }
}

/// Returns the constant zero.
///
/// # Original
/// - Ghidra: `FUN_807bb0c0` at `0x807bb0c0` (8 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb0c0_FUN_807bb0c0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Always `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the body is the literal `return 0`.
pub unsafe fn return_0_807bb0c0() -> u32 {
    0
}

/// Returns immediately.
///
/// # Original
/// - Ghidra: `FUN_807bb0d0` at `0x807bb0d0` (4 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807bb0d0_FUN_807bb0d0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// None. The whole body is the `blr`.
///
/// # Safety
/// No requirements.
///
/// # Confidence
/// high - the export is a bare `return`.
pub unsafe fn noop_807bb0d0() {}

/// Fills the world-map manager's nine-by-three zone table and sets the per-world
/// kind flags.
///
/// Guarded by the `0x8042A24F` "already built" byte: on the first call it walks
/// the nine per-world counters at `0x803748A8`, allocates
/// `0x16518`-byte scene objects through `0x802B9210`, installs vtable
/// `0x8031BE20` plus zeroed `+0xC`/`+0x10`/`+0x14`, stores each handle at
/// `manager + 0x80 + (slot + 3 * world) * 4`, initialises it with
/// `0x800F35A0(object, world, slot)` and finally walks its elements: for every
/// element of kind `3` (`0x800F9970`), the value returned by `0x800F9530` is
/// published through `0x801026D0` with mask `0x10` when `0x800F5770(object, 1,
/// i)` is positive and mask `0x20` when `0x800F5770(object, 0, i)` is positive.
///
/// # Original
/// - Ghidra: `FUN_807baf50` at `0x807BAF50` (356 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807baf50_FUN_807baf50.c`
///
/// # Arguments
/// None; `this`/`r4` are never read. The manager comes from `0x8042A234`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates up to 27 scene objects, writes the `manager + 0x80` pointer array,
/// and sets `0x803741F0`-style flag bits through `0x801026D0`.
///
/// # Safety
/// `0x8042A234` must hold the live world-map manager created by `0x807B9E40`,
/// `0x803748A8..0x803748CC` must hold the loaded per-world counts, and the
/// allocator must succeed (the shipped body dereferences the result
/// unconditionally).
///
/// # Confidence
/// high - the nine-world loop, the `+3` slot stride, the `0x16518` size, the
/// `0x80` array offset, both kind-`3` gates, the two `0x800F5770` selectors and
/// the `0x10`/`0x20` masks are literal; only the roles of `0x800F9530` and
/// `0x801026D0` are `// inferred:` from their neighbouring uses.
pub unsafe fn fill_world_zone_table_807baf50() {
    let manager = platform::read_u32(0x8042_A234) as usize;
    if platform::read_u8(0x8042_A24F) != 0 {
        return;
    }

    let mut world = 0usize;
    let mut counters = 0x8037_48A8usize;
    let mut slot_base = 0usize;
    while world < 9 {
        let mut slot = 0usize;
        while (slot as i32) < platform::read_i32(counters) {
            let object = abi_call1!(0x802B_9210, 0x16518) as usize;
            if object != 0 {
                platform::write_u32(object, 0x8031_BE20);
                Rec807baf50Object::at(object).set_unk_c((0) as i32);
                Rec807baf50Object::at(object).set_unk_10(0);
                Rec807baf50Object::at(object).set_unk_14(0);
            }
            let cell = manager + 0x80 + (slot + slot_base) * 4;
            platform::write_u32(cell, object as u32);
            abi_call3!(0x800F_35A0, object, world, slot);

            let object = platform::read_u32(cell) as usize;
            let mut index = 0usize;
            while (index as i32) < Rec807baf50Object::at(object).unk_c() {
                let element = abi_call2!(D_CSV_DATA_GET_POINT_NAME, object, index) as usize;
                if abi_call1!(D_WM_LIB_GET_POINT_TYPE_FROM_POINT_NAME, element) == 3 {
                    let element = abi_call2!(D_CSV_DATA_GET_POINT_NAME, object, index) as usize;
                    let value = abi_call1!(D_WM_LIB_GET_COURSE_NO_FROM_POINT_NAME, element);
                    if (abi_call3!(D_CSV_DATA_GET_OPEN_ROUTE_NUM, object, 1, index) as i32) > 0 {
                        abi_call3!(0x8010_26D0, world, value, 0x10);
                    }
                    if (abi_call3!(D_CSV_DATA_GET_OPEN_ROUTE_NUM, object, 0, index) as i32) > 0 {
                        abi_call3!(0x8010_26D0, world, value, 0x20);
                    }
                }
                index += 1;
            }
            slot += 1;
        }
        world += 1;
        counters += 4;
        slot_base += 3;
    }
}

/// Shuts the course scene down and restores the default render state.
///
/// # Original
/// - Ghidra: `FUN_807b90f0` at `0x807B90F0` (452 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel_d_basesNP/export/807b90f0_FUN_807b90f0.c`
///
/// # Arguments
/// None; the routine works on the two globals `0x8042A284` (scene) and
/// `0x8042A234` (sound/effect manager).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rebinds the `0x80169220` slot to `0x8042A284 + 0x20C`, releases the ten
/// `0x8016xxxx` layers, flushes the effect manager, clears font slots `3` and
/// `2`, and - when the byte at `0x80429F7C + 0x394` is set - runs the full
/// second display-list pass (including the `+0xAFC` font reset loops) and
/// flushes the effect manager again.
///
/// # Safety
/// The NW4R display list, the scene at `0x8042A284` and the screen object at
/// `0x80429F7C` must be initialised.
///
/// # Confidence
/// high - every call, argument and guard is literal; the only inferred part is
/// the role of the two global objects, taken from the sibling bodies that use
/// the same `0x8016xxxx` sequence.
pub unsafe fn world_map_draw_func() {
    let layer = call0_ret(0x8016_4B40);
    abi_call2!(
        0x8016_9220,
        layer,
        platform::read_u32(0x8042_A284) + 0x20C
    );
    abi_call1!(0x8016_4C10, 0);
    abi_call1!(M3D_CALC_WORLD, 0);
    abi_call1!(0x8016_4D60, 0);
    abi_call1!(STATE_GX_GX_SET_ALPHA_UPDATE, 0);
    platform::call0(0x8016_4E30);
    platform::call0(0x8016_4E40);
    abi_call1!(M3D_DRAW_DONE, 0);
    abi_call1!(crate::platform::rel(0x807B_A750), platform::read_u32(0x8042_A234));
    platform::call0(0x8016_3220);
    platform::call0(0x8000_67B0);
    abi_call2!(EFFECT_MANAGER_DRAW, 0, 3);
    abi_call2!(EFFECT_MANAGER_DRAW, 0, 2);

    let screen = platform::read_u32(0x8042_9F7C) as usize;
    let info = DInfo::at(screen);
    if RecWorldMapDrawFuncScreen::at(screen).unk_394() != 0 {
        platform::call0(0x801C_4EA0);
        platform::call0(0x8016_4E70);
        platform::call0(0x8016_4EC0);
        abi_call1!(0x8016_4B50, 1);
        platform::call0(0x8006_CAE0);
        abi_call1!(0x8016_4C10, 1);
        abi_call1!(M3D_CALC_WORLD, 1);
        abi_call1!(0x8016_4D60, 1);
        platform::call0(0x8016_4D50);
        platform::call0(0x8016_4E30);
        platform::call0(0x8016_4E40);
        abi_call1!(M3D_DRAW_DONE, 1);
        platform::call0(0x801C_4EA0);
        platform::call0(0x8016_4E70);
        platform::call0(0x8016_4EC0);
        abi_call3!(0x801C_8E70, 0, 7, 0);
        abi_call2!(0x8000_67D0, 0x80, 0x92);
        abi_call1!(0x8016_4B50, 1);
        platform::call0(0x8006_CB40);
        abi_call1!(0x8016_4C10, 1);
        abi_call1!(M3D_CALC_WORLD, 1);
        abi_call1!(0x8016_4D60, 1);
        platform::call0(0x8016_4D50);
        platform::call0(0x8016_4E30);
        platform::call0(0x8016_4E40);
        abi_call1!(M3D_DRAW_DONE, 1);
        if info.unk_afc() != 0 {
            for i in 0..4u32 {
                abi_call2!(EFFECT_MANAGER_DRAW, 0, i + 0xB);
            }
            for i in 0..4u32 {
                abi_call2!(EFFECT_MANAGER_DRAW, 0, i + 7);
            }
        }
        platform::call0(0x801C_4EA0);
        platform::call0(0x8016_4E70);
        platform::call0(0x8016_4EC0);
        abi_call2!(0x8000_67D0, 0x92, 0xFF);
        platform::call0(0x8016_3170);
        abi_call1!(0x8016_4B50, 0);
        abi_call1!(crate::platform::rel(0x807B_A750), platform::read_u32(0x8042_A234));
    }
}

/// Returns the boss name/model table for the current world.
///
/// Nine cases cover worlds `0`..`8`. Each case stores the number of entries in
/// `*count_out` and returns the address of that world's string-pointer table.
///
/// # Original
/// - Ghidra: `FUN_807b92c0` at `0x807b92c0` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b92c0_FUN_807b92c0.c`
///
/// # Arguments
/// * `count_out` - receives the table length for the selected world.
///
/// # Returns
/// Address of the world's table (`0x80820818`, `0x80820848`, `0x80820878`,
/// `0x808208A8`, `0x808208E8`, `0x80820948`, `0x80820980`, `0x808209C8`,
/// `0x808340E4`), or `0x80430000` for a world outside `0`..`8`.
///
/// # Side effects
/// Writes `*count_out` for every in-range world. The out-of-range path writes
/// nothing.
///
/// # Safety
/// `count_out` must be a writable 4-byte word.
///
/// # Confidence
/// medium - the switch, all nine counts and all nine table addresses are
/// literal; that the tables hold boss names/models is `// inferred:` from the
/// `larry`/`lemmy`/`wendy`/`morton`/`ludwig`/`kameck` string symbols.
pub unsafe fn get_boss_name_table_807b92c0(count_out: usize) -> usize {
    // unknown: the C seeds the result with 0x80430000, which looks like
    // Ghidra's uninitialised-register value rather than a real table.
    const DEFAULT_TABLE: usize = 0x8043_0000;
    match platform::read_u8(0x8042_A24D) {
        0 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0818) // "larry"
        }
        1 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0848)
        }
        2 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0878) // "lemmy"
        }
        3 => {
            platform::write_u32(count_out, 3);
            crate::platform::rel(0x8082_08A8) // "wendy"
        }
        4 => {
            platform::write_u32(count_out, 4);
            crate::platform::rel(0x8082_08E8)
        }
        5 => {
            platform::write_u32(count_out, 4);
            crate::platform::rel(0x8082_0948) // "morton"
        }
        6 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0980) // "ludwig"
        }
        7 => {
            platform::write_u32(count_out, 3);
            crate::platform::rel(0x8082_09C8) // "kameck"
        }
        8 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8083_40E4)
        }
        _ => DEFAULT_TABLE,
    }
}

/// Returns the course-object table for the current world.
///
/// # Original
/// - Ghidra: `FUN_807b9390` at `0x807b9390` (200 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/807b9390_FUN_807b9390.c`
///
/// # Arguments
/// * `count_out` - receives the table length for the selected world.
///
/// # Returns
/// Address of the world's table (`0x80820800`, `0x80820830`, `0x80820860`,
/// `0x8082088C`, `0x808340E0`, `0x80820920`, `0x80820968`, `0x808209A8`,
/// `0x808209E0`), or `0x80430000` for a world outside `0`..`8`.
///
/// # Side effects
/// Writes `*count_out` for every in-range world; the out-of-range path writes
/// nothing.
///
/// # Safety
/// `count_out` must be a writable 4-byte word.
///
/// # Confidence
/// medium - the switch, the nine counts and the nine table addresses are
/// literal; the object-table role is `// inferred:` from the
/// `cobPeachCastle`/`cobSandpillar`/`cobKiller`/`cobTsuta`/`cobKoopaCastle`/
/// `cobBoard` symbols stored in those tables.
pub unsafe fn get_course_object_table_807b9390(count_out: usize) -> usize {
    // unknown: same sentinel as `get_boss_name_table_807b92c0`.
    const DEFAULT_TABLE: usize = 0x8043_0000;
    match platform::read_u8(0x8042_A24D) {
        0 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8082_0800) // "cobPeachCastle"
        }
        1 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0830) // "cobSandpillar"
        }
        2 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8082_0860) // "cobHatenaSwitch"
        }
        3 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8082_088C) // "CS_W4_Palm"
        }
        4 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8083_40E0)
        }
        5 => {
            platform::write_u32(count_out, 3);
            crate::platform::rel(0x8082_0920) // "cobKiller"
        }
        6 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_0968) // "cobTsuta"
        }
        7 => {
            platform::write_u32(count_out, 2);
            crate::platform::rel(0x8082_09A8) // "cobKoopaCastle"
        }
        8 => {
            platform::write_u32(count_out, 1);
            crate::platform::rel(0x8082_09E0) // "cobBoard"
        }
        _ => DEFAULT_TABLE,
    }
}
}

pub use from_worldmap::*;

/// The functions that came from `src/game/worldmap.rs`.
mod from_worldmap {
    use crate::game::worldmap::*;


/// Packs an effect request and posts it to the scene manager.
///
/// Calls `0x80102A60(param_1, param_2, 5)` to build the packed identifier,
/// then `0x800E1E60(3, packed, 0)`.
///
/// # Original
/// - Ghidra: `FUN_80102690` at `0x80102690` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80102690_FUN_80102690.c`
///
/// # Arguments
/// * `param_1` - low byte of the packed identifier.
/// * `param_2` - middle nibble of the packed identifier.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Posts one scene event.
///
/// # Safety
/// The scene manager must be initialised.
///
/// # Confidence
/// high - the packing helper and the three scene arguments are explicit.
pub unsafe fn wm_effect_request(param_1: u32, param_2: u32) {
    let packed = crate::engine::globals::d_sc_w_map_assemble_boot_param(param_1, param_2 as i32, 5);
    crate::game::scene::scene_request(3, packed, 0);
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::ui::hud::*;


/// Reads the raw SDA byte at `0x8042A24D`.
///
/// The original loads `r13 - 0x5433` and returns it without a test, so the
/// field is a one-byte flag whose consumer is outside this bucket.
///
/// # Original
/// - Ghidra: `FUN_800105b0` at `0x800105B0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800105b0_FUN_800105b0.c`
///
/// # Arguments
/// None.
///
/// # Returns
/// The byte stored at `SDA_BASE - 0x5433`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the SDA slot is always mapped.
///
/// # Confidence
/// high - the single `lbu` off `r13` is literal. `// unknown:` the meaning of the
/// flag and its writer.
pub unsafe fn d_sc_w_map_get_world_no() -> u8 {
    platform::read_u8(SDA_BASE - 0x5433)
}
}

