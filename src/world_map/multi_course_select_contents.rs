//! `dMultiCourseSelectContents_c`: one selectable entry panel of the
//! multiplayer course select, 31 functions.
//!
//! Start at [`d_multi_course_select_contents_ctor`] (its first function). The fields are typed by the
//! [`DMultiCourseSelectContents`] view of guest memory
//! (`layouts/worldmap/dMultiCourseSelectContents_c.json`); engine calls are
//! named in [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bases::*;
use crate::game::layouts::DInfo;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::WmByteCell;
use crate::game::layouts::Rec80630bf0Entry;
use crate::game::layouts::{DMultiCourseSelectContents, FBase, MultiCourseSelectContentsUnk288, RecDMultiCourseSelectContentsInitializeStateClearAnimeEndWaitThis};
use super::engine::*;

/// Data table at `0x807C_7BA8`, indexed by `get_course_name_pane_id_80630660`.
const TBL_807C7BA8: usize = 0x807C_7BA8;

/// Data table at `0x807C_7BF0`, indexed by `refresh_course_preview_panes_806306c0`.
const TBL_807C7BF0: usize = 0x807C_7BF0;

/// Data table at `0x807D_D420`, indexed by `get_tbl_80630800`.
const TBL_807DD420: usize = 0x807D_D420;

/// Data table at `0x807D_D5D8`, indexed by `refresh_texture_banner_80630820`.
const TBL_807DD5D8: usize = 0x807D_D5D8;

/// `"MultiCourseSelectContents_03.brlyt"`
const STR_MULTICOURSESELECTCONTENTS_03_BRLYT: usize = 0x807D_CFB0;
/// `"Wm_2d_multiclear"`
const STR_WM_2D_MULTICLEAR: usize = 0x807D_D638;
/// `"MultiCorseSelectTexture/"`
const STR_MULTICORSESELECTTEXTURE: usize = 0x807D_D600;
/// `"MultiCorseSelectTexture"`
const STR_MULTICORSESELECTTEXTURE_D620: usize = 0x807D_D620;
/// `"dMultiCourseSelectContents_c::StateID_DispWait"`
const STR_DMULTICOURSESELECTCONTENTS_C_STATEID_DISPWAIT: usize = 0x807D_D8AC;
/// `"dMultiCourseSelectContents_c::StateID_ActionWait"`
const STR_DMULTICOURSESELECTCONTENTS_C_STATEID_ACTIONWAIT: usize = 0x807D_D8DC;
/// `"dMultiCourseSelectContents_c::StateID_OnAnimeEndWait"`
const STR_DMULTICOURSESELECTCONTENTS_C_STATEID_ONANIMEENDWAIT: usize = 0x807D_D910;
/// `"dMultiCourseSelectContents_c::StateID_HitAnimeEndWait"`
const STR_DMULTICOURSESELECTCONTENTS_C_STATEID_HITANIMEENDWAIT: usize = 0x807D_D948;
/// `"dMultiCourseSelectContents_c::StateID_PauseAnimeEndWait"`
const STR_DMULTICOURSESELECTCONTENTS_C_STATEID_PAUSEANIMEENDWAIT: usize = 0x807D_D980;
/// `"dMultiCourseSelectContents_c::StateID_OffAnimeEndWait"`
const STR_DMULTICOURSESELECTCONTENTS_C_STATEID_OFFANIMEENDWAIT: usize = 0x807D_D9B8;
/// `"dMultiCourseSelectContents_c::StateID_ClearAnimeEndWait"`
const STR_DMULTICOURSESELECTCONTENTS_C_STATEID_CLEARANIMEENDWAIT: usize = 0x807D_D9F0;
/// `dMultiCourseSelectContents_c`'s vtable.
const VTABLE: u32 = 0x807D_D650;


/// Constructs a `dMultiCourseSelect_c` screen in place.
///
/// Runs the actor base constructor `0x8006C420`, installs the class vtable
/// `0x807DD650` at `+0x60`, and builds the NW4R layout at `+0x70`. The
/// interface group at `+0x208..+0x21C` uses context `0x80826408`, then
/// `+0x208` is replaced by the final interface vtable `0x807DD6A0`.
/// `+0x290` is cleared and `+0x298` receives the low five bits of the
/// object word at `+0x04`.
///
/// # Original
/// `FUN_8062fef0`, `0x8062FEF0`, 188 bytes,
/// `work/ghidra/rel-d_basesNP/export/8062fef0_FUN_8062fef0.c`.
/// `// synthetic base: 0x80600000` (analysis address, not a runtime address).
///
/// # Arguments
/// * `actor` - storage for the new object, already allocated by the caller.
///
/// # Returns
/// `actor` unchanged.
///
/// # Side effects
/// Calls `0x8006C420`, `0x800C8950` and `0x8015FC90`; writes `+0x60`, `+0x208..+0x220`, `+0x290` and `+0x298`.
///
/// # Safety
/// `actor` must point to at least 0x29C writable bytes and the
/// base/NW4R constructors must be initialised.
///
/// # Confidence
/// medium - the body is explicit; the class attribution is `// inferred:`
/// from the adjacent `dMultiCourseSelect_c` table and vtable family.
pub unsafe fn d_multi_course_select_contents_ctor(actor: usize) -> usize {
    let contents = DMultiCourseSelectContents::at(actor);
    let fbase = FBase::at(actor);
    // observed: Ghidra drops the `this` argument of the base constructor.
    abi_call1!(D_BASE_CT, actor);
    platform::write_u32(actor + DMultiCourseSelectContents::OFFSET_VPTR, crate::platform::rel(VTABLE));
    abi_call1!(LYT_BASE_CT, contents.layout().addr());
    contents.set_unk_208(crate::platform::rel(0x807D_D6D0));
    contents.set_unk_20c(crate::platform::rel(0x807D_1018));
    contents.set_unk_210(crate::platform::rel(0x807D_D700));
    contents.set_unk_214(crate::platform::rel(0x807D_D718));
    contents.set_unk_218(actor as u32);
    contents.set_unk_21c(0);
    // unknown: 0x8015FC90 builds the NW4R interface wrapper.
    abi_call4!(
        S_STATE_METHOD_USR_FI_CT,
        actor + 0x220,
        actor + 0x20C,
        actor + 0x210,
        crate::platform::rel(0x8082_6408u32)
    );
    contents.set_unk_208(crate::platform::rel(0x807D_D6A0));
    contents.set_unk_290(0);
    contents.set_unk_298((fbase.params() & 0x1F) as i32);
    actor
}

