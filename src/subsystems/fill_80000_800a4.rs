//! Small `main.dol` functions between `0x800067B0` and `0x800A4E60` that had no
//! Rust body yet: thunks, tail calls, constructors, collision callbacks and a
//! few manager loops, in address order.
//!
//! # Safety
//! Every function takes guest addresses; each pointer argument must name a live
//! object of the class in its signature, as for the original.

#![allow(clippy::missing_safety_doc)]

use crate::platform::{
    self, call0, call1, call2, call3, call4, call6, fadds, fmuls, fsubs, read_f32, read_u16,
    read_u32, read_u8, write_f32, write_u16, write_u32, write_u8,
};

/// Small data base (`r13`).
const SDA: usize = 0x8042_F680;
/// Read-only small data base (`r2`).
const SDA2: usize = 0x8043_3080;
/// `__destroy_arr(array, destructor, element_size, count)`.
const DESTROY_ARRAY: usize = 0x802D_CA98;
/// Destructor shared by the arrays of 36-byte elements.
const DTOR_80014200: u32 = 0x8001_4200;
/// Destructor shared by the `dBg_ctr_c` arrays of 32-byte elements.
const DTOR_8007F700: u32 = 0x8007_F700;
/// Destructor shared by the effect arrays of 20-byte elements.
const DTOR_8008F170: u32 = 0x8008_F170;
/// Collision report: `(other actor, this actor, hit code)`.
const ACTOR_HIT_REPORT: usize = 0x8005_6370;

/// `fcmpo` "greater than" of two floats in guest memory, read left first.
unsafe fn above(value: usize, limit: usize) -> bool {
    read_f32(value) > read_f32(limit)
}

/// `fcmpo` "less than" of two floats in guest memory, read left first.
unsafe fn below(value: usize, limit: usize) -> bool {
    read_f32(value) < read_f32(limit)
}

unsafe fn destroy_array(array: u32, destructor: u32, size: u32, count: u32) {
    call4(DESTROY_ARRAY, array, destructor, size, count);
}

unsafe fn report_hit(other: usize, this: usize, code: u32) {
    call3(ACTOR_HIT_REPORT, other as u32, this as u32, code);
}

/// Hit code of a wall callback: 6 or 12 on one side, 5 or 11 on the other.
unsafe fn wall_hit_code(speed: usize, zero: usize, side: u32) -> u32 {
    if side != 0 {
        if above(speed, zero) { 6 } else { 12 }
    } else if below(speed, zero) {
        5
    } else {
        11
    }
}

/// Whether the speed points into the wall on the given side.
unsafe fn moving_into_side(speed: usize, zero: usize, positive_side: bool) -> u32 {
    let into = if positive_side { above(speed, zero) } else { below(speed, zero) };
    u32::from(into)
}

/// Draws the 2D layer before the scene.
///
/// # Original (untabled)
/// - Address: `0x800067B0`, `d2d::drawBefore()`.
pub unsafe fn d2d_draw_before_800067b0() {
    call1(0x8016_3300, 129);
}

/// Draws the 2D layer after the scene.
///
/// # Original (untabled)
/// - Address: `0x800067C0`, `d2d::drawAfter()`.
pub unsafe fn d2d_draw_after_800067c0() {
    call1(0x8016_3390, 128);
}

/// Draws the 2D layer between two priorities.
///
/// # Original (untabled)
/// - Address: `0x800067D0`, `d2d::drawBtween(unsigned char, unsigned char)`.
pub unsafe fn d2d_draw_between_800067d0(first: u32, last: u32) {
    call2(0x8016_3420, first, last);
}

/// Copies an alpha byte into a pane's two alpha bytes; returns 0.
///
/// # Original (untabled)
/// - Address: `0x80006850`, `d2d::setAlpha_patrolPane_patrol(nw4r::lyt::Pane*, void*)`.
pub unsafe fn d2d_set_alpha_patrol_pane_80006850(pane: usize, alpha: usize) -> u32 {
    write_u8(pane + 0xB8, read_u8(alpha));
    write_u8(pane + 0xB9, read_u8(alpha));
    0
}

/// Draws the textured quad with the variant picked by its mode and the course.
///
/// # Original (untabled)
/// - Address: `0x8000D000`, `d3d::rtexQuadManyTwin_c::drawTexQuadManyTwin()`.
pub unsafe fn draw_tex_quad_many_twin_8000d000(this: usize) {
    const INFO: usize = SDA - 0x54B8;
    let info = read_u32(INFO) as usize;
    let this32 = this as u32;
    let draw = match read_u32(this + 0xCE94) {
        0 => 0x8000_B530,
        1 => {
            let world = read_u8(info + 0x120C);
            if (world == 7 && read_u8(info + 0x120D) == 2)
                || (world == 7 && read_u8(info + 0x120D) == 0x17 && read_u8(info + 0x120E) == 3)
                || (world == 1 && read_u8(info + 0x120D) == 0x17 && read_u8(info + 0x120E) == 0)
            {
                0x8000_C5C0
            } else {
                0x8000_BA70
            }
        }
        2 => 0x8000_CA50,
        4 => 0x8000_C020,
        _ => return,
    };
    call1(draw, this32);
}

/// Draws the course select guide while both of its flags are set.
///
/// # Original (untabled)
/// - Address: `0x80010B10`, `dCourseSelectGuide_c::draw()`.
pub unsafe fn course_select_guide_draw_80010b10(this: usize) {
    if read_u8(this + 0x435) != 0 && read_u8(this + 0x441) != 0 {
        call1(0x8000_6EA0, this as u32 + 8);
    }
}

