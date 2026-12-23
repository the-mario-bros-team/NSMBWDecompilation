//! Node arrays and object construction.
//!
//! **What lives here.**
//! * [`init_150_node_array`] - clears the 150-entry node record (`u8[150]`,
//!   two `f32[150]` lanes, one `Vec3[150]` lane) and links the object into the
//!   scene.
//! * [`init_500_node_array`] - clears the 500-entry node record (six scalar
//!   lanes, `Vec3[500]`, `u16[500]`, `u8[500]`) and paints two per-node colour
//!   words with `0xFFFFFF00`.
//! * [`d_rail_scn_group_construct`] - constructor: base constructor, then vtable and class
//!   flag.
//! * [`d_rail_scn_group_construct_f4b0`] - sized factory: allocate `index*4 + 0xE8` bytes, run the
//!   constructor, apply the label.
//! * [`proc_share_proc_create`] - constructor variant that prepares the `+8` sub-object
//!   first and stores a word at `+0x24`.
//! * [`d_rail_scn_group_g3d_proc`] - per-state dispatch guarded by a class flag bit, with
//!   two virtual-call loops.
//! * [`m_vec3_destroy`] - "free when the signed release flag is positive" helper.
//! * [`force_in_course_list_t_dtor`] .. [`d_simple_capture_construct`] - actor release helpers and an
//!   intrusive doubly-linked node list (append, remove, clear, destroy).
//! * [`small_score_scissor_mask_set`], [`small_score_position_set`] - per-frame node position/fade ticks
//!   used by the coin/warning HUD scenes.
//! * [`warning_nunchuk_draw`], [`warning_nunchuk_set_player_no`], [`warning_nunchuk_window_close_setup`] - scene-node list
//!   registration flags.
//! * [`da_bullet_check_player_damage`], [`da_bullet_check_yoshi_damage`] - actor hit-dispatch predicates.
//!
//! **Original addresses.** `0x80008440`, `0x800099D0`, `0x8000F270`,
//! `0x8000F460`, `0x8000F4B0`, `0x8000F570`, `0x8000FBF0` - all inside the
//! `0x80005000..0x80014000` lane (`src/subsystems/r80005_80014.rs` before
//! promotion).
//!
//! **Wave 13 additions.** This file also owns the actor-band translations from
//! the main.dol range `0x80014000..0x80040000`: the release/list framework at
//! `0x80014200..0x80014970`, the coin-node animation pair
//! (`0x800156B0`/`0x80015C10`), the scene-node list helpers at
//! `0x800190F0..0x80019380`, and the hit predicates at
//! `0x8001E0B0`/`0x8001E100`. Their evidence is the same export directory;
//! each function's `# Original` block names its own file.
//!
//! **Wave 17 additions.** The same actor band also contributes the warning and
//! error scene destructors/state steps at `0x80017060..0x80017FD0`, the scene
//! node teardown/registration helpers at `0x80019080..0x80019390`, the
//! classic-controller scene constructor/builder at
//! `0x80019990`/`0x80019C10`, and the `"Wm_en_hit"` actor state steps at
//! `0x8001DF60..0x8001E850`. See `docs/COVERAGE_WAVE17_ACTOR.md`.
//!
//! **Why it exists.** Both initialisers are the largest clean functions of the
//! lane and reveal their object layouts by construction: every array tiles the
//! next with zero gaps, which is a strong self-check on the offsets. The
//! constructor/factory pair is the only object creation in the lane. Actors
//! built on the shared base initialiser `0x80164FD0` are the consumers.
//!
//! **Dependencies.** `crate::platform`; the opaque actor/scene callees are
//! documented beside their constants: `0x80164FD0` (actor base init),
//! `0x8016A2A0`/`0x8016A0F0` (model flags), `0x802C7C70` (scene sub-object),
//! `0x80258710` (base constructor) and `0x80257640` (label).
//!
//! **Start here.** [`init_150_node_array`] for the smaller record, then
//! [`d_rail_scn_group_construct`] for the construction path. For the Wave 13 block, start at
//! [`d_panel_obj_mgr_add_panel_obj_list`] (list append) and its three companions, then
//! [`small_score_position_set`] for the coin-pane tick. For Wave 17, start at
//! [`s_f_state_fct_dt_80017060`] (simplest warning teardown), then [`warning_error_info_execute_state_button_select`] (the
//! error-window state step) and [`da_bullet_hit_proc_star`] (the `Wm_en_hit` state).
//!
//! **Glossary.** "Node array" is a flat per-node record owned by the actor, not
//! a linked structure. See `docs/GLOSSARY.md`.

pub(crate) use crate::platform;
pub(crate) use crate::platform::{call1, call2, call3, call4, call5, call6};
pub(crate) use crate::game::layouts::DActor;
use crate::game::vslot;
use crate::game::layouts::{DCc};
use crate::game::layouts::{DaBullet, Unk802FF670};

// ---------------------------------------------------------------------------
// Cross-lane callees (opaque here).
//
// Each constant is the *entry* address of a function owned by another lane.
// They are declared so a reader can see which external effects a translation
// has without leaving this file.
// ---------------------------------------------------------------------------