/// Releases a course-select screen state object and returns it.
///
/// # Original
/// `FUN_80630030`, `0x80630030`, 96 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630030_FUN_80630030.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state object; may be null.
/// * `free` - when positive, the storage is released through `0x802B9280`.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Destroys the `+0x18` member through `0x8015F9F0` and optionally frees
/// `state`.
///
/// # Safety
/// `state` must be null or a live object with a constructed `+0x18` member.
///
/// # Confidence
/// high - both guards, both calls and the return are literal; the `+0x18`
/// comparison is preserved even though it can only fail for `state == -0x18`.
pub unsafe fn release_state_object_80630030(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Byte-identical twin of [`release_state_object_80630030`] at the next entry point.
///
/// # Original
/// `FUN_80630090`, `0x80630090`, 100 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630090_FUN_80630090.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// Same as [`release_state_object_80630030`].
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Same as [`release_state_object_80630030`].
///
/// # Safety
/// Same as [`release_state_object_80630030`].
///
/// # Confidence
/// high - the export body matches `0x80630030` statement for statement.
pub unsafe fn release_state_object_80630090(state: usize, free: i32) -> usize {
    if state != 0 {
        if state + 0x18 != 0 {
            abi_call2!(S_STATE_METHOD_DT, state + 0x18, 0);
        }
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Loads `MultiCourseSelectContents_03.brlyt` and its pane groups.
///
/// The function only runs when the resource word at `+0xF4` is non-zero. It
/// installs the layout through the `+0x78` virtual slot `+0x14`, binds the
/// `MultiCourseSelectContents_03_onB` animation set, the `A00_corse` picture
/// set, the seven `P_enpty` panes at `+0x248`, the eight `T_corseNum_00`
/// panes at `+0x264` and the two `N_courseInfo_00` panes at `+0x284`, and
/// publishes the root pane at `+0x244`.
///
/// # Original
/// `FUN_80630360`, `0x80630360`, 220 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630360_FUN_80630360.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen (layout at `+0x70`).
///
/// # Returns
/// `true` when the screen already had a resource pending at `+0xF4`, `false`
/// otherwise.
///
/// # Side effects
/// Mounts the layout, starts the named animation/panes, and stores the root
/// pane pointer at `+0x244`.
///
/// # Safety
/// `this` must be a live screen whose `+0x78` word points at a valid layout
/// vtable.
///
/// # Confidence
/// high - every string, pane count and call argument is literal in the export;
/// the `+0xF4` word's exact owner is `// unknown:`.
pub unsafe fn load_contents_layout_and_panes_80630360(this: usize) -> bool {
    let contents = DMultiCourseSelectContents::at(this);
    let present = contents.layout().resource_accessor() != 0;
    if present {
        let layout_vtable = contents.layout().sub_vtable() as usize;
        let load_layout = platform::read_u32(layout_vtable + crate::game::vslot::D2D_MULTI_BUILD) as usize;
        abi_call3!(load_layout, contents.layout().addr(), crate::platform::rel(STR_MULTICOURSESELECTCONTENTS_03_BRLYT), 0);
        abi_call3!(LYT_BASE_ANIME_RES_REGISTER, contents.layout().addr(), crate::platform::rel(0x807D_CE10u32), 6);
        abi_call4!(LYT_BASE_GROUP_REGISTER, contents.layout().addr(), crate::platform::rel(0x807D_CE50u32), crate::platform::rel(0x807C_7B90u32), 6);
        let root = abi_call1!(MULTI_GET_ROOT_PANE, contents.layout().addr());
        contents.set_unk_244(root);
        abi_call4!(LYT_BASE_P_PANE_REGISTER, contents.layout().addr(), crate::platform::rel(0x807D_CECCu32), this + 0x248, 7);
        abi_call4!(LYT_BASE_T_PANE_REGISTER, contents.layout().addr(), crate::platform::rel(0x807D_CF68u32), this + 0x264, 8);
        abi_call4!(LYT_BASE_N_PANE_REGISTER, contents.layout().addr(), crate::platform::rel(0x807D_CFA8u32), this + 0x284, 2);
    }
    present
}

/// Writes a decimal course number into one of the screen's text panes.
///
/// The digit count is computed by the same signed divide-by-ten loop as the
/// C, then `0x800CDDB0` formats the number into a 16-byte stack buffer and
/// `0x800C9A60` draws it. `0x800CDC60` supplies the text-object argument that
/// Ghidra leaves as `uVar2`.
///
/// # Original
/// `FUN_80630560`, `0x80630560`, 180 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630560_FUN_80630560.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `_this` - owner screen; unused by the export.
/// * `value` - number to format.
/// * `arg3` - argument forwarded to `0x800C9A60` (role `// unknown:`).
/// * `target` - pane/text object that receives the label.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes a stack buffer and draws into the target pane.
///
/// # Safety
/// `target` must be a live text pane and the NW4R routines initialised.
///
/// # Confidence
/// medium - the loop, 16-byte buffer and six call arguments are literal; the
/// callee roles and `arg3` are `// inferred:` from their positions.
pub unsafe fn write_course_number_text_80630560(_this: usize, value: i32, arg3: u32, target: u32) {
    let style = call0_ret(0x800C_DC60);
    let mut digits = 1i32;
    let mut rest = value;
    while 9 < rest {
        digits += 1;
        rest = rest / 10 + (rest >> 31);
        rest -= rest >> 31;
    }
    let mut text = crate::platform::GuestLocal::new( [0u8; 0x28]);
    abi_call5!(D_MESSAGE_ITOA_CUSTOM, value, text.as_mut_ptr(), 0x10, digits, 0);
    abi_call6!(LYT_TEXT_BOX_SET_MESSAGE, target, style, 0x32, arg3, 1, text.as_mut_ptr());
}

/// Shows the numbered course label on the `+0x274` pane.
///
/// # Original
/// `FUN_80630620`, `0x80630620`, 52 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630620_FUN_80630620.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
/// * `index` - course index; the label displays `index + 1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Turns the `+0x274` pane on, the `+0x278` pane off, and writes
/// `index + 1` through [`write_course_number_text_80630560`] with style `0x2A`.
///
/// # Safety
/// `this` must be a live screen with constructed panes at `+0x274`/`+0x278`.
///
/// # Confidence
/// medium - the two bit writes and the call are literal; the pane roles are
/// `// inferred:` from the surrounding number/name pane groups.
pub unsafe fn show_course_number_label_80630620(this: usize, index: i32) {
    let contents = DMultiCourseSelectContents::at(this);
    let number_pane = contents.unk_274();
    let empty_pane = contents.unk_278();
    pane_selected(number_pane as usize, true);
    pane_selected(empty_pane as usize, false);
    write_course_number_text_80630560(this, index + 1, 0x2A, number_pane);
}

/// Returns the course-name pane id for a course index.
///
/// Index `0x17` or `0x18` in mode `8` returns the special id `0x2F`; every
/// other index reads the four-byte table at `0x807C7BA8` with an origin of
/// `0x14`.
///
/// # Original
/// `FUN_80630660`, `0x80630660`, 92 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630660_FUN_80630660.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen; `+0x29C` is the current mode.
/// * `index` - course index.
///
/// # Returns
/// The pane/label id, or `0x2F` for the two special courses in mode `8`.
///
/// # Side effects
/// Clears bit 0 of the `+0x274` pane's `+0xBB` flags and sets it on the
/// `+0x278` pane; one table read.
///
/// # Safety
/// `this` must be a live screen.
///
/// # Confidence
/// medium - the arithmetic and the table base are literal; the table's exact
/// label meaning is `// unknown:`.
pub unsafe fn get_course_name_pane_id_80630660(this: usize, index: i32) -> u32 {
    let contents = DMultiCourseSelectContents::at(this);
    // observed 0x80630660..0x80630688: before any test, the `+0x274` pane is
    // hidden and the `+0x278` pane shown (bit 0 of `+0xBB`).
    pane_selected(contents.unk_274() as usize, false);
    pane_selected(contents.unk_278() as usize, true);
    if (index as u32).wrapping_sub(0x17) < 2 && contents.unk_29c() == 8 {
        return 0x2F;
    }
    platform::read_u32(crate::platform::rel(TBL_807C7BA8) + ((index - 0x14) as usize) * 4)
}

/// Refreshes the preview panes for the currently selected course.
///
/// The function wraps the selected index into `0..9`, reads the four-byte
/// table at `0x807C7BF0`, and chooses between two pane groups: values below
/// `0x14` show the numbered label on `+0x274`, larger values show the
/// translated name on `+0x268`. It then clears `+0x264`/`+0x26C`/`+0x278`
/// and shows `+0x270`/`+0x274`.
///
/// # Original
/// `FUN_806306c0`, `0x806306c0`, 316 bytes,
/// `work/ghidra/rel-d_basesNP/export/806306c0_FUN_806306c0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Toggles six panes and either formats a number or draws a name string.
///
/// # Safety
/// `this` must be a live screen with all six pane pointers initialised.
///
/// # Confidence
/// medium - the table lookup and pane writes are literal; Ghidra drops the
/// second argument of the `0x80630660` call, which is restored here as the
/// computed course index (`// inferred:`).
pub unsafe fn refresh_course_preview_panes_806306c0(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    let style = call0_ret(0x800C_DC60);
    let mut index = contents.unk_298();
    if index > 9 {
        index -= 10;
    }
    // observed 0x806306fc: r4 is the table word itself; the else arm forwards it
    // unchanged to 0x80630660 (which subtracts 0x14), not the course index.
    let kind = platform::read_i32(crate::platform::rel(TBL_807C7BF0) + index as usize * 4);
    if kind < 0x14 {
        pane_selected(contents.unk_274() as usize, true);
        pane_selected(contents.unk_268() as usize, false);
        crate::platform::in_frame(crate::platform::rel(0x8063_0560u32), || write_course_number_text_80630560(this, index + 1, 0x2A, contents.unk_274()));
    } else {
        pane_selected(contents.unk_274() as usize, false);
        pane_selected(contents.unk_268() as usize, true);
        let label = get_course_name_pane_id_80630660(this, kind);
        abi_call5!(
            LYT_TEXT_BOX_SET_MESSAGE,
            contents.unk_268(),
            style,
            0x32,
            label,
            0
        );
    }
    pane_selected(contents.unk_264() as usize, false);
    pane_selected(contents.unk_26c() as usize, false);
    pane_selected(contents.unk_270() as usize, true);
    pane_selected(contents.unk_274() as usize, true);
    pane_selected(contents.unk_278() as usize, false);
}

/// Returns one entry of the `im_W1_1.tpl` texture-name table.
///
/// # Original
/// `FUN_80630800`, `0x80630800`, 28 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630800_FUN_80630800.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `_this` - owner object; unused by the export.
/// * `row` - first index, multiplied by ten.
/// * `column` - added to the scaled row index.
///
/// # Returns
/// The pointer stored at `0x807DD420 + (row * 10 + column) * 4`.
///
/// # Side effects
/// None; one table read.
///
/// # Safety
/// The index must stay inside the `im_W1_1.tpl` pointer table.
///
/// # Confidence
/// medium - the address arithmetic is literal; the exact table extent is
/// `// unknown:`.
pub unsafe fn get_tbl_80630800(_this: usize, row: i32, column: i32) -> u32 {
    platform::read_u32(crate::platform::rel(TBL_807DD420) + (row * 10 + column) as usize * 4)
}

/// Clears the pending cursor sound/effect latch at `+0x2A4`.
///
/// When the latch is set and `+0x292` is non-zero, kind `1` replays
/// `0x800B44D0` on the `+0x284` object and kind `2` replays `0x8010C780` on
/// the manager word `0x8042A2C8`. The latch is always cleared afterwards.
///
/// # Original
/// `FUN_80630de0`, `0x80630de0`, 124 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630de0_FUN_80630de0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Replays one sound/effect call and writes `+0x2A4 = 0`.
///
/// # Safety
/// `this` must be a live screen and the sound manager must be initialised.
///
/// # Confidence
/// high - both kind branches and the final clear are literal; the meaning of
/// the two callees is `// inferred:` from their arguments.
pub unsafe fn apply_pending_cursor_change_80630de0(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    let kind = contents.unk_2a4();
    if kind != 0 {
        if contents.unk_292() != 0 {
            if kind == 1 {
                abi_call3!(D_GAME_COM_SELECT_CURSOR_SETUP, contents.unk_284(), 1, 0);
            }
            if kind == 2 {
                abi_call2!(D_SELECT_CURSOR_CANCEL, platform::read_u32(0x8042_A2C8), 1);
            }
        }
        contents.set_unk_2a4((0) as i32);
    }
}

/// Copies the `+0x288` transform block and spawns `Wm_2d_multiclear`.
///
/// Sixteen words are gathered from the object at `+0x288` into a stack
/// record, with `0x807C7B88` copied into slot 2 and the first/second words
/// duplicated into slots 7 and 11. `0x800B37E0` prepares the record and
/// `0x8016C890` spawns the `Wm_2d_multiclear` effect at the origin.
///
/// # Original
/// `FUN_80630e60`, `0x80630e60`, 212 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630e60_FUN_80630e60.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen; `+0x288` points at the source block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds a 64-byte stack record and spawns one effect.
///
/// # Safety
/// `this` must be a live screen and `+0x288` a readable 0x34-byte block.
///
/// # Confidence
/// medium - every copied offset and both call arguments are literal; slot 3
/// is never written by the export (`// unknown:`) and is zero-filled here.
pub unsafe fn spawn_multiclear_effect_80630e60(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    let source = contents.unk_288() as usize;
    let source_obj = MultiCourseSelectContentsUnk288::at(source);
    // observed 0x80630e84: `addi r3,r1,8`; word 3 (`r1+0x14`) is never stored, so
    // keep the original frame slot's leftover bytes there.
    let mut record = crate::platform::GuestLocal::at_frame_unwritten(0x8, [0u32; 16]);
    record[0] = source_obj.unk_90();
    record[1] = source_obj.unk_a0();
    record[2] = platform::read_u32(crate::platform::rel(0x807C_7B88));
    // unknown: slot 3 (stack `local_3C`) is never assigned by the export.
    record[4] = source_obj.unk_84();
    record[5] = source_obj.unk_88();
    record[6] = source_obj.unk_8c();
    record[7] = record[0];
    record[8] = source_obj.unk_94();
    record[9] = source_obj.unk_98();
    record[10] = source_obj.unk_9c();
    record[11] = record[1];
    record[12] = source_obj.unk_a4();
    record[13] = source_obj.unk_a8();
    record[14] = source_obj.unk_ac();
    record[15] = source_obj.unk_b0();
    abi_call2!(D_GAME_COM_GET_LYT_TO2_D_EFF, record.as_mut_ptr(), 0);
    abi_call5!(M_EF_CREATE_EFFECT, crate::platform::rel(STR_WM_2D_MULTICLEAR), 0, record.as_mut_ptr(), 0, 0);
}

/// Detaches the `0x800C9500` animation handle and marks the screen started.
///
/// # Original
/// `FUN_80630f40`, `0x80630f40`, 72 bytes,
/// `work/ghidra/rel-d_basesNP/export/80630f40_FUN_80630f40.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen (layout at `+0x70`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500` and `0x800C93D0(..., 0, 0)` on the layout, then writes
/// `+0x293 = 1`.
///
/// # Safety
/// `this` must be a live screen with an initialised layout.
///
/// # Confidence
/// high - the two calls and the byte write are literal.
pub unsafe fn d_multi_course_select_contents_initialize_state_disp_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    abi_call1!(LYT_BASE_ALL_ANIME_END_SETUP, contents.layout().addr());
    abi_call3!(LYT_BASE_REVERSE_ANIME_START_SETUP, contents.layout().addr(), 0, 0);
    contents.set_unk_293(1);
}

/// Stops the menu sound and clears the sound latch at `+0x292`.
///
/// # Original
/// `FUN_806310a0`, `0x806310a0`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806310a0_FUN_806310a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8010C780(0x8042A2C8, 1)` and writes `+0x292 = 0`.
///
/// # Safety
/// `this` must be a live screen and the sound manager initialised.
///
/// # Confidence
/// medium - the call and the write are literal; the sound-manager role is
/// `// inferred:` from the two-word argument shape.
pub unsafe fn d_multi_course_select_contents_finalize_state_action_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    abi_call2!(D_SELECT_CURSOR_CANCEL, platform::read_u32(0x8042_A2C8), 1);
    contents.set_unk_292(0);
}

/// Detaches the layout via `0x800C9500` and starts animation 0.
///
/// # Original
/// `FUN_806310e0`, `0x806310e0`, 72 bytes,
/// `work/ghidra/rel-d_basesNP/export/806310e0_FUN_806310e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C9500`, `0x800C92F0(..., 0, 0)` and writes `+0x293 = 1`.
///
/// # Safety
/// `this` must be a live screen with an initialised layout.
///
/// # Confidence
/// high - the calls and the flag write are literal.
pub unsafe fn d_multi_course_select_contents_initialize_state_on_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    abi_call1!(LYT_BASE_ALL_ANIME_END_SETUP, contents.layout().addr());
    abi_call3!(LYT_BASE_ANIME_START_SETUP, contents.layout().addr(), 0, 0);
    contents.set_unk_293(1);
}