/// Deletes the course select guide's layout.
///
/// # Original (untabled)
/// - Address: `0x80010B40`, `dCourseSelectGuide_c::doDelete()`.
pub unsafe fn course_select_guide_do_delete_80010b40(this: usize) -> u32 {
    call1(0x800C_9930, this as u32 + 8)
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x800141E0`, `__arraydtor$64535`.
pub unsafe fn array_dtor_800141e0() {
    destroy_array(0x802F_E4A8, DTOR_80014200, 36, 1);
}

/// Constructs a panel object list.
///
/// # Original (untabled)
/// - Address: `0x800145B0`, `dPanelObjList_c::dPanelObjList_c()`.
pub unsafe fn panel_obj_list_ctor_800145b0(this: usize) -> u32 {
    let position = read_f32(SDA2 - 0x7F00);
    let scale = read_f32(SDA2 - 0x7EFC);
    write_u32(this, 0);
    write_u32(this + 4, 0);
    write_u16(this + 8, 0);
    write_u8(this + 0xA, 0);
    write_u8(this + 0xB, 1);
    write_f32(this + 0xC, position);
    write_f32(this + 0x10, position);
    write_f32(this + 0x18, scale);
    write_u16(this + 0x1C, 0);
    write_u8(this + 0x1E, 0);
    this as u32
}

/// Sets the panel list's change flag.
///
/// # Original (untabled)
/// - Address: `0x80014660`, `dPanelObjList_c::setChange(bool)`.
pub unsafe fn panel_obj_list_set_change_80014660(this: usize, change: u8) {
    write_u8(this + 0xB, change);
}

/// Sets the panel list's position.
///
/// # Original (untabled)
/// - Address: `0x800146A0`, `dPanelObjList_c::setPosXY(float, float)`.
pub unsafe fn panel_obj_list_set_pos_xy_800146a0(this: usize, x: f32, y: f32) {
    write_f32(this + 0xC, x);
    write_f32(this + 0x10, y);
}

/// Starts scaling the panel list about its foot.
///
/// # Original (untabled)
/// - Address: `0x800146D0`, `dPanelObjList_c::setScaleFoot(float)`.
pub unsafe fn panel_obj_list_set_scale_foot_800146d0(this: usize, scale: f32) {
    write_u8(this + 0xA, 1);
    write_f32(this + 0x18, scale);
    write_u16(this + 0x1C, 0);
    write_u8(this + 0x1E, 0);
}

/// Destroys the simple capture's object at `+8`.
///
/// # Original (untabled)
/// - Address: `0x80014A20`, `dSimpleCapture_c::destroy()`.
pub unsafe fn simple_capture_destroy_80014a20(this: usize) {
    call1(0x802D_3370, read_u32(this + 8));
}

/// Creates the capture drawer with an allocator.
///
/// # Original (untabled)
/// - Address: `0x80014BE0`, `dSimpleCaptureDraw_c::create(mAllocator_c*)`.
pub unsafe fn simple_capture_draw_create_80014be0(this: usize, allocator: usize) -> u32 {
    call3(0x8000_7510, this as u32, allocator as u32, 0)
}

/// Sets the small score's position from a vector's x and y.
///
/// # Original (untabled)
/// - Address: `0x80015D40`, `dSmallScore_c::PosSet(const mVec3_c&)`.
pub unsafe fn small_score_pos_set_80015d40(this: usize, position: usize) {
    let x = read_f32(position);
    let y = read_f32(position + 4);
    write_f32(this + 0x19C, x);
    write_f32(this + 0x1A0, y);
}

/// Shows the warning and changes to the next state.
///
/// # Original (untabled)
/// - Address: `0x80017470`, `dWarningErrorInfo_c::executeState_DispWait()`.
pub unsafe fn warning_error_info_execute_disp_wait_80017470(this: usize) {
    const NEXT_STATE: u32 = 0x8035_2078;
    write_u8(this + 0x22D, 1);
    let pane = read_u32(this + 0x1DC) as usize;
    write_u8(pane + 0xBB, read_u8(pane + 0xBB) | 1);
    let state_mgr = this + 0x1A0;
    let change_state = read_u32(read_u32(state_mgr) as usize + 0x18);
    call2(change_state as usize, state_mgr as u32, NEXT_STATE);
}

/// Starts the file delete wait.
///
/// # Original (untabled)
/// - Address: `0x800180E0`, `dWarningErrorInfo_c::initializeState_FileDeleteWait()`.
pub unsafe fn warning_error_info_init_file_delete_wait_800180e0() {
    call1(0x800C_F8F0, read_u32(SDA - 0x56C8));
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x8001D690`, `__arraydtor$70930`.
pub unsafe fn array_dtor_8001d690() {
    destroy_array(0x8030_14E0, DTOR_80014200, 36, 1);
}

/// Constructs the big pile manager.
///
/// # Original (untabled)
/// - Address: `0x80020800`, `BigPileMng_c::BigPileMng_c()`.
pub unsafe fn big_pile_mng_ctor_80020800(this: usize) -> u32 {
    write_u8(this, 0);
    for offset in (4..=0x38).step_by(4) {
        write_u32(this + offset, 0);
    }
    this as u32
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x80020890`, `__arraydtor$68208`.
pub unsafe fn array_dtor_80020890() {
    destroy_array(0x8035_2974, 0x8002_0850, 60, 3);
}

/// Forwards the block's side collision to the shared object callback.
///
/// # Original (untabled)
/// - Address: `0x800210F0`, `daEnBlockMain_c::obj_callBackW(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn en_block_obj_call_back_w_800210f0(this: usize, other: usize, side: u32) {
    call3(0x8002_1010, this as u32, other as u32, side);
}

/// Forwards the block's player-only side collision to the shared callback.
///
/// # Original (untabled)
/// - Address: `0x80021160`, `daEnBlockMain_c::playeronly_callBackW(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn en_block_player_only_call_back_w_80021160(this: usize, other: usize, side: u32) {
    call3(0x8002_1010, this as u32, other as u32, side);
}

/// Blocks never revise a head collision.
///
/// # Original (untabled)
/// - Address: `0x80021170`, `daEnBlockMain_c::checkRevHead(dActor_c*, dActor_c*)`.
pub unsafe fn en_block_check_rev_head_80021170() -> u32 {
    0
}

/// Revises a foot collision while the block moves up.
///
/// # Original (untabled)
/// - Address: `0x80021180`, `daEnBlockMain_c::checkRevFoot(dActor_c*, dActor_c*)`.
pub unsafe fn en_block_check_rev_foot_80021180(this: usize) -> u32 {
    u32::from(above(this + 0xEC, SDA2 - 0x7DEC))
}

/// Blocks never revise a wall collision.
///
/// # Original (untabled)
/// - Address: `0x800211A0`, `daEnBlockMain_c::checkRevWall(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn en_block_check_rev_wall_800211a0() -> u32 {
    0
}

/// Handles a block's collision with another collision body by the owner's kind.
///
/// # Original (untabled)
/// - Address: `0x80021280`, `daEnBlockMain_c::clear_block_collcallback(dCc_c*, dCc_c*)`.
pub unsafe fn en_block_clear_block_coll_callback_80021280(own: usize, other: usize) {
    let owner = read_u32(other + 4) as usize;
    let (offset, side) = match read_u8(owner + 0x38C) {
        1 => (0x70, 0),
        2 => (0x78, 1),
        _ => return,
    };
    let depth = read_f32(own + offset);
    let call = platform::guest_fn!(0x8002_11B0usize, fn(u32, u32, u32, f32));
    call(own as u32, other as u32, side, depth);
}

/// Sets up the block's "create and clear" state.
///
/// # Original (untabled)
/// - Address: `0x80021690`, `daEnBlockMain_c::Block_CreateClearSet(float)`.
pub unsafe fn en_block_create_clear_set_80021690(this: usize, height: f32) {
    let f638 = read_f32(SDA2 - 0x7DE0);
    let f63c = read_f32(SDA2 - 0x7DDC);
    let f640 = read_f32(SDA2 - 0x7DD8);
    write_f32(this + 0x630, height);
    write_f32(this + 0x638, f638);
    write_f32(this + 0x63C, f63c);
    write_f32(this + 0x640, f640);
    #[rustfmt::skip]
    const FLAGS: [(usize, u8); 23] = [
        (0x675, 0), (0x668, 0xFF), (0x66C, 0xFF), (0x670, 0xFF), (0x679, 0), (0x676, 0),
        (0x669, 0xFF), (0x66D, 0xFF), (0x671, 0xFF), (0x67A, 0), (0x677, 0), (0x66A, 0xFF),
        (0x66E, 0xFF), (0x672, 0xFF), (0x67B, 0), (0x678, 0), (0x66B, 0xFF), (0x66F, 0xFF),
        (0x673, 0xFF), (0x67C, 0), (0x68B, 0), (0x674, 0xFF), (0x67F, 0),
    ];
    for (offset, value) in FLAGS {
        write_u8(this + offset, value);
    }
    write_u32(this + 0x64C, 0);
    write_u8(this + 0x667, 0);
    write_u8(this + 0x67D, 0);
    write_u8(this + 0x680, 0);
    write_u32(this + 0x648, 0);
    write_u16(this + 0x660, 8);
    write_u8(this + 0x689, 0);
    write_u8(this + 0x68A, 2);
}

/// Resets the block's "create and clear" bookkeeping when it runs.
///
/// # Original (untabled)
/// - Address: `0x800217B0`, `daEnBlockMain_c::Block_ExecuteClearSet()`.
pub unsafe fn en_block_execute_clear_set_800217b0(this: usize) {
    for offset in [0x668, 0x66C, 0x669, 0x66D, 0x66A, 0x66E, 0x66B, 0x66F, 0x674] {
        write_u8(this + offset, 0xFF);
    }
    write_u8(this + 0x67F, 0);
    write_u32(this + 0x64C, 0);
    write_u8(this + 0x680, 0);
    write_u8(this + 0x67D, 0);
}

/// Looks up a byte in the table at `0x802EE308`.
///
/// # Original (untabled)
/// - Address: `0x80022770`, unnamed `(this, index)`.
pub unsafe fn table_byte_802ee308_80022770(_this: usize, index: u32) -> u32 {
    u32::from(read_u8(0x802E_E308_u32.wrapping_add(index) as usize))
}

/// Initialises the coin's timers.
///
/// # Original (untabled)
/// - Address: `0x800272F0`, `daEnCoinMain_c::init()`.
pub unsafe fn en_coin_init_800272f0(this: usize) {
    write_u16(this + 0x744, 660);
    write_u16(this + 0x746, 4);
    write_u16(this + 0x748, 0);
}

/// Sets the coin's normal culling box.
///
/// # Original (untabled)
/// - Address: `0x800273F0`, `daEnCoinMain_c::NormalCullSizeSet()`.
pub unsafe fn en_coin_normal_cull_size_set_800273f0(this: usize) {
    let values = [
        read_f32(SDA2 - 0x7D28),
        read_f32(SDA2 - 0x7D24),
        read_f32(SDA2 - 0x7D20),
        read_f32(SDA2 - 0x7D1C),
    ];
    for (index, value) in values.into_iter().enumerate() {
        write_f32(this + 0x318 + index * 4, value);
    }
}

/// Spins the coin.
///
/// # Original (untabled)
/// - Address: `0x80027A60`, `daEnCoinMain_c::angle_add()`.
pub unsafe fn en_coin_angle_add_80027a60(this: usize) {
    write_u16(this + 0x102, read_u16(this + 0x102).wrapping_add(0x400));
}

/// Sets the coin's starting speed and gravity values.
///
/// # Original (untabled)
/// - Address: `0x80027DD0`, `daEnCoinMain_c::base_speed_set()`.
pub unsafe fn en_coin_base_speed_set_80027dd0(this: usize) {
    let speed_f4 = read_f32(SDA2 - 0x7CFC);
    let speed_f8 = read_f32(SDA2 - 0x7CF8);
    let speed_fc = read_f32(SDA2 - 0x7D20);
    let value_114 = read_f32(SDA2 - 0x7CF4);
    write_f32(this + 0xF4, speed_f4);
    write_f32(this + 0xF8, speed_f8);
    write_f32(this + 0xFC, speed_fc);
    write_f32(this + 0x114, value_114);
}

/// Zero of the ice platform's speed tests.
const ICE_ZERO: usize = SDA2 - 0x7900;

/// Reports a head collision on the ice platform.
///
/// # Original (untabled)
/// - Address: `0x80042500`, `daIceAshibaBase_c::callBackH(dActor_c*, dActor_c*)`.
pub unsafe fn ice_ashiba_call_back_h_80042500(this: usize, other: usize) {
    if read_u8(other + 0x38C) != 1 {
        return;
    }
    let code = if below(this + 0xC8, ICE_ZERO) { 2 } else { 10 };
    report_hit(other, this, code);
}

/// Reports a wall collision on the ice platform.
///
/// # Original (untabled)
/// - Address: `0x80042550`, `daIceAshibaBase_c::callBackW(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn ice_ashiba_call_back_w_80042550(this: usize, other: usize, side: u32) {
    if read_u8(other + 0x38C) != 1 {
        return;
    }
    let code = wall_hit_code(this + 0xC4, ICE_ZERO, side);
    report_hit(other, this, code);
}

