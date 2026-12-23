//! `dLight`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{MColor, MVec3, SLightTableS};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800C0AE0
// ---------------------------------------------------------------------------

/// Resets the lift cell palette and its layer modes, then flags the table.
///
/// The first palette entry becomes the neutral `0x80/0x80/0x80/0xFF` colour.
/// Layers `0..8` are set to mode `-1` and layer `0` is then set to mode `0`;
/// the three floats `(0, 1, -1)` are pushed through `0x80170980` and cell `0` is
/// re-keyed with `0xFFFFFFFF`. Finally bit `4` of the table flag word is set.
///
/// # Original
/// - Ghidra: `FUN_800c0ae0` at `0x800C0AE0` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c0ae0_FUN_800c0ae0.c`
/// - observed: `iVar1 = FUN_80164b60();`, `local_24 = 0x80; ... local_21 = 0xff;`,
///   the `do { FUN_8025fd50(&local_20,uVar2,0xffffffff); } while (uVar2 < 8)`
///   loop, `FUN_8025fd50(&local_20,0,0);`, the three `r2-0x6858/0x6854/0x6850`
///   words, `FUN_800c0bf0(0,&local_28,&local_18);` and
///   `*puVar3 = *puVar3 | 4;`.
///
/// # Arguments
/// None; the table comes from `0x80164B60`.
///
/// # Returns
/// The constant `1`.
///
/// # Side effects
/// Writes one palette entry, nine layer modes, one cell key and one flag word.
///
/// # Safety
/// The lift table must be live and its `+4` pointer must address the flag word.
///
/// # Confidence
/// medium - every call and literal is observed; the `+2`/`+0xC` fields are used
/// as the iterator's count/source pair without a printed role.
pub unsafe fn d_light_init() -> u32 {
    let table = crate::game::actor::call0_r(W85_CELL_TABLE) as usize;
    let mut iterator = crate::platform::GuestLocal::new( [0u32;
 2]);
    iterator[0] = table as u32;
    iterator[1] = if SLightTableS::at(table as usize).unk_2() == 0 {
        0
    } else {
        SLightTableS::at(table as usize).unk_c()
    };
    platform::call2(W85_RECT_INIT, iterator.as_mut_ptr() as u32, 0);
    let colour = crate::platform::GuestLocal::new( [0x80u8, 0x80, 0x80, 0xff]);
    platform::call2(0x800C_0CF0, 0, colour.as_ptr() as u32);
    for index in 0..8u32 {
        platform::call3(W85_RECT_MODE, iterator.as_ptr() as u32, index, 0xffff_ffff);
    }
    platform::call3(W85_RECT_MODE, iterator.as_ptr() as u32, 0, 0);
    let flags = SLightTableS::at(table as usize).cells() as usize;
    platform::call1(W85_RECT_FLUSH, flags as u32);
    let vector = crate::platform::GuestLocal::new( [
        read_f32(W85_F_6858),
        read_f32(W85_F_6854),
        read_f32(W85_F_6850),
    ]);
    platform::call1(W85_MTX_SET, vector.as_ptr() as u32);
    // observed 0x800C0B94..0x800C0BC4: `li r0,-1` / `stw r0,8(r1)` /
    // `addi r4,r1,8` - the second argument is the address of the -1 word.
    let key = crate::platform::GuestLocal::new( [0xffff_ffffu32]);
    platform::call3(
        0x800C_0BF0,
        0,
        key.as_ptr() as u32,
        vector.as_ptr() as u32,
    );
    write_u32(flags, read_u32(flags) | 4);
    1
}

// ---------------------------------------------------------------------------
// 0x800C0BF0
// ---------------------------------------------------------------------------