/// Dispatches the transition descriptor once no layout animation is running.
///
/// # Original
/// `FUN_80631130`, `0x80631130`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631130_FUN_80631130.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Queries `0x800C9610(+0x70, -1)` and, on zero, calls virtual slot `+0x18`
/// of the interface at `+0x208` with descriptor `0x80826448`.
///
/// # Safety
/// `this` must be a live screen with an initialised interface object.
///
/// # Confidence
/// high - the animation query, the slot and the descriptor are literal.
pub unsafe fn d_multi_course_select_contents_execute_state_on_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    if abi_call2!(LYT_BASE_IS_ANIME, contents.layout().addr(), 0xFFFF_FFFF) == 0 {
        vmethod1(this + 0x208, 0x18, crate::platform::rel(0x8082_6448));
    }
}

/// Replays the course-select sound and updates the two status bytes.
///
/// # Original
/// `FUN_80631190`, `0x80631190`, 72 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631190_FUN_80631190.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B44D0(*(+0x284), 1, 0)`, writes `+0x292 = 1` and `+0x293 = 0`.
///
/// # Safety
/// `this` must be a live screen with a constructed `+0x284` object.
///
/// # Confidence
/// medium - all arguments are literal; the `0x800B44D0` role is `// inferred:`
/// from its pane-object receiver.
pub unsafe fn d_multi_course_select_contents_finalize_state_on_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    abi_call3!(D_GAME_COM_SELECT_CURSOR_SETUP, contents.unk_284(), 1, 0);
    contents.set_unk_292(1);
    contents.set_unk_293(0);
}