/// Revises a foot collision while the ice platform moves up.
///
/// # Original (untabled)
/// - Address: `0x800425D0`, `daIceAshibaBase_c::checkRevFoot(dActor_c*, dActor_c*)`.
pub unsafe fn ice_ashiba_check_rev_foot_800425d0(this: usize) -> u32 {
    u32::from(above(this + 0xC8, ICE_ZERO))
}

/// Revises a head collision while the ice platform moves down.
///
/// # Original (untabled)
/// - Address: `0x800425F0`, `daIceAshibaBase_c::checkRevHead(dActor_c*, dActor_c*)`.
pub unsafe fn ice_ashiba_check_rev_head_800425f0(this: usize) -> u32 {
    u32::from(below(this + 0xC8, ICE_ZERO))
}

/// Revises a wall collision while the ice platform moves into that side.
///
/// # Original (untabled)
/// - Address: `0x80042610`, `daIceAshibaBase_c::checkRevWall(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn ice_ashiba_check_rev_wall_80042610(this: usize, _other: usize, side: u32) -> u32 {
    moving_into_side(this + 0xC4, ICE_ZERO, side != 0)
}

/// The river object has nothing to execute.
///
/// # Original (untabled)
/// - Address: `0x80042AA0`, `daKawanagareObj_c::execute()`.
pub unsafe fn kawanagare_obj_execute_80042aa0() -> u32 {
    1
}

/// The river object has nothing to draw.
///
/// # Original (untabled)
/// - Address: `0x80042AB0`, `daKawanagareObj_c::draw()`.
pub unsafe fn kawanagare_obj_draw_80042ab0() -> u32 {
    1
}

/// The river object has nothing to delete.
///
/// # Original (untabled)
/// - Address: `0x80042AD0`, `daKawanagareObj_c::doDelete()`.
pub unsafe fn kawanagare_obj_do_delete_80042ad0() -> u32 {
    1
}

/// Clears the riders of the remote-controlled lift.
///
/// # Original (untabled)
/// - Address: `0x80043CA0`, `daLiftRemoconMain_c::PlayerNoRideClear()`.
pub unsafe fn lift_remocon_player_no_ride_clear_80043ca0(this: usize) {
    for offset in 0x442..=0x449 {
        write_u8(this + offset, 0xFF);
    }
}

/// Stores the wire turn number in the object held at `r13-0x5770`.
///
/// # Original (untabled)
/// - Address: `0x80044AC0`, `daNetEnemy_c::setWireTurn(int)`.
pub unsafe fn net_enemy_set_wire_turn_80044ac0(turn: u32) {
    write_u32(read_u32(SDA - 0x5770) as usize + 0x164, turn);
}

/// Zero of the moving platform's speed tests.
const MOVE_ON_ZERO: usize = SDA2 - 0x7878;

/// Whether the moving platform reports hits from `other`: kind 1 while the
/// platform is solid. `up_to_one` says which way the `+0x348` test goes.
unsafe fn move_on_reports(this: usize, other: usize, up_to_one: bool) -> bool {
    let kind = read_u8(other + 0x38C);
    kind != 3
        && read_u8(this + 0x3D8) == 0
        && kind == 1
        && (read_u8(this + 0x348) <= 1) == up_to_one
}

/// Counts a foot collision and reports it.
///
/// # Original (untabled)
/// - Address: `0x800451F0`, `daObjMoveOnBase_c::callBackF(dActor_c*, dActor_c*)`.
pub unsafe fn obj_move_on_call_back_f_800451f0(this: usize, other: usize) {
    let count = u32::from(read_u8(this + 0x3DA)) + 1;
    write_u8(this + 0x3DA, count.min(255) as u8);
    if move_on_reports(this, other, false) {
        let code = if above(this + 0xC8, MOVE_ON_ZERO) { 1 } else { 9 };
        report_hit(other, this, code);
    }
}

/// Reports a head collision on the moving platform.
///
/// # Original (untabled)
/// - Address: `0x80045270`, `daObjMoveOnBase_c::callBackH(dActor_c*, dActor_c*)`.
pub unsafe fn obj_move_on_call_back_h_80045270(this: usize, other: usize) {
    if move_on_reports(this, other, false) {
        let code = if below(this + 0xC8, MOVE_ON_ZERO) { 2 } else { 10 };
        report_hit(other, this, code);
    }
}

/// Reports a wall collision on the moving platform.
///
/// # Original (untabled)
/// - Address: `0x800452E0`, `daObjMoveOnBase_c::callBackW(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn obj_move_on_call_back_w_800452e0(this: usize, other: usize, side: u32) {
    if move_on_reports(this, other, true) {
        let code = wall_hit_code(this + 0xC4, MOVE_ON_ZERO, side);
        report_hit(other, this, code);
    }
}

/// Revises a foot collision while the solid platform moves up.
///
/// # Original (untabled)
/// - Address: `0x80045380`, `daObjMoveOnBase_c::checkRevFoot(dActor_c*, dActor_c*)`.
pub unsafe fn obj_move_on_check_rev_foot_80045380(this: usize) -> u32 {
    u32::from(read_u8(this + 0x3D8) == 0 && above(this + 0xC8, MOVE_ON_ZERO))
}

/// Revises a head collision while the solid platform moves down.
///
/// # Original (untabled)
/// - Address: `0x800453B0`, `daObjMoveOnBase_c::checkRevHead(dActor_c*, dActor_c*)`.
pub unsafe fn obj_move_on_check_rev_head_800453b0(this: usize) -> u32 {
    u32::from(read_u8(this + 0x3D8) == 0 && below(this + 0xC8, MOVE_ON_ZERO))
}

/// Revises a wall collision while the solid platform moves into that side.
///
/// # Original (untabled)
/// - Address: `0x800453E0`, `daObjMoveOnBase_c::checkRevWall(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn obj_move_on_check_rev_wall_800453e0(this: usize, _other: usize, side: u32) -> u32 {
    if read_u8(this + 0x3D8) != 0 || read_u8(this + 0x348) > 1 {
        return 0;
    }
    moving_into_side(this + 0xC4, MOVE_ON_ZERO, side != 0)
}

/// Installs the moving platform's collision callbacks in a background set info.
///
/// # Original (untabled)
/// - Address: `0x800454C0`, `daObjMoveOnBase_c::setObjBgInfoCallBack(sBgSetInfo&)`.
pub unsafe fn obj_move_on_set_obj_bg_info_call_back_800454c0(info: usize) {
    write_u32(info + 0x10, 0x8004_51F0);
    write_u32(info + 0x14, 0x8004_5270);
    write_u32(info + 0x18, 0x8004_52E0);
}

/// Installs the moving platform's collision revision checks.
///
/// # Original (untabled)
/// - Address: `0x800454F0`, `daObjMoveOnBase_c::setCheckRevCallBack()`.
pub unsafe fn obj_move_on_set_check_rev_call_back_800454f0(this: usize) {
    write_u32(this + 0x428, 0x8004_5380);
    write_u32(this + 0x42C, 0x8004_53B0);
    write_u32(this + 0x430, 0x8004_53E0);
}

/// Zero of the spinning platform's speed tests.
const SPIN_ZERO: usize = SDA2 - 0x7848;

/// Whether the spinning platform reports a foot or head hit from `other`.
unsafe fn spin_child_reports(this: usize, other: usize, up_to_one: bool) -> bool {
    let kind = read_u8(other + 0x38C);
    kind != 3 && kind == 1 && (read_u8(this + 0x3DD) <= 1) == up_to_one
}

/// Reports a foot collision on the spinning platform.
///
/// # Original (untabled)
/// - Address: `0x80045D20`, `daObjSpinChildBase_c::callBackF(dActor_c*, dActor_c*)`.
pub unsafe fn obj_spin_child_call_back_f_80045d20(this: usize, other: usize) {
    if spin_child_reports(this, other, false) {
        let code = if above(this + 0xC8, SPIN_ZERO) { 1 } else { 9 };
        report_hit(other, this, code);
    }
}

/// Reports a head collision on the spinning platform.
///
/// # Original (untabled)
/// - Address: `0x80045D80`, `daObjSpinChildBase_c::callBackH(dActor_c*, dActor_c*)`.
pub unsafe fn obj_spin_child_call_back_h_80045d80(this: usize, other: usize) {
    if spin_child_reports(this, other, false) {
        let code = if below(this + 0xC8, SPIN_ZERO) { 2 } else { 10 };
        report_hit(other, this, code);
    }
}

/// Reports a wall collision on the spinning platform.
///
/// # Original (untabled)
/// - Address: `0x80045DE0`, `daObjSpinChildBase_c::callBackW(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn obj_spin_child_call_back_w_80045de0(this: usize, other: usize, side: u32) {
    if spin_child_reports(this, other, true) {
        let code = wall_hit_code(this + 0xC4, SPIN_ZERO, side);
        report_hit(other, this, code);
    }
}

