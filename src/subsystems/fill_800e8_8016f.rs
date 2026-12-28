//! Untabled `main.dol` bodies in `0x800E8000..0x80170000` that had none yet.
//!
//! An address partition, not a subsystem: world map actors and helpers, small
//! stage, score and ice functions, parts of `sLib`, `m3d`, `mPad` and `mPrint`,
//! and the static-array destructors of those files. Calls go to the original
//! addresses.

use crate::platform::{self, call0, call1, call2, call3, call4, call5, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};

/// Constants in `.sdata2`.
const FLOAT_ZERO_COUNTER: usize = 0x8042_CD50;
const FLOAT_MINUS_ONE: usize = 0x8042_CD54;
const FLOAT_ZERO_HERMITE: usize = 0x8042_CD58;
const FLOAT_ZERO_WATER: usize = 0x8042_CE08;

/// Globals in `.sbss` / `.sdata` shared by several bodies.
const CURRENT_PLAYER_SLOT_BYTE: usize = 0x8042_A24D;
const SAVE_MANAGER: usize = 0x8042_9F7C;
const WORLD_MAP_MANAGER: usize = 0x8042_A18C;
const PLAYER_LIST_OWNER: usize = 0x8042_A1A0;
const GAME_INFO_PTR: usize = 0x8042_A1C8;
const M3D_SCN_ROOT: usize = 0x8042_A3CC;

/// `__destroy_arr(array, destructor, element_size, count)`.
const DESTROY_ARRAY: usize = 0x802D_CA98;
/// `snprintf`.
const SNPRINTF: usize = 0x802E_16E8;

/// Tail call of the static-array destructors.
unsafe fn destroy_array(array: u32, destructor: u32, size: u32, count: u32) {
    call4(DESTROY_ARRAY, array, destructor, size, count);
}

/// Destructor of the 36-byte static objects.
const STATIC_OBJECT_DTOR: u32 = 0x8001_4200;

/// Copies three floats, reading all of them before the first store.
unsafe fn store_vec3(dst: usize, src: usize) {
    let x = read_f32(src);
    let y = read_f32(src + 4);
    let z = read_f32(src + 8);
    write_f32(dst, x);
    write_f32(dst + 4, y);
    write_f32(dst + 8, z);
}

/// Returns the float at `+0x3C` of the display singleton.
///
/// # Original (untabled)
/// - Address: `0x800E80B0`
/// - Signature: `dDisp_c Util::getPosY()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn get_pos_y_800e80b0() -> f32 {
    read_f32(read_u32(0x8042_9E00) as usize + 0x3C)
}

/// Sets a frame counter's range and starts it.
///
/// # Original (untabled)
/// - Address: `0x800E81B0`
/// - Signature: `Util::FrameCounter_c::play(float speed, Type_e type, float start, float end)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn frame_counter_play_range_800e81b0(this: usize, kind: u32, speed: f32, start: f32, end: f32) {
    write_f32(this + 0x04, start);
    write_f32(this + 0x08, end);
    frame_counter_play_800e81c0(this, kind, speed);
}

/// Restarts a frame counter at its start frame.
///
/// # Original (untabled)
/// - Address: `0x800E81C0`
/// - Signature: `Util::FrameCounter_c::play(float speed, Type_e type)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn frame_counter_play_800e81c0(this: usize, kind: u32, speed: f32) {
    let start = read_f32(this + 0x04);
    write_f32(this + 0x0C, speed);
    write_u32(this + 0x14, kind);
    write_f32(this, start);
}

/// Advances a frame counter, stopping, looping or bouncing at its ends.
///
/// # Original (untabled)
/// - Address: `0x800E81E0`
/// - Signature: `Util::FrameCounter_c::calc()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn frame_counter_calc_800e81e0(this: usize) {
    const CURRENT: usize = 0x00;
    const START: usize = 0x04;
    const END: usize = 0x08;
    const SPEED: usize = 0x0C;
    const AT_END: usize = 0x10;
    const TYPE: usize = 0x14;

    let current = read_f32(this + CURRENT);
    let speed = read_f32(this + SPEED);
    let zero = read_f32(FLOAT_ZERO_COUNTER);
    let next = platform::fadds(current as f64, speed as f64);
    write_u8(this + AT_END, 0);
    write_f32(this + CURRENT, next);
    if speed >= zero {
        let end = read_f32(this + END);
        if next >= end {
            let kind = read_u32(this + TYPE);
            write_u8(this + AT_END, 1);
            match kind {
                0 => write_f32(this + CURRENT, end),
                1 => {
                    let over = platform::fsubs(next as f64, end as f64);
                    let start = read_f32(this + START);
                    write_f32(this + CURRENT, platform::fadds(start as f64, over as f64));
                }
                2 => {
                    let over = platform::fsubs(next as f64, end as f64);
                    let minus_one = read_f32(FLOAT_MINUS_ONE);
                    let reversed = platform::fmuls(speed as f64, minus_one as f64);
                    let back = platform::fsubs(end as f64, over as f64);
                    write_f32(this + SPEED, reversed);
                    write_f32(this + CURRENT, back);
                }
                _ => {}
            }
        }
    }
    let speed = read_f32(this + SPEED);
    let zero = read_f32(FLOAT_ZERO_COUNTER);
    if speed <= zero {
        let current = read_f32(this + CURRENT);
        let start = read_f32(this + START);
        if current <= start {
            let kind = read_u32(this + TYPE);
            write_u8(this + AT_END, 1);
            match kind {
                0 => write_f32(this + CURRENT, start),
                1 => {
                    let over = platform::fsubs(current as f64, start as f64);
                    let end = read_f32(this + END);
                    write_f32(this + CURRENT, platform::fadds(end as f64, over as f64));
                }
                2 => {
                    let over = platform::fsubs(current as f64, start as f64);
                    let minus_one = read_f32(FLOAT_MINUS_ONE);
                    let reversed = platform::fmuls(speed as f64, minus_one as f64);
                    let back = platform::fsubs(start as f64, over as f64);
                    write_f32(this + SPEED, reversed);
                    write_f32(this + CURRENT, back);
                }
                _ => {}
            }
        }
    }
}

/// Zeroes a float Hermite key.
///
/// # Original (untabled)
/// - Address: `0x800E8300`
/// - Signature: `Util::HermiteKey_s<float>::HermiteKey_s()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn hermite_key_float_ctor_800e8300(this: usize) -> u32 {
    let zero = read_f32(FLOAT_ZERO_HERMITE);
    write_f32(this, zero);
    write_f32(this + 4, zero);
    write_f32(this + 8, zero);
    this as u32
}

/// Zeroes an integer Hermite key.
///
/// # Original (untabled)
/// - Address: `0x800E8320`
/// - Signature: `Util::HermiteKey_s<long>::HermiteKey_s()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn hermite_key_long_ctor_800e8320(this: usize) -> u32 {
    let zero = read_f32(FLOAT_ZERO_HERMITE);
    write_u32(this, 0);
    write_u32(this + 4, 0);
    write_f32(this + 8, zero);
    this as u32
}

/// Zeroes a vector Hermite key.
///
/// # Original (untabled)
/// - Address: `0x800E8340`
/// - Signature: `Util::HermiteKey_s<mVec3_c>::HermiteKey_s()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn hermite_key_vec3_ctor_800e8340(this: usize) -> u32 {
    let zero = read_f32(FLOAT_ZERO_HERMITE);
    for offset in (0..0x1C).step_by(4) {
        write_f32(this + offset, zero);
    }
    this as u32
}

/// Water entry slots: 80 records of 28 bytes (five floats, a state word at
/// `+0x14`, two bytes at `+0x18`).
const WATER_ENTRY_SIZE: usize = 28;
const WATER_ENTRY_COUNT: u32 = 80;
const WATER_ENTRY_STATE: usize = 0x14;

/// Clears the water entry manager.
///
/// # Original (untabled)
/// - Address: `0x800EB4C0`
/// - Signature: `dWaterEntryMng_c::WaterEntryInital()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn water_entry_initial_800eb4c0(this: usize) {
    let zero = read_f32(FLOAT_ZERO_WATER);
    write_f32(this + 0x8C0, zero);
    for index in 0..WATER_ENTRY_COUNT as usize {
        let entry = this + index * WATER_ENTRY_SIZE;
        for offset in (0..WATER_ENTRY_STATE).step_by(4) {
            write_f32(entry + offset, zero);
        }
        write_u32(entry + WATER_ENTRY_STATE, 0);
        write_u8(entry + 0x18, 0);
    }
}

/// Fills the first free water entry from `source` and returns its index, or -1.
///
/// # Original (untabled)
/// - Address: `0x800EB5C0`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn water_entry_add_800eb5c0(this: usize, source: usize) -> u32 {
    for index in 0..WATER_ENTRY_COUNT {
        let entry = this + index as usize * WATER_ENTRY_SIZE;
        if read_u32(entry + WATER_ENTRY_STATE) == 0 {
            for offset in (0..WATER_ENTRY_STATE).step_by(4) {
                write_f32(entry + offset, read_f32(source + offset));
            }
            write_u8(entry + 0x19, read_u8(source + 0x19));
            write_u8(entry + 0x18, read_u8(source + 0x18));
            write_u32(entry + WATER_ENTRY_STATE, 1);
            return index;
        }
    }
    u32::MAX
}

/// Releases one water entry.
///
/// # Original (untabled)
/// - Address: `0x800EBB30`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn water_entry_remove_800ebb30(this: usize, index: i32) {
    let entry = this.wrapping_add((index.wrapping_mul(WATER_ENTRY_SIZE as i32)) as usize);
    let zero = read_f32(FLOAT_ZERO_WATER);
    for offset in (0..WATER_ENTRY_STATE).step_by(4) {
        write_f32(entry + offset, zero);
    }
    write_u8(entry + 0x19, 0);
    write_u8(entry + 0x18, 0);
    write_u32(entry + WATER_ENTRY_STATE, 0);
}