/// Starts layout animation 1 and marks the screen started.
///
/// # Original
/// `FUN_806311e0`, `0x806311e0`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/806311e0_FUN_806311e0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(+0x70, 1, 0)` and writes `+0x293 = 1`.
///
/// # Safety
/// `this` must be a live screen with an initialised layout.
///
/// # Confidence
/// high - the animation index and the flag write are literal.
pub unsafe fn d_multi_course_select_contents_initialize_state_hit_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    abi_call3!(LYT_BASE_ANIME_START_SETUP, contents.layout().addr(), 1, 0);
    contents.set_unk_293(1);
}

/// Twin of [`d_multi_course_select_contents_execute_state_on_anime_end_wait`] at a second transition entry point.
///
/// # Original
/// `FUN_80631220`, `0x80631220`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631220_FUN_80631220.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`d_multi_course_select_contents_execute_state_on_anime_end_wait`].
///
/// # Safety
/// Same as [`d_multi_course_select_contents_execute_state_on_anime_end_wait`].
///
/// # Confidence
/// high - the export body is identical to `0x80631130`.
pub unsafe fn d_multi_course_select_contents_execute_state_hit_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    if abi_call2!(LYT_BASE_IS_ANIME, contents.layout().addr(), 0xFFFF_FFFF) == 0 {
        vmethod1(this + 0x208, 0x18, crate::platform::rel(0x8082_6448));
    }
}