/// Actor/scene base initialiser (`this, param, 0`) returning 1 on success.
/// `0x80007510` is a 4-byte tail thunk to this address.
///
/// Ghidra: 80164fd0 FUN_80164fd0.c ; thunk at 80007510_thunk_FUN_80164fd0.c
pub(crate) const FN_80164FD0: usize = 0x8016_4FD0;

/// Applies two model/instance flags: `(this, a, b)`.
///
/// Ghidra: 8016a2a0 FUN_8016a2a0.c
pub(crate) const FN_8016A2A0: usize = 0x8016_A2A0;

/// Sets one model/instance flag: `(this, flag, value)`.
///
/// Ghidra: 8016a0f0 FUN_8016a0f0.c
pub(crate) const FN_8016A0F0: usize = 0x8016_A0F0;

/// Configures a sub-object built by [`FN_80164FD0`]:
/// `(sub, &vec2, a, b, c, d)`.
///
/// Ghidra: 802c7c70 FUN_802c7c70.c
pub(crate) const FN_802C7C70: usize = 0x802C_7C70;

/// Base-class constructor forwarding three arguments:
/// `(this, a, b, c)`. Stores `b`/`c` at `+0xDC`/`+0xE0` and ORs
/// `0x60000000` into `+0xCC`.
///
/// Ghidra: 80258710 FUN_80258710.c
pub(crate) const FN_80258710: usize = 0x8025_8710;

/// Applies a "type/label" word to an object: `(this, value)`.
///
/// Ghidra: 80257640 FUN_80257640.c
pub(crate) const FN_80257640: usize = 0x8025_7640;

/// Sets up a sub-object at `this+8` before the actor base initialiser:
/// `(sub, param, 0x20)`.
///
/// Ghidra: 8016a690 FUN_8016a690.c
pub(crate) const FN_8016A690: usize = 0x8016_A690;

/// Creates/flushes a render or resource queue with one selector word.
///
/// Ghidra: 8024d5e0 FUN_8024d5e0.c
pub(crate) const FN_8024D5E0: usize = 0x8024_D5E0;

/// Returns the current render/transform context word.
///
/// Ghidra: 80164b30 FUN_80164b30.c
pub(crate) const FN_80164B30: usize = 0x8016_4B30;

/// Copies a transform/state block into caller storage: `(context, out)`.
///
/// Ghidra: 802540b0 FUN_802540b0.c
pub(crate) const FN_802540B0: usize = 0x8025_40B0;

/// Frees an object when the caller's release flag is positive.
///
/// Ghidra: 802b9280 FUN_802b9280.c
pub(crate) const FN_802B9280: usize = 0x802B_9280;

// ---------------------------------------------------------------------------
// Wave 13 actor-band callees (entry addresses in `0x80014000..0x80040000`).
//
// These are entry points owned by other translation lanes. They are named so
// a reader can see each caller's external effects without leaving this file.
// ---------------------------------------------------------------------------

/// Release-if-positive helper: frees the object only when the second argument
/// is positive.
///
/// `0x80014240` calls it with a zero flag, so in this image the guarded free
/// is skipped and the call has no visible effect.
///
/// Ghidra: 8015f800 FUN_8015f800.c
pub(crate) const FN_8015F800: usize = 0x8015_F800;

/// Reads the byte state selector at `this + 0x0A`.
///
/// This 8-byte leaf is below the 16-byte task minimum, so it is called by
/// address instead of translated.
///
/// Ghidra: 800146c0 FUN_800146c0.c
pub(crate) const FN_800146C0: usize = 0x8001_46C0;

/// Base constructor used by `d_simple_capture_construct`: installs vtable `0x80329670` at
/// `+0x00` and clears `+0x04`.
///
/// Ghidra: 8016a010 FUN_8016a010.c
pub(crate) const FN_8016A010: usize = 0x8016_A010;

/// Fills the 216-byte table at `this + 0x1B4` with ids `0..0x14`, then id
/// `0x19` and the `0xFF` terminator.
///
/// Ghidra: 801c3fe0 FUN_801c3fe0.c
pub(crate) const FN_801C3FE0: usize = 0x801C_3FE0;

/// Initialises the array at `this + 0x04` with ids `9..0x14`.
///
/// Ghidra: 801c4700 FUN_801c4700.c
pub(crate) const FN_801C4700: usize = 0x801C_4700;

/// Applies the 8-byte entries at `this + 0x1B4` to the renderer bitfields
/// until the `0xFF` terminator.
///
/// Ghidra: 801c3a30 FUN_801c3a30.c
pub(crate) const FN_801C3A30: usize = 0x801C_3A30;

/// Applies the 16-byte entries at `this + 0x04` to the renderer fields until
/// the `0xFF` terminator; selector `0` is forwarded to the callee.
///
/// Ghidra: 801c4250 FUN_801c4250.c
pub(crate) const FN_801C4250: usize = 0x801C_4250;

/// Applies the two-bit value stored at `this + 0x2D0` to the renderer field
/// at `0x254` and marks that state dirty.
///
/// Ghidra: 801c5860 FUN_801c5860.c
pub(crate) const FN_801C5860: usize = 0x801C_5860;

/// Computes four viewport-derived words (two origins, two extents) into
/// `this + 0x2C0..+0x2CC` from the global renderer object.
///
/// Ghidra: 801c9cd0 FUN_801c9cd0.c (a 4-byte thunk forwards to this address).
pub(crate) const FN_801C9CD0: usize = 0x801C_9CD0;