/// Moves a used water entry to `position`.
///
/// # Original (untabled)
/// - Address: `0x800EBB70`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn water_entry_set_position_800ebb70(this: usize, position: usize, index: i32) {
    let entry = this.wrapping_add((index.wrapping_mul(WATER_ENTRY_SIZE as i32)) as usize);
    if read_u32(entry + WATER_ENTRY_STATE) == 0 {
        return;
    }
    for offset in [0, 4, 8] {
        write_f32(entry + offset, read_f32(position + offset));
    }
}

/// Moves a used water entry and sets its two extra floats.
///
/// # Original (untabled)
/// - Address: `0x800EBBA0`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn water_entry_set_800ebba0(this: usize, position: usize, index: i32, first: f32, second: f32) {
    let entry = this.wrapping_add((index.wrapping_mul(WATER_ENTRY_SIZE as i32)) as usize);
    if read_u32(entry + WATER_ENTRY_STATE) == 0 {
        return;
    }
    for offset in [0, 4, 8] {
        write_f32(entry + offset, read_f32(position + offset));
    }
    write_f32(entry + 0x0C, first);
    write_f32(entry + 0x10, second);
}

/// Points the model's motion record at the current world's table entry.
///
/// # Original (untabled)
/// - Address: `0x800EE490`
/// - Signature: `dWmMapModel_c::postInitialize()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_map_model_post_initialize_800ee490(this: usize) {
    const WORLD_TABLE: usize = 0x8031_C9B0;
    let manager = read_u32(WORLD_MAP_MANAGER) as usize;
    let record = read_u32(this + 0xBF4) as usize;
    let world = read_u32(manager + 0x3388);
    let row = WORLD_TABLE.wrapping_add(world.wrapping_mul(4) as usize);
    let data = row + 0x2C;
    write_u32(record + 0x18, data as u32);
    let first = read_u16(row + 0x2C) as i16 as i32;
    write_u32(record + 0x04, first.wrapping_sub(1) as u32);
    let second = read_u16(data + 2) as i16 as i32;
    write_u32(record + 0x08, second as u32);
}

/// Calls virtual `+0x14` on the member at `+8`.
///
/// # Original (untabled)
/// - Address: `0x800EFE10`
/// - Signature: `dWmMapModel_c::entry()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_map_model_entry_800efe10(this: usize) -> u32 {
    crate::game::bases::vmethod0(this + 8, 0x14)
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800F2370`
/// - Signature: `__arraydtor$53756`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800f2370() {
    destroy_array(0x8031_BBC8, STATIC_OBJECT_DTOR, 36, 1);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800F26F0`
/// - Signature: `__arraydtor$57873`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800f26f0() {
    destroy_array(0x8031_BBF0, STATIC_OBJECT_DTOR, 36, 1);
}

/// Tail call to the base actor factory.
///
/// # Original (untabled)
/// - Address: `0x800F29F0`
/// - Signature: `dWmActor_c::construct(unsigned short, unsigned long, const mVec3_c*, const mAng3_c*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_actor_construct_800f29f0(profile: u32, param: u32, position: u32, angle: u32) -> u32 {
    call4(0x8006_CA80, profile, param, position, angle)
}

/// Applies the map soft light to a model.
///
/// # Original (untabled)
/// - Address: `0x800F2A10`
/// - Signature: `dWmActor_c::setSoftLight_Map(m3d::bmdl_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_actor_set_soft_light_map_800f2a10(model: u32) {
    call2(0x800B_3F50, model, 0);
}

/// Applies the map object soft light to a model.
///
/// # Original (untabled)
/// - Address: `0x800F2A20`
/// - Signature: `dWmActor_c::setSoftLight_MapObj(m3d::bmdl_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_actor_set_soft_light_map_obj_800f2a20(model: u32) {
    call2(0x800B_42B0, model, 0);
}

/// Applies the enemy soft light to a model.
///
/// # Original (untabled)
/// - Address: `0x800F2A30`
/// - Signature: `dWmActor_c::setSoftLight_Enemy(m3d::bmdl_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_actor_set_soft_light_enemy_800f2a30(model: u32) {
    call2(0x800B_4170, model, 0);
}

/// Applies the boss soft light to a model.
///
/// # Original (untabled)
/// - Address: `0x800F2A40`
/// - Signature: `dWmActor_c::setSoftLight_Boss(m3d::bmdl_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_actor_set_soft_light_boss_800f2a40(model: u32) {
    call2(0x800B_4050, model, 0);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800F2AD0`
/// - Signature: `__arraydtor$62271`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800f2ad0() {
    destroy_array(0x8031_BC38, STATIC_OBJECT_DTOR, 36, 1);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800F3440`
/// - Signature: `__arraydtor$53530`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800f3440() {
    destroy_array(0x8031_BCC0, STATIC_OBJECT_DTOR, 36, 1);
}

/// `dCsvData_c`: route animation records of 448 bytes from the start of the
/// object, route records of 24 bytes from `+0x10000`.
const CSV_ANIM_SIZE: u32 = 448;
const CSV_ROUTE_SIZE: u32 = 24;

/// Address of route record `index` (before the field offset).
fn csv_route(this: usize, index: i32) -> usize {
    this.wrapping_add((index as u32).wrapping_mul(CSV_ROUTE_SIZE) as usize).wrapping_add(0x10000)
}

/// Address of animation record `index`.
fn csv_anim(this: usize, index: i32) -> usize {
    this.wrapping_add((index as u32).wrapping_mul(CSV_ANIM_SIZE) as usize)
}

/// Returns the parameter byte of a point.
///
/// # Original (untabled)
/// - Address: `0x800F57E0`
/// - Signature: `dCsvData_c::GetPointParam(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn csv_get_point_param_800f57e0(this: usize, index: i32) -> u32 {
    read_u8(csv_anim(this, index) + 0x1CC) as u32
}

/// Returns the address of a route's name.
///
/// # Original (untabled)
/// - Address: `0x800F57F0`
/// - Signature: `dCsvData_c::GetRouteName(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn csv_get_route_name_800f57f0(this: usize, index: i32) -> u32 {
    (csv_route(this, index) + 0x5F18) as u32
}

/// Returns the address of a route's child point name (5 bytes each).
///
/// # Original (untabled)
/// - Address: `0x800F5810`
/// - Signature: `dCsvData_c::GetChildPointName(int, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn csv_get_child_point_name_800f5810(this: usize, route: i32, child: i32) -> u32 {
    read_u32(csv_route(this, route) + 0x5F24).wrapping_add((child as u32).wrapping_mul(5))
}

/// Returns a route's point count.
///
/// # Original (untabled)
/// - Address: `0x800F5930`
/// - Signature: `dCsvData_c::GetPointNum(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn csv_get_point_num_800f5930(this: usize, index: i32) -> u32 {
    read_u32(csv_route(this, index) + 0x5F28)
}

/// Returns a route's sub-route flag.
///
/// # Original (untabled)
/// - Address: `0x800F5950`
/// - Signature: `dCsvData_c::GetSubRouteFlag(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn csv_get_sub_route_flag_800f5950(this: usize, index: i32) -> u32 {
    read_u8(csv_route(this, index) + 0x502C) as u32
}

/// Returns one of a record's two animation counts.
///
/// # Original (untabled)
/// - Address: `0x800F5970`
/// - Signature: `dCsvData_c::GetRouteAnimNum(bool, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn csv_get_route_anim_num_800f5970(this: usize, first: bool, index: i32) -> u32 {
    let field = if first { 0x1C0 } else { 0x1C4 };
    read_u32(csv_anim(this, index) + field)
}

/// Returns the address of one of a record's animation names.
///
/// # Original (untabled)
/// - Address: `0x800F59A0`
/// - Signature: `dCsvData_c::GetRouteAnimName(bool, int, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn csv_get_route_anim_name_800f59a0(this: usize, first: bool, index: i32, anim: i32) -> u32 {
    let names = if first { 408 } else { 428 };
    csv_anim(this, index).wrapping_add((anim as u32).wrapping_mul(10) as usize).wrapping_add(names) as u32
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800F5FB0`
/// - Signature: `__arraydtor$54234`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800f5fb0() {
    destroy_array(0x8031_BCE8, STATIC_OBJECT_DTOR, 36, 1);
}

/// Whether the actor is one of the two staff actors.
///
/// # Original (untabled)
/// - Address: `0x800F60E0`
/// - Signature: `dWmDemoActor_c::isStaff()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_demo_actor_is_staff_800f60e0(this: u32) -> u32 {
    let manager = read_u32(0x8042_A1AC) as usize;
    let first = read_u32(manager + 0x1AC);
    let second = read_u32(manager + 0x1B0);
    u32::from(first == this || second == this)
}

/// Turns the actor's Y angle, optionally also its second copy.
///
/// # Original (untabled)
/// - Address: `0x800F64C0`
/// - Signature: `dWmDemoActor_c::rotDirectionY(short, bool)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_demo_actor_rot_direction_y_800f64c0(this: usize, delta: i32, both: bool) {
    let angle = (read_u16(this + 0x102) as i16 as i32).wrapping_add(delta) as u16;
    write_u16(this + 0x102, angle);
    if both {
        write_u16(this + 0x108, angle);
    }
}

/// Forwards to virtual `+0x14` of the shadow model, if any.
///
/// # Original (untabled)
/// - Address: `0x800F6920`
/// - Signature: `dWmDemoActor_c::DrawShadow(bool)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_demo_actor_draw_shadow_800f6920(this: usize, flag: u32) {
    let shadow = read_u32(this + 0x164) as usize;
    if shadow != 0 {
        crate::game::bases::vmethod1(shadow, 0x14, flag);
    }
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800F6F20`
/// - Signature: `__arraydtor$58103`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800f6f20() {
    destroy_array(0x8031_BE30, STATIC_OBJECT_DTOR, 36, 1);
}

/// Constructs the enemy path: empties its 64 entries of 20 bytes.
///
/// # Original (untabled)
/// - Address: `0x800F6F40`
/// - Signature: `dWmEnPath_c::dWmEnPath_c()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_en_path_ctor_800f6f40(this: usize) -> u32 {
    const VTABLE: u32 = 0x8031_BEC8;
    const NONE: u32 = u32::MAX;
    write_u32(this, VTABLE);
    write_u32(this + 0x504, 0);
    for index in 0..64 {
        let entry = this + 4 + index * 20;
        write_u32(entry, 0);
        write_u32(entry + 8, NONE);
        write_u32(entry + 4, NONE);
        write_u32(entry + 16, 0);
        write_u32(entry + 12, 0);
    }
    write_u8(this + 0x510, 1);
    this as u32
}