/// Third copy of the [`d_multi_course_select_contents_execute_state_on_anime_end_wait`] transition gate.
///
/// # Original
/// `FUN_806312a0`, `0x806312a0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806312a0_FUN_806312a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`d_multi_course_select_contents_execute_state_on_anime_end_wait`].
///
/// # Safety
/// Same as [`d_multi_course_select_contents_execute_state_on_anime_end_wait`].
///
/// # Confidence
/// high - the export body is identical to `0x80631130`.
pub unsafe fn d_multi_course_select_contents_execute_state_pause_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    if abi_call2!(LYT_BASE_IS_ANIME, contents.layout().addr(), 0xFFFF_FFFF) == 0 {
        vmethod1(this + 0x208, 0x18, crate::platform::rel(0x8082_6448));
    }
}

/// Stops the cursor sound when the mode is `5` and the sound latch is set.
///
/// # Original
/// `FUN_80631300`, `0x80631300`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631300_FUN_80631300.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen; `+0x28C` is the mode, `+0x294` the latch.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800B44D0(*(+0x284), 1, 0)` when the condition holds, then writes
/// `+0x293 = 0`.
///
/// # Safety
/// `this` must be a live screen with a constructed `+0x284` object.
///
/// # Confidence
/// medium - the two comparisons and the call are literal; the sound role is
/// `// inferred:` from the calibrated `0x800B44D0` call.
pub unsafe fn d_multi_course_select_contents_finalize_state_pause_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    if contents.unk_28c() == 5 && contents.unk_294() != 0 {
        abi_call3!(D_GAME_COM_SELECT_CURSOR_SETUP, contents.unk_284(), 1, 0);
    }
    contents.set_unk_293(0);
}

/// Starts layout animation 4 and marks the screen started.
///
/// # Original
/// `FUN_80631360`, `0x80631360`, 64 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631360_FUN_80631360.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x800C92F0(+0x70, 4, 0)` and writes `+0x293 = 1`.
///
/// # Safety
/// `this` must be a live screen with an initialised layout.
///
/// # Confidence
/// high - the animation index and the flag write are literal.
pub unsafe fn d_multi_course_select_contents_initialize_state_off_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    abi_call3!(LYT_BASE_ANIME_START_SETUP, contents.layout().addr(), 4, 0);
    contents.set_unk_293(1);
}

/// Fourth copy of the [`d_multi_course_select_contents_execute_state_on_anime_end_wait`] transition gate.
///
/// # Original
/// `FUN_806313a0`, `0x806313a0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/806313a0_FUN_806313a0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same as [`d_multi_course_select_contents_execute_state_on_anime_end_wait`].
///
/// # Safety
/// Same as [`d_multi_course_select_contents_execute_state_on_anime_end_wait`].
///
/// # Confidence
/// high - the export body is identical to `0x80631130`.
pub unsafe fn d_multi_course_select_contents_execute_state_off_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    if abi_call2!(LYT_BASE_IS_ANIME, contents.layout().addr(), 0xFFFF_FFFF) == 0 {
        vmethod1(this + 0x208, 0x18, crate::platform::rel(0x8082_6448));
    }
}

/// Switches to the course-clear preview and arms its 0x4B-frame timer.
///
/// The face-button mask `0x20` in `0x80429F80` selects the branch. Without
/// the bit, pane `+0x258` is shown. With it, mode `1` from
/// `0x80630BF0` shows `+0x27C`/`+0x254`, mode `3` shows `+0x280`/`+0x258`,
/// and both spawn the `Wm_2d_multiclear` effect through [`spawn_multiclear_effect_80630e60`].
/// The tail starts layout animation `5`, sets `+0x293`, the `+0x2A8` timer to
/// `0x4B` and the animation byte `+0x7C` to `0x0D`.
///
/// # Original
/// `FUN_80631410`, `0x80631410`, 260 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631410_FUN_80631410.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Toggles four panes, may spawn one effect, starts animation `5`, and writes
/// three state fields.
///
/// # Safety
/// `this` must be a live screen with all referenced panes constructed.
///
/// # Confidence
/// medium - all constants are literal; Ghidra drops the argument of the
/// `0x80630BF0` call, restored here as `this` (`// inferred:`).
pub unsafe fn d_multi_course_select_contents_initialize_state_clear_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    let mode = abi_call1!(crate::platform::rel(0x8063_0BF0), this);
    if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
        pane_selected(contents.unk_258() as usize, true);
    } else {
        if mode == 1 {
            pane_selected(contents.unk_27c() as usize, true);
            pane_selected(contents.unk_280() as usize, false);
            pane_selected(contents.unk_254() as usize, true);
        }
        if mode == 3 {
            pane_selected(contents.unk_27c() as usize, false);
            pane_selected(contents.unk_280() as usize, true);
            pane_selected(contents.unk_258() as usize, true);
        }
        crate::platform::in_frame(crate::platform::rel(0x8063_0E60u32), || spawn_multiclear_effect_80630e60(this));
    }
    abi_call3!(LYT_BASE_ANIME_START_SETUP, contents.layout().addr(), 5, 0);
    contents.set_unk_293(1);
    contents.set_unk_2a8((0x4B) as i32);
    RecDMultiCourseSelectContentsInitializeStateClearAnimeEndWaitThis::at(this).set_unk_7c(0x0D);
}