/// Prepares the block at `this + 0x28C` from the global renderer state.
///
/// Ghidra: 801c9900 FUN_801c9900.c
pub(crate) const FN_801C9900: usize = 0x801C_9900;

/// Prepares the block at `this + 0x2A8` from the global renderer state.
///
/// Ghidra: 801c9c40 FUN_801c9c40.c
pub(crate) const FN_801C9C40: usize = 0x801C_9C40;

/// Packs the two-bit value from the global renderer field into the word at
/// `this + 0x2D0`.
///
/// Ghidra: 801c5890 FUN_801c5890.c
pub(crate) const FN_801C5890: usize = 0x801C_5890;

/// Commits the block at `this + 0x28C` through `0x801C98B0` and sets renderer
/// state bit 0.
///
/// Ghidra: 802d31d0 FUN_802d31d0.c
pub(crate) const FN_802D31D0: usize = 0x802D_31D0;

/// Commits the six floats at `this + 0x2A8` through `0x801C9C10` and sets
/// renderer state bit 1.
///
/// Ghidra: 802d3200 FUN_802d3200.c
pub(crate) const FN_802D3200: usize = 0x802D_3200;

/// Commits the four words at `this + 0x2C0` through `0x801C9C60` and sets
/// renderer state bit 2.
///
/// Ghidra: 802d3230 FUN_802d3230.c
pub(crate) const FN_802D3230: usize = 0x802D_3230;

/// Sets the global default byte `0x804248CC` through `0x801C8E10`; the
/// argument is the byte stored at `+0x2D4`.
///
/// Ghidra: 802d2f20 FUN_802d2f20.c
pub(crate) const FN_802D2F20: usize = 0x802D_2F20;

/// Sets the global default byte `0x804248CD` through `0x801C8E40`; the
/// argument is the byte stored at `+0x2D5`.
///
/// Ghidra: 802d2f80 FUN_802d2f80.c
pub(crate) const FN_802D2F80: usize = 0x802D_2F80;

/// Sets the global default byte `0x804248CE` through `0x801C8F90`; the
/// argument is the byte stored at `+0x2D6`.
///
/// Ghidra: 802d2fe0 FUN_802d2fe0.c
pub(crate) const FN_802D2FE0: usize = 0x802D_2FE0;

/// Calls the global state poll `0x801DC8B0` with a 1-byte buffer and returns
/// the resulting byte.
///
/// Ghidra: 801dd1d0 FUN_801dd1d0.c (the call at `0x800156E0` goes through a
/// 4-byte thunk at `0x800B54B0`). The callee takes no arguments.
pub(crate) const FN_801DD1D0: usize = 0x801D_D1D0;

/// Adjusts a two-float point in place with the global camera/screen state:
/// `(point2)`. `// inferred:` the exact projection role from its call site.
///
/// Ghidra: 800b33d0 FUN_800b33d0.c
pub(crate) const FN_800B33D0: usize = 0x800B_33D0;

/// Inserts a node into the global sorted list `0x80377AB0`: `(node)`.
///
/// Ghidra: 80163850 FUN_80163850.c (the call at `0x800190F0` goes through a
/// 4-byte thunk at `0x80006EA0`).
pub(crate) const FN_80163850: usize = 0x8016_3850;

// ---------------------------------------------------------------------------
// Wave 17 callees (warning scenes and the "Wm_en_hit" actor).
//
// Every constant is an entry address owned by another lane. Byte-level
// evidence for each call site is in the function doc that uses it; the roles
// below are one-line summaries of the exported C, not recovered symbols.
// ---------------------------------------------------------------------------

/// Release-if-positive helper: frees `obj` only when `release > 0`, then
/// returns `obj`. The warning-scene destructors call it with `0`, so in this
/// image it only performs the null check.
///
/// Ghidra: 8015f9f0 FUN_8015f9f0.c
pub(crate) const FN_8015F9F0: usize = 0x8015_F9F0;

/// Two-stage sub-object cleanup: `(block, release)`. When `block` is non-null
/// it clears `block + 0xAC` through `0x80006AF0` and `block` through
/// `0x80006E30`, then frees `block` only when `release > 0`.
///
/// Ghidra: 800c89a0 FUN_800c89a0.c
pub(crate) const FN_800C89A0: usize = 0x800C_89A0;

/// Returns zero when the layout animation at `(pane_group, -1)` has finished;
/// non-zero while it is still running. `// inferred:` from every caller's
/// `== 0` test before advancing a state.
///
/// Ghidra: 800c9610 FUN_800c9610.c
pub(crate) const FN_800C9610: usize = 0x800C_9610;

/// Plays/starts one layout animation by index: `(pane_group, index)`.
///
/// Ghidra: 800c9490 FUN_800c9490.c
pub(crate) const FN_800C9490: usize = 0x800C_9490;

/// Starts or stops one layout animation slot: `(pane_group, index, mode)`.
///
/// Ghidra: 800c92f0 FUN_800c92f0.c
pub(crate) const FN_800C92F0: usize = 0x800C_92F0;

/// Rebuilds the layout panes after a bind step: `(pane_group)`.
///
/// Ghidra: 800c9560 FUN_800c9560.c
pub(crate) const FN_800C9560: usize = 0x800C_9560;