/// Sets the demo-continue state words.
///
/// # Original (untabled)
/// - Address: `0x800F7AB0`
/// - Signature: `dWmEnemy_c::init_DemoContinue()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_enemy_init_demo_continue_800f7ab0(this: usize) {
    write_u32(this + 0x6C4, 1);
    write_u32(this + 0x6CC, 2);
    write_u32(this + 0x6C8, 10);
}

/// Starts a demo jump from a parameter record, scaling its speeds.
///
/// # Original (untabled)
/// - Address: `0x800F85F0`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn start_demo_jump_800f85f0(this: u32, motion: u32, params: usize, scale: f32) {
    const DEFAULT_VECTOR: u32 = 0x8037_7DE0;
    let speed_a = read_f32(params + 0x0C);
    let speed_b = read_f32(params + 0x10);
    let first = platform::fmuls(speed_a as f64, scale as f64);
    let angle = read_u16(params + 0x08) as i16 as u32;
    let second = platform::fmuls(speed_b as f64, scale as f64);
    let time = read_f32(params + 0x04);
    let start = platform::guest_fn!(0x800F_69F0usize, fn(u32, u32, u32, u32, f32, f32, f32, u32));
    start(this, motion, 0, angle, time, first, second, DEFAULT_VECTOR);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800F9250`
/// - Signature: `__arraydtor$57931`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800f9250() {
    destroy_array(0x8031_BED8, STATIC_OBJECT_DTOR, 36, 1);
}

/// Whether the airship course of a world is cleared.
///
/// # Original (untabled)
/// - Address: `0x800FB320`
/// - Signature: `dWmLib::IsAirshipCleared(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_lib_is_airship_cleared_800fb320(world: u32) -> u32 {
    let course = read_u32(0x8042_CF80);
    call2(0x800F_AE40, world, course)
}

/// Returns the Zorome time word.
///
/// # Original (untabled)
/// - Address: `0x800FB330`
/// - Signature: `dWmLib::getZoromeTime()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_lib_get_zorome_time_800fb330() -> u32 {
    read_u32(read_u32(SAVE_MANAGER) as usize + 0x64)
}

/// Clears the Zorome time word.
///
/// # Original (untabled)
/// - Address: `0x800FB340`
/// - Signature: `dWmLib::clearZoromeTime()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_lib_clear_zorome_time_800fb340() {
    write_u32(read_u32(SAVE_MANAGER) as usize + 0x64, 0);
}

/// Whether every active player is in the demo-wait state (12).
///
/// # Original (untabled)
/// - Address: `0x800FB990`
/// - Signature: `dWmLib::checkIsAllPlayerWaitDemo()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_lib_check_is_all_player_wait_demo_800fb990() -> u32 {
    let owner = read_u32(PLAYER_LIST_OWNER) as usize;
    let mut all = true;
    let mut player = read_u32(owner + 0x184) as usize;
    while player != 0 {
        if read_u8(player + 0x124) != 0 {
            let waiting = read_u32(player + 0x1D0) == 12;
            all = all && waiting;
        }
        player = read_u32(player + 0x184) as usize;
    }
    u32::from(all)
}

/// Copies a position and shifts it `distance` toward a direction (2..5).
///
/// # Original (untabled)
/// - Address: `0x800FC480`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn offset_position_800fc480(out: usize, position: usize, direction: u32, distance: f32) {
    let z = read_f32(position + 8);
    let y = read_f32(position + 4);
    let x = read_f32(position);
    write_f32(out, x);
    write_f32(out + 4, y);
    write_f32(out + 8, z);
    match direction {
        5 => write_f32(out, platform::fsubs(x as f64, distance as f64)),
        4 => write_f32(out, platform::fadds(x as f64, distance as f64)),
        2 => write_f32(out + 8, platform::fsubs(z as f64, distance as f64)),
        3 => write_f32(out + 8, platform::fadds(z as f64, distance as f64)),
        _ => {}
    }
}

/// Whether the current save slot byte is 1.
///
/// # Original (untabled)
/// - Address: `0x800FC7F0`
/// - Signature: `dWmLib::IsAntlionWorld()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_lib_is_antlion_world_800fc7f0() -> u32 {
    u32::from(read_u8(CURRENT_PLAYER_SLOT_BYTE) == 1)
}

/// Asks about course 2 of world 0.
///
/// # Original (untabled)
/// - Address: `0x800FC9F0`
/// - Signature: `dWmLib::IsStartKinopioHelpDemo()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_lib_is_start_kinopio_help_demo_800fc9f0() -> u32 {
    call2(0x800F_B040, 0, 2)
}

/// Resets the Toad rescue course bytes.
///
/// # Original (untabled)
/// - Address: `0x800FCA00`
/// - Signature: `dWmLib::InitKinopioCourse()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_lib_init_kinopio_course_800fca00() {
    let save = read_u32(SAVE_MANAGER) as usize;
    write_u8(save + 0x395, 0);
    write_u8(save + 0x39F, 42);
    write_u8(save + 0x3A9, 0);
}

/// Asks about course 2 of world 0.
///
/// # Original (untabled)
/// - Address: `0x800FCAE0`
/// - Signature: `dWmLib::IsKinopioStartFirst()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_lib_is_kinopio_start_first_800fcae0() -> u32 {
    call2(0x800F_B040, 0, 2)
}

/// Stores two bytes through pointers and returns true.
///
/// # Original (untabled)
/// - Address: `0x800FD120`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn store_byte_pair_800fd120(first: u32, second: u32, first_out: usize, second_out: usize) -> u32 {
    write_u8(first_out, first as u8);
    write_u8(second_out, second as u8);
    1
}

/// Whether a controller's setting word is zero.
///
/// # Original (untabled)
/// - Address: `0x800FD390`
/// - Signature: `dWmLib::isYokoCon(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_lib_is_yoko_con_800fd390(channel: i32) -> u32 {
    let manager = read_u32(0x8042_9F50) as usize;
    let pad = read_u32(manager.wrapping_add((channel as u32).wrapping_mul(4) as usize) + 4) as usize;
    u32::from(read_u32(pad + 8) == 0)
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800FD570`
/// - Signature: `__arraydtor$53530`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800fd570() {
    destroy_array(0x8031_C09C, STATIC_OBJECT_DTOR, 36, 1);
}

/// `dWmObjActor_c`: the course word at `+4` (world in the low byte, course in
/// the next).
const WM_OBJ_COURSE: usize = 0x04;

/// Tail call `function(slot, world)`; reads the slot byte first.
unsafe fn course_query_world(this: usize, function: usize) -> u32 {
    let slot = read_u8(CURRENT_PLAYER_SLOT_BYTE) as u32;
    let course = read_u32(this + WM_OBJ_COURSE);
    call2(function, slot, course & 0xFF)
}

/// Tail call `function(slot, world, course)`; reads the course word first.
unsafe fn course_query(this: usize, function: usize) -> u32 {
    let course = read_u32(this + WM_OBJ_COURSE);
    let slot = read_u8(CURRENT_PLAYER_SLOT_BYTE) as u32;
    call3(function, slot, course & 0xFF, (course >> 8) & 0xFF)
}

/// Course open status.
///
/// # Original (untabled)
/// - Address: `0x800FD7E0`
/// - Signature: `dWmObjActor_c::GetOpenStatus()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_get_open_status_800fd7e0(this: usize) -> u32 {
    course_query_world(this, 0x800F_A330)
}

/// Course clear status.
///
/// # Original (untabled)
/// - Address: `0x800FD800`
/// - Signature: `dWmObjActor_c::GetClearStatus()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_get_clear_status_800fd800(this: usize) -> u32 {
    course_query_world(this, 0x800F_A8C0)
}

/// Course result of the current play.
///
/// # Original (untabled)
/// - Address: `0x800FD820`
/// - Signature: `dWmObjActor_c::GetCurrentPlayResultStatus()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_get_current_play_result_status_800fd820(this: usize) -> u32 {
    course_query(this, 0x800F_A9C0)
}

/// Whether the course's normal exit is cleared.
///
/// # Original (untabled)
/// - Address: `0x800FD840`
/// - Signature: `dWmObjActor_c::IsCourseOmoteClear()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_omote_clear_800fd840(this: usize) -> u32 {
    course_query_world(this, 0x800F_AD60)
}

/// Whether the course's secret exit is cleared.
///
/// # Original (untabled)
/// - Address: `0x800FD860`
/// - Signature: `dWmObjActor_c::IsCourseUraClear()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_ura_clear_800fd860(this: usize) -> u32 {
    course_query_world(this, 0x800F_ADB0)
}

/// Whether the course was cleared with help.
///
/// # Original (untabled)
/// - Address: `0x800FD880`
/// - Signature: `dWmObjActor_c::IsCourseOtasukeClear()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_otasuke_clear_800fd880(this: usize) -> u32 {
    course_query_world(this, 0x800F_AE10)
}

/// Whether the course is cleared.
///
/// # Original (untabled)
/// - Address: `0x800FD8A0`
/// - Signature: `dWmObjActor_c::IsCourseClear()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_clear_800fd8a0(this: usize) -> u32 {
    course_query_world(this, 0x800F_AE40)
}

/// Whether the normal exit was cleared for the first time.
///
/// # Original (untabled)
/// - Address: `0x800FD8C0`
/// - Signature: `dWmObjActor_c::IsCourseFirstOmoteClear()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_first_omote_clear_800fd8c0(this: usize) -> u32 {
    course_query(this, 0x800F_AE80)
}