/// Runs the `0x4B`-frame clear-state timer and leaves when animation ends.
///
/// # Original
/// `FUN_80631520`, `0x80631520`, 132 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631520_FUN_80631520.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `this` - course-select screen; `+0x2A8` is the countdown.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Decrements `+0x2A8`, plays sound `0xA6` through `0x80195380` on reaching
/// zero, and dispatches descriptor `0x80826448` when `0x800C9610` reports
/// that no animation is running.
///
/// # Safety
/// `this` must be a live screen and the sound manager initialised.
///
/// # Confidence
/// medium - the countdown, sound id and descriptor are literal; the sound
/// manager word at `0x8042A488` is `// unknown:`.
pub unsafe fn d_multi_course_select_contents_execute_state_clear_anime_end_wait(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    let timer = contents.unk_2a8();
    if timer != 0 {
        let next = timer - 1;
        contents.set_unk_2a8(next);
        if next == 0 {
            abi_call3!(SND_AUDIO_MGR_START_SYSTEM_SE, platform::read_u32(0x8042_A488), 0xA6, 1);
        }
    }
    if abi_call2!(LYT_BASE_IS_ANIME, contents.layout().addr(), 0xFFFF_FFFF) == 0 {
        vmethod1(this + 0x208, 0x18, crate::platform::rel(0x8082_6448));
    }
}

/// Refreshes the multi-course-select texture banner and its thirteen panes.
///
/// The body only works when the requested index `+0x2A0` differs from the
/// published one `+0x29C`. It then takes one of two early-out arms (hide the two
/// navigation panes, or show the "both tenths" pair), builds the
/// `"MultiCorseSelectTexture/<name>"` path, loads the texture through the BRRES
/// registry and the archive manager, and finally drives the banner, the two
/// topic panes, the two course-number panes, the best-time pane, the
/// record-message pane, the two help panes and the coin-battle pair.
///
/// # Original
/// - Ghidra: `FUN_80630820` at `0x80630820` (972 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80630820_FUN_80630820.c`
///
/// # Arguments
/// * `this` - course-select screen; index triple `+0x298`/`+0x29C`/`+0x2A0`,
///   world and course selectors `+0x2AC`/`+0x2B0`, panes `+0x248..+0x280`,
///   layout at `+0x70`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the published index `+0x29C`, the `+0xBB` visibility byte of up to
/// thirteen panes, a 100-byte path buffer and the archive texture handle, then
/// switches the layout's fifth page on or off.
///
/// # Safety
/// `this` must be live, every pane pointer at `+0x248..+0x280` must be a valid
/// BRK pane, and `G_RES_MNG` must hold the archive manager.
///
/// # Confidence
/// medium - every pane write, string, table entry and branch is literal;
/// `0x80630800`, `0x800B4F40` and `0x80630BF0` are unclaimed helpers called with
/// visible registers, and only their integer results are consumed.
pub unsafe fn refresh_texture_banner_80630820(this: usize) {
    let contents = DMultiCourseSelectContents::at(this);
    // observed: change gate on the requested/published index pair.
    if contents.unk_29c() == contents.unk_2a0() {
        return;
    }
    let mut course = contents.unk_298();
    let published = contents.unk_2a0();
    contents.set_unk_29c(published);
    if course > 9 {
        course -= 10;
    }

    // observed: hide arm - both navigation panes lose bit 0.
    if published != 0 && published != 10 {
        let world = contents.unk_2ac();
        let column = contents.unk_2b0();
        // observed: `r4`/`r5` are loaded at 0x8063087C/0x80630888 and survive
        // the two compares, so the probe really takes three arguments.
        if world == 10
            || column == 0x2A
            || abi_call3!(crate::platform::rel(0x8063_0800), this, world, column) == 0
        {
            pane_selected(contents.unk_248() as usize, false);
            pane_selected(contents.unk_24c() as usize, false);
            return;
        }
    }

    // observed: both-tenths arm - show "previous", keep "current" selected.
    if published == 10 && contents.unk_2ac() == 10 {
        pane_selected(contents.unk_248() as usize, true);
        pane_selected(contents.unk_24c() as usize, false);
        return;
    }

    // observed: path build - memset 100 bytes, then the folder prefix.
    let mut path = crate::platform::GuestLocal::new( [0u8; 100]);
    abi_call3!(MEMSET, path.as_mut_ptr() as u32, 0u32, 100u32);
    abi_call3!(STRNCAT, path.as_mut_ptr() as u32, crate::platform::rel(STR_MULTICORSESELECTTEXTURE), 99u32);

    // observed: the same three-way test appears twice (steps 5 and 8 of the
    // specification); it is re-evaluated from memory both times.
    let special = platform::read_u32(0x8042_9F80) & 0x40 == 0
        || published != 0
        || course > 4;
    if special {
        pane_selected(contents.unk_260() as usize, false);
        let name = abi_call3!(
            crate::platform::rel(0x8063_0800),
            this,
            contents.unk_2ac(),
            contents.unk_2b0()
        );
        abi_call3!(STRNCAT, path.as_mut_ptr() as u32, name, 99u32);
    } else {
        // observed: pointer table 0x807DD5D8; entries 5 and 6 are NULL, hence
        // the `course < 5` gate in `special`.
        let name = platform::read_u32(crate::platform::rel(TBL_807DD5D8) + course as usize * 4);
        pane_selected(contents.unk_260() as usize, true);
        abi_call3!(STRNCAT, path.as_mut_ptr() as u32, name, 99u32);
    }

    // observed: texture load through the archive manager, kept across the pane
    // method call.
    let texture = abi_call3!(
        D_RES_GET_RES,
        platform::read_u32(G_RES_MNG) + 4,
        crate::platform::rel(STR_MULTICORSESELECTTEXTURE_D620),
        path.as_ptr() as u32
    );
    let current = contents.unk_24c() as usize;
    let returned = abi_call1!(ptr_at(ptr_at(current) + 0x68), current);
    let system = platform::call1(MATERIAL_GET_TEX_MAP_ARY, returned); // observed: r3 is the pane method's result
    abi_call3!(TEX_MAP_REPLACE_IMAGE, system, texture, 0u32);
    pane_selected(contents.unk_248() as usize, false);
    pane_selected(contents.unk_24c() as usize, true);

    if special {
        // observed: large arm - the two course-number panes replace the topic pair.
        pane_selected(contents.unk_264() as usize, false);
        pane_selected(contents.unk_268() as usize, false);
        pane_selected(contents.unk_26c() as usize, true);
        pane_selected(contents.unk_270() as usize, true);
        abi_call4!(
            crate::platform::rel(0x8063_0560),
            this,
            (contents.unk_2ac() + 1) as u32,
            0x28u32,
            contents.unk_26c()
        );
        let kind = abi_call2!(
            0x800B_4F40,
            (contents.unk_2ac() as u32),
            (contents.unk_2b0() as u32)
        ) as i32;
        if kind < 0x14 {
            abi_call2!(crate::platform::rel(0x8063_0620), this, kind);
        } else {
            let writer = call0_ret(0x800C_DC60);
            let text = abi_call2!(crate::platform::rel(0x8063_0660), this, kind);
            abi_call5!(
                LYT_TEXT_BOX_SET_MESSAGE,
                contents.unk_278(),
                writer,
                0x32u32,
                text,
                0u32
            );
        }
    } else {
        // observed: small arm - the helper drives +0x264..+0x278 itself.
        abi_call1!(crate::platform::rel(0x8063_06C0), this);
    }

    // observed: reset four panes before the mode arm.
    pane_selected(contents.unk_27c() as usize, false);
    pane_selected(contents.unk_280() as usize, false);
    pane_selected(contents.unk_254() as usize, false);
    pane_selected(contents.unk_258() as usize, false);

    let mode = abi_call1!(crate::platform::rel(0x8063_0BF0), this) as i32;
    if mode == 2 || mode == 4 {
        // observed: the two mode bits are tested in this order in the image.
        if platform::read_u32(0x8042_9F80) & 0x20 == 0 {
            pane_selected(contents.unk_258() as usize, true);
        } else if mode == 2 {
            pane_selected(contents.unk_254() as usize, true);
        } else {
            pane_selected(contents.unk_258() as usize, true);
        }
        abi_call3!(LYT_BASE_ANIME_START_SETUP, contents.layout().addr(), 5u32, 1u32);
    } else {
        abi_call3!(LYT_BASE_REVERSE_ANIME_START_SETUP, contents.layout().addr(), 5u32, 0u32);
    }
}