/// Registers a transform/animation pair with a counter:
/// `(owner, time, id, link, flag)`.
///
/// Ghidra: 800c9a60 FUN_800c9a60.c
pub(crate) const FN_800C9A60: usize = 0x800C_9A60;

/// Returns the current layout/context word (no arguments).
///
/// Ghidra: 800cdc60 FUN_800cdc60.c
pub(crate) const FN_800CDC60: usize = 0x800C_DC60;

/// Resets the global HUD owner `0x8042A2C8`: `(owner, mode)`.
///
/// Ghidra: 8010c780 FUN_8010c780.c
pub(crate) const FN_8010C780: usize = 0x8010_C780;

/// Plays one sound/effect id through a global handle: `(handle, id, flag)`.
///
/// Ghidra: 80195380 FUN_80195380.c
pub(crate) const FN_80195380: usize = 0x8019_5380;

/// Loads an archive and binds it to a pane group: `(group, path, mode)`.
/// Returns the bound object, or null when the archive is missing.
///
/// Ghidra: 800c8cb0 FUN_800c8cb0.c
pub(crate) const FN_800C8CB0: usize = 0x800C_8CB0;

/// Binds a name table to a pane group: `(group, names, count)`.
///
/// Ghidra: 800c8fb0 FUN_800c8fb0.c
pub(crate) const FN_800C8FB0: usize = 0x800C_8FB0;

/// Binds a pane table plus its data table: `(group, panes, data, count)`.
///
/// Ghidra: 800c90f0 FUN_800c90f0.c
pub(crate) const FN_800C90F0: usize = 0x800C_90F0;

/// Returns the root object of a pane group: `(group)`.
///
/// Ghidra: 80007220 FUN_80007220.c
pub(crate) const FN_80007220: usize = 0x8000_7220;

/// Looks up a named object in a pane group: `(group, name)`. The exported
/// helper at this address is a thunk to `0x80007320`.
///
/// Ghidra: 800c8a90 thunk_FUN_80007320.c
pub(crate) const FN_800C8A90: usize = 0x800C_8A90;

/// Binds three position/animation records: `(group, table_a, table_b, id,
/// count)`.
///
/// Ghidra: 800c8f20 FUN_800c8f20.c
pub(crate) const FN_800C8F20: usize = 0x800C_8F20;

/// Binds a pane array into caller storage: `(group, names, out, count)`.
///
/// Ghidra: 800c8dd0 FUN_800c8dd0.c
pub(crate) const FN_800C8DD0: usize = 0x800C_8DD0;

/// Finishes pane setup with two mode words: `(group, a, b)`.
///
/// Ghidra: 800c93d0 FUN_800c93d0.c
pub(crate) const FN_800C93D0: usize = 0x800C_93D0;

/// Commits the pane group after binding: `(group)`.
///
/// Ghidra: 800c9500 FUN_800c9500.c
pub(crate) const FN_800C9500: usize = 0x800C_9500;

/// Constructs the render/transform block at `(out, a, b, c)`.
///
/// Ghidra: 8015fc90 FUN_8015fc90.c
pub(crate) const FN_8015FC90: usize = 0x8015_FC90;

/// Constructs a small sub-object: `(out)`.
///
/// Ghidra: 800c8950 FUN_800c8950.c
pub(crate) const FN_800C8950: usize = 0x800C_8950;

/// Returns the global controller/vibration handler (no arguments).
///
/// Ghidra: 80107f10 FUN_80107f10.c
pub(crate) const FN_80107F10: usize = 0x8010_7F10;

/// Enables or disables vibration on a handler: `(handler, on)`.
///
/// Ghidra: 80108160 FUN_80108160.c
pub(crate) const FN_80108160: usize = 0x8010_8160;

/// Copies/converts a position block: `(out, position)`.
///
/// Ghidra: 8006a4b0 FUN_8006a4b0.c
pub(crate) const FN_8006A4B0: usize = 0x8006_A4B0;

/// Spawns a named effect at a position: `(name, arg, position, a, b)`.
///
/// Ghidra: 8016c890 FUN_8016c890.c
pub(crate) const FN_8016C890: usize = 0x8016_C890;

/// Plays an effect/sound id with a position: `(handle, id, position, flag)`.
///
/// Ghidra: 80197f00 FUN_80197f00.c
pub(crate) const FN_80197F00: usize = 0x8019_7F00;

// ---------------------------------------------------------------------------
// Image constants read through r2 (small data area 2).
//
// Addresses are absolute; the original instruction is `lfs f, disp(r2)` with
// `r2 = 0x80433080`. Values were read out of `work/dol/main.elf`:
//   0x8042B0A0 = 0x00000000 (0.0f)     0x8042B0D0 = 0xFFFFFF00
// ---------------------------------------------------------------------------

/// `r2-0x7FE0` - zero, used to clear floats.
pub(crate) const ZERO_F32_A: usize = 0x8042_B0A0;
/// `r2-0x7FB0` - per-node colour word, image value `0xFFFFFF00`
/// (channels are 0xFF,0xFF,0xFF,0x00 - `// unknown:` which channel is alpha).
pub(crate) const NODE_COLOR_U32: usize = 0x8042_B0D0;

/// Vtable installed by the constructor at `0x8000F460`. Ghidra:
/// `&DAT_802fe448`.
pub(crate) const VTABLE_802FE448: u32 = 0x802F_E448;