/// Whether the secret exit was cleared for the first time.
///
/// # Original (untabled)
/// - Address: `0x800FD8E0`
/// - Signature: `dWmObjActor_c::IsCourseFirstUraClear()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_first_ura_clear_800fd8e0(this: usize) -> u32 {
    course_query(this, 0x800F_AF70)
}

/// Whether the course was failed.
///
/// # Original (untabled)
/// - Address: `0x800FD900`
/// - Signature: `dWmObjActor_c::IsCourseFailed()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_failed_800fd900(this: usize) -> u32 {
    course_query(this, 0x800F_B290)
}

/// Whether the course is cleared for the first time.
///
/// # Original (untabled)
/// - Address: `0x800FD920`
/// - Signature: `dWmObjActor_c::IsCourseFirstClear()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_first_clear_800fd920(this: usize) -> u32 {
    course_query_world(this, 0x800F_B040)
}

/// Simple help-clear test.
///
/// # Original (untabled)
/// - Address: `0x800FD940`
/// - Signature: `dWmObjActor_c::IsCourseOtasukeClearSimple()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_otasuke_clear_simple_800fd940(this: usize) -> u32 {
    course_query_world(this, 0x800F_B150)
}

/// Simple normal-exit test.
///
/// # Original (untabled)
/// - Address: `0x800FD960`
/// - Signature: `dWmObjActor_c::IsCourseOmoteClearSimple()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_omote_clear_simple_800fd960(this: usize) -> u32 {
    course_query_world(this, 0x800F_B1F0)
}

/// Simple secret-exit test.
///
/// # Original (untabled)
/// - Address: `0x800FD980`
/// - Signature: `dWmObjActor_c::IsCourseUraClearSimple()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_ura_clear_simple_800fd980(this: usize) -> u32 {
    course_query_world(this, 0x800F_B240)
}

/// Simple secret-exit help-clear test.
///
/// # Original (untabled)
/// - Address: `0x800FD9A0`
/// - Signature: `dWmObjActor_c::IsCourseUraOtasukeClearSimple()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_obj_is_course_ura_otasuke_clear_simple_800fd9a0(this: usize) -> u32 {
    course_query_world(this, 0x800F_B1A0)
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800FDA30`
/// - Signature: `__arraydtor$57873`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800fda30() {
    destroy_array(0x8031_C1B8, STATIC_OBJECT_DTOR, 36, 1);
}

/// Whether the player reached the target along a direction; snaps the passed axis.
///
/// # Original (untabled)
/// - Address: `0x800FDB30`
/// - Signature: `dWmPlayerBase_c::checkArriveSimple(const mVec3_c&, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_check_arrive_simple_800fdb30(this: usize, target: usize, direction: u32) -> u32 {
    const POS_X: usize = 0xAC;
    const POS_Y: usize = 0xB0;
    const POS_Z: usize = 0xB4;
    let (field, axis, rising, snap) = match direction {
        3 => (POS_Z, 8, false, true),
        2 => (POS_Z, 8, true, true),
        4 => (POS_X, 0, false, true),
        5 => (POS_X, 0, true, true),
        0 => (POS_Y, 4, true, false),
        1 => (POS_Y, 4, false, false),
        _ => return 0,
    };
    let current = read_f32(this + field);
    let goal = read_f32(target + axis);
    let arrived = if rising { current >= goal } else { current <= goal };
    if !arrived {
        return 0;
    }
    if snap {
        write_f32(this + field, goal);
    }
    1
}

/// Dispatches the arrive test on the move type (0 walk, 1 jump).
///
/// # Original (untabled)
/// - Address: `0x800FDC30`
/// - Signature: `dWmPlayerBase_c::checkArriveTarget(const mVec3_c&, const mVec3_c&, MoveType_e)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_check_arrive_target_800fdc30(this: u32, from: u32, to: u32, move_type: u32) -> u32 {
    match move_type {
        0 => call4(0x800F_6500, this, from, to, move_type),
        1 => call4(0x800F_65C0, this, from, to, move_type),
        _ => 0,
    }
}

/// Walking arrive test.
///
/// # Original (untabled)
/// - Address: `0x800FDC60`
/// - Signature: `dWmPlayerBase_c::checkWalkArriveTarget(const mVec3_c&, const mVec3_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_check_walk_arrive_target_800fdc60(this: u32, from: u32, to: u32) -> u32 {
    call3(0x800F_6500, this, from, to)
}

/// Jumping arrive test.
///
/// # Original (untabled)
/// - Address: `0x800FDC70`
/// - Signature: `dWmPlayerBase_c::checkJumpArriveTarget(const mVec3_c&, const mVec3_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_check_jump_arrive_target_800fdc70(this: u32, from: u32, to: u32) -> u32 {
    call3(0x800F_65C0, this, from, to)
}

/// Sets a mode: clears `+0x1B8`, writes 2 and the given word.
///
/// # Original (untabled)
/// - Address: `0x800FDD40`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn start_mode_800fdd40(this: usize, value: u32) {
    write_u32(this + 0x1B8, 0);
    write_u32(this + 0x1BC, 2);
    write_u32(this + 0x1C4, value);
}

/// Whether `kind` is 1, 2, 4, 5 or 6.
///
/// # Original (untabled)
/// - Address: `0x800FDF10`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn is_listed_kind_800fdf10(_this: u32, kind: u32) -> u32 {
    u32::from(matches!(kind, 1 | 2 | 4 | 5 | 6))
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x800FE010`
/// - Signature: `__arraydtor$67275`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_800fe010() {
    destroy_array(0x8031_C1F0, STATIC_OBJECT_DTOR, 36, 1);
}

/// Sets the frustum held at `+4`.
///
/// # Original (untabled)
/// - Address: `0x800FE030`
/// - Signature: `dWmViewClip_c::set(float, float, float, float, const mMtx_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_view_clip_set_800fe030(this: u32, matrix: u32, f1: f32, f2: f32, f3: f32, f4: f32) {
    let set = platform::guest_fn!(0x8016_DE00usize, fn(u32, u32, f32, f32, f32, f32));
    set(this.wrapping_add(4), matrix, f1, f2, f3, f4);
}

/// Clears the flag bits 0..7, keeping the current player's bit in one course.
///
/// # Original (untabled)
/// - Address: `0x800FFE70`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn clear_course_flag_bits_800ffe70() {
    const FLAGS: usize = 0x8042_A178;
    let info = read_u32(GAME_INFO_PTR) as usize;
    let mut flags = read_u8(FLAGS) as u32;
    let world = read_u8(info + 0x120C) as u32;
    let course = read_u8(info + 0x120D) as u32;
    for bit in 0..8u32 {
        if bit != world || course != 23 {
            flags &= ((1 << bit) ^ 0xFF) & 0xFF;
            write_u8(FLAGS, flags as u8);
        }
    }
}

/// Clears a flag byte unless the game is at world 7, course 37.
///
/// # Original (untabled)
/// - Address: `0x800FFF90`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn clear_flag_outside_course_800fff90() {
    let info = read_u32(GAME_INFO_PTR) as usize;
    let world = read_u8(info + 0x120C);
    let course = read_u8(info + 0x120D);
    if world != 7 || course != 37 {
        write_u8(0x8042_A180, 0);
    }
}

/// `daWmMap_c`: one record of 91416 bytes per map.
const WM_MAP_CSV_STRIDE: u32 = 91416;
/// `daWmMap_c`: the current map index.
const WM_MAP_CURRENT: usize = 0x338C;

/// Finds a point index by name in one map's CSV data.
///
/// # Original (untabled)
/// - Address: `0x801002D0`
/// - Signature: `daWmMap_c::GetIndex(const char*, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_map_get_index_801002d0(this: u32, name: u32, map: u32) -> u32 {
    let data = this.wrapping_add(map.wrapping_mul(WM_MAP_CSV_STRIDE)).wrapping_add(13204);
    call3(0x800F_53A0, data, name, map)
}

/// The current map's model data.
unsafe fn wm_map_current_model(this: u32) -> u32 {
    let map = read_u32(this as usize + WM_MAP_CURRENT);
    this.wrapping_add(map.wrapping_mul(3064)).wrapping_add(416)
}

/// Gets a node's position from the current map's model.
///
/// # Original (untabled)
/// - Address: `0x801006C0`
/// - Signature: `daWmMap_c::GetNodePos(long, mVec3_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_map_get_node_pos_801006c0(this: u32, node: u32, out: u32) -> u32 {
    let model = wm_map_current_model(this);
    call3(0x800F_0EB0, model, node, out)
}

/// Looks a node up by name in the current map's model.
///
/// # Original (untabled)
/// - Address: `0x80100700`
/// - Signature: `daWmMap_c::CheckNode(const char*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_map_check_node_80100700(this: u32, name: u32) -> u32 {
    let model = wm_map_current_model(this);
    call2(0x800F_0F70, model, name)
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x801008E0`
/// - Signature: `__arraydtor$57873`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_801008e0() {
    destroy_array(0x8031_C8B0, STATIC_OBJECT_DTOR, 36, 1);
}

/// Maps a walk surface kind to its effect id.
///
/// # Original (untabled)
/// - Address: `0x80100970`
/// - Signature: `daWmPlayer_c::getWalkEffectId(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_get_walk_effect_id_80100970(kind: u32) -> u32 {
    match kind {
        1 | 2 | 7 => 2,
        6 => 10,
        8 | 18 => 8,
        15 => 3,
        16 => 4,
        17 => 5,
        19 => 6,
        20 => 7,
        23 => 9,
        _ => 47,
    }
}

/// Returns a speed rate for a player kind.
///
/// # Original (untabled)
/// - Address: `0x80100A00`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_rate_80100a00(kind: u32) -> f32 {
    let constant = match kind {
        0 => 0x8042_D0C4,
        3 => 0x8042_D0CC,
        _ => 0x8042_D0C8,
    };
    read_f32(constant)
}

/// Returns the name string for a player kind.
///
/// # Original (untabled)
/// - Address: `0x80100A50`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_name_80100a50(kind: u32) -> u32 {
    const NAMES: u32 = 0x8031_D378;
    match kind {
        0 => NAMES + 1144,
        1 => NAMES + 1160,
        2 | 3 => NAMES + 1176,
        _ => 0x8042_8E70,
    }
}

