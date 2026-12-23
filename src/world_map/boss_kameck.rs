//! `daWmBossKameck_c`: Kameck on the world map (`kameck` model on a broom), 6
//! functions.
//!
//! Start at [`bind_model_and_clips_8078a8f0`] (it loads the model and binds its clips). The
//! fields are typed by the [`DaWmBossKameck`] view of guest memory
//! (`layouts/worldmap/daWmBossKameck_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved from `src/game/bases.rs` (docs/LAYOUT.md); helpers shared with it are
//! `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::{DWmDemoActor, DaWmBossKameck, Rec8078a8f0P};
use super::engine::*;

/// Data table at `0x807C_FB68`, indexed by `bind_model_and_clips_8078a8f0`.
const TBL_807CFB68: usize = 0x807C_FB68;

/// Data table at `0x8081_9658`, indexed by `bind_model_and_clips_8078a8f0`.
const TBL_80819658: usize = 0x8081_9658;

/// Data table at `0x8081_9690`, indexed by `bind_model_and_clips_8078a8f0`.
const TBL_80819690: usize = 0x8081_9690;

/// Data table at `0x8081_96D8`, indexed by `bind_model_and_clips_8078a8f0`.
const TBL_808196D8: usize = 0x8081_96D8;

/// `"kameck"`
const STR_KAMECK: usize = 0x8081_9704;
/// `"g3d/kameck.brres"`
const STR_G3D_KAMECK_BRRES: usize = 0x8081_96F0;
/// `"kameck_broom"`
const STR_KAMECK_BROOM: usize = 0x8081_970C;
/// `"wand_model_root"`
const STR_WAND_MODEL_ROOT: usize = 0x8081_9720;
/// `"wand_model"`
const STR_WAND_MODEL: usize = 0x8081_9730;
/// `"broom"`
const STR_BROOM: usize = 0x8081_973C;
/// `"?fff?"`
const STR_FFF: usize = 0x807C_FB50;


/// Releases class `653` (`0x28d`) through the registered
/// delete pair `0x800F29F0`/`0x800F2A00`.
///
/// # Original
/// - Ghidra: `FUN_8078a740` at `0x8078A740` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a740_FUN_8078a740.c`
///
/// # Arguments
/// * `this` - object pointer passed as the second argument.
/// * `arg` - forwarded in `r5`.
///
/// # Returns
/// The callee's return value.
///
/// # Side effects
/// A null `this` takes the `0x800F29F0` arm with `(id, arg, 0, 0)`; a
/// non-null `this` takes the `0x800F2A00` arm with `(id, this, arg, 0, 0)`.
///
/// # Safety
/// `this` must be null or a live object of the registered class.
///
/// # Confidence
/// high - the `cmpi`/`bne`/`mr` register shuffles and both tail branches are
/// literal; the class id is the only per-body constant.
pub unsafe fn spawn_actor_profile_653_8078a740(this: usize, arg: u32) -> u32 {
    if this == 0 {
        abi_call4!(0x800F_29F0, 653, arg, 0, 0)
    } else {
        abi_call5!(0x800F_2A00, 653, this, arg, 0, 0)
    }
}