/// Vtable installed by the constructor at `0x80014970`. Ghidra:
/// `&DAT_802ff690`.
pub(crate) const VTABLE_802FF690: u32 = 0x802F_F690;

/// `r2-0x7EFC` - image value `0x3F800000`, `f32 1.0`.
pub(crate) const SDA_ONE_F32: usize = 0x8042_B184;

/// `r2-0x7EF8` - image value `0x38C90FDB`, `f32 0.0000958738` = pi/32768.
/// It converts the signed 16-bit angle at `+0x1C` into radians.
pub(crate) const SDA_ANGLE_SCALE: usize = 0x8042_B188;

/// `r2-0x7ED8` - image value `0x00000000`, `f32 0.0`.
pub(crate) const SDA_ZERO_F32: usize = 0x8042_B1A8;

/// `r2-0x7ED0` - image value `0x3F000000`, `f32 0.5`.
pub(crate) const SDA_HALF_F32: usize = 0x8042_B1B0;

/// `r2-0x7E60` - two `f32` values `1.0`, `-1.0`, selected by the state flag
/// of the `Wm_en_hit` actor. The same table is used for the scale sign and
/// for the state-step sign.
pub(crate) const SDA_SIGN_TABLE: usize = 0x8042_B220;

/// `r2-0x7E54` - image value `0x00000000`, `f32 0.0`.
pub(crate) const SDA_ZERO_F32_B: usize = 0x8042_B22C;

/// `r2-0x7E4C` - image value `0x3FE00000`, `f32 1.75` (X scale base).
pub(crate) const SDA_ACTOR_SCALE_X: usize = 0x8042_B234;

/// `r2-0x7E48` - image value `0x3EB33333`, `f32 0.35` (height factor).
pub(crate) const SDA_ACTOR_HEIGHT_FACTOR: usize = 0x8042_B238;

/// `r2-0x7E44` - image value `0x40700000`, `f32 3.75` (Y scale).
pub(crate) const SDA_ACTOR_SCALE_Y: usize = 0x8042_B23C;

/// `r2-0x7E40` - image value `0x45ABE000`, `f32 5504.0` (effect height).
pub(crate) const SDA_ACTOR_EFFECT_Y: usize = 0x8042_B240;

/// `r2-0x7E3C` - image value `0x40300000`, `f32 2.75` (Y scale for the
/// state-1 vector).
pub(crate) const SDA_ACTOR_SCALE_Y_ALT: usize = 0x8042_B244;

/// `r13-0x5730` - pointer to the per-player controller record array; the
/// active player index is at `0x8042A464` and each slot is a pointer. The
/// record's `+0x1C` word holds the button bits tested by `warning_error_info_execute_state_button_select`.
pub(crate) const SDA_CONTROLLER_TABLE: usize = 0x8042_9F50;

/// `r13-0x521C` - signed index of the active player slot.
pub(crate) const SDA_ACTIVE_PLAYER: usize = 0x8042_A464;

/// `r13-0x51F8` - global sound/effect handle used by the warning scenes.
pub(crate) const SDA_WARNING_SOUND_HANDLE: usize = 0x8042_A488;

/// `r13-0x5218` - pointer to the allocation interface whose virtual slot
/// `+0x20` reserves `0x900` bytes for the warning object.
pub(crate) const SDA_WARNING_ALLOCATOR: usize = 0x8042_A468;

/// `r13-0x6F4E` - `u16` global tested before enabling vibration; zero means
/// vibration is allowed.
pub(crate) const SDA_VIBRATION_LOCK: usize = 0x8042_8732;

/// `r13-0x5924` - global sound/effect handle used by the `Wm_en_hit` actor.
pub(crate) const SDA_ACTOR_EFFECT_HANDLE: usize = 0x8042_9D5C;

/// `r13-0x53B8` - global HUD owner passed to `0x8010C780`.
pub(crate) const SDA_HUD_OWNER: usize = 0x8042_A2C8;

/// String `"Wm_en_hit"` at `0x803017C0`, used as the effect name by the
/// `Wm_en_hit` actor state steps.
pub(crate) const STR_WM_EN_HIT: u32 = 0x8030_17C0;

/// Empty BSS event objects used as the argument of the warning scenes'
/// vtable slot `+0x18` (`(state, event)`).
pub(crate) const EVENT_803520F8: u32 = 0x8035_20F8;
pub(crate) const EVENT_80352178: u32 = 0x8035_2178;
pub(crate) const EVENT_803521F8: u32 = 0x8035_21F8;
pub(crate) const EVENT_80352238: u32 = 0x8035_2238;
pub(crate) const EVENT_803522F8: u32 = 0x8035_22F8;
pub(crate) const EVENT_80352338: u32 = 0x8035_2338;
pub(crate) const EVENT_80352378: u32 = 0x8035_2378;

// ---------------------------------------------------------------------------
// Classic-controller warning scene tables (`0x803009E8` is the base of the
// string block; the constants are absolute because they are passed to opaque
// layout helpers).
// ---------------------------------------------------------------------------