/// Maps a motion kind (and player mode) to a motion id.
///
/// # Original (untabled)
/// - Address: `0x80100BD0`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_motion_id_80100bd0(kind: u32, mode: u32) -> u32 {
    let in_mode = |id: u32| if mode == 2 { id } else { 121 };
    match kind {
        2 | 23 => 16,
        3 | 21 | 22 => 26,
        6 => 9,
        7 => in_mode(21),
        8 | 14 => in_mode(18),
        15 => 19,
        16 => 20,
        17 => 21,
        18 => 18,
        19 => 23,
        20 => 22,
        24 => 27,
        25 => 25,
        26 => 17,
        _ => 121,
    }
}

/// Computes the wipe centre from the position at `+0xAC`.
///
/// # Original (untabled)
/// - Address: `0x80100D90`
/// - Signature: `daWmPlayer_c::getWipeCenter()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_get_wipe_center_80100d90(out: u32, this: u32) {
    call3(0x8010_0DA0, out, this, this.wrapping_add(172));
}

/// Whether no active player is still before state 4 and the wait count has reached 4.
///
/// # Original (untabled)
/// - Address: `0x801010B0`
/// - Signature: `daWmPlayer_c::checkOtherWaitAntlion()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_player_check_other_wait_antlion_801010b0() -> u32 {
    let owner = read_u32(PLAYER_LIST_OWNER) as usize;
    let mut player = read_u32(owner + 0x184) as usize;
    while player != 0 {
        if read_u8(player + 0x124) != 0 && (read_u32(player + 0x304) as i32) < 4 {
            return 0;
        }
        player = read_u32(player + 0x184) as usize;
    }
    u32::from(read_u32(owner + 0x2F4) as i32 >= 4)
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x80101580`
/// - Signature: `__arraydtor$62843`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_80101580() {
    destroy_array(0x8031_D378, STATIC_OBJECT_DTOR, 36, 1);
}

/// Resets a cutscene order record.
///
/// # Original (untabled)
/// - Address: `0x80101670`
/// - Signature: `dCsSeqMng_c::order_c::init()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn cs_seq_order_init_80101670(this: usize) {
    write_u32(this, u32::MAX);
    write_u32(this + 4, 0);
    write_u32(this + 8, 0);
    write_u32(this + 12, 0);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x80101790`
/// - Signature: `__arraydtor$62900`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_80101790() {
    destroy_array(0x8031_D890, STATIC_OBJECT_DTOR, 36, 1);
}

/// Records a stage camera.
///
/// # Original (untabled)
/// - Address: `0x80101940`
/// - Signature: `dScStage_c::setCamera(int, dCamera_c*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_stage_set_camera_80101940(index: i32, camera: u32) {
    write_u32(0x8042_A1C4usize.wrapping_add((index as u32).wrapping_mul(4) as usize), camera);
}

/// Wraps a position's X across the loop seam.
///
/// # Original (untabled)
/// - Address: `0x80101BF0`
/// - Signature: `dScStage_c::changePosLoop1(mVec3_c*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_stage_change_pos_loop1_80101bf0(position: usize) {
    const HALF: usize = 0x8042_D138;
    let camera = read_u32(0x8042_9E00) as usize;
    let x = read_f32(position);
    let center = read_f32(camera + 0x38);
    let background = read_u32(0x8042_9DD0) as usize;
    let offset = platform::fsubs(center as f64, x as f64);
    let zero = read_f32(0x8042_D134);
    let width = read_f32(background + 0x8FEA0);
    if offset < zero {
        let half = read_f32(HALF);
        if offset < platform::fmuls(-width as f64, half as f64) {
            write_f32(position, platform::fsubs(x as f64, width as f64));
        }
    } else {
        let half = read_f32(HALF);
        if offset > platform::fmuls(width as f64, half as f64) {
            write_f32(position, platform::fadds(x as f64, width as f64));
        }
    }
}

/// Boss effect resource list: its count and ids.
const BOSS_EFF_COUNT: usize = 0x8042_A218;
const BOSS_EFF_LIST: usize = 0x8037_4188;

/// Adds a boss effect resource id once.
///
/// # Original (untabled)
/// - Address: `0x80101F00`
/// - Signature: `dScStage_c::addBossEffResList(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_stage_add_boss_eff_res_list_80101f00(id: u32) {
    let count = read_u32(BOSS_EFF_COUNT) as i32;
    for index in 0..count.max(0) as usize {
        if read_u32(BOSS_EFF_LIST + index * 4) == id {
            return;
        }
    }
    let again = read_u32(BOSS_EFF_COUNT);
    write_u32(BOSS_EFF_LIST.wrapping_add((count as u32).wrapping_mul(4) as usize), id);
    write_u32(BOSS_EFF_COUNT, again.wrapping_add(1));
}

/// Empties the boss effect resource list, filling it with 14.
///
/// # Original (untabled)
/// - Address: `0x80101F50`
/// - Signature: `dScStage_c::deleteBossEffResList()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_stage_delete_boss_eff_res_list_80101f50() {
    let count = read_u32(BOSS_EFF_COUNT);
    for index in (0..count as usize).rev() {
        write_u32(BOSS_EFF_LIST + index * 4, 14);
    }
    write_u32(BOSS_EFF_COUNT, 0);
}

/// Formats a replay file path.
///
/// # Original (untabled)
/// - Address: `0x801024A0`
/// - Signature: `dScStage_c::createReplayPath(char*, const char*, int, int, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_stage_create_replay_path_801024a0(buffer: u32, root: u32, kind: u32, variant: u32, number: u32) -> u32 {
    const STRINGS: u32 = 0x8032_13F8;
    const KIND_LETTERS: usize = 0x8042_D140;
    const VARIANT_LETTERS: usize = 0x8042_D13C;
    let name_slot = STRINGS.wrapping_add(36).wrapping_add(kind.wrapping_mul(4)) as usize;
    // `number` (and the string base in the last form) stay in the argument
    // registers behind the values the format reads.
    let print8 = platform::guest_fn!(SNPRINTF, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    if kind == 1 {
        const BOOT: usize = 0x8031_5B90;
        let special = read_u8(BOOT + 0xC) == 2
            && read_u8(BOOT + 0xD) == 3
            && read_u8(read_u32(SAVE_MANAGER) as usize + 0x380) != 0;
        let letter = read_u8(KIND_LETTERS + usize::from(special));
        let name = read_u32(name_slot);
        print8(buffer, 29, STRINGS + 56, name, root, letter as i8 as u32, number.wrapping_add(1), number)
    } else if kind == 4 {
        let letter = read_u8(VARIANT_LETTERS.wrapping_add(variant as usize));
        let name = read_u32(name_slot);
        print8(buffer, 29, STRINGS + 56, name, root, letter as i8 as u32, number.wrapping_add(1), number)
    } else {
        let name = read_u32(name_slot);
        print8(buffer, 29, STRINGS + 80, name, root, number.wrapping_add(1), STRINGS, number)
    }
}

/// Increments a title-screen counter, wrapping at `limit`.
unsafe fn tick_counter(counter: usize, limit: i32) {
    let next = read_u32(counter).wrapping_add(1);
    write_u32(counter, next);
    if next as i32 >= limit {
        write_u32(counter, 0);
    }
}

/// Advances the title switch counter (0..19).
///
/// # Original (untabled)
/// - Address: `0x80102580`
/// - Signature: `dScStage_c::calcTitleSwitchCount()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_stage_calc_title_switch_count_80102580() {
    tick_counter(0x8042_A1F4, 20);
}

/// Advances the title counter (0..14).
///
/// # Original (untabled)
/// - Address: `0x801025A0`
/// - Signature: `dScStage_c::calcTitleCount()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_stage_calc_title_count_801025a0() {
    tick_counter(0x8042_A1F8, 15);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x80102640`
/// - Signature: `__arraydtor$78728`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_80102640() {
    destroy_array(0x8032_13F8, STATIC_OBJECT_DTOR, 36, 1);
}

/// Records a world map camera.
///
/// # Original (untabled)
/// - Address: `0x80102660`
/// - Signature: `dScWMap_c::setCamera(int, dWCamera_c*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_wmap_set_camera_80102660(_this: u32, index: i32, camera: u32) {
    write_u32(0x8042_A238usize.wrapping_add((index as u32).wrapping_mul(4) as usize), camera);
}

/// Formats the world map archive name.
///
/// # Original (untabled)
/// - Address: `0x80102670`
/// - Signature: `dScWMap_c::setWorldMapArcName(unsigned char, char*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_wmap_set_world_map_arc_name_80102670(world: u32, buffer: u32) -> u32 {
    call4(SNPRINTF, buffer, 6, 0x8042_9048, world.wrapping_add(1))
}

/// Course type words: 42 per world.
const COURSE_TYPES: usize = 0x8037_41F0;
/// Non-zero stops the course type and count setters.
const COURSE_TABLE_LOCKED: usize = 0x8042_A24F;

/// Address of a course's type word.
fn course_type_slot(world: u32, course: u32) -> usize {
    COURSE_TYPES
        .wrapping_add(world.wrapping_mul(168) as usize)
        .wrapping_add(course.wrapping_mul(4) as usize)
}

/// Adds type bits to a course, unless the tables are locked.
///
/// # Original (untabled)
/// - Address: `0x801026D0`
/// - Signature: `dScWMap_c::SetCourseType(int, int, dScWMap_c::CourseType_e)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_wmap_set_course_type_801026d0(world: u32, course: u32, kind: u32) {
    if read_u8(COURSE_TABLE_LOCKED) != 0 {
        return;
    }
    sc_wmap_set_course_type_force_80102700(world, course, kind);
}

/// Adds type bits to a course.
///
/// # Original (untabled)
/// - Address: `0x80102700`
/// - Signature: `dScWMap_c::SetCourseTypeForce(int, int, dScWMap_c::CourseType_e)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_wmap_set_course_type_force_80102700(world: u32, course: u32, kind: u32) {
    let slot = course_type_slot(world, course);
    let current = read_u32(slot);
    write_u32(slot, current | kind);
}