/// A-type destructor: releases `this` through `0x802B9280` when
/// `this` is non-null and the signed count is positive, then returns `this`.
///
/// # Original
/// - Ghidra: `FUN_8062fff0` at `0x8062FFF0` (64 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/8062fff0_FUN_8062fff0.c`
///
/// # Arguments
/// * `this` - candidate object pointer.
/// * `count` - signed release count in r4.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this, count)` when `this != 0 && (count as i32) > 0`.
///
/// # Safety
/// `this` must be null or a live allocation owned by the `0x802B9280`
/// allocator.
///
/// # Confidence
/// high - byte-identical to the twenty-one Wave 165 destructors after
/// normalising the single `bl` displacement.
pub unsafe fn release_buffer_if_nonzero_8062fff0(this: usize, count: u32) -> usize {
    if this != 0 && (count as i32) > 0 {
        abi_call2!(0x802B_9280, this, count);
    }
    this
}

/// Resolves the score-table bucket word for one (row, column) selection.
///
/// `+0x298` is reduced once by 10 when it is at least 10, then combined as
/// `index = (+0x298 % 10) + (+0x29C * 10)`. The split-screen flag
/// (`0x80429F80 & 0x20`) selects the 8-byte entry array at `+0x770` or `+0x400`
/// behind `0x80429F7C`. Entry `index` holds a next-row byte (`+0`), a wanted
/// key byte (`+1`) and a value word (`+4`). When `+0x29C` is non-zero the
/// wanted key is looked up in the ten 8-byte entries of row `next + 1` (row stride
/// `0x50`, key at `+1`); the value word of the matching entry - or of the
/// eleventh entry (`next * 10 + 20`) when nothing matches - is returned.
///
/// # Original
/// - Ghidra: `FUN_80630bf0` at `0x80630BF0` (484 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80630bf0_FUN_80630bf0.c`
///
/// # Arguments
/// * `this` - multi-course select screen; row word `+0x298`, column word
///   `+0x29C`.
///
/// # Returns
/// The `u32` at `value` (or `+0x404` for the paired table) of the resolved
/// 8-byte entry.
///
/// # Side effects
/// None; the body only reads the main.dol tables.
///
/// # Safety
/// `0x80429F7C` must hold the score-table base, both table regions must be
/// initialised for the derived indices, and `+0x298`/`+0x29C` must describe a
/// valid selection.
///
/// # Confidence
/// high - every offset, the single `-10` reduction, the two table bases, the
/// 0x50 row stride, the 11-entry fallback and both value offsets come straight
/// from the raw words; the table role is `// inferred:` from [`lookup_point_result_rank_bucket_8063bc90`],
/// which documents the same `0x80429F7C`/`0x80429F80 & 0x20` pair.
pub unsafe fn lookup_course_table_value_80630bf0(this: usize) -> u32 {
    let contents = DMultiCourseSelectContents::at(this);
    let mut row = contents.unk_298();
    // observed: a single conditional `-10`, not a division.
    if row > 9 {
        row -= 10;
    }
    let column = contents.unk_29c();
    let mut index = row + column * 10;

    let table = platform::read_u32(0x8042_9F7C) as usize;
    let split = platform::read_u32(0x8042_9F80) & 0x20 != 0;
    // observed: byte 0 = next row, byte 1 = key, word at +4 = value.
    let (link, key, value) = if split {
        (0x770usize, 0x771usize, 0x774usize)
    } else {
        (0x400usize, 0x401usize, 0x404usize)
    };

    if column != 0 {
        let entry = table + index as usize * 8;
        let next = WmByteCell::at(entry + Rec80630bf0Entry::OFFSET_UNK_0 + link).value() as i32;
        let wanted = WmByteCell::at(entry + Rec80630bf0Entry::OFFSET_UNK_0 + key).value();

        // 0x80630C3C / 0x80630D14: the ten candidates are row `next + 1`; no
        // match leaves the entry after them.
        let first = (next + 1) * 10;
        index = first + 10;
        for slot in 0..10i32 {
            let candidate = first + slot;
            if wanted == WmByteCell::at(table + DInfo::OFFSET_UNK_0 + candidate as usize * 8 + key).value() {
                index = candidate;
                break;
            }
        }
    }

    WmWordCell::at(table + DInfo::OFFSET_UNK_0 + index as usize * 8 + value).value()
}