/// `"extensionControllerClasic/extensionControllerClasic.arc"`.
pub(crate) const ARC_CLASSIC_CONTROLLER: u32 = 0x8030_0AC8;
/// `"extensionControllerClasic_05.brlyt"`.
pub(crate) const BRLYT_CLASSIC_CONTROLLER: u32 = 0x8030_0B00;
/// Three-name table (pane names).
pub(crate) const PANES_CLASSIC_3: u32 = 0x8030_0A74;
/// Three-pane table bound with [`PANES_CLASSIC_3`].
pub(crate) const PANES_CLASSIC_3B: u32 = 0x8030_0A8C;
/// Data table passed as the third argument of `0x800C90F0`.
pub(crate) const DATA_802EE018: u32 = 0x802E_E018;
/// `"T_player"` name used by the classic-controller scene.
pub(crate) const NAME_T_PLAYER: u32 = 0x8030_0B24;
/// Two-name table at `r13-0x7EF0` (`0x80427790`).
pub(crate) const TABLE_80427790: u32 = 0x8042_7790;
/// Float table at `r2-0x7EA8` (`0x8042B1D8`).
pub(crate) const TABLE_8042B1D8: u32 = 0x8042_B1D8;
/// Three-name table at `r13-0x7EE8` (`0x80427798`).
pub(crate) const TABLE_80427798: u32 = 0x8042_7798;
/// Empty BSS event object for the classic-controller scene.
pub(crate) const EVENT_803523F8: u32 = 0x8035_23F8;

/// Vtables and sub-vtables installed by `warning_other_ct`.
pub(crate) const VT_80300B30: u32 = 0x8030_0B30;
pub(crate) const VT_80300B40: u32 = 0x8030_0B40;
pub(crate) const VT_80300B70: u32 = 0x8030_0B70;
pub(crate) const VT_802FEAF8: u32 = 0x802F_EAF8;
pub(crate) const VT_80300BA0: u32 = 0x8030_0BA0;
pub(crate) const VT_80300BB8: u32 = 0x8030_0BB8;

/// Global array of pane-group owners indexed by the word at `this + 0x218`.
pub(crate) const SDA_PANE_GROUP_TABLE: usize = 0x8037_7C88;

/// `r13-0x5200` - pointer to a global frame object; its `u16` at `+0x06` is
/// the counter consumed by `small_score_scissor_mask_set`. `// unknown:` owner and reset site.
pub(crate) const SDA_FRAME_COUNTER_PTR: usize = 0x8042_A480;

/// Three consecutive default bytes (`0x804248CC..0x804248CE`) copied into the
/// `+0x2D4..+0x2D6` fields by `gx_state_save_save`. The region is BSS at boot, so the
/// translation reads it at runtime instead of assuming zero.
pub(crate) const SDA_DEFAULT_FLAGS: usize = 0x8042_48CC;

// ---------------------------------------------------------------------------
// Local helpers.
// ---------------------------------------------------------------------------

/// Reads a big-endian `f32` word without changing its bit pattern.
#[inline]
pub(crate) unsafe fn read_f32(addr: usize) -> f32 {
    f32::from_bits(platform::read_u32(addr))
}

/// Writes a big-endian `f32` word without changing its bit pattern.
#[inline]
pub(crate) unsafe fn write_f32(addr: usize, value: f32) {
    platform::write_u32(addr, value.to_bits());
}

// ===========================================================================
// 3. Actor base-constructor variants and release helpers
// ===========================================================================

/// Calls a no-argument function that returns `u32`.
#[inline]
pub(crate) unsafe fn call0_r(addr: usize) -> u32 {
    let f = crate::platform::guest_fn!(addr, fn() -> u32);
    f()
}

/// Calls a PowerPC function with six `f32` arguments in `f1..f13`.
///
/// `crate::platform::call6` passes integer registers; the original
/// `0x802D3200` call uses floating registers, so this local helper keeps the
/// argument class correct.
#[inline]
pub(crate) unsafe fn call6_f32(
    addr: usize,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    e: f32,
    f: f32,
) {
    let func = crate::platform::guest_fn!(addr, fn(f32, f32, f32, f32, f32, f32));
    func(a, b, c, d, e, f)
}

/// A 48-byte, 8-byte-aligned scratch block used by [`d_rail_scn_group_g3d_proc`].
///
/// The original builds a 48-byte transform/state block on the stack and passes
/// its address to `0x802540B0` and to the per-entry callbacks.
#[repr(C, align(8))]
pub(crate) struct Scratch48(pub(crate) [u8; 48]);

impl Scratch48 {
    /// Reserves the zeroed guest scratch buffer.
    #[inline]
    pub(crate) fn new() -> Self {
        Self([0u8; 48])
    }

    /// Returns the guest address of the scratch buffer.
    #[inline]
    pub(crate) fn addr(&mut self) -> u32 {
        self.0.as_mut_ptr() as u32
    }
}

/// Releases a warning-scene object after offering its `+0x18` sub-object to
/// the guarded release helper.
///
/// # Original
/// - Ghidra: `FUN_800170A0` at `0x800170A0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800170a0_FUN_800170a0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` (a no-op release in this image) and
/// frees `this` when `release > 0`.
///
/// # Safety
/// `this + 0x18` must be readable when `this` is non-null.
///
/// # Confidence
/// high.
pub unsafe fn s_state_mgr_destroy_800170a0(this: usize, release: i32) -> usize {
    if this != 0 {
        // observed 0x800170C4: `addic. r3, r3, 0x18` - the sub-object guard.
        let sub = this + 0x18;
        if sub != 0 {
            let _ = call2(FN_8015F9F0, sub as u32, 0);
        }
        if release > 0 {
            let _ = call1(FN_802B9280, this as u32);
        }
    }
    this
}