/// Sets a world's course count, unless the tables are locked.
///
/// # Original (untabled)
/// - Address: `0x80102730`
/// - Signature: `dScWMap_c::SetWorldCourseNum(int, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_wmap_set_world_course_num_80102730(world: u32, count: u32) {
    if read_u8(COURSE_TABLE_LOCKED) != 0 {
        return;
    }
    write_u32(0x8037_4880usize.wrapping_add(world.wrapping_mul(4) as usize), count);
}

/// Builds the world map boot parameter from the save manager.
///
/// # Original (untabled)
/// - Address: `0x80102A40`
/// - Signature: `dScWMap_c::CreateBootParam()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_wmap_create_boot_param_80102a40() -> u32 {
    let save = read_u32(SAVE_MANAGER) as usize;
    let first = read_u32(save + 0x3C);
    let second = read_u32(save + 0x40);
    call3(0x8010_2A60, first, second, 5)
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x80102C80`
/// - Signature: `__arraydtor$65837`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_80102c80() {
    destroy_array(0x8032_1460, STATIC_OBJECT_DTOR, 36, 1);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x80102EF0`
/// - Signature: `__arraydtor$53530`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_80102ef0() {
    destroy_array(0x8032_1488, STATIC_OBJECT_DTOR, 36, 1);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x801037A0`
/// - Signature: `__arraydtor$53819`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_801037a0() {
    destroy_array(0x8032_14C0, STATIC_OBJECT_DTOR, 36, 1);
}

/// Sets the rotater amplitude.
///
/// # Original (untabled)
/// - Address: `0x80103A10`
/// - Signature: `dWmRotater_c::setAmplitude(float)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_rotater_set_amplitude_80103a10(this: usize, amplitude: f32) {
    write_f32(this + 0x08, amplitude);
}

/// Sets the rotater offset.
///
/// # Original (untabled)
/// - Address: `0x80103A20`
/// - Signature: `dWmRotater_c::setOffset(float)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_rotater_set_offset_80103a20(this: usize, offset: f32) {
    write_f32(this + 0x2C, offset);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x80103AA0`
/// - Signature: `__arraydtor$53530`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_80103aa0() {
    destroy_array(0x8032_1890, STATIC_OBJECT_DTOR, 36, 1);
}

/// Evaluates the route spline at the current distance.
///
/// # Original (untabled)
/// - Address: `0x80103C80`
/// - Signature: `dWmRouteManager_c::getCurrentPos()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_route_get_current_pos_80103c80(out: u32, this: u32) {
    let spline = read_u32(this as usize + 4);
    let distance = read_f32(this as usize + 0x2C);
    let evaluate = platform::guest_fn!(0x8010_6B40usize, fn(u32, u32, u32, f32));
    evaluate(out, spline, this, distance);
}

/// Evaluates the route spline at distance zero.
///
/// # Original (untabled)
/// - Address: `0x80103C90`
/// - Signature: `dWmRouteManager_c::getStartPos()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_route_get_start_pos_80103c90(out: u32, this: u32) {
    let spline = read_u32(this as usize + 4);
    let zero = read_f32(0x8042_D1C8);
    let evaluate = platform::guest_fn!(0x8010_6B40usize, fn(u32, u32, f32));
    evaluate(out, spline, zero);
}

/// Copies a nine-word record to `+4` of this object.
///
/// # Original (untabled)
/// - Address: `0x80103D40`
/// - Signature: `unknown`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn copy_route_record_80103d40(this: usize, source: usize) -> u32 {
    write_u32(this + 0x04, read_u32(source));
    for offset in [0x04, 0x08, 0x0C] {
        write_f32(this + 4 + offset, read_f32(source + offset));
    }
    write_u32(this + 0x14, read_u32(source + 0x10));
    for offset in [0x14, 0x18, 0x1C, 0x20] {
        write_f32(this + 4 + offset, read_f32(source + offset));
    }
    this as u32
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x80105FB0`
/// - Signature: `__arraydtor$54686`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_80105fb0() {
    destroy_array(0x8032_18C8, STATIC_OBJECT_DTOR, 36, 1);
}

/// Spline control point `index` (12 bytes each).
fn spline_point(points: u32, index: u32) -> usize {
    points.wrapping_add(index.wrapping_mul(12)) as usize
}

/// Sets a spline point (index 0 is after the start control).
///
/// # Original (untabled)
/// - Address: `0x80106280`
/// - Signature: `dWmSpline_c::setPoint(int, const mVec3_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_spline_set_point_80106280(this: usize, index: u32, position: usize) {
    let points = read_u32(this + 4);
    store_vec3(spline_point(points, index.wrapping_add(1)), position);
}

/// Sets the spline's start control point.
///
/// # Original (untabled)
/// - Address: `0x80106D10`
/// - Signature: `dWmSpline_c::setStartControll(const mVec3_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_spline_set_start_controll_80106d10(this: usize, position: usize) {
    let point = read_u32(this + 4) as usize;
    for offset in [0, 4, 8] {
        write_f32(point + offset, read_f32(position + offset));
    }
}

/// Sets the spline's end control point.
///
/// # Original (untabled)
/// - Address: `0x80106D30`
/// - Signature: `dWmSpline_c::setEndControll(const mVec3_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn wm_spline_set_end_controll_80106d30(this: usize, position: usize) {
    let count = read_u32(this + 8);
    let points = read_u32(this + 4);
    store_vec3(spline_point(points, count.wrapping_add(1)), position);
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x80106DD0`
/// - Signature: `__arraydtor$61609`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_80106dd0() {
    destroy_array(0x8032_1BB0, STATIC_OBJECT_DTOR, 36, 1);
}

/// Records the result of the disk check.
///
/// # Original (untabled)
/// - Address: `0x801072E0`
/// - Signature: `callbackCheckDisk(long, DVDCommandBlock*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn dvd_error_callback_check_disk_801072e0(result: u32) {
    write_u32(0x8042_A2A0, result);
    write_u8(0x8042_A29C, 1);
}

/// Enters the HOME menu wait mode.
///
/// # Original (untabled)
/// - Address: `0x80108860`
/// - Signature: `dReset::Manage_c::ModeInit_HbmWait()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn reset_manage_mode_init_hbm_wait_80108860(this: u32) {
    call2(0x8010_84D0, this, 0x8042_91E0);
}

/// Starts the key-pose wait state.
///
/// # Original (untabled)
/// - Address: `0x8010B2B0`
/// - Signature: `dGoalManager_c::initializeState_KiMePoseStartWait()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn goal_manager_initialize_state_kime_pose_start_wait_8010b2b0() {
    call1(0x8005_C130, read_u32(0x8042_9C94));
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x8010BF10`
/// - Signature: `__arraydtor$69614`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_8010bf10() {
    destroy_array(0x8032_22C0, STATIC_OBJECT_DTOR, 36, 1);
}

/// `dSmallScoreManager_c`: four entries of 548 bytes, and the next one to use.
const SCORE_ENTRY_SIZE: u32 = 548;
const SCORE_NEXT: usize = 0x4A10;

/// Address of the next entry, before the field offset.
unsafe fn score_next_entry(this: usize) -> usize {
    let next = read_u32(this + SCORE_NEXT);
    this.wrapping_add(next.wrapping_mul(SCORE_ENTRY_SIZE) as usize)
}

/// Shows a blue-coin number.
///
/// # Original (untabled)
/// - Address: `0x8010CEB0`
/// - Signature: `dSmallScoreManager_c::CreateBlueNumber(const mVec3_c&, int, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn small_score_create_blue_number_8010ceb0(this: usize, position: u32, number: u32, player: u32) {
    let entry = score_next_entry(this);
    write_u8(entry + 0x369, 1);
    call4(0x8010_CEF0, this as u32, position, number, player);
}

/// Shows a red-coin number.
///
/// # Original (untabled)
/// - Address: `0x8010CED0`
/// - Signature: `dSmallScoreManager_c::CreateRedNumber(const mVec3_c&, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn small_score_create_red_number_8010ced0(this: usize, position: u32, player: u32) {
    let entry = score_next_entry(this);
    write_u8(entry + 0x367, 1);
    call4(0x8010_CEF0, this as u32, position, 15, player);
}

/// Moves the active score entry of a player (else entry 0) to the goal position.
///
/// # Original (untabled)
/// - Address: `0x8010D050`
/// - Signature: `dSmallScoreManager_c::GoalScoreExecute(const mVec3_c&, int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn small_score_goal_score_execute_8010d050(this: usize, position: u32, player: u32) {
    const ACTIVE: usize = 0x439C;
    const OWNER: usize = 0x4388;
    let mut found = 0;
    for index in 0..4 {
        let entry = this + index * SCORE_ENTRY_SIZE as usize;
        if read_u8(entry + ACTIVE) != 0 && read_u32(entry + OWNER) == player {
            found = index;
            break;
        }
    }
    let entry = this + found * SCORE_ENTRY_SIZE as usize;
    if read_u8(entry + ACTIVE) != 0 {
        call3(0x8001_5D40, (entry + 16768) as u32, position, player);
    }
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x8011A450`
/// - Signature: `__arraydtor$74778`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_8011a450() {
    destroy_array(0x8037_5440, 0x8011_A410, 128, 2);
}

/// Shakes the ice: nudges `+0x59C` by one, alternating each two frames.
///
/// # Original (untabled)
/// - Address: `0x8011D950`
/// - Signature: `daIce_c::normalShake()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn ice_normal_shake_8011d950(this: usize) {
    let constant = if read_u32(0x8042_A200) & 2 != 0 { 0x8042_D518 } else { 0x8042_D584 };
    let step = read_f32(constant);
    let value = read_f32(this + 0x59C);
    write_f32(this + 0x59C, platform::fadds(value as f64, step as f64));
}

/// `0.0`, compared against by the ice revive checks.
const ICE_ZERO: usize = 0x8042_D52C;