/// Model/clip binder of the world-map Kameck actor.
///
/// Loads `g3d/kameck.brres` into `+0x60C`, builds the `kameck_broom` pane and its
/// `+0x610` animation object, binds the two ride clips (`ride_wait_broom`,
/// `fly_broom`) at `+0x44C`, hides the `wand_model_root` / `wand_model` nodes,
/// binds the three `fly_wmap_A1/B1/B2` clips at `+0x4BC` and the three
/// `fly_wmap_broom_A1/B1/B2` clips at `+0x564`, and releases the animation
/// accessor.
///
/// # Original
/// - Ghidra: `FUN_8078a8f0` at `0x8078A8F0` (632 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078a8f0_FUN_8078a8f0.c`
///
/// # Arguments
/// * `this` - the Kameck world-map actor; `+0x1A0` is its pre-existing `kameck`
///   model handle (read only, set by the constructor chain).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x60C`, `+0x610`, the six clip entries and their per-entry bytes at
/// `+0x480`/`+0x4F0`/`+0x598`, and clears bit `0x100` of the two wand nodes'
/// `+0x14` flag words.
///
/// # Safety
/// `this` must be live and every handle at `+0x1A0`/`+0x1A4`/`+0x60C` readable.
///
/// # Confidence
/// high - every string, clip id, frame value and call argument is literal; there
/// is no `psq` word in the body.
pub unsafe fn bind_model_and_clips_8078a8f0(this: usize) {
    let boss_kameck = DaWmBossKameck::at(this);
    // 1./2. Archive handle and the broom model.
    let handle = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_KAMECK),
        crate::platform::rel(STR_G3D_KAMECK_BRRES),
    );
    boss_kameck.set_unk_60c(handle);

    let mut broom = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_MDL, this + 0x60C, crate::platform::rel(STR_KAMECK_BROOM)));
    abi_call6!(
        MDL_CREATE,
        this + 0x610,
        (broom.as_mut_ptr() as *mut u32) as u32,
        this + 0x184,
        0x20,
        1,
        0,
    );

    // 4. Two ride clips at +0x44C, end frame 0.0, current frame 1.0.
    let mut entry = this + 0x44C;
    for i in 0..2usize {
        let mut anim = crate::platform::GuestLocal::new( abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x60C,
            platform::read_u32(crate::platform::rel(TBL_80819658) + i * 4),
        ));
        if *anim != 0 {
            let mut model = crate::platform::GuestLocal::new( *broom);
            abi_call5!(
                ANM_CHR_CREATE,
                entry,
                (model.as_mut_ptr() as *mut u32) as u32,
                (anim.as_mut_ptr() as *mut u32) as u32,
                this + 0x184,
                0,
            );
            WmByteCell::at(this + DaWmBossKameck::OFFSET_UNK_480 + i * 0x38).set_value(
                platform::read_u32(crate::platform::rel(TBL_807CFB68) + i * 4) as u8,
            );
            call_f32_u32(FANM_SET_FRAME, 0.0, entry as u32);
            call_f32_u32(BANM_SET_RATE, 1.0, entry as u32);
        }
        entry += 0x38;
    }
    call_f32_u32x2(MDL_SET_ANM, 0.0, (this + 0x610) as u32, (this + 0x44C) as u32);

    // 6./7. Hide the two wand nodes.
    let node = crate::platform::GuestLocal::new( abi_call1!(BMDL_GET_RES_MDL, this + 0x1A4));
    let hit_root = abi_call2!(RES_MDL_GET_RES_NODE, (node.as_ptr() as *const u32) as u32, crate::platform::rel(STR_WAND_MODEL_ROOT));
    if hit_root != 0 {
        let p = hit_root as usize;
        Rec8078a8f0P::at(p).set_unk_14(Rec8078a8f0P::at(p).unk_14() & !0x100);
    }
    let hit_model = abi_call2!(RES_MDL_GET_RES_NODE, (node.as_ptr() as *const u32) as u32, crate::platform::rel(STR_WAND_MODEL));
    if hit_model != 0 {
        let p = hit_model as usize;
        Rec8078a8f0P::at(p).set_unk_14(Rec8078a8f0P::at(p).unk_14() & !0x100);
    }

    // 8. The two map models.
    let kameck = abi_call2!(RES_FILE_GET_RES_MDL, this + 0x1A0, crate::platform::rel(STR_KAMECK));
    let broom2 = abi_call2!(RES_FILE_GET_RES_MDL, this + 0x60C, crate::platform::rel(STR_KAMECK_BROOM));

    // 9. Three map clips and three broom clips, both from frame 0.0 to 0.0.
    for i in 0..3usize {
        let mut map_anim = crate::platform::GuestLocal::new( abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x1A0,
            platform::read_u32(crate::platform::rel(TBL_80819690) + i * 4),
        ));
        if *map_anim != 0 {
            let target = this + 0x4BC + i * 0x38;
            let mut model = crate::platform::GuestLocal::new( kameck);
            abi_call5!(
                ANM_CHR_CREATE,
                target,
                (model.as_mut_ptr() as *mut u32) as u32,
                (map_anim.as_mut_ptr() as *mut u32) as u32,
                this + 0x184,
                0,
            );
            WmByteCell::at(this + DaWmBossKameck::OFFSET_UNK_4F0 + i * 0x38).set_value(1);
            call_f32_u32(FANM_SET_FRAME, 0.0, target as u32);
            call_f32_u32(BANM_SET_RATE, 0.0, target as u32);
        }

        let mut broom_anim = crate::platform::GuestLocal::new( abi_call2!(
            RES_FILE_GET_RES_ANM_CHR,
            this + 0x60C,
            platform::read_u32(crate::platform::rel(TBL_808196D8) + i * 4),
        ));
        if *broom_anim != 0 {
            let target = this + 0x564 + i * 0x38;
            let mut model = crate::platform::GuestLocal::new( broom2);
            abi_call5!(
                ANM_CHR_CREATE,
                target,
                (model.as_mut_ptr() as *mut u32) as u32,
                (broom_anim.as_mut_ptr() as *mut u32) as u32,
                this + 0x184,
                0,
            );
            WmByteCell::at(this + DaWmBossKameck::OFFSET_UNK_598 + i * 0x38).set_value(1);
            call_f32_u32(FANM_SET_FRAME, 0.0, target as u32);
            call_f32_u32(BANM_SET_RATE, 0.0, target as u32);
        }
    }

    // 10. Release the animation accessor.
    abi_call1!(0x800F_2A40, this + 0x610);
}