/// Releases a warning object after offering its `+0x18` sub-object to the
/// guarded release helper.
///
/// # Original
/// - Ghidra: `FUN_80018DD0` at `0x80018DD0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80018dd0_FUN_80018dd0.c`
///
/// # Arguments
/// * `this` - object to release; may be null.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x8015F9F0(this + 0x18, 0)` and frees `this` when `release > 0`.
///
/// # Safety
/// `this + 0x18` must be readable when `this` is non-null.
///
/// # Confidence
/// high.
pub unsafe fn s_state_mgr_destroy_80018dd0(this: usize, release: i32) -> usize {
    if this != 0 {
        let sub = this + 0x18;
        if sub != 0 {
            let _ = call2(FN_8015F9F0, sub as u32, 0);
        }
        if release > 0 {
            let _ = call1(FN_802B9280, this as u32);
        }
    }
    this
}

// ===========================================================================
// 12. "Wm_en_hit" actor state steps (0x8001DF60..0x8001E850)
//
// A small actor family whose state steps write `+0x3F0` (variant flag) and
// `+0x3F4` (next state), scale the actor through vtable slot `+0x150`, and
// spawn the "Wm_en_hit" effect at the actor position. `da_bullet_revenge_callback` is the
// per-frame dispatch body; the remaining five are the state entry points.
// ===========================================================================

/// Shared tail of the three hit-state entry points.
///
/// Writes the variant flag, builds the 3-float scale vector
/// `[(1.75 + 0.35*|height|) * ±1, y_scale, 0.0]`, calls vtable slot `+0x150`,
/// spawns the `"Wm_en_hit"` effect at `+0x1D8..+0x1E0`, converts the actor
/// position through `0x8006A4B0`, plays effect `0x1A4`, and stores
/// `next_state` at `+0x3F4`.
///
/// This is the common body of `0x8001E1C0`, `0x8001E2E0` and `0x8001E400`;
/// it has no address of its own.
///
/// # Arguments
/// * `this` - actor; scale target and effect fields.
/// * `other` - the hit record's owner (`hit + 4`); its `+0xE8` height feeds
///   the scale.
/// * `flag` - 0 or 1 selector written to `+0x3F0`.
/// * `y_scale` - `3.75` for `0x8001E1C0`, `2.75` for the other two.
/// * `scale_mode` - third argument of the scale call (`0x1000`/`0xC00`).
/// * `next_state` - value stored at `+0x3F4`.
///
/// # Returns
/// `1` (the original returns a constant success value).
///
/// # Safety
/// `this`, `other` and both vtables must be valid.
///
/// # Confidence
/// high for the arithmetic: `fabs` + `frsp` produce `|height|`, the `lfsx`
/// selects the ±1 table entry, and the two `fmuls`/`fadds` order matches
/// Ghidra's expression.
pub(crate) unsafe fn actor_hit_state_step(
    this: usize,
    other: usize,
    flag: u32,
    y_scale: f32,
    scale_mode: u32,
    next_state: u32,
) -> u32 {
    let bullet = DaBullet::at(this);
    bullet.set_unk_3f0(flag);

    // observed: `fabs f2`/`frsp f5` for |height|, `lfsx` from the ±1 table.
    let mut scale = crate::platform::GuestLocal::new( [0.0f32; 3]);
    scale[0] = (read_f32(SDA_ACTOR_SCALE_X)
        + read_f32(SDA_ACTOR_HEIGHT_FACTOR)
            * DActor { addr: other as u32 }.as_d_base_actor().speed().x().abs())
        * read_f32(SDA_SIGN_TABLE + flag as usize * 4);
    scale[1] = y_scale;
    scale[2] = read_f32(SDA_ZERO_F32_B);

    let vtable = platform::read_u32(this + DaBullet::OFFSET_VPTR) as usize;
    let set_scale = platform::read_u32(vtable + vslot::DA_BULLET_SET_LAUNCH_MOTION) as usize;
    let _ = call3(
        set_scale,
        this as u32,
        scale.as_mut_ptr() as u32,
        scale_mode,
    );

    // observed: the effect position is +0x1D8/+0x1DC with 5504.0 as Z.
    let mut effect_position = crate::platform::GuestLocal::new( [0.0f32; 3]);
    // `+0x90`/`+0x94` of the actor's `dCc_c`: not fields of that layout yet.
    let cc = DActor::at(this).cc().addr as usize;
    let cc_view = DCc::at(cc);
    effect_position[0] = cc_view.unk_90();
    effect_position[1] = cc_view.unk_94();
    effect_position[2] = read_f32(SDA_ACTOR_EFFECT_Y);
    let _ = call5(
        FN_8016C890,
        STR_WM_EN_HIT,
        0,
        effect_position.as_ptr() as u32,
        0,
        0,
    );

    // observed: 0x20-byte stack block filled from the actor position.
    let mut position = crate::platform::GuestLocal::new( [0u8; 0x20]);
    let pos_ptr = DActor { addr: this as u32 }.as_d_base_actor().pos().addr;
    let _ = call2(FN_8006A4B0, position.as_mut_ptr() as u32, pos_ptr);
    let _ = call4(
        FN_80197F00,
        platform::read_u32(SDA_ACTOR_EFFECT_HANDLE),
        0x1A4,
        position.as_ptr() as u32,
        0,
    );

    bullet.set_unk_3f4(next_state);
    1
}