/// Positions one lift cell and applies the three orientation setters.
///
/// The index is bounds-checked against the table count at `+0`; the cell is
/// `*(table + 4) + index * 0x44`. The key word is stored first, then the
/// three-float vector is copied and applied as the cell position, followed by
/// the two `(1, 0, 0)` scale calls.
///
/// # Original
/// - Ghidra: `FUN_800c0bf0` at `0x800C0BF0` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c0bf0_FUN_800c0bf0.c`
/// - observed: the `*puVar1 <= param_1` guard, `local_28 = *param_2;`,
///   `iVar3 = *(int *)(puVar1 + 2) + param_1 * 0x44;`, the
///   `FUN_8025f440`/`FUN_80170980`/`FUN_8025f4b0`/`FUN_8025f470` chain,
///   `FUN_8025f530(1.0f,0.0f,0.0f,iVar3)` and the same call on `0x8025F5B0`.
///
/// # Arguments
/// - `index`: cell index inside the table.
/// - `key`: address of the colour word copied into the cell before the position.
/// - `vector`: three floats (x, y, z) applied as the cell position.
///
/// # Returns
/// `1` when the index was valid, `0` otherwise.
///
/// # Side effects
/// Writes one cell record (`0x44` bytes) and its scale.
///
/// # Safety
/// `vector` must be readable for twelve bytes; the table must hold at least
/// `index + 1` cells.
///
/// # Confidence
/// medium - the bounds check, stride and all six calls are literal; three
/// products with `r2-0x684C` are computed into stack locals that the C never
/// reads again, so they are not reproduced.
pub unsafe fn d_light_set_far_light(index: i32, key: u32, vector: usize) -> u32 {
    let m_vec3 = MVec3::at(vector);
    let table = crate::game::actor::call0_r(W85_CELL_TABLE) as usize;
    if index < 0 || SLightTableS::at(table).unk_0() as i32 <= index {
        return 0;
    }
    // observed 0x800C0C3C: `lwz r0,0x0(r29)` - the second argument is the
    // address of the colour word, copied to a stack slot before 0x8025F440.
    let mut word = crate::platform::GuestLocal::new( [read_u32(key as usize)]);
    let cell = SLightTableS::at(table as usize).cells() as usize + index as usize * 0x44;
    platform::call2(W85_CELL_WORD, cell as u32, word.as_mut_ptr() as u32);
    platform::call1(W85_MTX_SET, vector as u32);
    let place = crate::platform::guest_fn!(W85_CELL_MTX, fn(f32, f32, f32, u32));
    place(
        m_vec3.x(),
        m_vec3.y(),
        m_vec3.z(),
        cell as u32,
    );
    // observed: f1..f3 = the vector scaled by the r2-0x684C float.
    let k = read_f32(W85_F_6854 + 8);
    crate::platform::guest_fn!(W85_CELL_APPLY, fn(u32, f32, f32, f32))(
        cell as u32,
        m_vec3.x() * k,
        m_vec3.y() * k,
        m_vec3.z() * k,
    );
    let one = read_f32(W85_F_6854);
    let zero = read_f32(W85_F_6858);
    let scale_a = crate::platform::guest_fn!(W85_CELL_SCALE_A, fn(f32, f32, f32, u32));
    scale_a(one, zero, zero, cell as u32);
    let scale_b = crate::platform::guest_fn!(W85_CELL_SCALE_B, fn(f32, f32, f32, u32));
    scale_b(one, zero, zero, cell as u32);
    1
}

// ---------------------------------------------------------------------------
// 0x800C0CF0
// ---------------------------------------------------------------------------

/// Writes one palette entry of the lift cell table.
///
/// The index is bounds-checked against the count at `+0`; the destination is
/// `*(table + 8) + index * 4` and receives the four bytes of `colour` in order.
///
/// # Original
/// - Ghidra: `FUN_800c0cf0` at `0x800C0CF0` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c0cf0_FUN_800c0cf0.c`
/// - observed: the `*puVar2 <= param_1` guard, the `*(int *)(puVar2 + 4) +
///   param_1 * 4` destination and the four `puVar1[0..3] = param_2[0..3]`
///   stores.
///
/// # Arguments
/// - `index`: palette slot.
/// - `colour`: four bytes to copy.
///
/// # Returns
/// `1` when the index was valid, `0` otherwise.
///
/// # Side effects
/// Writes four bytes.
///
/// # Safety
/// `colour` must be readable for four bytes; the table must hold at least
/// `index + 1` entries.
///
/// # Confidence
/// high - the guard, the stride and the four byte stores are literal.
pub unsafe fn d_light_set_amb(index: i32, colour: usize) -> u32 {
    let m_color = MColor::at(colour);
    let table = crate::game::actor::call0_r(W85_CELL_TABLE) as usize;
    if index < 0 || SLightTableS::at(table).unk_0() as i32 <= index {
        return 0;
    }
    let destination = SLightTableS::at(table as usize).colours() as usize + index as usize * 4;
    MColor::at(destination).set_unk_0(m_color.unk_0());
    MColor::at(destination as usize).set_unk_1(m_color.unk_1());
    MColor::at(destination as usize).set_unk_2(m_color.unk_2());
    MColor::at(destination as usize).set_unk_3(m_color.unk_3());
    1
}