/// Runs the shared pre-handler and then the two command phases of a scripted
/// screen object.
///
/// The body is the sibling of [`handle_boss_cut_command_807886e0`]: it first forwards
/// `(this, command, run_first)` to that routine, then gates on the `+0x64`
/// virtual, on `command != -1` and on the `+0x65C` once-only latch, runs the
/// `+0x6C` "start" virtual, performs the `run_first` phase over the interface
/// object at `+0x444`, and finally runs the always-on phase that either
/// finishes the screen (`+0x139 = 1`) or retires the command.
///
/// # Original
/// - Ghidra: `FUN_8078af50` at `0x8078AF50` (464 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078af50_FUN_8078af50.c`
///
/// # Arguments
/// * `this` - screen object; vtable `+0x60`, finished byte `+0x139`,
///   interface object `+0x444`, one-shot latch `+0x65C`, record `+0x660`.
/// * `command` - `-1` returns, `0x63` (99), `0x64` (100), `0x65` (101),
///   `0x68` (104) or `0x69` (105); anything else only sets the finished byte.
/// * `run_first` - non-zero runs the interface phase before the state phase.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to eleven virtual calls on `+0x60`, five `0x80C5xxxx` interface helpers
/// in the first phase, four in the second, one `0x801034E0` report keyed by the
/// global `0x8042A26C` and `[this+0x660]`, and the two `+0x139`/`+0x65C` byte
/// stores.
///
/// # Safety
/// `this` must be a live screen object, `+0x60` and (for `0x64`/`0x68`/`0x69`)
/// `+0x444` must be live, and the `0x80C5xxxx` helpers must be loaded.
///
/// # Confidence
/// high - the gate, all five command arms of both phases and every call target
/// are literal in the raw words; the helpers are address-only and the doc names
/// them by band rather than by behaviour.
pub unsafe fn handle_kameck_cut_command_8078af50(this: usize, command: i32, run_first: i32) {
    let boss_kameck = DaWmBossKameck::at(this);
    let demo = DWmDemoActor::at(this);
    crate::platform::in_frame(crate::platform::rel(0x8078_86E0u32), || handle_boss_cut_command_807886e0(this, command, run_first));

    if actor_method0(this, 0x64) == 0 || command == -1 {
        return;
    }
    if command == 0x68 && boss_kameck.unk_65c() != 0 {
        return;
    }

    actor_method0(this, 0x6C);

    if run_first != 0 {
        match command {
            0x63 => {
                actor_method0(this, 0x68);
            }
            0x64 => {
                abi_call1!(crate::platform::rel(0x80C5_1140), boss_kameck.unk_444());
            }
            0x68 => {
                abi_call1!(crate::platform::rel(0x80C5_11D0), boss_kameck.unk_444());
            }
            0x69 => {
                abi_call1!(crate::platform::rel(0x80C5_1290), boss_kameck.unk_444());
            }
            0x65 => {
                abi_call1!(crate::platform::rel(0x80C5_17F0), boss_kameck.unk_444());
            }
            _ => {}
        }
    }

    // observed: the exported C renders this as `if (param_2 != 99)`; the arm is
    // a plain early exit because command 99 does nothing in the second phase.
    if command == 0x63 {
        return;
    }
    match command {
        0x64 => {
            if abi_call1!(crate::platform::rel(0x80C5_11C0), boss_kameck.unk_444()) != 0 {
                actor_method0(this, 0x68);
            }
        }
        0x68 => {
            if boss_kameck.unk_65c() == 0
                && abi_call1!(crate::platform::rel(0x80C5_11E0), boss_kameck.unk_444()) != 0
            {
                actor_method0(this, 0x68);
                boss_kameck.set_unk_65c(1);
            }
        }
        0x69 => {
            if abi_call1!(crate::platform::rel(0x80C5_12A0), boss_kameck.unk_444()) != 0 {
                abi_call2!(
                    D_WM_EFFECT_MANAGER_END_EFFECT,
                    platform::read_u32(0x8042_A26C),
                    boss_kameck.unk_660()
                );
                actor_method0(this, 0x68);
            }
        }
        _ => {
            demo.set_unk_139(1);
        }
    }
}