/// Revises a foot collision while the spinning platform moves up.
///
/// # Original (untabled)
/// - Address: `0x80045E70`, `daObjSpinChildBase_c::checkRevFoot(dActor_c*, dActor_c*)`.
pub unsafe fn obj_spin_child_check_rev_foot_80045e70(this: usize) -> u32 {
    u32::from(above(this + 0xC8, SPIN_ZERO))
}

/// Revises a head collision while the spinning platform moves down.
///
/// # Original (untabled)
/// - Address: `0x80045E90`, `daObjSpinChildBase_c::checkRevHead(dActor_c*, dActor_c*)`.
pub unsafe fn obj_spin_child_check_rev_head_80045e90(this: usize) -> u32 {
    u32::from(below(this + 0xC8, SPIN_ZERO))
}

/// Revises a wall collision while the spinning platform moves into that side.
///
/// # Original (untabled)
/// - Address: `0x80045EB0`, `daObjSpinChildBase_c::checkRevWall(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn obj_spin_child_check_rev_wall_80045eb0(this: usize, _other: usize, side: u32) -> u32 {
    moving_into_side(this + 0xC4, SPIN_ZERO, side != 0)
}

/// Releases the spinning platform's collision object after a state ran.
///
/// # Original (untabled)
/// - Address: `0x80045F30`, `daObjSpinChildBase_c::post_execute_state()`.
pub unsafe fn obj_spin_child_post_execute_state_80045f30(this: usize) {
    call1(0x8007_FDA0, this as u32 + 0x3E0);
}

/// Constructs a sound object's handle parameters.
///
/// # Original (untabled)
/// - Address: `0x80046470`, `NMSndObject<4>::SoundHandlePrm::SoundHandlePrm()`.
pub unsafe fn snd_object4_sound_handle_prm_ctor_80046470(this: usize) -> u32 {
    let value = read_f32(SDA2 - 0x780C);
    write_u32(this, 0);
    write_f32(this + 4, value);
    this as u32
}