/// Whether the actor moves downward.
///
/// # Original (untabled)
/// - Address: `0x8011E680`
/// - Signature: `daIce_c::checkRevHead(dActor_c*, dActor_c*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn ice_check_rev_head_8011e680(actor: usize) -> u32 {
    let speed = read_f32(actor + 0xC8);
    u32::from(speed < read_f32(ICE_ZERO))
}

/// Whether the actor moves upward.
///
/// # Original (untabled)
/// - Address: `0x8011E6A0`
/// - Signature: `daIce_c::checkRevFoot(dActor_c*, dActor_c*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn ice_check_rev_foot_8011e6a0(actor: usize) -> u32 {
    let speed = read_f32(actor + 0xC8);
    u32::from(speed > read_f32(ICE_ZERO))
}

/// Whether the actor moves toward the wall side given.
///
/// # Original (untabled)
/// - Address: `0x8011E6C0`
/// - Signature: `daIce_c::checkRevWall(dActor_c*, dActor_c*, unsigned char)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn ice_check_rev_wall_8011e6c0(actor: usize, _other: u32, direction: u32) -> u32 {
    let speed = read_f32(actor + 0xC4);
    let zero = read_f32(ICE_ZERO);
    let hit = if direction == 1 {
        speed > zero || read_f32(actor + 0x310) > zero
    } else {
        speed < zero || read_f32(actor + 0x310) < zero
    };
    u32::from(hit)
}

/// Creates the ice water-break effect.
///
/// # Original (untabled)
/// - Address: `0x80121F80`
/// - Signature: `dIceWaterBreakEf_c::create(const mVec3_c&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn ice_water_break_ef_create_80121f80(this: u32, position: u32) -> u32 {
    call5(0x8016_C890, 0x8032_46D4, 0, position, 0, this.wrapping_add(4))
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x8014A320`
/// - Signature: `__arraydtor$87879`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_8014a320() {
    destroy_array(0x8037_68B0, 0x8005_D830, 240, 2);
}

/// Counts an eaten fruit, up to 5.
///
/// # Original (untabled)
/// - Address: `0x80150680`
/// - Signature: `daYoshi_c::addFruitCount()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn yoshi_add_fruit_count_80150680(this: usize) {
    let count = read_u32(this + 0x1564).wrapping_add(1);
    write_u32(this + 0x1564, count);
    if count as i32 > 5 {
        write_u32(this + 0x1564, 5);
    }
}

/// Arms the remaining-coin animation when enabled.
///
/// # Original (untabled)
/// - Address: `0x80159D20`
/// - Signature: `dGameDisplay_c::RestCoinAnimeSetup()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn game_display_rest_coin_anime_setup_80159d20(this: usize) {
    if read_u8(0x8042_9FE2) != 0 {
        write_u8(this + 0x449, 1);
    }
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x8015B820`
/// - Signature: `__arraydtor$74546`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_8015b820() {
    destroy_array(0x8032_79B8, STATIC_OBJECT_DTOR, 36, 1);
}

/// Tail call to `0x800067A0`.
///
/// # Original (untabled)
/// - Address: `0x8015B960`
/// - Signature: `painter()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn painter_8015b960() {
    call0(0x8000_67A0);
}

/// Starts the boot scene's NAND space check.
///
/// # Original (untabled)
/// - Address: `0x8015D460`
/// - Signature: `dScBoot_c::initializeState_NandSpaceCheck()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn sc_boot_initialize_state_nand_space_check_8015d460() {
    call1(0x800C_EF70, read_u32(0x8042_9FB8));
}

/// The `divw` quotient, including the hardware's value for a zero divisor.
fn divw(dividend: i32, divisor: i32) -> i32 {
    dividend
        .checked_div(divisor)
        .unwrap_or(if dividend < 0 { -1 } else { 0 })
}

/// Reads a signed halfword.
unsafe fn read_s16(address: usize) -> i32 {
    read_u16(address) as i16 as i32
}

/// Moves a value toward `target` by a fraction of the distance, between a minimum and maximum step; returns the distance left.
///
/// # Original (untabled)
/// - Address: `0x8015F220`
/// - Signature: `sLib::addCalcAngleT<short>(short*, short, short, short, short)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn s_lib_add_calc_angle_t_8015f220(value: usize, target: i32, ratio: i32, max_step: i32, min_step: i32) -> i32 {
    let current = read_s16(value);
    if current != target {
        let distance = target.wrapping_sub(current) as i16 as i32;
        let mut step = divw(distance, ratio) as i16 as i32;
        if step > min_step || step < min_step.wrapping_neg() {
            if step > max_step {
                step = max_step;
            } else if step < max_step.wrapping_neg() {
                step = max_step.wrapping_neg() as i16 as i32;
            }
            let now = read_s16(value);
            write_u16(value, now.wrapping_add(step) as u16);
        } else if distance >= 0 {
            let next = current.wrapping_add(min_step);
            write_u16(value, next as u16);
            if target.wrapping_sub(next as i16 as i32) as i16 <= 0 {
                write_u16(value, target as u16);
            }
        } else {
            let next = current.wrapping_sub(min_step);
            write_u16(value, next as u16);
            if target.wrapping_sub(next as i16 as i32) as i16 >= 0 {
                write_u16(value, target as u16);
            }
        }
    }
    target.wrapping_sub(read_s16(value)) as i16 as i32
}

/// Moves an angle toward `target` by a fraction of the distance, at most `max_step`.
///
/// # Original (untabled)
/// - Address: `0x8015F2E0`
/// - Signature: `sLib::addCalcAngle(short*, short, short, short)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn s_lib_add_calc_angle_8015f2e0(value: usize, target: i32, ratio: i32, max_step: i32) {
    s_lib_add_calc_angle_t_v_8015f2f0(value, target as i16 as i32, ratio as i16 as i32, max_step as i16 as i32);
}

/// The `short` instance behind `addCalcAngle`.
///
/// # Original (untabled)
/// - Address: `0x8015F2F0`
/// - Signature: `sLib::addCalcAngleT<short>(short*, short, short, short)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn s_lib_add_calc_angle_t_v_8015f2f0(value: usize, target: i32, ratio: i32, max_step: i32) {
    let current = read_s16(value);
    let distance = target.wrapping_sub(current) as i16 as i32;
    let step = divw(distance, ratio) as i16 as i32;
    let next = if step > max_step {
        current.wrapping_add(max_step)
    } else if step < max_step.wrapping_neg() {
        current.wrapping_sub(max_step)
    } else {
        current.wrapping_add(step)
    };
    write_u16(value, next as u16);
}

/// Steps a value toward `target`; returns 1 once there.
///
/// # Original (untabled)
/// - Address: `0x8015F350`
/// - Signature: `sLib::chaseT<short>(short*, short, short)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn s_lib_chase_t_8015f350(value: usize, target: i32, step: i32) -> u32 {
    let current = read_s16(value);
    if current == target {
        return 1;
    }
    if step == 0 {
        return 0;
    }
    let step = if current > target { step.wrapping_neg() as i16 as i32 } else { step };
    let next = read_s16(value).wrapping_add(step);
    write_u16(value, next as u16);
    let past = (next as i16 as i32).wrapping_sub(target);
    if step.wrapping_mul(past) < 0 {
        return 0;
    }
    write_u16(value, target as u16);
    1
}

/// Turns an angle toward `target` in the direction of `step`'s sign; returns 1 once there.
///
/// # Original (untabled)
/// - Address: `0x8015F560`
/// - Signature: `sLib::chaseAngleByRotDir(short*, short, short)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn s_lib_chase_angle_by_rot_dir_8015f560(value: usize, target: i32, step: i32) -> u32 {
    let current = read_s16(value);
    if current == target {
        return 1;
    }
    if step == 0 {
        return 0;
    }
    // The original's special case for 0x8000 cannot be reached with a negative step.
    let mut toward = if step < 0 { step.wrapping_neg() as i16 as i32 } else { step };
    if current.wrapping_sub(target) as i16 > 0 {
        toward = toward.wrapping_neg() as i16 as i32;
    }
    let step16 = step as i16 as i32;
    let same_way = step16.wrapping_mul(toward as i16 as i32);
    let next = read_s16(value).wrapping_add(step);
    write_u16(value, next as u16);
    if same_way <= 0 {
        return 0;
    }
    let past = (next as i16 as i32).wrapping_sub(target) as i16 as i32;
    if step16.wrapping_mul(past) < 0 {
        return 0;
    }
    write_u16(value, target as u16);
    1
}

/// Calls virtual `+0x1C` of the table at `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80160230`
/// - Signature: `DynamicModuleControl::callback(void*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn dynamic_module_control_callback_80160230(control: u32) -> u32 {
    let vtable = read_u32(control as usize + 0x0C) as usize;
    let function = read_u32(vtable + 0x1C) as usize;
    call1(function, control)
}

/// Returns the next object in the connect tree.
///
/// # Original (untabled)
/// - Address: `0x801625D0`
/// - Signature: `fBase_c::getConnectBrNext()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn f_base_get_connect_br_next_801625d0(this: usize) -> u32 {
    let node = read_u32(this + 0x1C) as usize;
    if node == 0 {
        0
    } else {
        read_u32(node + 0x10)
    }
}

/// Counts the listed objects with a profile name.
///
/// # Original (untabled)
/// - Address: `0x80162C60`
/// - Signature: `fLiMgBa_c::countNodeByProfName(unsigned short)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn f_li_mg_ba_count_node_by_prof_name_80162c60(this: usize, profile: u32) -> u32 {
    let mut node = read_u32(this) as usize;
    let mut count = 0u32;
    while node != 0 {
        let object = read_u32(node + 8) as usize;
        if read_u16(object + 8) as u32 == profile {
            count = count.wrapping_add(1);
        }
        node = read_u32(node + 4) as usize;
    }
    count
}

/// Constructs an empty list.
///
/// # Original (untabled)
/// - Address: `0x80162FF0`
/// - Signature: `fLiMgBa_c::fLiMgBa_c()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn f_li_mg_ba_ctor_80162ff0(this: usize) -> u32 {
    write_u32(this, 0);
    write_u32(this + 4, 0);
    this as u32
}