/// Plays one of two broom animation clips and binds the actor to a variant.
///
/// Converts `flag` into a `0`/`1` index, plays the five-second clip through
/// [`switch_boss_animation_80789b80`], resolves the animation name from the two-entry table at
/// `0x80819658` (`"ride_wait_broom"`, `"fly_broom"`), and only when the slot
/// handle is non-null binds `this+0x610` to the variant sub-object at
/// `this + 0x44C + 56 * index`.
///
/// # Original
/// - Ghidra: `FUN_8078b120` at `0x8078B120` (168 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b120_FUN_8078b120.c`
///
/// # Arguments
/// * `this` - actor: layout at `+0x60C`, rider anchor `+0x610`, variant array
///   at `+0x44C`.
/// * `flag` - zero selects index `0`, any non-zero value index `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Starts an animation, looks up a named layout part, and on success calls
/// `0x801651F0` and `0x80169F80` on the variant.
///
/// # Safety
/// `this` must be a live actor and the name table must hold two valid pointers.
///
/// # Confidence
/// medium - every operand is decoded and the export agrees; the animation-name
/// semantics and the `+0x610`/`+0x44C` sub-object pair are inferred.
pub unsafe fn play_broom_clip_8078b120(this: usize, flag: u32) {
    // observed: `neg` / `or` / `rlwinm 1,31,31` - 0 when flag == 0, else 1.
    let index = ((flag.wrapping_neg() | flag) >> 31) as usize;

    // observed: f1 = 5.0 (0x807CFB64), r3 = this, r4 = index.
    crate::platform::in_frame(crate::platform::rel(0x8078_9B80u32), || switch_boss_animation_80789b80(5.0, this, index as i32));

    // observed: `lwzx` over the pointer table at 0x80819658.
    let name = platform::read_u32(crate::platform::rel(TBL_80819658) + 4 * index);
    let mut handle = crate::platform::GuestLocal::new( abi_call2!(RES_FILE_GET_RES_ANM_CHR, this + 0x60C, name));
    if *handle == 0 {
        return;
    }

    // observed: `mulli r0,index,0x38` then `addi 0x44C`.
    let target = this + 0x44C + 56 * index;
    // observed: `stw r3,8(r1)` then `addi r5,r1,8` - the handle slot is an out
    // parameter.
    abi_call4!(
        ANM_CHR_SET_ANM,
        target,
        this + 0x610,
        (handle.as_mut_ptr() as *mut u32) as u32,
        0
    );
    call_f32_u32x2(MDL_SET_ANM, 5.0, (this + 0x610) as u32, target as u32);
}