/// Calls `0x80056C70` with code 135.
///
/// # Original (untabled)
/// - Address: `0x800568F0`, unnamed `(this)`.
pub unsafe fn call_80056c70_code_135_800568f0(this: usize) -> u32 {
    call2(0x8005_6C70, this as u32, 135)
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x8005D7C0`, `__arraydtor$72504`.
pub unsafe fn array_dtor_8005d7c0() {
    destroy_array(0x8030_9608, DTOR_80014200, 36, 1);
}

/// The "up" bit of the keys pressed this frame.
///
/// # Original (untabled)
/// - Address: `0x8005E530`, `dAcPyKey_c::triggerUp() const`.
pub unsafe fn ac_py_key_trigger_up_8005e530(this: usize) -> u32 {
    u32::from(read_u16(this + 6) & 2)
}

/// Reads the light's settings from its spawn parameter.
///
/// # Original (untabled)
/// - Address: `0x80061820`, `daLightBase_c::create()`.
pub unsafe fn light_base_create_80061820(this: usize) -> u32 {
    let param = read_u32(this + 4);
    write_u32(this + 0x3D0, 0);
    let kind = (param >> 12) & 3;
    write_u8(this + 0x3E6, kind as u8);
    write_u8(this + 0x3E7, 0xFF);
    if kind == 1 || kind == 2 {
        if read_u8(SDA - 0x5968 + 1) != 0 {
            const SAVE: usize = SDA - 0x5608;
            let save = read_u32(SAVE) as usize;
            let mask_high = read_u32(SDA - 0x5960);
            let flags_high = read_u32(save);
            let flags_low = read_u32(save + 4);
            let mask_low = read_u32(SDA - 0x595C);
            if (flags_low & mask_low) | (flags_high & mask_high) != 0 {
                write_u8(this + 0x3E2, 1);
                let save = read_u32(SAVE) as usize;
                write_u8(this + 0x3E7, read_u8(save + 0x6C8));
            }
        }
    } else {
        write_u8(this + 0x3E2, 1);
    }
    write_u8(this + 0x3E3, param as u8);
    write_u8(this + 0x3E4, ((param >> 8) & 3) as u8);
    1
}

/// Runs the rotating object's search with its own setting byte.
///
/// # Original (untabled)
/// - Address: `0x80062840`, `daRotObjsBase_c::executeState_Search()`.
pub unsafe fn rot_objs_base_execute_search_80062840(this: usize) {
    call2(0x8006_2520, this as u32, u32::from(read_u8(this + 0x3E8)));
}

/// Gives a player model its soft light.
///
/// # Original (untabled)
/// - Address: `0x80064BC0`, `dActor_c::setSoftLight_Player(m3d::bmdl_c&)`.
pub unsafe fn actor_set_soft_light_player_80064bc0(model: usize) {
    call2(0x800B_3E50, model as u32, 0);
}

/// Collects the rectangles of every group entry with this group and kind.
///
/// Per kind of list: a used flag at `+0x200`, a 16-byte rectangle at `+0x0`
/// and a value at `+0x280`, for up to 32 entries.
///
/// # Original (untabled)
/// - Address: `0x80066220`, `dActorGroupIdMng_c::groupId_check(int, unsigned char)`.
pub unsafe fn actor_group_id_mng_group_id_check_80066220(this: usize, group: u32, kind: u32) {
    for slot in 0..32 {
        write_u32(this + 0x200 + slot * 4, 0);
    }
    let mut node = read_u32(SDA - 0x5948) as usize;
    let mut count = 0;
    while node != 0 {
        let entry = read_u32(node + 8) as usize;
        node = read_u32(node + 4) as usize;
        if group != read_u32(entry + 0x1C) || kind != u32::from(read_u8(entry + 0x20)) || count >= 32 {
            continue;
        }
        write_u32(this + 0x200 + count * 4, 1);
        let rect = this + count * 16;
        for (from, to) in [(0xC, 0), (0x14, 8)] {
            let second = read_u32(entry + from + 4);
            let first = read_u32(entry + from);
            write_u32(rect + to, first);
            write_u32(rect + to + 4, second);
        }
        let value = read_u32(entry + 0x24);
        write_u32(this + 0x280 + count * 4, value);
        count += 1;
    }
}

/// Returns a collected group rectangle and stores its value, or null.
///
/// # Original (untabled)
/// - Address: `0x80066330`, `dActorGroupIdMng_c::getGroupBuff(int, unsigned long*)`.
pub unsafe fn actor_group_id_mng_get_group_buff_80066330(this: usize, index: u32, value: usize) -> u32 {
    let slot = (this as u32).wrapping_add(index.wrapping_mul(4)) as usize;
    if read_u32(slot + 0x200) == 0 {
        return 0;
    }
    write_u32(value, read_u32(slot + 0x280));
    (this as u32).wrapping_add(index.wrapping_mul(16))
}

/// Empties one floor entry.
///
/// # Original (untabled)
/// - Address: `0x80066860`, `dActorMng_c::floorEntryBufferClear(int)`.
pub unsafe fn actor_mng_floor_entry_buffer_clear_80066860(this: usize, index: u32) {
    let entry = (this as u32).wrapping_add(index.wrapping_mul(16)) as usize;
    let zero = read_f32(SDA2 - 0x74C8);
    write_f32(entry + 0x48, zero);
    write_f32(entry + 0x4C, zero);
    write_f32(entry + 0x50, zero);
    write_u32(entry + 0x54, 0);
}

/// Puts a position in the first free floor entry; returns its index or -1.
///
/// # Original (untabled)
/// - Address: `0x80066890`, `dActorMng_c::floorEntryBufferEntry(dActorMng_c::FloorEntryInfo*)`.
pub unsafe fn actor_mng_floor_entry_buffer_entry_80066890(this: usize, info: usize) -> u32 {
    for index in 0..32 {
        if read_u32(this + index * 16 + 0x54) == 0 {
            let entry = this + index * 16;
            write_f32(entry + 0x48, read_f32(info));
            write_f32(entry + 0x4C, read_f32(info + 4));
            write_f32(entry + 0x50, read_f32(info + 8));
            write_u32(entry + 0x54, 1);
            return index as u32;
        }
    }
    u32::MAX
}

/// Clears the actor create manager's pending creation info.
///
/// # Original (untabled)
/// - Address: `0x80068040`, `dActorCreateMng_c::ActorCreateInfoClear()`.
pub unsafe fn actor_create_mng_info_clear_80068040(this: usize) {
    write_u16(this + 0xBC8, 0);
    write_u8(this + 0xBCA, 0);
    write_u8(this + 0xBCB, 0);
    for offset in [0, 4, 8, 0xC] {
        write_u32(this + offset, 0);
    }
}

/// Bit 0 of this word stops map actor creation.
const MAP_ACTOR_STOP: usize = SDA - 0x5700;

/// Forgets every map actor, then creates the initial ones.
///
/// # Original (untabled)
/// - Address: `0x800680B0`, `dActorCreateMng_c::setMapActorCreate()`.
pub unsafe fn actor_create_mng_set_map_actor_create_800680b0(this: usize) {
    for index in 0..1000 {
        write_u8(this + 0x7E0 + index, 0);
        write_u16(this + 0x10 + index * 2, 0);
    }
    if read_u32(MAP_ACTOR_STOP) & 1 != 0 {
        return;
    }
    for offset in [0xBCC, 0xBD0, 0xBD4, 0xBD8] {
        write_u32(this + offset, 0);
    }
    call1(0x8006_81F0, this as u32);
}

/// Allows every map actor to appear again, then creates those of the next area.
///
/// # Original (untabled)
/// - Address: `0x80068140`, `dActorCreateMng_c::setMapActorCreate_next()`.
pub unsafe fn actor_create_mng_set_map_actor_create_next_80068140(this: usize) {
    if read_u32(MAP_ACTOR_STOP) & 1 != 0 || read_u8(this + 0xBCA) != 0 {
        return;
    }
    for index in 0..1000 {
        let state = this + 0x7E0 + index;
        write_u8(state, read_u8(state) & 0xFE);
    }
    for offset in [0xBCC, 0xBD0, 0xBD4, 0xBD8] {
        write_u32(this + offset, 0);
    }
    call1(0x8006_8230, this as u32);
}

/// The current area's map actor data, or null when it has none.
unsafe fn current_area_data() -> usize {
    let info = read_u32(SDA - 0x54B8) as usize;
    let data = read_u32(SDA - 0x57E8) as usize;
    let area = data + usize::from(read_u8(info + 0x120E)) * 944;
    if read_u32(area + 0x2C) != 0 { area } else { 0 }
}

/// Creates the whole area's initial map actors.
///
/// # Original (untabled)
/// - Address: `0x800681F0`, `dActorCreateMng_c::MapActorInital_set()`.
pub unsafe fn actor_create_mng_map_actor_initial_set_800681f0(this: usize) {
    let area = current_area_data();
    let actors = read_u32(area + 0x24);
    let count = read_u32(area + 0x94);
    let this = this as u32;
    call6(0x8006_8320, this, actors, this + 0x10, this + 0x7E0, count, 0);
}

/// Creates the initial map actors of the zone being entered.
///
/// # Original (untabled)
/// - Address: `0x80068230`, `dActorCreateMng_c::MapActorInital_next()`.
pub unsafe fn actor_create_mng_map_actor_initial_next_80068230(this: usize) {
    let area = current_area_data();
    let info = read_u32(SDA - 0x54B8) as usize;
    let zone = area + usize::from(read_u8(info + 0x120F)) * 4;
    let first = read_u32(zone + 0x2B0);
    let actors = read_u32(zone + 0xB0);
    let count = read_u32(zone + 0x1B0);
    let this = this as u32;
    let slots = this.wrapping_add(first.wrapping_mul(2)).wrapping_add(0x10);
    let states = this.wrapping_add(first).wrapping_add(0x7E0);
    call6(0x8006_8320, this, actors, slots, states, count, 1);
}

/// Clears both frames of attention targets.
///
/// # Original (untabled)
/// - Address: `0x80069150`, `dAttention_c::reset()`.
pub unsafe fn attention_reset_80069150(this: usize) {
    for offset in (0..0x28).step_by(4) {
        write_u32(this + 4 + offset, 0);
        write_u32(this + 0x30 + offset, 0);
    }
    write_u32(this + 0x2C, 0);
}

/// Moves this frame's attention targets to the previous frame's list.
///
/// # Original (untabled)
/// - Address: `0x800691B0`, `dAttention_c::update()`.
pub unsafe fn attention_update_800691b0(this: usize) {
    write_u32(this + 4, 0);
    for offset in (8..=0x2C).step_by(4) {
        let target = read_u32(this + offset);
        write_u32(this + offset + 0x28, target);
        write_u32(this + offset, 0);
    }
}

/// Forbids Wii Remote speaker effects.
///
/// # Original (untabled)
/// - Address: `0x80069500`, `dAudio::onForbidRemoteSE()`.
pub unsafe fn audio_on_forbid_remote_se_80069500() {
    write_u8(SDA - 0x5918, 1);
}

/// The sound player object.
const SOUND_PLAYER: usize = SDA - 0x51D8;
/// The sound system object.
const SOUND_SYSTEM: usize = SDA - 0x51F8;

/// Tells the sound player the HOME menu opened.
///
/// # Original (untabled)
/// - Address: `0x800695A0`, `dAudio::enterHBM()`.
pub unsafe fn audio_enter_hbm_800695a0() {
    call1(0x8019_CD30, read_u32(SOUND_PLAYER));
}

/// Tells the sound player the HOME menu closed.
///
/// # Original (untabled)
/// - Address: `0x800695B0`, `dAudio::exitHBM()`.
pub unsafe fn audio_exit_hbm_800695b0() {
    call1(0x8019_CD70, read_u32(SOUND_PLAYER));
}

/// Tells the sound player the HOME menu closed with a reset.
///
/// # Original (untabled)
/// - Address: `0x800695C0`, `dAudio::exitHBMWithReset()`.
pub unsafe fn audio_exit_hbm_with_reset_800695c0() {
    call1(0x8019_CE00, read_u32(SOUND_PLAYER));
}

/// Resets the sound system.
///
/// # Original (untabled)
/// - Address: `0x800695D0`, `dAudio::reset(int)`.
pub unsafe fn audio_reset_800695d0(mode: u32) {
    call2(0x8019_4D40, read_u32(SOUND_SYSTEM), mode);
}

/// Shuts the sound system down.
///
/// # Original (untabled)
/// - Address: `0x800695E0`, `dAudio::exit()`.
pub unsafe fn audio_exit_800695e0() {
    call1(0x8019_4DF0, read_u32(SOUND_SYSTEM));
}

/// Initialises a small record: empty, id -1, a default float and 64.
///
/// # Original (untabled)
/// - Address: `0x800699D0`, unnamed `(this)`.
pub unsafe fn init_record_800699d0(this: usize) -> u32 {
    let value = read_f32(SDA2 - 0x7488);
    write_u32(this, 0);
    write_u32(this + 4, u32::MAX);
    write_f32(this + 0xC, value);
    write_u32(this + 0x10, 64);
    this as u32
}

/// Constructs a positionless sound object's handle parameters.
///
/// # Original (untabled)
/// - Address: `0x80069B60`, `NMNonPosSndObject<2>::SoundHandlePrm::SoundHandlePrm()`.
pub unsafe fn non_pos_snd_object2_sound_handle_prm_ctor_80069b60(this: usize) -> u32 {
    write_u32(this, 0);
    this as u32
}

/// Constructs a positionless sound object's handle parameters.
///
/// # Original (untabled)
/// - Address: `0x80069F20`, `NMNonPosSndObject<1>::SoundHandlePrm::SoundHandlePrm()`.
pub unsafe fn non_pos_snd_object1_sound_handle_prm_ctor_80069f20(this: usize) -> u32 {
    write_u32(this, 0);
    this as u32
}

/// Whether the music's current beat trigger is `beat`.
///
/// # Original (untabled)
/// - Address: `0x8006A1D0`, `dAudio::isBgmBeatTrg(unsigned char)`.
pub unsafe fn audio_is_bgm_beat_trg_8006a1d0(beat: u32) -> u32 {
    u32::from(u32::from(read_u8(SDA - 0x5917)) == beat)
}

/// The music's accent sign credit.
///
/// # Original (untabled)
/// - Address: `0x8006A220`, `dAudio::getBgmAccentSignCredit()`.
pub unsafe fn audio_get_bgm_accent_sign_credit_8006a220() -> u32 {
    u32::from(read_u8(SDA - 0x5915))
}

/// Loads a scene's sounds from a callback argument.
///
/// # Original (untabled)
/// - Address: `0x8006A6E0`, `dAudio::cb_loadSceneSnd(void*)`.
pub unsafe fn audio_cb_load_scene_snd_8006a6e0(scene: usize) -> u32 {
    let player = read_u32(SOUND_PLAYER);
    call2(0x8019_B9C0, player, read_u32(scene))
}

/// Loads a game music set.
///
/// # Original (untabled)
/// - Address: `0x8006A750`, `dAudio::loadGameBGM(int)`.
pub unsafe fn audio_load_game_bgm_8006a750(bgm: u32) {
    call2(0x8019_BA00, read_u32(SOUND_PLAYER), bgm);
}

/// Clears the pause movement flags.
///
/// # Original (untabled)
/// - Address: `0x8006A810`, `dAudio::clearPauseMove()`.
pub unsafe fn audio_clear_pause_move_8006a810() {
    write_u8(SDA - 0x58FC, 0);
    write_u8(SDA - 0x58FB, 0);
    write_u8(SDA - 0x58FA, 0);
}

/// Ends the pause sound state and resets.
///
/// # Original (untabled)
/// - Address: `0x8006A990`, `dAudio::pauseOffGameWithReset()`.
pub unsafe fn audio_pause_off_game_with_reset_8006a990() {
    write_u32(SDA - 0x5908, 1);
    call1(0x8019_C920, read_u32(SOUND_PLAYER));
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x8006C090`, `__arraydtor$73806`.
pub unsafe fn array_dtor_8006c090() {
    destroy_array(0x8030_F020, DTOR_80014200, 36, 1);
}

/// Clears the balloon manager's records.
///
/// # Original (untabled)
/// - Address: `0x8006C0B0`, `dBalloonMng_c::BalloonInfoClear()`.
pub unsafe fn balloon_mng_info_clear_8006c0b0(this: usize) {
    for offset in [0x18, 0x1C, 0, 0x20, 4, 8, 0xC, 0x10, 0x14] {
        write_u32(this + offset, 0);
    }
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x8006C670`, unnamed.
pub unsafe fn return_two_8006c670() -> u32 {
    2
}

/// Clears the bean Goomba random counts.
///
/// # Original (untabled)
/// - Address: `0x80076BC0`, `dBeansKuriboMng_c::BeansKuriboClrRandamCount()`.
pub unsafe fn beans_kuribo_mng_clr_random_count_80076bc0(this: usize) {
    for index in 0..4 {
        write_u8(this + 0x1F4 + index, 0);
        write_u16(this + 0x1F8 + index * 2, 0);
    }
}

/// Empties all 100 bean Goomba slots and clears the counts.
///
/// # Original (untabled)
/// - Address: `0x80076BF0`, `dBeansKuriboMng_c::BeansKuriboInfoAllClear()`.
pub unsafe fn beans_kuribo_mng_info_all_clear_80076bf0(this: usize) {
    for index in 0..100 {
        write_u32(this + index * 4, 0);
        write_u8(this + 0x190 + index, 0xFF);
    }
    beans_kuribo_mng_clr_random_count_80076bc0(this);
}

/// Records a bean Goomba in the first free slot; returns the slot or `0xFFFF`.
///
/// # Original (untabled)
/// - Address: `0x80076D70`, `dBeansKuriboMng_c::setBeansKuriboInfo(fBaseID_e, signed char)`.
pub unsafe fn beans_kuribo_mng_set_info_80076d70(this: usize, id: u32, value: u32) -> u32 {
    for slot in 0..100 {
        if read_u8(this + 0x190 + slot) == 0xFF {
            write_u32(this + slot * 4, id);
            write_u8(this + 0x190 + slot, value as u8);
            return slot as u32;
        }
    }
    0xFFFF
}

/// Frees a bean Goomba slot.
///
/// # Original (untabled)
/// - Address: `0x80076FB0`, `dBeansKuriboMng_c::deleteBeansKuriboInfo(unsigned short)`.
pub unsafe fn beans_kuribo_mng_delete_info_80076fb0(this: usize, slot: u32) {
    write_u32(this + (slot & 0xFFFF) as usize * 4, 0);
    write_u8((this as u32).wrapping_add(slot).wrapping_add(0x190) as usize, 0xFF);
}

/// Turns automatic scrolling on.
///
/// # Original (untabled)
/// - Address: `0x8007A6A0`, `dBg_c::AutoScroll_start()`.
pub unsafe fn bg_auto_scroll_start_8007a6a0(this: usize) {
    write_u8(this + 0x9_00C6, 1);
}

/// Copies a record into the first of a list's 20 slots whose kind is 99 or more.
///
/// # Original (untabled)
/// - Address: `0x8007E060`, unnamed `(this, record, list)`.
pub unsafe fn add_record_to_free_slot_8007e060(this: usize, record: usize, list: u32) {
    let slots = (this as u32)
        .wrapping_add(list.wrapping_mul(400))
        .wrapping_add(0x8_9078) as usize;
    for index in 0..20 {
        let slot = slots + index * 20;
        if read_u8(slot + 0x10) < 99 {
            continue;
        }
        for offset in [0, 4, 8, 0xC] {
            write_f32(slot + offset, read_f32(record + offset));
        }
        for offset in [0x10, 0x11, 0x12] {
            write_u8(slot + offset, read_u8(record + offset));
        }
        return;
    }
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x8007F6E0`, `__arraydtor$67758`.
pub unsafe fn array_dtor_8007f6e0() {
    destroy_array(0x8030_F520, DTOR_8007F700, 32, 2);
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x8007F740`, `__arraydtor$67764`.
pub unsafe fn array_dtor_8007f740() {
    destroy_array(0x8030_F560, DTOR_8007F700, 32, 28);
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x8007F760`, `__arraydtor$67766`.
pub unsafe fn array_dtor_8007f760() {
    destroy_array(0x8030_F8E0, DTOR_8007F700, 32, 19);
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x8007F780`, `__arraydtor$67768`.
pub unsafe fn array_dtor_8007f780() {
    destroy_array(0x8030_FB40, DTOR_8007F700, 32, 13);
}

/// Clears the background collision lists.
///
/// # Original (untabled)
/// - Address: `0x8007F880`, `dBg_ctr_c::reset()`.
pub unsafe fn bg_ctr_reset_8007f880() {
    for offset in [0, 4, 8, 0xC] {
        write_u32(SDA - 0x58A0 + offset, 0);
    }
}

/// Sets the collision box from two offset vectors.
///
/// # Original (untabled)
/// - Address: `0x8007FCC0`, `dBg_ctr_c::setOfs(mVec2_c, mVec2_c, mVec3_c*)`.
pub unsafe fn bg_ctr_set_ofs_8007fcc0(this: usize, first: usize, second: usize, angle: usize) {
    let x1 = read_f32(first);
    let x2 = read_f32(second);
    let y1 = read_f32(first + 4);
    let y2 = read_f32(second + 4);
    let [this, angle, second, first] = [this, angle, second, first].map(|value| value as u32);
    let set = platform::guest_fn!(0x8007_FBF0usize, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32));
    set(this, angle, second, angle, first, x1, y1, x2, y2);
}

/// The linked object belonging to a player, or null.
///
/// # Original (untabled)
/// - Address: `0x80080490`, `dBg_ctr_c::getLinkNetPlayer(signed char)`.
pub unsafe fn bg_ctr_get_link_net_player_80080490(this: usize, player: u32) -> u32 {
    for offset in [0x18, 0x1C, 0x20, 0x24] {
        let linked = read_u32(this + offset);
        if linked != 0 && read_u8(linked as usize + 0x98) == player as u8 {
            return linked;
        }
    }
    0
}

/// Zero of the background collision speed tests.
const BG_ZERO: usize = SDA2 - 0x71F8;

/// Revises from above while the actor moves up.
///
/// # Original (untabled)
/// - Address: `0x80080DC0`, `dBg_ctr_c::CheckRevUpperSpeed(dActor_c*, dActor_c*)`.
pub unsafe fn bg_ctr_check_rev_upper_speed_80080dc0(actor: usize) -> u32 {
    u32::from(above(actor + 0xEC, BG_ZERO))
}

/// Revises from below while the actor moves down.
///
/// # Original (untabled)
/// - Address: `0x80080DE0`, `dBg_ctr_c::CheckRevUnderSpeed(dActor_c*, dActor_c*)`.
pub unsafe fn bg_ctr_check_rev_under_speed_80080de0(actor: usize) -> u32 {
    u32::from(below(actor + 0xEC, BG_ZERO))
}

/// Revises from a side while the actor moves into it.
///
/// # Original (untabled)
/// - Address: `0x80080E00`, `dBg_ctr_c::CheckRevSideSpeed(dActor_c*, dActor_c*, unsigned char)`.
pub unsafe fn bg_ctr_check_rev_side_speed_80080e00(actor: usize, _other: usize, side: u32) -> u32 {
    moving_into_side(actor + 0xE8, BG_ZERO, side == 0)
}

/// Tail call to the tile number function `0x80085E40`.
///
/// # Original (untabled)
/// - Address: `0x800861C0`, unnamed; the arguments pass through.
pub unsafe fn forward_to_80085e40_800861c0(this: usize, unit: usize, mode: u32) -> u32 {
    call3(0x8008_5E40, this as u32, unit as u32, mode)
}

/// The word at `+0x70` for index 0 or 1; any other index reads entry 0.
///
/// # Original (untabled)
/// - Address: `0x80089DE0`, unnamed `(this, index)`.
pub unsafe fn indexed_word_70_80089de0(this: usize, index: u32) -> u32 {
    let offset = if index > 1 { 0 } else { index as usize * 4 };
    read_u32(this + 0x70 + offset)
}

/// `dDOF_c` destructor, reached through the base at `+8`.
///
/// # Original (untabled)
/// - Address: `0x8008A010`, `@8@dDOF_c::~dDOF_c()`.
pub unsafe fn dof_dtor_thunk_8_8008a010(this: usize, flags: u32) -> u32 {
    call2(0x8008_9E50, (this as u32).wrapping_sub(8), flags)
}

/// `dDOF_c` destructor, reached through the base at `+20`.
///
/// # Original (untabled)
/// - Address: `0x8008A020`, `@20@dDOF_c::~dDOF_c()`.
pub unsafe fn dof_dtor_thunk_20_8008a020(this: usize, flags: u32) -> u32 {
    call2(0x8008_9E50, (this as u32).wrapping_sub(20), flags)
}

/// `dDOF_c` destructor, reached through the base at `+24`.
///
/// # Original (untabled)
/// - Address: `0x8008A030`, `@24@dDOF_c::~dDOF_c()`.
pub unsafe fn dof_dtor_thunk_24_8008a030(this: usize, flags: u32) -> u32 {
    call2(0x8008_9E50, (this as u32).wrapping_sub(24), flags)
}

/// Empties the collision body list and picks the pass's default.
///
/// # Original (untabled)
/// - Address: `0x8008C480`, `dCc_c::reset()`.
pub unsafe fn cc_reset_8008c480() {
    let index = read_u32(SDA - 0x5478);
    write_u32(SDA - 0x5820, 0);
    let value = read_u32(0x802F_00E8_u32.wrapping_add(index.wrapping_mul(4)) as usize);
    write_u32(SDA - 0x581C, 0);
    write_u32(0x8031_0DB0, value);
}

/// The asked-for bits of the body's hit flags.
///
/// # Original (untabled)
/// - Address: `0x8008C4B0`, `dCc_c::isHit(unsigned short) const`.
pub unsafe fn cc_is_hit_8008c4b0(this: usize, mask: u32) -> u32 {
    u32::from(read_u16(this + 0x98)) & mask
}

/// The asked-for bits of the body's damage hit flags.
///
/// # Original (untabled)
/// - Address: `0x8008C4C0`, `dCc_c::isHitAtDmg(unsigned short) const`.
pub unsafe fn cc_is_hit_at_dmg_8008c4c0(this: usize, mask: u32) -> u32 {
    u32::from(read_u16(this + 0x9C)) & mask
}

/// Constructs the center save manager and registers it.
///
/// # Original (untabled)
/// - Address: `0x8008DC80`, `dCenterSaveMng_c::dCenterSaveMng_c()`.
pub unsafe fn center_save_mng_ctor_8008dc80(this: usize) -> u32 {
    write_u32(SDA - 0x5810, this as u32);
    this as u32
}

/// Finds the saved center at this position and area and returns its value.
///
/// # Original (untabled)
/// - Address: `0x8008DD50`, `dCenterSaveMng_c::center_check(const mVec3_c*, unsigned char, short*)`.
pub unsafe fn center_save_mng_center_check_8008dd50(
    _this: usize,
    position: usize,
    area: u32,
    value: usize,
) -> u32 {
    let mut node = read_u32(SDA - 0x5808) as usize;
    write_u16(value, 0);
    while node != 0 {
        let entry = read_u32(node + 8) as usize;
        let x = read_f32(position);
        let entry_x = read_f32(entry + 0xC);
        node = read_u32(node + 4) as usize;
        if x != entry_x {
            continue;
        }
        let entry_y = read_f32(entry + 0x10);
        if read_f32(position + 4) != entry_y || area != u32::from(read_u8(entry + 0x1A)) {
            continue;
        }
        write_u16(value, read_u16(entry + 0x18));
        return 1;
    }
    0
}

/// Advances the shared animation frames and angles of all coins.
///
/// # Original (untabled)
/// - Address: `0x8008DED0`, `dCoin_c::execute()`.
///
/// The turning state is shared by all coins (`r13-0x5800..`, `0x80429E80..`).
/// The angle at `0x80429E82` is the step counter times `0x400`, one full turn
/// every 64 calls; `dCaptureCoin_c::drawCoin` (`0x8008A780`) reads it.
pub unsafe fn coin_execute_8008ded0() -> u32 {
    const TIMER: usize = SDA - 0x57F2;
    const FRAME: usize = SDA - 0x57F1;
    const SPIN_ANGLE: usize = SDA - 0x5800 + 2;
    const STEP_ANGLE: usize = SDA - 0x57F8 + 2;
    const PHASE_A: usize = SDA - 0x57F0;
    const WAIT_A: usize = SDA - 0x57EF;
    const PHASE_B: usize = SDA - 0x57EE;
    const WAIT_B: usize = SDA - 0x57ED;
    const WAIT_TABLE_A: usize = SDA2 - 0x7060;
    const WAIT_TABLE_B: usize = SDA2 - 0x705C;

    let timer = read_u8(TIMER);
    let frame = timer >> 3;
    write_u8(FRAME, frame);
    if frame >= 4 {
        write_u8(FRAME, frame - 4);
    }
    let next = read_u8(TIMER).wrapping_add(1);
    write_u16(SPIN_ANGLE, (u32::from(timer) << 10) as u16);
    write_u8(TIMER, next);
    if next >= 64 {
        write_u8(TIMER, 0);
    }

    let wait = read_u8(WAIT_A).wrapping_sub(1);
    write_u8(WAIT_A, wait);
    if wait == 0 {
        let mut phase = read_u8(PHASE_A).wrapping_add(1);
        write_u8(PHASE_A, phase);
        if phase >= 4 {
            phase = 0;
            let angle = read_u16(STEP_ANGLE);
            write_u8(PHASE_A, 0);
            write_u16(STEP_ANGLE, angle.wrapping_add(0x3FFF) & 0xC000);
        }
        write_u8(WAIT_A, read_u8(WAIT_TABLE_A + usize::from(phase)));
    }
    if read_u8(PHASE_A) != 0 {
        write_u16(STEP_ANGLE, read_u16(STEP_ANGLE).wrapping_add(682));
    }

    let wait = read_u8(WAIT_B).wrapping_sub(1);
    write_u8(WAIT_B, wait);
    if wait == 0 {
        let mut phase = read_u8(PHASE_B).wrapping_add(1);
        write_u8(PHASE_B, phase);
        if phase >= 4 {
            phase = 0;
            write_u8(PHASE_B, 0);
        }
        write_u8(WAIT_B, read_u8(WAIT_TABLE_B + usize::from(phase)));
    }
    1
}

/// Constructs a CD file object.
///
/// # Original (untabled)
/// - Address: `0x8008EB90`, `dCdFile_c::dCdFile_c()`.
pub unsafe fn cd_file_ctor_8008eb90(this: usize) -> u32 {
    write_u32(this, 0x8031_0E20);
    this as u32
}

/// Formats a course archive name from zero-based world and course numbers.
///
/// # Original (untabled)
/// - Address: `0x8008EC90`, `dCd_c::setCourseArcName(int, int, char*)`.
pub unsafe fn cd_set_course_arc_name_8008ec90(world: u32, course: u32, name: usize) -> u32 {
    const SPRINTF: usize = 0x802E_17DC;
    const FORMAT: u32 = 0x8031_0E14;
    // `r7` still holds the untouched world number; the format reads two values.
    crate::platform::call5(SPRINTF, name as u32, FORMAT, world.wrapping_add(1), course.wrapping_add(1), world)
}

/// Empties all 16 curtain records.
///
/// # Original (untabled)
/// - Address: `0x8008ECC0`, `dCurtainMng_c::CurtainInfoAllClear()`.
pub unsafe fn curtain_mng_info_all_clear_8008ecc0(this: usize) {
    let zero = read_f32(SDA2 - 0x7048);
    for index in 0..16 {
        let record = this + index * 0x24;
        write_u16(record, 0xFFFF);
        for offset in (4..0x24).step_by(4) {
            write_f32(record + offset, zero);
        }
    }
}

/// Constructs the effect actor manager and registers it.
///
/// # Original (untabled)
/// - Address: `0x80092300`, `dEffActorMng_c::dEffActorMng_c()`.
pub unsafe fn eff_actor_mng_ctor_80092300(this: usize) -> u32 {
    write_u16(this, 0);
    write_u32(SDA - 0x5798, this as u32);
    this as u32
}

/// Clears a pair of words.
///
/// # Original (untabled)
/// - Address: `0x80092710`, unnamed `(this)`.
pub unsafe fn clear_word_pair_80092710(this: usize) -> u32 {
    write_u32(this, 0);
    write_u32(this + 4, 0);
    this as u32
}

/// Resets one kind of effect resource if it is loaded.
///
/// # Original (untabled)
/// - Address: `0x800934D0`, `EffectManager_c::resetResource(EffectManager_c::Kind_e)`.
pub unsafe fn effect_manager_reset_resource_800934d0(kind: u32) {
    let slot = 0x8035_7368_u32.wrapping_add(kind.wrapping_mul(4)) as usize;
    let resource = read_u32(slot) as usize;
    if read_u32(resource + 0x10) != 0 && read_u32(resource + 0x14) != 0 {
        let reset = read_u32(read_u32(resource) as usize + 0x10);
        call1(reset as usize, resource as u32);
    }
}

/// Stops the effects when a course ends.
///
/// # Original (untabled)
/// - Address: `0x80093520`, `EffectManager_c::courseOut()`.
pub unsafe fn effect_manager_course_out_80093520() {
    call0(0x8016_C4A0);
}

/// Starts the Bullet Bill launcher's smoke at a position.
///
/// # Original (untabled)
/// - Address: `0x80094490`, `EffectManager_c::SetKillerHoudaiSmokeEffect(mVec3_c*)`.
pub unsafe fn effect_manager_set_killer_houdai_smoke_effect_80094490(position: usize) -> u32 {
    call6(0x8016_D640, 0x8035_66D0, 0x8031_1AD4, 0, position as u32, 0, 0)
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x80094E40`, `__arraydtor$69164`.
pub unsafe fn array_dtor_80094e40() {
    destroy_array(0x8035_73B0, DTOR_8008F170, 20, 14);
}

/// Static array destructor.
///
/// # Original (untabled)
/// - Address: `0x80094E60`, `__arraydtor$69166`.
pub unsafe fn array_dtor_80094e60() {
    destroy_array(0x8035_74D8, DTOR_8008F170, 20, 14);
}

/// Starts an enemy sound with an argument.
///
/// # Original (untabled)
/// - Address: `0x80098FD0`, `dAudio::SndObjctEmy::startSound(unsigned long, short, unsigned long)`.
pub unsafe fn snd_objct_emy_start_sound_80098fd0(this: usize, id: u32, arg: u32, player: u32) -> u32 {
    call4(0x8019_78F0, this as u32, id, i32::from(arg as i16) as u32, player)
}

/// Holds an enemy sound.
///
/// # Original (untabled)
/// - Address: `0x8009A120`, `dAudio::SndObjctEmy::holdSound(unsigned long, unsigned long)`.
pub unsafe fn snd_objct_emy_hold_sound_8009a120(this: usize, id: u32, player: u32) -> u32 {
    call3(0x8019_77A0, this as u32, id, player)
}

/// Life steps per boss damage section.
const BOSS_SECTION: i32 = 6;

/// On a section boundary, raises the life to the next one for counts of 6 or more.
///
/// # Original (untabled)
/// - Address: `0x8009A1D0`, `dBossLife_Common_c::damageRev(int)`.
pub unsafe fn boss_life_damage_rev_8009a1d0(this: usize, count: i32) {
    let life = read_u32(this + 4) as i32;
    if life % BOSS_SECTION == 0 || count < BOSS_SECTION {
        return;
    }
    write_u32(this + 4, ((life / BOSS_SECTION + 1) * BOSS_SECTION) as u32);
}

/// Whether the life is on a section boundary.
///
/// # Original (untabled)
/// - Address: `0x8009A210`, `dBossLife_Common_c::isDmgSection() const`.
pub unsafe fn boss_life_is_dmg_section_8009a210(this: usize) -> u32 {
    u32::from(read_u32(this + 4) as i32 % BOSS_SECTION == 0)
}

/// The section number of the last life step.
unsafe fn boss_life_section(this: usize) -> i32 {
    (read_u32(this + 4).wrapping_sub(1) as i32) / BOSS_SECTION
}

/// Whether the life is in the first section (or below).
///
/// # Original (untabled)
/// - Address: `0x8009A240`, `dBossLife_Common_c::isTwoDamage() const`.
pub unsafe fn boss_life_is_two_damage_8009a240(this: usize) -> u32 {
    u32::from(boss_life_section(this) <= 0)
}

/// Whether the life is in the second section.
///
/// # Original (untabled)
/// - Address: `0x8009A270`, `dBossLife_Common_c::isOneDamage() const`.
pub unsafe fn boss_life_is_one_damage_8009a270(this: usize) -> u32 {
    u32::from(boss_life_section(this) == 1)
}

/// Whether the life is above the second section.
///
/// # Original (untabled)
/// - Address: `0x8009A2A0`, `dBossLife_Common_c::isNonDamage() const`.
pub unsafe fn boss_life_is_non_damage_8009a2a0(this: usize) -> u32 {
    u32::from(boss_life_section(this) > 1)
}

/// Awards a boss score, by player for players 0 to 3.
unsafe fn koopa_jr_score(this: usize, player: u32, value: f32, kind: u32) {
    let add: usize = if player < 4 { 0x800E_20A0 } else { 0x800E_23C0 };
    let manager = read_u32(SDA - 0x5630);
    let height = read_f32(SDA2 - 0x6E48);
    let score = platform::guest_fn!(add, fn(u32, u32, u32, u32, f32, f32));
    score(manager, this as u32, kind, player, height, value);
}

/// Scores a hit on Bowser Jr.
///
/// # Original (untabled)
/// - Address: `0x8009BEE0`, `dEnBossKoopaJrBase_c::damageScore(unsigned char, float)`.
pub unsafe fn koopa_jr_damage_score_8009bee0(this: usize, player: u32, value: f32) {
    koopa_jr_score(this, player, value, 5);
}

/// Scores Bowser Jr's defeat.
///
/// # Original (untabled)
/// - Address: `0x8009BF20`, `dEnBossKoopaJrBase_c::deadScore(unsigned char, float)`.
pub unsafe fn koopa_jr_dead_score_8009bf20(this: usize, player: u32, value: f32) {
    koopa_jr_score(this, player, value, 6);
}

/// Shows or hides Bowser Jr's legs.
///
/// # Original (untabled)
/// - Address: `0x8009BFD0`, `dEnBossKoopaJrBase_c::setLegVisibility(bool)`.
pub unsafe fn koopa_jr_set_leg_visibility_8009bfd0(this: usize, visible: u8) {
    write_u8(this + 0x7B4, visible);
}

/// Starts the squash animation of a Boyo.
///
/// # Original (untabled)
/// - Address: `0x8009EA30`, `dEnBoyoMng_c::begin(int, float)`.
pub unsafe fn boyo_mng_begin_8009ea30(this: usize, frames: u32, step: f32) {
    let start = read_f32(SDA2 - 0x6DE0);
    write_u32(this + 0x14, frames);
    write_f32(this + 0xC, start);
    write_f32(this + 0x10, step);
}

/// Steps the squash animation and scales the actor's size by it.
///
/// # Original (untabled)
/// - Address: `0x8009EA50`, `dEnBoyoMng_c::execute()`.
pub unsafe fn boyo_mng_execute_8009ea50(this: usize) {
    let frames = read_u32(this + 0x14);
    let actor = read_u32(this + 0x18) as usize;
    if frames == 0 {
        write_f32(this + 0xC, read_f32(SDA2 - 0x6DE0));
        for axis in 0..3 {
            write_f32(this + axis * 4, read_f32(actor + 0xDC + axis * 4));
        }
        return;
    }
    let frames = frames.wrapping_sub(1);
    write_u32(this + 0x14, frames);
    let scale = f64::from(read_f32(this + 0xC));
    let step = f64::from(read_f32(this + 0x10));
    let scale = if frames & 4 != 0 { fadds(scale, step) } else { fsubs(scale, step) };
    write_f32(this + 0xC, scale);
    let scale = f64::from(read_f32(this + 0xC));
    for axis in 0..3 {
        let size = f64::from(read_f32(actor + 0xDC + axis * 4));
        write_f32(this + axis * 4, fmuls(scale, size));
    }
}

/// Sets a carried enemy's speed when thrown by `thrower`.
///
/// # Original (untabled)
/// - Address: `0x8009EB50`, `dEnemyCarry_c::setThrowSpeed(dActor_c*)`.
pub unsafe fn enemy_carry_set_throw_speed_8009eb50(this: usize, thrower: usize) {
    const SPEEDS: usize = SDA2 - 0x6DD8;
    const SPEEDS_ALT: usize = SDA2 - 0x6DD0;
    const ZERO: usize = SDA2 - 0x6DC8;
    let table = if read_u8(this + 0x525) == 0 { SPEEDS } else { SPEEDS_ALT };
    let direction = read_u8(this + 0x348);
    let mut speed = read_f32(table + usize::from(direction) * 4);
    let thrower_speed = read_f32(thrower + 0xE8);
    if u8::from(thrower_speed < read_f32(ZERO)) == direction {
        let share = read_f32(SDA2 - 0x6DC4);
        let added = fmuls(f64::from(share), f64::from(thrower_speed));
        speed = fadds(f64::from(speed), f64::from(added));
    }
    // The original compares with +0xF4 but keeps the speed on every branch.
    let _ = read_f32(this + 0xF4);
    let zero = read_f32(ZERO);
    write_f32(this + 0xE8, speed);
    write_f32(this + 0xEC, zero);
    write_f32(this + 0xF0, zero);
}

/// Marks the enemy as being put down and changes its state.
///
/// # Original (untabled)
/// - Address: `0x8009EC10`, `dEnemyCarry_c::setPutOnChangeState()`.
pub unsafe fn enemy_carry_set_put_on_change_state_8009ec10(this: usize) {
    const PUT_ON_STATE: u32 = 0x8035_7B74;
    write_u8(this + 0x524, 1);
    let change_state = read_u32(read_u32(this + 0x60) as usize + 0xD4);
    call2(change_state as usize, this as u32, PUT_ON_STATE);
}

/// Sets up a thrown enemy's no-hit timer and flags.
///
/// # Original (untabled)
/// - Address: `0x8009EF90`, `dEnemyCarry_c::initializeState_Throw()`.
pub unsafe fn enemy_carry_initialize_state_throw_8009ef90(this: usize) {
    let player = read_u8(this + 0x38D) as i8;
    write_u16((this as u32).wrapping_add_signed(i32::from(player) * 2 + 0x504) as usize, 12);
    let put_down = read_u8(this + 0x524);
    let flags = read_u32(this + 0x178);
    write_u32(this + 0x178, flags | 0xA0);
    if put_down == 0 {
        write_u8(this + 0x175, 9);
    }
}

/// Whether the clown car's x position is inside its movement limits.
///
/// # Original (untabled)
/// - Address: `0x800A4E60`, `dEnJrClownBase_c::isInMoveLimit() const`.
pub unsafe fn jr_clown_is_in_move_limit_800a4e60(this: usize) -> u32 {
    let lower = read_f32(this + 0x77C);
    let x = read_f32(this + 0xAC);
    u32::from(lower < x && x < read_f32(this + 0x778))
}