/// Makes a camera current.
///
/// # Original (untabled)
/// - Address: `0x80164B50`
/// - Signature: `m3d::setCurrentCamera(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn m3d_set_current_camera_80164b50(index: u32) {
    call2(0x8025_8C70, read_u32(M3D_SCN_ROOT), index);
}

/// Per-camera fog and light texture manager arrays.
const M3D_LIGHT_TEXTURE_MGRS: usize = 0x8042_A3D4;
const M3D_FOG_MGRS: usize = 0x8042_A3DC;

/// Returns a camera's fog manager.
///
/// # Original (untabled)
/// - Address: `0x80164B80`
/// - Signature: `m3d::getFogMgr(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn m3d_get_fog_mgr_80164b80(index: i32) -> u32 {
    let table = read_u32(M3D_FOG_MGRS);
    read_u32(table.wrapping_add((index as u32).wrapping_mul(4)) as usize)
}

/// Draws a camera's light map textures.
///
/// # Original (untabled)
/// - Address: `0x80164C10`
/// - Signature: `m3d::drawLightMapTexture(int)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn m3d_draw_light_map_texture_80164c10(index: i32) {
    let table = read_u32(M3D_LIGHT_TEXTURE_MGRS);
    if table == 0 {
        return;
    }
    let manager = read_u32(table.wrapping_add((index as u32).wrapping_mul(4)) as usize);
    if manager == 0 {
        return;
    }
    let zero = read_f32(0x8042_DC50);
    let textures = read_u32(manager as usize + 0x14);
    let draw = platform::guest_fn!(0x802C_D4B0usize, fn(u32, u32, f32, f32, f32, f32));
    draw(textures, table, zero, zero, zero, zero);
}

/// Draws the scene's opaque pass.
///
/// # Original (untabled)
/// - Address: `0x80164E30`
/// - Signature: `m3d::drawOpa()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn m3d_draw_opa_80164e30() {
    call1(0x8025_92E0, read_u32(M3D_SCN_ROOT));
}

/// Draws the scene's translucent pass.
///
/// # Original (untabled)
/// - Address: `0x80164E40`
/// - Signature: `m3d::drawXlu()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn m3d_draw_xlu_80164e40() {
    call1(0x8025_9360, read_u32(M3D_SCN_ROOT));
}

/// Runs virtual `+0x18` of the procedure's user object when the flag is set, else `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80164FA0`
/// - Signature: `m3d::proc_c_drawProc(nw4r::g3d::ScnProc*, bool)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn m3d_proc_draw_proc_80164fa0(procedure: usize, flag: u32) -> u32 {
    let slot = if flag != 0 { 0x18 } else { 0x1C };
    let user = read_u32(procedure + 0xF0) as usize;
    crate::game::bases::vmethod1(user, slot, flag)
}

/// Address of animation object `index` (56 bytes each) of an `m3d` blend animation.
unsafe fn anm_child(this: usize, index: i32) -> u32 {
    read_u32(this + 0x28).wrapping_add((index as u32).wrapping_mul(56))
}

/// Tests whether an animation passes a frame.
///
/// # Original (untabled)
/// - Address: `0x80166330`
/// - Signature: `m3d::anmMatClr_c::checkFrame(float, long)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn anm_mat_clr_check_frame_80166330(this: usize, index: i32, frame: f32) -> u32 {
    let child = anm_child(this, index);
    let check = platform::guest_fn!(0x8016_90E0usize, fn(u32, u32, f32) -> u32);
    check(child, index as u32, frame)
}

/// Returns an animation's start frame.
///
/// # Original (untabled)
/// - Address: `0x80166380`
/// - Signature: `m3d::anmMatClr_c::getFrameStart(long)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn anm_mat_clr_get_frame_start_80166380(this: usize, index: i32) -> f32 {
    read_f32(anm_child(this, index) as usize + 0x2C)
}

/// Returns an animation's last frame.
///
/// # Original (untabled)
/// - Address: `0x80166F60`
/// - Signature: `m3d::anmTexPat_c::getFrameMax(long)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn anm_tex_pat_get_frame_max_80166f60(this: usize, index: i32) -> f32 {
    read_f32(anm_child(this, index) as usize + 0x28)
}

/// Enters the leaf's scene object.
///
/// # Original (untabled)
/// - Address: `0x8016A0E0`
/// - Signature: `m3d::scnLeaf_c::entry()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn scn_leaf_entry_8016a0e0(this: usize) -> u32 {
    call1(0x8016_4E50, read_u32(this + 4))
}

/// Current pad channel and its core id.
const PAD_CURRENT_CHANNEL: usize = 0x8042_A464;
const PAD_CURRENT_CORE: usize = 0x8042_A468;

/// Selects the current pad channel; returns the previous one.
///
/// # Original (untabled)
/// - Address: `0x8016F430`
/// - Signature: `mPad::setCurrentChannel(mPad::CH_e)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn m_pad_set_current_channel_8016f430(channel: u32) -> u32 {
    const CORES: usize = 0x8037_7C88;
    let previous = read_u32(PAD_CURRENT_CHANNEL);
    let core = read_u32(CORES.wrapping_add(channel.wrapping_mul(4) as usize));
    write_u32(PAD_CURRENT_CHANNEL, channel);
    write_u32(PAD_CURRENT_CORE, core);
    previous
}

/// Per-channel `WPADInfo` copies (24 bytes each).
const PAD_INFO: usize = 0x8037_7D08;
const PAD_INFO_REQUEST: usize = 0x8037_7D68;

/// Stores a channel's controller information and marks it valid.
///
/// # Original (untabled)
/// - Address: `0x8016F490`
/// - Signature: `mPad::setWPADInfo(mPad::CH_e, const WPADInfo&)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn m_pad_set_wpad_info_8016f490(channel: u32, info: usize) {
    const VALID: usize = 0x8042_A474;
    let out = PAD_INFO.wrapping_add(channel.wrapping_mul(24) as usize);
    let word0 = read_u32(info);
    let word1 = read_u32(info + 4);
    write_u32(out, word0);
    let word2 = read_u32(info + 8);
    write_u32(out + 4, word1);
    let word3 = read_u32(info + 12);
    write_u32(out + 8, word2);
    let word4 = read_u32(info + 16);
    write_u32(out + 12, word3);
    let byte0 = read_u8(info + 20);
    write_u32(out + 16, word4);
    let byte1 = read_u8(info + 21);
    write_u8(out + 20, byte0);
    let byte2 = read_u8(info + 22);
    write_u8(out + 21, byte1);
    let byte3 = read_u8(info + 23);
    write_u8(out + 22, byte2);
    write_u8(out + 23, byte3);
    write_u8(VALID.wrapping_add(channel as usize), 1);
}

/// Callback of the controller information request.
///
/// # Original (untabled)
/// - Address: `0x8016F590`
/// - Signature: `getWPADInfoCb(long, long)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn get_wpad_info_cb_8016f590(channel: u32, result: i32) {
    if read_u32(0x8042_A478) == 0 {
        return;
    }
    if result == 0 {
        let info = PAD_INFO_REQUEST.wrapping_add(channel.wrapping_mul(24) as usize);
        call2(0x8016_F490, channel, info as u32);
    } else if result == -1 {
        call2(0x8016_F500, channel, result as u32);
    }
}

/// Destroys a static object array.
///
/// # Original (untabled)
/// - Address: `0x8016F720`
/// - Signature: `__arraydtor$13953`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn arraydtor_8016f720() {
    destroy_array(0x8037_7CA8, 0x8016_F6E0, 24, 4);
}

/// Shows or hides a narrow-character print object.
///
/// # Original (untabled)
/// - Address: `0x8016F850`
/// - Signature: `mPrint::MyPrintBase<char>::SetVisible(bool)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn my_print_char_set_visible_8016f850(this: usize, visible: u32) {
    write_u8(this + 0x14, visible as u8);
}

/// Whether a narrow-character print object is visible.
///
/// # Original (untabled)
/// - Address: `0x8016F860`
/// - Signature: `mPrint::MyPrintBase<char>::IsVisible() const`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn my_print_char_is_visible_8016f860(this: usize) -> u32 {
    read_u8(this + 0x14) as u32
}

/// `nw4r::ut::List_GetNext`.
const LIST_GET_NEXT: usize = 0x8022_8FF0;

/// Returns the first text of the list at `+8`.
///
/// # Original (untabled)
/// - Address: `0x8016FE20`
/// - Signature: `mPrint::MyPrintBase<char>::GetFirstText()`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn my_print_char_get_first_text_8016fe20(this: u32) -> u32 {
    call2(LIST_GET_NEXT, this.wrapping_add(8), 0)
}

/// Returns the text after `previous`.
///
/// # Original (untabled)
/// - Address: `0x8016FE30`
/// - Signature: `mPrint::MyPrintBase<char>::GetNextText(MyText*)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn my_print_char_get_next_text_8016fe30(this: u32, previous: u32) -> u32 {
    call2(LIST_GET_NEXT, this.wrapping_add(8), previous)
}

/// Returns a wide-character print object's font.
///
/// # Original (untabled)
/// - Address: `0x8016FFD0`
/// - Signature: `mPrint::MyPrintBase<wchar_t>::GetFont() const`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn my_print_wchar_get_font_8016ffd0(this: usize) -> u32 {
    read_u32(this + 4)
}

/// Shows or hides a wide-character print object.
///
/// # Original (untabled)
/// - Address: `0x8016FFE0`
/// - Signature: `mPrint::MyPrintBase<wchar_t>::SetVisible(bool)`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn my_print_wchar_set_visible_8016ffe0(this: usize, visible: u32) {
    write_u8(this + 0x14, visible as u8);
}

/// Whether a wide-character print object is visible.
///
/// # Original (untabled)
/// - Address: `0x8016FFF0`
/// - Signature: `mPrint::MyPrintBase<wchar_t>::IsVisible() const`
///
/// # Safety
/// Pointer arguments and the globals read must be live guest objects.
pub unsafe fn my_print_wchar_is_visible_8016fff0(this: usize) -> u32 {
    read_u8(this + 0x14) as u32
}