/// Registers the seven `dMultiCourseSelectContents_c` state descriptors.
///
/// The states are `DispWait`, `ActionWait`, `OnAnimeEndWait`,
/// `HitAnimeEndWait`, `PauseAnimeEndWait`, `OffAnimeEndWait` and
/// `ClearAnimeEndWait`. All use state vtable `0x807DDA28` and destructor
/// [`destroy_contents_state_object_80631ec0`].
///
/// # Original
/// `FUN_80631950`, `0x80631950`, 1,388 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631950_FUN_80631950.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds seven descriptors at `0x80826408..0x808265B4` and pushes seven
/// registry nodes at `-0x10`.
///
/// # Safety
/// The REL data/BSS descriptors must be writable; run once during boot.
///
/// # Confidence
/// high - every state string, parameter block and the shared vtable is
/// explicit.
pub unsafe fn register_contents_state_descriptors_80631950() {
    register_state_desc(
        crate::platform::rel(0x8082_6408),
        crate::platform::rel(STR_DMULTICOURSESELECTCONTENTS_C_STATEID_DISPWAIT), // dMultiCourseSelectContents_c::StateID_DispWait
        crate::platform::rel(0x807D_DA28),
        crate::platform::rel(0x807D_D7B0),
        crate::platform::rel(0x8063_1EC0),
        crate::platform::rel(0x8082_63F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6448),
        crate::platform::rel(STR_DMULTICOURSESELECTCONTENTS_C_STATEID_ACTIONWAIT), // dMultiCourseSelectContents_c::StateID_ActionWait
        crate::platform::rel(0x807D_DA28),
        crate::platform::rel(0x807D_D7D4),
        crate::platform::rel(0x8063_1EC0),
        crate::platform::rel(0x8082_6438),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6488),
        crate::platform::rel(STR_DMULTICOURSESELECTCONTENTS_C_STATEID_ONANIMEENDWAIT), // dMultiCourseSelectContents_c::StateID_OnAnimeEndWait
        crate::platform::rel(0x807D_DA28),
        crate::platform::rel(0x807D_D7F8),
        crate::platform::rel(0x8063_1EC0),
        crate::platform::rel(0x8082_6478),
    );
    register_state_desc(
        crate::platform::rel(0x8082_64C8),
        crate::platform::rel(STR_DMULTICOURSESELECTCONTENTS_C_STATEID_HITANIMEENDWAIT), // dMultiCourseSelectContents_c::StateID_HitAnimeEndWait
        crate::platform::rel(0x807D_DA28),
        crate::platform::rel(0x807D_D81C),
        crate::platform::rel(0x8063_1EC0),
        crate::platform::rel(0x8082_64B8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6508),
        crate::platform::rel(STR_DMULTICOURSESELECTCONTENTS_C_STATEID_PAUSEANIMEENDWAIT), // dMultiCourseSelectContents_c::StateID_PauseAnimeEndWait
        crate::platform::rel(0x807D_DA28),
        crate::platform::rel(0x807D_D840),
        crate::platform::rel(0x8063_1EC0),
        crate::platform::rel(0x8082_64F8),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6548),
        crate::platform::rel(STR_DMULTICOURSESELECTCONTENTS_C_STATEID_OFFANIMEENDWAIT), // dMultiCourseSelectContents_c::StateID_OffAnimeEndWait
        crate::platform::rel(0x807D_DA28),
        crate::platform::rel(0x807D_D864),
        crate::platform::rel(0x8063_1EC0),
        crate::platform::rel(0x8082_6538),
    );
    register_state_desc(
        crate::platform::rel(0x8082_6588),
        crate::platform::rel(STR_DMULTICOURSESELECTCONTENTS_C_STATEID_CLEARANIMEENDWAIT), // dMultiCourseSelectContents_c::StateID_ClearAnimeEndWait
        crate::platform::rel(0x807D_DA28),
        crate::platform::rel(0x807D_D888),
        crate::platform::rel(0x8063_1EC0),
        crate::platform::rel(0x8082_6578),
    );
}

/// Destroys one registered `dMultiCourseSelectContents_c` state object.
///
/// # Original
/// `FUN_80631ec0`, `0x80631EC0`, 88 bytes,
/// `work/ghidra/rel-d_basesNP/export/80631ec0_FUN_80631ec0.c`.
/// Synthetic base `0x80600000`; not a runtime address.
///
/// # Arguments
/// * `state` - registered state descriptor, or 0.
/// * `free` - free flag; only a positive value releases the memory.
///
/// # Returns
/// `state` unchanged.
///
/// # Side effects
/// Calls `0x8015F800(state, 0)` and, when `free > 0`, `0x802B9280(state)`.
///
/// # Safety
/// `state` must be null or a live descriptor.
///
/// # Confidence
/// high - standard registered-state destructor shape.
pub unsafe fn destroy_contents_state_object_80631ec0(state: usize, free: i32) -> usize {
    if state != 0 {
        abi_call2!(S_STATE_ID_DT, state, 0);
        if free > 0 {
            abi_call1!(0x802B_9280, state);
        }
    }
    state
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806318f0` at `0x806318F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806318f0_FUN_806318f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0x18`.
///
/// # Original
/// - Ghidra: `FUN_806318f0` at `0x806318F0` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/806318f0_FUN_806318f0.c`
///
/// # Arguments
/// * `interface` - object whose `+0x18` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0x18` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0x18` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_18_806318f0(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0x18)
}

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80631920` at `0x80631920` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80631920_FUN_80631920.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.

/// Forwards both register arguments to the interface embedded at
/// `interface + 0xC`.
///
/// # Original
/// - Ghidra: `FUN_80631920` at `0x80631920` (48 bytes)
/// - Synthetic base: `0x80600000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_basesNP/export/80631920_FUN_80631920.c`
///
/// # Arguments
/// * `interface` - object whose `+0xC` descriptor is read.
/// * `object` - receiver forwarded in `r4`.
///
/// # Returns
/// The dispatched method's `r3`.
///
/// # Side effects
/// Tail-calls the interface method once.
///
/// # Safety
/// `interface + 0xC` must hold a valid descriptor.
///
/// # Confidence
/// high - `mr r5,r3` / `mr r3,r4` / `addi r12,r5,0xC` are the whole
/// body; the callee is the shipped `0x802DCBFC` dispatcher.
pub unsafe fn call_interface_slot_c_80631920(interface: usize, object: u32) -> u32 {
    crate::game::bases::interface_call_thunk::<u32>(interface, object, 0xC)
}