// ===========================================================================
// Wave 273 lane E - untabled gap body in the 0x8001 main-DOL band (`_E273`)
// ===========================================================================
//
// One prologue-shaped body that no documented extent covered and that the
// wave-266 sweep (`work/wave266/e_candidates.tsv`) listed as still untranslated.
// It was re-walked against `work/dol/main.elf` for this wave: the first word is
// `stwu r1,-0x10(r1)` + `mflr r0`, the recursive descent ends on a single
// `blr` at `0x80014B70`, and no extent in `src/` starts or overlaps the address
// (the two zero words at `0x80014B28`/`0x80014B2C` precede it and the eight
// padding bytes at `0x80014B74..0x80014B80` follow it).
//
// | address | extent | bytes | role |
// |---|---|---|---|
// | `0x80014B30` | `0x80014B30..0x80014B74` | 68 | constructor for the class whose vtable is `0x802FF670` |

/// `0x802FF670`: vtable installed at `this + 0` by [`init_base_object_80014b30`]. Its two
/// RTTI header words are zero; the methods are `0x80014B80`, `0x8000F720`,
/// `0x8016A090`, `0x8016A0E0`, `0x80014BF0` and `0x80014EF0`.
pub(crate) const W273_VTABLE_802FF670: u32 = 0x802F_F670;

/// Constructs an object of the class whose vtable is `0x802FF670`.
///
/// The body is the standard CodeWarrior constructor sequence, identical to the
/// sibling [`d_simple_capture_construct`] except for the vtable word: run the base constructor
/// `0x8016A010`, overwrite the vtable at `+0x00`, clear the word at `+0x08`.
/// The class name is not recovered; the vtable sits directly before the
/// `0x802FF690` table installed by [`d_simple_capture_construct`] in the same data block.
///
/// # Original (untabled)
/// - Ghidra: none - no `functions.tsv` row and no export file for `0x80014B30`.
/// - Extent: `0x80014B30..0x80014B74` (68 bytes), ending at the `blr` at
///   `0x80014B70`; two zero words precede it and eight zero bytes follow at
///   `0x80014B74..0x80014B80`.
/// - Reach: no `b` or `bl` in the executable segments targets it and no data
///   word names it.
/// - Table: the vtable `0x802FF670` that it installs is not itself named by a
///   `lis`/`addi` pair inside translated code; the class has no caller in
///   `main.dol`.
/// - Observed: `stwu r1,-0x10(r1)`; `mflr r0`; `stw r0,0x14(r1)`;
///   `stw r31,0xC(r1)`; `mr r31,r3`; `bl 0x8016A010`; `lis r3,0x8030`;
///   `li r0,0`; `addi r3,r3,-0x990` (`0x802FF670`); `stw r3,0(r31)`;
///   `mr r3,r31`; `stw r0,8(r31)`; epilogue; `4E800020 bclr 20,0` (blr).
///
/// # Arguments
/// - `this`: object to construct; at least `0x0C` writable bytes.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Runs the base constructor, writes the vtable word and clears `+0x08`.
///
/// # Safety
/// `this` must be writable through `+0x08` and accepted by `0x8016A010`.
///
/// # Confidence
/// high - the call, the address pair and both stores are literal; low for the
/// class identity (no RTTI name and no caller in `main.dol`).
pub unsafe fn init_base_object_80014b30(this: usize) -> usize {
    // observed 0x80014B44: Ghidra prints no argument, but r3 is still `this`.
    let _ = call1(FN_8016A010, this as u32);
    let object = Unk802FF670::at(this);
    platform::write_u32(this + Unk802FF670::OFFSET_VPTR, W273_VTABLE_802FF670);
    object.set_unk_08(0);
    this
}

// Functions moved to one file per class (docs/LAYOUT.md), re-exported so
// their old paths keep working.
#[allow(unused_imports)]
mod moved {}
#[allow(unused_imports)]
pub use crate::enemies::bullet::*;
#[allow(unused_imports)]
pub use crate::framework::d3d::*;
#[allow(unused_imports)]
pub use crate::framework::gx_state_save::*;
#[allow(unused_imports)]
pub use crate::framework::simple_capture::*;
#[allow(unused_imports)]
pub use crate::framework::vec3::*;
#[allow(unused_imports)]
pub use crate::hud::small_score::*;
#[allow(unused_imports)]
pub use crate::menus::warning_error_info::*;
#[allow(unused_imports)]
pub use crate::menus::warning_nunchuk::*;
#[allow(unused_imports)]
pub use crate::menus::warning_other::*;
#[allow(unused_imports)]
pub use crate::scenes::proc_share_proc::*;
#[allow(unused_imports)]
pub use crate::stage::panel_obj_list::*;
#[allow(unused_imports)]
pub use crate::stage::panel_obj_mgr::*;
#[allow(unused_imports)]
pub use crate::stage::rail_scn_group::*;
#[allow(unused_imports)]
pub use crate::world_map::course_select_guide::*;
#[allow(unused_imports)]
pub use crate::world_map::lib_::*;