/// Configures both emitter panes of one 56-byte slot and forwards the request.
///
/// Two identical groups (host `+0x1A4` with emitter `+0x4BC`, and host `+0x610`
/// with emitter `+0x564`) each push `b` and `c` into the emitter, reset the host
/// and register the emitter with `a`. A positive `b` spawns the `broom` effect
/// through `0x80103410` and stores its handle at `+0x660`; a live `+0x448`
/// forwards the same triple to the sibling `0x80776C80` with `index - 1`.
///
/// # Original
/// - Ghidra: `FUN_8078b1d0` at `0x8078B1D0` (340 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8078b1d0_FUN_8078b1d0.c`
///
/// # Arguments
/// * `this` - actor owning the two hosts and the `broom` handle.
/// * `index` - slot number; the call sites pass `0` and `1`.
/// * `a`, `b`, `c` - the float triple; the call sites pass all zero, or
///   `a = 5.0` with `b = c = 0.0`. `// unknown:` position, scale or colour.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Eight emitter calls, one optional spawn, one handle store and one optional
/// tail call into `0x80776C80`.
///
/// # Safety
/// `this` must be a live actor, the emitters writable and the spawner behind
/// `0x8042A26C` loaded.
///
/// # Confidence
/// medium - every operand and both guards are literal; the meaning of the
/// `a`/`b`/`c` triple and the four emitter contracts are not visible here.
pub unsafe fn set_kameck_and_broom_animation_8078b1d0(this: usize, index: u32, a: f32, b: f32, c: f32) {
    let boss_kameck = DaWmBossKameck::at(this);
    let emitter = this + index as usize * 56;

    // unknown: 0x801680E0 / 0x80168FE0 set the two emitter values.
    call_f32_u32(BANM_SET_RATE, b, (emitter + 0x4BC) as u32);
    call_f32_u32(FANM_SET_FRAME, c, (emitter + 0x4BC) as u32);
    abi_call2!(BMDL_REMOVE_ANM, this + 0x1A4, 0);
    call_f32_u32x2(MDL_SET_ANM, a, (this + 0x1A4) as u32, (emitter + 0x4BC) as u32);

    call_f32_u32(BANM_SET_RATE, b, (emitter + 0x564) as u32);
    call_f32_u32(FANM_SET_FRAME, c, (emitter + 0x564) as u32);
    abi_call2!(BMDL_REMOVE_ANM, this + 0x610, 0);
    call_f32_u32x2(MDL_SET_ANM, a, (this + 0x610) as u32, (emitter + 0x564) as u32);

    if platform::read_f32(crate::platform::rel(0x807C_FB60)) < b {
        // unknown: 0x80103410 is the effect spawner; 25 is the effect id and
        // 0x8081973C is the "broom" resource name.
        let handle = abi_call6!(
            0x8010_3410,
            platform::read_u32(0x8042_A26C),
            25,
            this + 0x610,
            crate::platform::rel(STR_BROOM),
            0,
            0
        );
        boss_kameck.set_unk_660(handle);
    }

    if boss_kameck.unk_448() != 0 {
        // observed: `index - 1` wraps, so slot 0 passes 0xFFFFFFFF.
        call_f32x3_u32x2(
            crate::platform::rel(0x8077_6C80),
            a,
            b,
            c,
            boss_kameck.unk_448(),
            index.wrapping_sub(1),
        );
    }
}

/// Registers an unnamed class object with a conditional default block.
///
/// # Original
/// `FUN_8078B460`, `0x8078B460`, 224 bytes,
/// `work/ghidra/rel-d_basesNP/export/8078b460_FUN_8078b460.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x808195A4..0x808195D0` and `0x80832D44/0x80832D48`; calls
/// [`push_registry_node_80600160`] with node `0x80832D38`.
///
/// # Safety
/// The REL data/BSS block must be writable; run once during boot.
///
/// # Confidence
/// medium - every store is explicit, but the class has no name string.
pub unsafe fn register_class_object_with_defaults_8078b460() {
    platform::write_u32(crate::platform::rel(0x8081_95A4), platform::read_u32(0x8042_CF6C));
    platform::write_u32(crate::platform::rel(0x8081_95B0), platform::read_u32(crate::platform::rel(0x807C_FB84)));
    platform::write_u32(crate::platform::rel(0x8081_95B4), platform::read_u32(crate::platform::rel(0x807C_FB88)));
    platform::write_u32(crate::platform::rel(0x8081_95B8), platform::read_u32(crate::platform::rel(0x807C_FB8C)));
    push_registry_node_80600160(0, crate::platform::rel(0x8078_B540), crate::platform::rel(0x8083_2D38));
    platform::write_u32(crate::platform::rel(0x8083_2D44), platform::read_u32(0x8042_CF84));
    if platform::read_u8(crate::platform::rel(0x8083_2D48)) == 0 {
        platform::write_u32(crate::platform::rel(0x8081_95BC), platform::read_u32(crate::platform::rel(0x807C_FB48)));
        platform::write_u32(crate::platform::rel(0x8081_95C0), platform::read_u32(crate::platform::rel(0x807C_FB4C)));
        platform::write_u32(crate::platform::rel(0x8081_95C4), platform::read_u32(crate::platform::rel(STR_FFF)));
        platform::write_u32(crate::platform::rel(0x8081_95C8), platform::read_u32(crate::platform::rel(0x807C_FB54)));
        platform::write_u32(crate::platform::rel(0x8081_95CC), platform::read_u32(crate::platform::rel(0x807C_FB58)));
        platform::write_u32(crate::platform::rel(0x8081_95D0), platform::read_u32(crate::platform::rel(0x807C_FB5C)));
        platform::write_u8(crate::platform::rel(0x8083_2D48), 1);
    }
}
