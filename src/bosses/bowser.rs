//! `daEnBossKoopa_c`: 47 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{FBase, Rec80c21bc0Child, Rec80c21fe0Sub, Rec80c22ca0Entry, Rec80c22ca0Slot, Rec80c293c0Current, RecGlobal80429e00, RecGlobal8042a070};
use crate::game::layouts::{DActor, DActorMultiState, DBaseActor, DEn, DEnBoss, DaEnBossKoopa};
use crate::game::bosses::*;


// ---------------------------------------------------------------------------
// Spawn/effect systems (0x80C22CA0..0x80C4FF10)
// ---------------------------------------------------------------------------

/// Per-frame spawn, trail and collision manager for one actor family.
///
/// The function walks a table of model/animation entries at `0x80C613D8`
/// (count at `0x80C617F8`, three live words per entry at `+0x424/+0x428/+0x42C`),
/// asks a collision helper for spawn points, fills the ten-entry position
/// array at `+0x130`, and then advances the four `0x140`-byte trail records at
/// `+0x10C0..+0x10D4`. Each trail record carries a counter, an animation handle,
/// a scaled velocity vector, and an index used for the decay formula.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c22ca0`, address `0x80C22CA0`, size 2,520 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c22ca0_FUN_80c22ca0.c`.
/// - Removed: the modelled `_savegpr_14` prologue call (`0x802DCD40`) and the
///   two `_restgpr_14` epilogue calls (`0x802DCD8C`, one per exit); the image
///   reads the manager from the incoming `r3` (`mr r15,r3`) and has no return.
///
/// # Arguments
/// * `actor` - the manager/actor object; the incoming `r3`.
/// * `0x80162D50(0x17, 0)`
/// supplies a related actor used by the collision sweep.
///
/// # Side effects
/// Constructs and destroys temporary controller arrays through
/// `0x802DC9A0`/`0x802DCA98`, reads positions through `0x800E7880`, applies
/// damage/interaction callbacks to nearby actors, and writes the four trail
/// records' counters, handles, velocities and positions.
///
/// # Safety
/// The manager object, every table entry, the ten-entry spawn array and the
/// four trail records must be valid in the synthetic image.
///
/// # Confidence
/// medium - the gameplay body is exact: every spawn, trail and collision step is
/// present with its table bases and offsets. The export's leading
/// paired-single/GQR spills are Ghidra's rendering of the PPC register save area
/// and carry no game state (noted inside the body), and the vtable-slot
/// prototypes and the `0x8065C9A0` `double` arguments are inferred conventions
/// rather than missing code, so the row is `translated`.
pub unsafe fn run_spawn_trail_manager_80c22ca0(actor: usize) {
    // unknown: the export's first ~90 lines are paired-single register spills
    // and `ldexpf` GQR scaling (`unaff_GQR0`, `in_f27..in_f31`). They are
    // Ghidra's representation of the PPC register save area, not game state, so
    // they are not translated. The gameplay body starts here.

    let a = actor as u32;
    let model = actor + DaEnBossKoopa::OFFSET_MODEL;

    // observed: ten spawn positions (3 floats each) and their animation handles.
    let mut positions = crate::platform::GuestLocal::new( [0f32; 30]);
    let mut handles = [0u32; 10];
    platform::call5(
        0x802D_C9A0,
        positions.as_mut_ptr() as u32,
        crate::platform::rel(0x80C0_4C70),
        crate::platform::rel(0x80C0_0200usize) as u32,
        0x0C,
        10,
    );

    let related_actor = platform::call2(0x8016_2D50, 0x17, 0) as usize;
    let table = crate::platform::rel(0x80C6_13D8usize);
    let count = platform::read_i32(crate::platform::rel(0x80C6_17F8));
    // inferred: table[1] is a scalar compared with actor +0xB4 in one branch.
    let table_scalar = platform::read_f32(crate::platform::rel(0x80C5_7CE8) + 4);
    let mut spawn_count: usize = 0;
    // observed: the loop writes this register each test; it survives with the
    // value from 0x80C61D9C when no spawn branch runs.
    let mut hit_count = platform::read_u32(crate::platform::rel(0x80C6_1D9C));

    let mut slot = actor;
    let mut index = 0;
    while index < count {
        let entry = table + (index as usize) * 0x0C;
        if Rec80c22ca0Entry::at(entry).unk_42c() <= Rec80c22ca0Slot::at(slot).unk_f98() {
            let anim = Rec80c22ca0Entry::at(entry).unk_424();
            let mut origin = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call4(
                0x800E_7880,
                origin.as_mut_ptr() as u32,
                model as u32,
                anim,
                0x8037_7DC8,
            );
            // inferred: the second table word is a float radius multiplier.
            let radius = DBaseActor::at(actor).scale().x()
                * f32::from_bits(Rec80c22ca0Entry::at(entry).unk_428());
            let radius64 = radius as f64;

            let list = vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x28, a + 0x394) as usize;
            let tag = vcall2(list, 0x14, list as u32, crate::platform::rel(0x80C6_EF0C));
            // observed: `-tag | tag` has its sign bit clear only when tag == 0.
            if tag == 0 {
                let mut hits = crate::platform::GuestLocal::new( [0f32; 30]);
                platform::call5(
                    0x802D_C9A0,
                    hits.as_mut_ptr() as u32,
                    crate::platform::rel(0x80C0_4C70),
                    crate::platform::rel(0x80C0_0200usize) as u32,
                    0x0C,
                    10,
                );
                let found = call_fff_uuu(
                    crate::platform::rel(0x8065_C9A0),
                    origin[0] as f64,
                    origin[1] as f64,
                    radius64,
                    related_actor as u32,
                    10,
                    hits.as_mut_ptr() as u32,
                );
                hit_count = found;
                let mut k = 0usize;
                while k < found as usize && k < 10 {
                    let out = if spawn_count > 9 {
                        platform::call1(0x800B_2ED0, 10) as usize
                    } else {
                        spawn_count
                    };
                    positions[out * 3] = hits[k * 3];
                    positions[out * 3 + 1] = hits[k * 3 + 1];
                    positions[out * 3 + 2] = hits[k * 3 + 2];
                    handles[out] = anim;
                    spawn_count += 1;
                    k += 1;
                }
                platform::call4(
                    0x802D_CA98,
                    hits.as_mut_ptr() as u32,
                    crate::platform::rel(0x80C0_0200usize) as u32,
                    0x0C,
                    10,
                );
            }

            if platform::read_u8(crate::platform::rel(0x80C6_1CFC)) != 0 {
                let mut port = 0u32;
                while port < 4 {
                    if platform::read_u8(0x8042_9CA8) as u32 & ((1u64 << ((port & 0xFF) & 63)) as u32) != 0 {
                        let other = platform::call1(0x8005_F900, port) as usize;
                        let mut p0 = crate::platform::GuestLocal::new( [0f32; 3]);
                        let mut p1 = crate::platform::GuestLocal::new( [0f32; 3]);
                        platform::call2(0x8006_CED0, p0.as_mut_ptr() as u32, other as u32);
                        platform::call2(0x8006_CED0, p1.as_mut_ptr() as u32, other as u32);
                        // observed: the export reads x from the first output and
                        // y from the second (adjacent stack slots).
                        let dx = origin[0] - p0[0];
                        let dy = origin[1] - p1[1];
                        // observed: `fmuls`/`fadds` in single precision, then
                        // `bl 0x802E8868` (sqrt, `f64`) and `frsp`; not 0x801C14C0.
                        let dist = call_f64_ret(0x802E_8868, (dx * dx + dy * dy) as f64);
                        if (dist as f32) as f64 <= radius64 {
                            let state = vcall1(other + DActor::OFFSET_VPTR, 0x3D4, other as u32);
                            if state == 0 {
                                vcall3(other + DActor::OFFSET_VPTR, 0x3F4, other as u32, a, 1);
                            } else {
                                vcall3(other + DActor::OFFSET_VPTR, 0x3F8, other as u32, a, 3);
                            }
                        }
                    }
                    port += 1;
                }
            }

            let mut other = platform::call2(0x8016_2DB0, 2, 0) as usize;
            while other != 0 {
                let mut p0 = crate::platform::GuestLocal::new( [0f32; 3]);
                let mut p1 = crate::platform::GuestLocal::new( [0f32; 3]);
                platform::call2(0x8006_CED0, p0.as_mut_ptr() as u32, other as u32);
                platform::call2(0x8006_CED0, p1.as_mut_ptr() as u32, other as u32);
                let dx = origin[0] - p0[0];
                let dy = origin[1] - p1[1];
                // observed: as above, `bl 0x802E8868` on `dx*dx + dy*dy`.
                let dist = call_f64_ret(0x802E_8868, (dx * dx + dy * dy) as f64);
                if (dist as f32) as f64 <= radius64 {
                    let kind = (FBase::at(other).profile_name() as i16);
                    // observed 0x80C2300C/0x80C23058/0x80C23080/0x80C230CC/
                    // 0x80C230F4/0x80C23140/0x80C23168: every slot-0x14/0x18
                    // argument is `addi r4,r28|r29|r30|r31,0` on a register the
                    // prologue cleared with `lis rX,0` (0x80C22D48..0x80C22D54),
                    // i.e. a null tag, not a data pointer.
                    if kind == 0x113 {
                        if table_scalar as f64 == DBaseActor::at(other).pos().z() as f64 {
                            vcall2(other + DBaseActor::OFFSET_UNK_394, 0x18, (other + DBaseActor::OFFSET_UNK_394) as u32, 0);
                        }
                    } else if kind == 0x105 {
                        if DBaseActor::at(other).pos().x()
                            < DBaseActor::at(actor).pos().x()
                                + platform::read_f32(crate::platform::rel(0x80C6_1478))
                        {
                            let list = vcall1(other + DBaseActor::OFFSET_UNK_394, 0x28, (other + DBaseActor::OFFSET_UNK_394) as u32)
                                as usize;
                            let tag = vcall2(list, 0x14, list as u32, 0);
                            if tag == 0 {
                                vcall2(
                                    other + DBaseActor::OFFSET_UNK_394,
                                    0x18,
                                    (other + DBaseActor::OFFSET_UNK_394) as u32,
                                    0,
                                );
                            }
                        }
                    } else if kind == 0x1C9 {
                        if DBaseActor::at(other).pos().x()
                            < DBaseActor::at(actor).pos().x()
                                + platform::read_f32(crate::platform::rel(0x80C6_1474))
                        {
                            let list = vcall1(other + DBaseActor::OFFSET_UNK_394, 0x28, (other + DBaseActor::OFFSET_UNK_394) as u32)
                                as usize;
                            let tag = vcall2(list, 0x14, list as u32, 0);
                            if tag == 0 {
                                vcall2(
                                    other + DBaseActor::OFFSET_UNK_394,
                                    0x18,
                                    (other + DBaseActor::OFFSET_UNK_394) as u32,
                                    0,
                                );
                            }
                        }
                    } else if kind == 0x1B0
                        && DBaseActor::at(other).pos().x()
                            < DBaseActor::at(actor).pos().x()
                                + platform::read_f32(crate::platform::rel(0x80C6_1474))
                    {
                        let list =
                            vcall1(other + DBaseActor::OFFSET_UNK_394, 0x28, (other + DBaseActor::OFFSET_UNK_394) as u32) as usize;
                        let tag = vcall2(list, 0x14, list as u32, 0);
                        if tag == 0 {
                            vcall2(other + DBaseActor::OFFSET_UNK_394, 0x18, (other + DBaseActor::OFFSET_UNK_394) as u32, 0);
                        }
                    }
                }
                other = platform::call2(0x8016_2DB0, 2, other as u32) as usize;
            }

            Rec80c22ca0Slot::at(slot).set_unk_f98(0);
        }
        slot += 4;
        index += 1;
    }

    // observed: four trail records of 0x140 bytes each.
    let trail_offset = platform::read_i32(crate::platform::rel(0x80C6_1DA8));
    // inferred: the export reuses one register for this value and an inner loop
    // counter; the counter test consumes the constant at 0x80C61DA4.
    let max_index = platform::read_i32(crate::platform::rel(0x80C6_1DA4));
    let count_minus_offset = hit_count as i32 - trail_offset;
    // observed 0x80C2329C: `lfd r31,0x10(r3)` with r3 = 0x80C57CE8, i.e. the
    // 2^52 + 2^31 bias at 0x80C57CF8 (0x80C57CF0 is the f32 4096.0).
    let bias = read_f64(crate::platform::rel(0x80C5_7CF8));
    let table_z = platform::read_f32(crate::platform::rel(0x80C5_7CE8));
    let decay_scale = platform::read_f32(crate::platform::rel(0x80C5_7CE8) + 0x18) as f64;
    let delta_scale =
        (decay_scale / DBaseActor::at(actor).scale().x() as f64) as f32 as f64;
    let distance_limit = platform::read_f32(crate::platform::rel(0x80C6_1DA0)) as f64;

    let mut trail = crate::platform::GuestLocal::new( [0f32; 12]);
    for record in 0..4 {
        let rec = actor + record * 0x140;
        let counter = platform::read_i32(rec + DaEnBossKoopa::OFFSET_UNK_10C0) + 1;
        platform::write_u32(rec + DaEnBossKoopa::OFFSET_UNK_10C0, counter as u32);
        if counter < hit_count as i32 {
            let mut pos = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call4(
                0x800E_7880,
                pos.as_mut_ptr() as u32,
                model as u32,
                platform::read_u32(rec + DaEnBossKoopa::OFFSET_UNK_10C4),
                (rec + DaEnBossKoopa::OFFSET_UNK_10C8) as u32,
            );
            trail[record * 3] = pos[0];
            trail[record * 3 + 1] = pos[1];
            trail[record * 3 + 2] = pos[2];
            if max_index <= platform::read_i32(rec + DaEnBossKoopa::OFFSET_UNK_10D4) {
                let trail_pos = (trail.as_ptr() as u32) + (record * 3 * 4) as u32;
                vcall6(
                    rec + DaEnBossKoopa::OFFSET_UNK_10D8,
                    0xA0,
                    (rec + DaEnBossKoopa::OFFSET_UNK_10D8) as u32,
                    crate::platform::rel(0x80C6_1194),
                    0,
                    trail_pos,
                    0,
                    0,
                );
            }
        }
    }

    let mut consumed = 0usize;
    loop {
        if spawn_count <= consumed || consumed > 9 {
            platform::call4(
                0x802D_CA98,
                positions.as_mut_ptr() as u32,
                crate::platform::rel(0x80C0_0200usize) as u32,
                0x0C,
                10,
            );
            return;
        }

        let mut matched = false;
        for record in 0..4 {
            let rec = actor + record * 0x140;
            if platform::read_i32(rec + DaEnBossKoopa::OFFSET_UNK_10C0) < hit_count as i32 {
                let dx = positions[consumed * 3] - trail[record * 3];
                let dy = positions[consumed * 3 + 1] - trail[record * 3 + 1];
                let mut delta = crate::platform::GuestLocal::new( [dx, dy, table_z]);
                let dist = call_f32_1(0x801C_14C0, delta.as_mut_ptr() as u32) as f64;
                if dist <= distance_limit {
                    let rec = actor + record * 0x140;
                    if platform::read_i32(rec + DaEnBossKoopa::OFFSET_UNK_10D4) < max_index {
                        if platform::read_u8(crate::platform::rel(0x80C6_1DAC)) == 0 {
                            let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
                            platform::call3(
                                0x8016_8180,
                                model as u32,
                                handles[consumed],
                                matrix.as_mut_ptr() as u32,
                            );
                            let mut mpos = crate::platform::GuestLocal::new( [0f32; 3]);
                            platform::call2(
                                0x8016_F130,
                                matrix.as_ptr() as u32,
                                mpos.as_mut_ptr() as u32,
                            );
                            let mut rot = crate::platform::GuestLocal::new( [0i16; 2]);
                            platform::call2(
                                0x8016_F050,
                                matrix.as_ptr() as u32,
                                rot.as_mut_ptr() as u32,
                            );

                            let mut velocity = crate::platform::GuestLocal::new( [
                                positions[consumed * 3] - mpos[0],
                                positions[consumed * 3 + 1] - mpos[1],
                                table_z,
                            ]);
                            let mut angle1 = crate::platform::GuestLocal::new( [-rot[1]]);
                            platform::call2(
                                0x8017_0B40,
                                velocity.as_mut_ptr() as u32,
                                angle1.as_mut_ptr() as u32,
                            );
                            let mut angle2 = crate::platform::GuestLocal::new( [-rot[0]]);
                            platform::call2(
                                0x8017_0A90,
                                velocity.as_mut_ptr() as u32,
                                angle2.as_mut_ptr() as u32,
                            );

                            let age = platform::read_i32(rec + DaEnBossKoopa::OFFSET_UNK_10D4);
                            let age_f = int_to_double(age as u32, bias) as f32;
                            let inv_age = (decay_scale / int_to_double((age + 1) as u32, bias))
                                as f32;
                            let vx = platform::read_f32(rec + DaEnBossKoopa::OFFSET_UNK_10C8) * age_f
                                + (velocity[0] as f64 * delta_scale) as f32;
                            let vy = platform::read_f32(rec + DaEnBossKoopa::OFFSET_UNK_10CC) * age_f
                                + (velocity[1] as f64 * delta_scale) as f32;
                            let vz = platform::read_f32(rec + DaEnBossKoopa::OFFSET_UNK_10D0) * age_f
                                + (velocity[2] as f64 * delta_scale) as f32;
                            platform::write_f32(rec + DaEnBossKoopa::OFFSET_UNK_10C8, vx * inv_age);
                            platform::write_f32(rec + DaEnBossKoopa::OFFSET_UNK_10CC, vy * inv_age);
                            platform::write_f32(rec + DaEnBossKoopa::OFFSET_UNK_10D0, vz * inv_age);

                            let mut out = crate::platform::GuestLocal::new( [0f32; 3]);
                            platform::call4(
                                0x800E_7880,
                                out.as_mut_ptr() as u32,
                                model as u32,
                                platform::read_u32(rec + DaEnBossKoopa::OFFSET_UNK_10C4),
                                (rec + DaEnBossKoopa::OFFSET_UNK_10C8) as u32,
                            );
                            trail[record * 3] = out[0];
                            trail[record * 3 + 1] = out[1];
                            trail[record * 3 + 2] = out[2];
                        }
                        // observed: saturate the counter at zero.
                        let value = platform::read_i32(rec + DaEnBossKoopa::OFFSET_UNK_10C0) - trail_offset;
                        platform::write_u32(
                            rec + DaEnBossKoopa::OFFSET_UNK_10C0,
                            if value > 0 { value as u32 } else { 0 },
                        );
                    } else {
                        platform::write_u32(rec + DaEnBossKoopa::OFFSET_UNK_10C0, 0xFFFF_FFFF);
                    }
                    matched = true;
                    platform::write_u32(
                        rec + DaEnBossKoopa::OFFSET_UNK_10D4,
                        (platform::read_i32(rec + DaEnBossKoopa::OFFSET_UNK_10D4) + 1) as u32,
                    );
                    break;
                }
            }
        }

        if !matched {
            for record in 0..4 {
                let rec = actor + record * 0x140;
                if hit_count as i32 <= platform::read_i32(rec + DaEnBossKoopa::OFFSET_UNK_10C0) {
                    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
                    platform::call3(
                        0x8016_8180,
                        model as u32,
                        handles[consumed],
                        matrix.as_mut_ptr() as u32,
                    );
                    let mut mpos = crate::platform::GuestLocal::new( [0f32; 3]);
                    platform::call2(
                        0x8016_F130,
                        matrix.as_ptr() as u32,
                        mpos.as_mut_ptr() as u32,
                    );
                    let mut rot = crate::platform::GuestLocal::new( [0i16; 2]);
                    platform::call2(
                        0x8016_F050,
                        matrix.as_ptr() as u32,
                        rot.as_mut_ptr() as u32,
                    );

                    let mut velocity = crate::platform::GuestLocal::new( [
                        positions[consumed * 3] - mpos[0],
                        positions[consumed * 3 + 1] - mpos[1],
                        table_z,
                    ]);
                    let mut angle1 = crate::platform::GuestLocal::new( [-rot[1]]);
                    platform::call2(
                        0x8017_0B40,
                        velocity.as_mut_ptr() as u32,
                        angle1.as_mut_ptr() as u32,
                    );
                    let mut angle2 = crate::platform::GuestLocal::new( [-rot[0]]);
                    platform::call2(
                        0x8017_0A90,
                        velocity.as_mut_ptr() as u32,
                        angle2.as_mut_ptr() as u32,
                    );

                    let handle = handles[consumed];
                    platform::write_u32(rec + DaEnBossKoopa::OFFSET_UNK_10D4, 1);
                    platform::write_u32(rec + DaEnBossKoopa::OFFSET_UNK_10C0, count_minus_offset as u32);
                    platform::write_u32(rec + DaEnBossKoopa::OFFSET_UNK_10C4, handle);

                    platform::write_f32(
                        rec + DaEnBossKoopa::OFFSET_UNK_10C8,
                        (velocity[0] as f64 * delta_scale) as f32,
                    );
                    platform::write_f32(
                        rec + DaEnBossKoopa::OFFSET_UNK_10CC,
                        (velocity[1] as f64 * delta_scale) as f32,
                    );
                    platform::write_f32(
                        rec + DaEnBossKoopa::OFFSET_UNK_10D0,
                        (velocity[2] as f64 * delta_scale) as f32,
                    );

                    let mut out = crate::platform::GuestLocal::new( [0f32; 3]);
                    platform::call4(
                        0x800E_7880,
                        out.as_mut_ptr() as u32,
                        model as u32,
                        platform::read_u32(rec + DaEnBossKoopa::OFFSET_UNK_10C4),
                        (rec + DaEnBossKoopa::OFFSET_UNK_10C8) as u32,
                    );
                    trail[record * 3] = out[0];
                    trail[record * 3 + 1] = out[1];
                    trail[record * 3 + 2] = out[2];
                    break;
                }
            }
        }

        consumed += 1;
    }
}

/// Castle spawn/attack phase manager keyed on `+0x76C`.
///
/// Phase 0 tracks the player's side: `0x80C23B60` returns the target actor,
/// the x comparison chooses a side byte, and the handler reacts in one of
/// three ways - spawn/pulse the object at `+0x788` and send `0x80C6ED8C`,
/// decrement `+0x784` and send `0x80C6EC8C`, or flip sides and send
/// `0x80C6EC4C`. When `+0x788` is positive it counts down and selects one of
/// four reaction actions from the distance bands at `0x80C61D04..+0x10`
/// (indexed by `leading_zeros` of the side difference) - `0x80C6ECCC`,
/// `0x80C6ED0C`, `0x80C6ED4C` or `0x80C6EBCC`.
///
/// Phase 1 walks a four-slot timing table at `0x80C61410`/`0x80C61418` chosen
/// by `+0x770` and drives sub-state `+0x774`: 0 waits on `+0x70C` and sends
/// `0x80C6EE8C`/`0x80C6ECCC`, 3 sends `0x80C6EECC` and clears the sub-state,
/// 4 arms `+0x718/+0x71C` and sends `0x80C6EC0C`, 5 compares `0x80C61C94` plus
/// the slot offset against x and sends `0x80C6EF0C` or `0x80C6EECC`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c23fd0`, address `0x80C23FD0`, size 1,048 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c23fd0_FUN_80c23fd0.c`.
///
/// # Arguments
/// * `actor` - spawner/phase actor.
///
/// # Side effects
/// Per-frame phase updates, timers, side flags and action dispatches.
///
/// # Safety
/// `actor` and the target returned by `0x80C23B60` must be readable; the
/// action slot at `+0x60/+0xD4` must be valid.
///
/// # Confidence
/// medium - every branch, timer and table address is exact; the action
/// strings are opaque, the two helpers [`select_closest_side_player_80c23b60`]/[`check_boss_past_side_offset_80c243f0`] are
/// translated in wave 5, and the GQR preamble is decompiler noise.
pub unsafe fn choose_koopa_next_state_80c23fd0(actor: usize) {
    if DaEnBossKoopa::at(actor).phase() == 0 {
        let mut direction = DActor::at(actor as usize).facing() as i8 as i32 as u32;

        let target = platform::call1(crate::platform::rel(0x80C2_3B60), actor as u32) as usize;
        if target != 0 {
            if DBaseActor::at(actor as usize).pos().x() <= DBaseActor::at(target).pos().x() {
                if DBaseActor::at(actor as usize).pos().x() <= DBaseActor::at(target).pos().x() {
                    direction = 0;
                }
            } else {
                direction = 1;
            }
        }

        if direction == DActor::at(actor as usize).facing() as u32 {
            if DaEnBossKoopa::at(actor).cooldown_timer() < 1 {
                if DaEnBossKoopa::at(actor).interval_timer() < 1 {
                    DaEnBossKoopa::at(actor).set_cooldown_timer(1);
                    let created =
                        platform::call2(0x800E_77C0, crate::platform::rel(0x80C6_1D24), crate::platform::rel(0x80C6_1D28));
                    DaEnBossKoopa::at(actor).set_interval_timer(created as i32);
                    vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_ED8C));
                } else {
                    DaEnBossKoopa::at(actor).set_cooldown_timer(1);
                    DaEnBossKoopa::at(actor).set_interval_timer(((DaEnBossKoopa::at(actor).interval_timer() as u32) - 1) as i32);

                    // observed: the random float comes back in f1 (`fmr f31,f1`).
                    let now = call_f32_0(0x800B_2EF0) as f64;
                    let base = platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64;
                    let side = DActor::at(actor as usize).facing();
                    let side_function = platform::call1(crate::platform::rel(0x80C2_43F0), actor as u32) as u8;

                    let difference = (side_function as i8 as i32 as u32)
                        .wrapping_sub(side as u32);
                    let table_offset = ((difference.leading_zeros() >> 1) & 0x7FFF_FFF0) as usize;

                    let mut phase = 4i32;
                    let step0 = (base
                        + platform::read_f32(crate::platform::rel(0x80C6_1D04) + table_offset) as f64)
                        as f32 as f64;
                    if step0 <= now {
                        let step1 = (step0
                            + platform::read_f32(crate::platform::rel(0x80C6_1D08) + table_offset) as f64)
                            as f32 as f64;
                        if step1 <= now {
                            let step2 = (step1
                                + platform::read_f32(crate::platform::rel(0x80C6_1D0C) + table_offset) as f64)
                                as f32 as f64;
                            if step2 <= now {
                                let step3 = (step2
                                    + platform::read_f32(crate::platform::rel(0x80C6_1D10) + table_offset) as f64)
                                    as f32 as f64;
                                if now < step3 {
                                    phase = 3;
                                }
                            } else {
                                phase = 2;
                            }
                        } else {
                            phase = 1;
                        }
                    } else {
                        phase = 0;
                    }

                    if phase == 0 {
                        vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_ECCC));
                    } else if phase == 1 {
                        vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_ED0C));
                    } else if phase == 2 {
                        vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_ED4C));
                    } else {
                        vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_EBCC));
                    }
                }
            } else {
                DaEnBossKoopa::at(actor).set_cooldown_timer(((DaEnBossKoopa::at(actor).cooldown_timer() as u32) - 1) as i32);
                vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_EC8C));
            }
        } else {
            DaEnBossKoopa::at(actor).set_cooldown_timer(0);
            DActor::at(actor as usize).set_facing(direction as u8);
            vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_EC4C));
        }
    } else if DaEnBossKoopa::at(actor).phase() == 1 {
        let slot = DaEnBossKoopa::at(actor).slot_index() as usize * 4;
        let start = platform::read_i32(crate::platform::rel(0x80C6_1410) + slot);
        let end = platform::read_i32(crate::platform::rel(0x80C6_1418) + slot);

        let roll = if start < end {
            platform::call1(0x800B_2ED0, ((end + 1) - start) as u32) as i32
        } else {
            0
        };

        match DaEnBossKoopa::at(actor).sub_state() {
            0 => {
                if DaEnBossKoopa::at(actor).wait_timer() < 1 {
                    DaEnBossKoopa::at(actor).set_wait_timer(((start + roll) as u32) as i32);
                    vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_EE8C));
                } else {
                    DaEnBossKoopa::at(actor).set_wait_timer(((DaEnBossKoopa::at(actor).wait_timer() as u32) - 1) as i32);
                    vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_ECCC));
                }
            }
            3 => {
                DaEnBossKoopa::at(actor).set_wait_timer(((start + roll) as u32) as i32);
                vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_EECC));
                DaEnBossKoopa::at(actor).set_sub_state(0);
            }
            4 => {
                vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_EC0C));
                DaEnBossKoopa::at(actor).set_approach_active(1);
                DaEnBossKoopa::at(actor).set_approach_distance(f32::from_bits(DaEnBossKoopa::at(actor).unk_760()));
                DaEnBossKoopa::at(actor).set_slot_index(1);
                DaEnBossKoopa::at(actor).set_sub_state(3);
            }
            5 => {
                let slot_offset = DaEnBossKoopa::at(actor).slot_index() as usize * 4;
                let slot_height = platform::read_f32(actor + DaEnBossKoopa::OFFSET_SLOT_LIMITS + slot_offset);
                if platform::read_f32(crate::platform::rel(0x80C6_1C94)) + slot_height
                    <= DBaseActor::at(actor as usize).pos().x()
                {
                    vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_EF0C));
                    DaEnBossKoopa::at(actor).set_sub_state(6);
                } else {
                    DaEnBossKoopa::at(actor).set_approach_active(1);
                    DaEnBossKoopa::at(actor).set_approach_distance(f32::from_bits(slot_height.to_bits()));
                    vcall2(actor + DaEnBossKoopa::OFFSET_VPTR, 0xD4, actor as u32, crate::platform::rel(0x80C6_EECC));
                }
            }
            _ => {}
        }
    }
}

/// Computes the vertical aim angle for the castle spawn manager and clamps the
/// stored heading.
///
/// The actor either uses a cached target position (`+0x746` flag, `+0x748..`)
/// or reads a live base position through `0x8006CED0`. The angle between the
/// target and the actor's own position (`0x801611C0`) becomes the heading step,
/// optionally corrected by the two model axes `0x80168180(..., 0x15/0x16, ...)`
/// and their dot product. The result is clamped by [`step_heading_toward_target_80c12790`] and blended
/// by [`blend_headings_80c23940`] into `+0x744`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c23680`, address `0x80C23680`, size 692 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c23680_FUN_80c23680.c`.
///
/// # Arguments
/// * `actor` - actor with the cached target flag at `+0x746`, the cached target
///   at `+0x748..`, the model at `+0x604`, the side byte at `+0x348` and the
///   heading at `+0x744`.
///
/// # Side effects
/// May write a corrected `+0x744` in the matrix branch, then always writes the
/// clamped/blended heading back to `+0x744`.
///
/// # Safety
/// The model and the target object must be valid; `0x8006CED0` is called with
/// one argument in the export (see the note in the body).
///
/// # Confidence
/// medium - the branch structure, constants and call sequence are exact; one
/// `0x8006CED0` call, the matrix-axis meaning and the one-argument
/// `0x802E8608` prototype are inferred.
pub unsafe fn compute_aim_angle_80c23680(actor: usize) {
    let mut have_target = false;
    let mut aim = crate::platform::GuestLocal::new( [0f32; 3]);

    if DaEnBossKoopa::at(actor).has_cached_target() == 0 {
        if DaEnBossKoopa::at(actor).target_actor() != 0 {
            // observed: the export passes only the output pointer here.
            platform::call2(0x8006_CED0, aim.as_mut_ptr() as u32, DaEnBossKoopa::at(actor).target_actor() as u32);
            have_target = true;
        }
    } else {
        aim[0] = DaEnBossKoopa::at(actor).cached_target_x();
        have_target = true;
        aim[1] = DaEnBossKoopa::at(actor).cached_target_y();
        aim[2] = f32::from_bits(DaEnBossKoopa::at(actor).cached_target_z());
    }

    let mut step = crate::platform::GuestLocal::<i16>::new( 0i16);
    let mut anchor = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call4(
        0x800E_7880,
        anchor.as_mut_ptr() as u32,
        (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
        platform::read_u32(crate::platform::rel(0x80C6_13F8)),
        0x8037_7DC8,
    );

    let side = DActor::at(actor as usize).facing();
    if have_target
        && ((aim[0] < anchor[0] && side == 1) || (anchor[0] <= aim[0] && side == 0))
    {
        *step = call_i16_ff(
            0x8016_11C0,
            (aim[1] - anchor[1]) as f64,
            (aim[0] - anchor[0]).abs() as f64,
        );
    }

    *step = if *step < 0x1001 {
        if -0x1001 < *step {
            *step
        } else {
            -0x1000
        }
    } else {
        0x1000
    };

    if have_target && platform::read_u8(crate::platform::rel(0x80C6_1408)) != 0 {
        let mut axes15 = crate::platform::GuestLocal::new( [0f32; 12]);
        platform::call3(
            0x8016_8180,
            (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
            0x15,
            axes15.as_mut_ptr() as u32,
        );
        let mut dir15 = crate::platform::GuestLocal::new( [axes15[0], axes15[4], axes15[8]]);
        platform::call1(0x8017_0980, dir15.as_mut_ptr() as u32);

        let mut axes16 = crate::platform::GuestLocal::new( [0f32; 12]);
        platform::call3(
            0x8016_8180,
            (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
            0x16,
            axes16.as_mut_ptr() as u32,
        );
        let mut dir16 = crate::platform::GuestLocal::new( [axes16[0], axes16[4], axes16[8]]);
        platform::call1(0x8017_0980, dir16.as_mut_ptr() as u32);

        let dot = (dir15[0] * dir16[0] + dir15[1] * dir16[1] + dir15[2] * dir16[2])
            as f64;
        let mut value = platform::read_f32(crate::platform::rel(0x80C5_7D00)) as f64;
        if dot <= value {
            value = dot;
            if dot < platform::read_f32(crate::platform::rel(0x80C5_7D4C)) as f64 {
                value = platform::read_f32(crate::platform::rel(0x80C5_7D4C)) as f64;
            }
        }
        let clamped = call_f64_ret(0x802E_8608, value) as f32 as f64;
        let angle = platform::in_frame(0x8016_1120u32, || convert_angle_to_s16_80161120(clamped));
        let correction_limit = read_i16(crate::platform::rel(0x80C6_1404));
        let remainder = (0x4000i32 - angle as i32) as i16;
        if remainder < correction_limit {
            let delta = correction_limit - remainder;
            DaEnBossKoopa::at(actor).set_heading(DaEnBossKoopa::at(actor).heading().wrapping_add(delta as i16));
            *step = step.wrapping_add(delta);
        }
    }

    let limited = step_heading_toward_target_80c12790(
        actor + DaEnBossKoopa::OFFSET_HEADING,
        ((step.as_ptr() as *const i16)) as usize,
        // observed 0x80C238FC: `lha r5,0x24(r30)` - a signed halfword (0x0400).
        read_i16(crate::platform::rel(0x80C6_13FC)) as i32,
    ) as i16;
    *step = limited;

    let blended = blend_headings_80c23940(
        platform::read_f32(crate::platform::rel(0x80C6_1400)) as f64,
        actor + DaEnBossKoopa::OFFSET_HEADING,
        ((step.as_ptr() as *const i16)) as usize,
    );
    DaEnBossKoopa::at(actor).set_heading(blended as i16);
}

/// Blends two signed 16-bit headings by a `0..1` fraction.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c23940`, address `0x80C23940`, size 128 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c23940_FUN_80c23940.c`.
///
/// # Arguments
/// * `t` - blend fraction; values at or below `0x80C57CE8` select the current
///   heading, values at or above `0x80C57D00` select the target.
/// * `current` - address of the current `i16`.
/// * `target` - address of the target `i16`.
///
/// # Returns
/// The interpolated heading as `i32`.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// Both addresses must be readable 16-bit values.
///
/// # Confidence
/// high - the shape conversions and the two threshold comparisons are literal.
pub unsafe fn blend_headings_80c23940(t: f64, current: usize, target: usize) -> i32 {
    let current_value = read_i16(current);
    let target_value = read_i16(target);
    if platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64 <= t {
        if t <= platform::read_f32(crate::platform::rel(0x80C5_7D00)) as f64 {
            let delta = (target_value as i32 - current_value as i32) as u32;
            let fraction =
                int_to_double(delta, read_f64(crate::platform::rel(0x80C5_7CF8))) as f32;
            // observed: `fmuls` (rounded to single) before `fctiwz`.
            let product = ((t * fraction as f64) as f32) as i32;
            return current_value.wrapping_add(product as i16) as i32;
        }
        return target_value as i32;
    }
    current_value as i32
}

/// Side-aware aim step for the secondary turret heading at `+0x754`.
///
/// The actor compares its own facing (`0x800E7880` on the `0x80C61D88` axis)
/// against a target object at `+0x780` and, when the target is on the
/// appropriate side, derives the angle with `0x801611C0`. The step is clamped
/// to `+-0x2000` and applied through [`step_heading_toward_target_80c12790`].
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c239c0`, address `0x80C239C0`, size 412 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c239c0_FUN_80c239c0.c`.
///
/// # Arguments
/// * `actor` - actor with the model at `+0x604`, target pointer at `+0x780`,
///   side byte at `+0x348` and heading at `+0x754`.
///
/// # Side effects
/// Writes the limited heading back to `+0x754`.
///
/// # Safety
/// The target object and model must be valid.
///
/// # Confidence
/// medium - branches and stores are exact; the first `0x8006CED0` call is
/// printed with one argument, and the `0x80C61D88` axis role is inferred.
pub unsafe fn step_secondary_aim_heading_80c239c0(actor: usize) {
    let mut step = crate::platform::GuestLocal::<i16>::new( 0i16);
    let mut anchor = crate::platform::GuestLocal::new( [0f32; 6]);
    platform::call4(
        0x800E_7880,
        anchor.as_mut_ptr() as u32,
        (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
        platform::read_u32(crate::platform::rel(0x80C6_13F8)),
        0x8037_7DC8,
    );
    let mut facing = crate::platform::GuestLocal::new( [0f32; 3]);
    platform::call4(
        0x800E_7880,
        facing.as_mut_ptr() as u32,
        (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
        platform::read_u32(crate::platform::rel(0x80C6_1D88)),
        crate::platform::rel(0x80C6_1D8C),
    );

    let mut use_target = false;
    if DaEnBossKoopa::at(actor).tracked_target() != 0 {
        let target = DaEnBossKoopa::at(actor).tracked_target() as u32;
        let mut same_side = true;
        let mut crossed = false;

        let mut probe = crate::platform::GuestLocal::new( [0f32; 3]);
        // observed: the export passes only the output pointer here.
        platform::call2(0x8006_CED0, probe.as_mut_ptr() as u32, target);
        if probe[0] < anchor[0] && DActor::at(actor as usize).facing() == 1 {
            crossed = true;
        }
        if !crossed {
            let mut probe_target = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call2(0x8006_CED0, probe_target.as_mut_ptr() as u32, target);
            if anchor[0] <= probe_target[0] && DActor::at(actor as usize).facing() == 0 {
                crossed = true;
            }
            if !crossed {
                same_side = false;
            }
        }
        if same_side {
            use_target = true;
        }
    }

    if use_target {
        let target = DaEnBossKoopa::at(actor).tracked_target() as u32;
        let mut self_pos = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call2(0x8006_CED0, self_pos.as_mut_ptr() as u32, target);
        let mut other_pos = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call2(0x8006_CED0, other_pos.as_mut_ptr() as u32, target);
        *step = call_i16_ff(
            0x8016_11C0,
            (self_pos[1] - facing[1]) as f64,
            (other_pos[0] - facing[0]).abs() as f64,
        );
    }

    *step = if *step < 0x2001 {
        if -0x2001 < *step {
            *step
        } else {
            -0x2000
        }
    } else {
        0x2000
    };

    let limited = step_heading_toward_target_80c12790(
        actor + DaEnBossKoopa::OFFSET_TRACKING_HEADING,
        ((step.as_ptr() as *const i16)) as usize,
        // observed 0x80C23B2C: `lha r5,0x9c0(r4)` - a signed halfword (0x0400).
        read_i16(crate::platform::rel(0x80C6_1D98)) as i32,
    );
    DaEnBossKoopa::at(actor).set_tracking_heading(limited as u16);
}

/// Selects the closest active player on the correct side of the castle boss.
///
/// Four player ports are tested through the mask at `0x80429CA8`. The x
/// distance to the boss selects a candidate; `+0x76C` switches between the two
/// selection rules in the export (the otherwise constant comparison words
/// `0x80C57CE8` are reproduced literally).
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c23b60`, address `0x80C23B60`, size 368 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c23b60_FUN_80c23b60.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the manager
///   from the incoming `r3` (`mr r27,r3`) and returns `best` (`mr r3,r29`).
///
/// # Arguments
/// * `actor` - the boss object; the incoming `r3`.
/// * players come from `0x8005F900(port)`.
///
/// # Returns
/// The selected player pointer, or `0`.
///
/// # Side effects
/// Reads the four player slots and republishes the selected pointer.
///
/// # Safety
/// The manager, the player objects and the selection sink must be valid.
///
/// # Confidence
/// medium - the loop, mask and comparisons are exact; the boss/player roles
/// are inferred from the castle spawn manager's use of the result.
pub unsafe fn select_closest_side_player_80c23b60(actor: usize) -> u32 {
    let fixed = platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64;
    let mut best: usize = 0;
    let mut best_delta = fixed;

    let mut port: u32 = 0;
    while (port as i32) < 4 {
        if platform::read_u8(0x8042_9CA8) as u32 & ((1u64 << ((port & 0xFF) & 63)) as u32) != 0 {
            let other = platform::call1(0x8005_F900, port) as usize;
            let delta = (DBaseActor::at(other).pos().x()
                - DBaseActor::at(actor).pos().x()) as f64;
            if DaEnBossKoopa::at(actor).phase() == 0 {
                // observed 0x80C23C18..0x80C23C34: f29/f30 are `fmr` copies of f28
                // (0x80C23BB4/BC/C0/C4), so this path is only reached with
                // delta < fixed and always branches to 0x80C23C38; the
                // "delta >= fixed && best_delta >= fixed" store does not exist.
                if best == 0
                    || (fixed <= delta && best_delta < fixed)
                    || (delta < fixed && best_delta < fixed && delta < best_delta)
                {
                    best = other;
                    best_delta = delta;
                }
            } else if fixed <= delta && (best == 0 || delta < best_delta) {
                best = other;
                best_delta = delta;
            }
        }
        port += 1;
    }
    best as u32
}

/// Predicate: is the boss's x position past the side offset of its current
/// facing?
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c243f0`, address `0x80C243F0`, size 148 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c243f0_FUN_80c243f0.c`.
///
/// # Arguments
/// * `actor` - castle boss with the phase word at `+0x76C`, facing at `+0x348`
///   and x at `+0xAC`.
///
/// # Returns
/// `1` when phase is 0 and `side_offset + 0x800B30C0() <= x`, else `0`.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// `actor` must be a valid boss object.
///
/// # Confidence
/// high - both offsets, the side selection and the comparison are literal.
pub unsafe fn check_boss_past_side_offset_80c243f0(actor: usize) -> u32 {
    if DaEnBossKoopa::at(actor).phase() == 0 {
        let base = if DActor::at(actor).facing() == 1 {
            platform::read_f32(crate::platform::rel(0x80C6_1B7C))
        } else {
            platform::read_f32(crate::platform::rel(0x80C6_1B80))
        };
        let offset = call_f32_0(0x800B_30C0);
        if base + offset <= DBaseActor::at(actor).pos().x() {
            1
        } else {
            0
        }
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// Koopa shout/death and Mr. electric-shock handlers
// (0x80C24730..0x80C31520)
// ---------------------------------------------------------------------------

/// Frame-driven shout attack for the Koopa family.
///
/// While `+0x778` is zero the handler updates the model, ticks the secondary
/// animation at `+0x6A8`, and compares the current clip frame from
/// `0x80168080` against `0x80C61D2C`/`0x80C61D30`. On the first threshold it
/// spawns `Wm_ko_shout` (`0x80C611B0`) through the effect object at `+0xE80`
/// (slot `+0xA0`) with the position triple selected by `+0x76C` from
/// `0x80C61D38..0x80C61D40`, plays clip `0x4F9` or `0x500`, and on the second
/// threshold emits the slot-`+0xB0` variant. The finished clip returns to the
/// castle phase manager [`choose_koopa_next_state_80c23fd0`].
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c24730`, address `0x80C24730`, size 608 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c24730_FUN_80c24730.c`.
///
/// # Arguments
/// * `actor` - Koopa boss with the phase audio object at `0x8042A008`.
///
/// # Side effects
/// Per-frame model/animation updates, effect spawns, clip changes, sound
/// calls `0x800D8960`/`0x800D8A80`, and a call to [`choose_koopa_next_state_80c23fd0`].
///
/// # Safety
/// The actor, its model `+0x604`, animation `+0x644`, effect object `+0xE80`
/// and the audio object read from `0x8042A008` must be valid.
///
/// # Confidence
/// high - every branch, table index, effect name and store is literal.
pub unsafe fn da_en_boss_koopa_execute_state_roar(actor: usize) {
    if DaEnBossKoopa::at(actor).death_state_778() != 0 {
        return;
    }

    vcall0(actor + DaEnBossKoopa::OFFSET_MODEL, 0x1C);
    vcall1(actor + DaEnBossKoopa::OFFSET_UNK_6A8, 0x14, (actor + DaEnBossKoopa::OFFSET_UNK_6A8) as u32);

    let first_threshold = platform::read_i32(crate::platform::rel(0x80C6_1D2C));
    let clip_value = call_f32_1(0x8016_8080, (actor + DaEnBossKoopa::OFFSET_ANIM) as u32) as f64 as i32;

    if first_threshold == clip_value {
        if DaEnBossKoopa::at(actor).phase() == 0 {
            platform::call4(
                0x800D_8960,
                platform::read_u32(0x8042_A008),
                7,
                1,
                0,
            );
        }

        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
        platform::call4(
            0x800E_7880,
            position.as_mut_ptr() as u32,
            (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
            0x31,
            crate::platform::rel(0x80C6_1D50),
        );

        let phase = DaEnBossKoopa::at(actor).phase() as usize;
        let effect_offset = crate::platform::GuestLocal::new( [
            platform::read_f32(crate::platform::rel(0x80C6_1D38) + phase * 12),
            platform::read_f32(crate::platform::rel(0x80C6_1D3C) + phase * 12),
            platform::read_f32(crate::platform::rel(0x80C6_1D40) + phase * 12),
        ]);
        vcall6(
            actor + DaEnBossKoopa::OFFSET_EFFECT,
            0xA0,
            (actor + DaEnBossKoopa::OFFSET_EFFECT) as u32,
            crate::platform::rel(0x80C6_11B0), // s_Wm_ko_shout
            0,
            position.as_mut_ptr() as u32,
            0,
            effect_offset.as_ptr() as u32,
        );

        if phase == 0 {
            vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x4F9, 0);
        } else if phase == 1 {
            vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x500, 0);
        }
    }

    let second_threshold = platform::read_i32(crate::platform::rel(0x80C6_1D30));
    let clip_value = call_f32_1(0x8016_8080, (actor + DaEnBossKoopa::OFFSET_ANIM) as u32) as f64 as i32;
    if second_threshold == clip_value {
        platform::call1(0x800D_8A80, platform::read_u32(0x8042_A008));
    }

    let clip_value = call_f32_1(0x8016_8080, (actor + DaEnBossKoopa::OFFSET_ANIM) as u32) as f64 as i32;
    if first_threshold <= clip_value {
        let clip_value = call_f32_1(0x8016_8080, (actor + DaEnBossKoopa::OFFSET_ANIM) as u32) as f64 as i32;
        if clip_value <= second_threshold {
            let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call4(
                0x800E_7880,
                position.as_mut_ptr() as u32,
                (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
                0x31,
                crate::platform::rel(0x80C6_1D50),
            );

            let phase = DaEnBossKoopa::at(actor).phase() as usize;
            let effect_offset = crate::platform::GuestLocal::new( [
                platform::read_f32(crate::platform::rel(0x80C6_1D38) + phase * 12),
                platform::read_f32(crate::platform::rel(0x80C6_1D3C) + phase * 12),
                platform::read_f32(crate::platform::rel(0x80C6_1D40) + phase * 12),
            ]);
            vcall4(
                actor + DaEnBossKoopa::OFFSET_EFFECT,
                0xB0,
                (actor + DaEnBossKoopa::OFFSET_EFFECT) as u32,
                position.as_mut_ptr() as u32,
                0,
                effect_offset.as_ptr() as u32,
            );
        }
    }

    if platform::call1(0x8016_9020, (actor + DaEnBossKoopa::OFFSET_ANIM) as u32) != 0 {
        platform::call1(0x800D_8A80, platform::read_u32(0x8042_A008));
        platform::in_frame(crate::platform::rel(0x80C2_3FD0u32), || choose_koopa_next_state_80c23fd0(actor));
    }
}

/// Four-state Koopa death sequence.
///
/// State 0 waits for the clip query `0x801690E0` to succeed, then binds
/// `kp_death2` (`0x80C611C8`) and resets the motion/phase fields. State 1 runs
/// the per-frame physics and advances when `0x80064F50` reports state 2 or the
/// actor falls below the scene floor. State 2 waits `0x80C61D7C` frames, plays
/// clip `0x5D3` and emits sound `0x15`. State 3 spawns `Wm_ko_downsmoke`
/// (`0x80C611D8`) once at `0x80C61D80` and advances at `0x80C61D84`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c24c00`, address `0x80C24C00`, size 652 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c24c00_FUN_80c24c00.c`.
///
/// # Arguments
/// * `actor` - Koopa boss with state word `+0x778` and timer `+0x710`.
///
/// # Side effects
/// Animation binds, sound/effect calls, physics updates and per-state stores.
///
/// # Safety
/// The actor, model `+0x604`, animations `+0x644` and the scene pointer read
/// from `0x80429E00` must be valid.
///
/// # Confidence
/// medium - every branch and store is exact; the export's paired-single GQR
/// preamble is decompiler bookkeeping and is not translated, and the scene
/// field roles are inferred from the wave-4 usage.
pub unsafe fn da_en_boss_koopa_execute_state_fall(actor: usize) {
    // unknown: the export begins and ends with `unaff_GQR0`/`ldexpf` register
    // spill noise from paired-single code; it has no memory effect.

    let state = DaEnBossKoopa::at(actor).death_state_778();
    if state == 0 {
        vcall0(actor + DaEnBossKoopa::OFFSET_MODEL, 0x1C);
        if call_f64_1(
            0x8016_90E0,
            platform::read_f32(crate::platform::rel(0x80C6_1D74)) as f64,
            (actor + DaEnBossKoopa::OFFSET_ANIM) as u32,
        ) != 0
        {
            let mut clip = crate::platform::GuestLocal::new(
                [platform::call2(0x8023_A0B0, (actor + DaEnBossKoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_11C8))]);
            call_ff_uuuu(
                0x800E_7970,
                platform::read_f32(crate::platform::rel(0x80C6_1D78)) as f64,
                platform::read_f32(crate::platform::rel(0x80C6_13F0)) as f64,
                (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
                (actor + DaEnBossKoopa::OFFSET_ANIM) as u32,
                clip.as_mut_ptr() as u32,
                1,
            );

            DaEnBossKoopa::at(actor).set_target_actor(0);
            DaEnBossKoopa::at(actor).set_tracked_target(0);
            DaEnBossKoopa::at(actor).set_has_cached_target(0);
            DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7CE8))));
            DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7CE8))));
            DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7CE8))));
            vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x5D2, 0);
            vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x4FA, 0);
            DaEnBossKoopa::at(actor).set_frame_timer(0xFFFF_FFFFu32 as i32);
            DaEnBossKoopa::at(actor).set_death_state_778(1);
        }
    } else if state == 1 {
        vcall0(actor + DaEnBossKoopa::OFFSET_MODEL, 0x1C);
        platform::call1(0x8006_CDE0, actor as u32);
        platform::call1(0x8009_55F0, actor as u32);

        let scene = platform::read_u32(0x8042_9E00) as usize;
        let floor = RecGlobal80429e00::at(scene).unk_3c() as f64;
        let margin = RecGlobal80429e00::at(scene).unk_44() as f64;

        if platform::call2(0x8006_4F50, actor as u32, 2) != 0
            || DBaseActor::at(actor).pos().y() + DActor::at(actor).visible_size().y()
                < (floor - margin) as f32
        {
            DaEnBossKoopa::at(actor).set_death_state_778(2);
        }
    } else if state == 2 {
        if platform::read_i32(crate::platform::rel(0x80C6_1D7C)) <= DaEnBossKoopa::at(actor).frame_timer() {
            platform::call5(
                0x800D_8C60,
                platform::read_u32(0x8042_A008),
                0x15,
                3,
                0,
                0,
            );
            vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x5D3, 0);
            DaEnBossKoopa::at(actor).set_frame_timer(0xFFFF_FFFFu32 as i32);
            DaEnBossKoopa::at(actor).set_death_state_778(3);
        }
    } else if state == 3 {
        if DaEnBossKoopa::at(actor).frame_timer() == platform::read_i32(crate::platform::rel(0x80C6_1D80)) {
            let scene = platform::read_u32(0x8042_9E00) as usize;
            let position = crate::platform::GuestLocal::new( [
                DBaseActor::at(actor).pos().x(),
                RecGlobal80429e00::at(scene).unk_3c() - RecGlobal80429e00::at(scene).unk_40(),
                platform::read_f32(crate::platform::rel(0x80C5_7D54)),
            ]);
            platform::call5(
                0x8016_C890,
                crate::platform::rel(0x80C6_11D8), // s_Wm_ko_downsmoke
                0,
                position.as_ptr() as u32,
                0,
                0,
            );
        }
        if platform::read_i32(crate::platform::rel(0x80C6_1D84)) <= DaEnBossKoopa::at(actor).frame_timer() {
            DaEnBossKoopa::at(actor).set_death_state_778(4);
        }
    }
}

// ---------------------------------------------------------------------------
// Castle aim/fire scripts and phase dispatcher
// (0x80C21FE0..0x80C27860)
// ---------------------------------------------------------------------------

/// Per-frame castle-boss phase dispatcher.
///
/// Phase 0 copies the ten entry positions from `0x80C61480` (three words
/// apart) into the sub-objects at `+0xF94` (stride 0xA4), storing only the
/// x/y offsets from the actor. Phase 1 ticks the auxiliary objects at `+0x6D4`
/// and `+0x67C`, runs [`run_spawn_trail_manager_80c22ca0`], selects a target with [`select_player_max_x_offset_80c23cd0`], and
/// clamps the approach distance at `+0x71C` against
/// `0x80C61C1C`/`0x80C61C2C`. Every phase then runs class slot `+0x390`, both
/// aim solvers [`compute_aim_angle_80c23680`]/[`step_secondary_aim_heading_80c239c0`], increments the frame counter
/// `+0x710`, and increments the `0x80C617F8` per-slot counters at `+0xF98`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c21fe0`, address `0x80C21FE0`, size 760 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c21fe0_FUN_80c21fe0.c`.
/// - Removed: the modelled `_savegpr_26` prologue call (`0x802DCD70`) and the
///   `_restgpr_26` epilogue call (`0x802DCDBC`); the image reads the boss from
///   the incoming `r3` (`mr r31,r3`) and the tail `li r3,1` is the return.
///
/// # Arguments
/// * `actor` - the boss manager; the incoming `r3`.
///
/// # Side effects
/// Sub-object position writes, auxiliary updates, target tracking, both aim
/// solvers, per-slot counter increments, and the tail returns `1`.
///
/// # Safety
/// The manager, its `+0xF94` array and the selected target must be valid.
///
/// # Confidence
/// medium - all stores and branches are exact; the export unrolls the final
/// counter loop by eight (the Rust loop is store-for-store equivalent), and
/// the missing `0x8006CED0` argument is not used here.
pub unsafe fn dispatch_boss_phase_80c21fe0(actor: usize) -> u32 {
    vcall1(actor + DActorMultiState::OFFSET_STATE_MGR, 0x10, (actor + DActorMultiState::OFFSET_STATE_MGR) as u32);

    let entry_count = platform::read_i32(crate::platform::rel(0x80C6_147C));
    if DaEnBossKoopa::at(actor).phase() == 0 {
        let mut index = 0i32;
        let mut offset = 0usize;
        while index < entry_count {
            let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call4(
                0x800E_7880,
                position.as_mut_ptr() as u32,
                (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
                platform::read_u32(crate::platform::rel(0x80C6_1480) + index as usize * 12),
                0x8037_7DC8,
            );

            let sub = DaEnBossKoopa::at(actor).sub_object_array() as usize + offset;
            Rec80c21fe0Sub::at(sub).set_unk_1c(position[0] - DBaseActor::at(actor).pos().x());
            Rec80c21fe0Sub::at(sub).set_unk_20(position[1] - DBaseActor::at(actor).pos().y());

            index += 1;
            offset += 0xA4;
        }
    }

    if DaEnBossKoopa::at(actor).phase() == 1 {
        vcall1(actor + DaEnBossKoopa::OFFSET_UNK_6D4, 0x14, (actor + DaEnBossKoopa::OFFSET_UNK_6D4) as u32);
        vcall1(actor + DaEnBossKoopa::OFFSET_UNK_67C, 0x14, (actor + DaEnBossKoopa::OFFSET_UNK_67C) as u32);
        platform::in_frame(crate::platform::rel(0x80C2_2CA0u32), || run_spawn_trail_manager_80c22ca0(actor));

        let target = platform::in_frame(crate::platform::rel(0x80C2_3CD0u32), || select_player_max_x_offset_80c23cd0(actor)) as usize;
        if target != 0 {
            let slot = DaEnBossKoopa::at(actor).slot_index() as usize * 4;
            let mut limit = platform::read_f32(actor + slot + 0x758);
            let target_x = DBaseActor::at(target).pos().x();
            let candidate = target_x + platform::read_f32(crate::platform::rel(0x80C6_1C2C) + slot);
            if candidate <= limit {
                limit = candidate;
            }

            if DaEnBossKoopa::at(actor).approach_active() == 0 {
                if platform::read_f32(crate::platform::rel(0x80C6_1C1C) + slot)
                    < target_x - DBaseActor::at(actor).pos().x()
                    && DaEnBossKoopa::at(actor).sub_state() != 4
                    && DaEnBossKoopa::at(actor).sub_state() != 5
                {
                    DaEnBossKoopa::at(actor).set_approach_distance(limit);
                    DaEnBossKoopa::at(actor).set_approach_active(1);
                    DaEnBossKoopa::at(actor).set_sub_state(3);
                }
            } else {
                let current = DaEnBossKoopa::at(actor).approach_distance();
                DaEnBossKoopa::at(actor).set_approach_distance(if current < limit { limit } else { current });
            }
        }
    }

    vcall1(actor + DaEnBossKoopa::OFFSET_VPTR, 0x390, actor as u32);
    platform::in_frame(crate::platform::rel(0x80C2_3680u32), || compute_aim_angle_80c23680(actor));
    platform::in_frame(crate::platform::rel(0x80C2_39C0u32), || step_secondary_aim_heading_80c239c0(actor));

    DaEnBossKoopa::at(actor).set_frame_timer(((DaEnBossKoopa::at(actor).frame_timer() as u32) + 1) as i32);

    // observed: the export unrolls this by eight and then runs the remainder;
    // the ascending word writes are identical.
    let counter_count = platform::read_i32(crate::platform::rel(0x80C6_17F8));
    let mut index = 0i32;
    while index < counter_count {
        let address = actor + DaEnBossKoopa::OFFSET_SLOT_COUNTERS + index as usize * 4;
        platform::write_u32(address, platform::read_u32(address) + 1);
        index += 1;
    }

    1
}

/// Castle aim-and-fire script driven by the frame counter `+0x710`.
///
/// At `0x80C6140C` the script selects a target with [`select_closest_side_player_80c23b60`], samples
/// the position through `0x800E7880`, computes the aim angle with
/// `0x801611C0` when a target exists, clamps the angle through the two heading
/// windows `0x80C6134E..0x80C6135C` with [`select_heading_bound_80c27400`], and sends the result
/// through [`spawn_actor_105_80c228a0`]/`0x806BAEB0`. It caches the target position at
/// `+0x748..+0x750`; a finished clip returns to [`choose_koopa_next_state_80c23fd0`].
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c27230`, address `0x80C27230`, size 456 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c27230_FUN_80c27230.c`.
///
/// # Arguments
/// * `actor` - castle boss with frame counter `+0x710` and target `+0x77C`.
///
/// # Side effects
/// Target writes, heading writes, a position-cache copy and phase-manager
/// dispatch.
///
/// # Safety
/// The actor, the target and the aim helpers must be valid. `0x8006CED0` is
/// exported without its target argument; the cached target at `+0x77C` is
/// supplied, following the wave-5 aim-solver convention.
///
/// # Confidence
/// medium - the angle math and stores are exact; the missing `0x8006CED0`
/// argument is inferred and [`spawn_actor_105_80c228a0`] was recovered from the raw REL.
pub unsafe fn da_en_boss_koopa_execute_state_fire(actor: usize) {
    vcall1(actor + DaEnBossKoopa::OFFSET_MODEL, 0x1C, (actor + DaEnBossKoopa::OFFSET_MODEL) as u32);

    let fire_frame = platform::read_i32(crate::platform::rel(0x80C6_140C));
    if DaEnBossKoopa::at(actor).frame_timer() <= fire_frame {
        // The export prints `FUN_80c23b60(param_1)` and consumes its `r3`.
        // Its own export is `void`, so the return is recovered here exactly as
        // the wave-5 phase manager did. The function is [`select_closest_side_player_80c23b60`].
        let target = platform::call1(crate::platform::rel(0x80C2_3B60), actor as u32);
        DaEnBossKoopa::at(actor).set_target_actor(target as i32);
        DaEnBossKoopa::at(actor).set_tracked_target(target as i32);
        DaEnBossKoopa::at(actor).set_has_cached_target(0);
    }

    if DaEnBossKoopa::at(actor).frame_timer() == fire_frame {
        // `addi r3,r1,0x24` (filled by 0x800E7880), then `addi r4,r1,0x24`:
        // 0x80C228A0 hands it to 0x80064610, which keeps this slot's address
        // in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame_unwritten(0x24, [0f32; 3]);
        platform::call4(
            0x800E_7880,
            position.as_mut_ptr() as u32,
            (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
            platform::read_u32(crate::platform::rel(0x80C6_1428)),
            crate::platform::rel(0x80C6_142C),
        );

        let facing = DActor::at(actor).facing();
        let zeros = (facing as u32).leading_zeros();
        let mut heading = crate::platform::GuestLocal::new( ((!(-(((zeros >> 5) & 1) as i32))) as u16) & 0x8000);

        let target = (DaEnBossKoopa::at(actor).target_actor() as u32) as usize;
        if target != 0 {
            let mut target_position = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call2(
                0x8006_CED0,
                target_position.as_mut_ptr() as u32,
                target as u32,
            );
            *heading = call_i16_ff(
                0x8016_11C0,
                (target_position[1] - position[1]) as f64,
                (target_position[0] - position[0]) as f64,
            ) as u16;
        }

        if facing == 0 {
            *heading = select_heading_bound_80c27400(
                ((heading.as_ptr() as *const u16)) as usize,
                crate::platform::rel(0x80C6_134E),
                crate::platform::rel(0x80C6_1350),
            ) as u16;
            *heading = select_heading_bound_80c27400(
                ((heading.as_ptr() as *const u16)) as usize,
                crate::platform::rel(0x80C6_1352),
                crate::platform::rel(0x80C6_1354),
            ) as u16;
        } else {
            *heading = select_heading_bound_80c27400(
                ((heading.as_ptr() as *const u16)) as usize,
                crate::platform::rel(0x80C6_1356),
                crate::platform::rel(0x80C6_1358),
            ) as u16;
            *heading = select_heading_bound_80c27400(
                ((heading.as_ptr() as *const u16)) as usize,
                crate::platform::rel(0x80C6_135A),
                crate::platform::rel(0x80C6_135C),
            ) as u16;
        }

        // observed: FUN_80c228a0(param_1, &local_1c) - the position sampled
        // above is the second argument; its handle feeds the heading call.
        let handle = spawn_actor_105_80c228a0(actor, position.as_mut_ptr() as usize);
        platform::call2(crate::platform::rel(0x806B_AEB0), handle, *heading as i16 as i32 as u32);

        if target != 0 {
            DaEnBossKoopa::at(actor).set_has_cached_target(1);
            let mut target_position = crate::platform::GuestLocal::new( [0f32; 3]);
            platform::call2(
                0x8006_CED0,
                target_position.as_mut_ptr() as u32,
                target as u32,
            );
            DaEnBossKoopa::at(actor).set_cached_target_x(f32::from_bits(target_position[0].to_bits()));
            DaEnBossKoopa::at(actor).set_cached_target_y(f32::from_bits(target_position[1].to_bits()));
            DaEnBossKoopa::at(actor).set_cached_target_z(target_position[2].to_bits());
        }
    }

    if platform::call1(0x8016_9020, (actor + DaEnBossKoopa::OFFSET_ANIM) as u32) != 0 {
        DaEnBossKoopa::at(actor).set_has_cached_target(0);
        platform::in_frame(crate::platform::rel(0x80C2_3FD0u32), || choose_koopa_next_state_80c23fd0(actor));
    }
}

/// Castle multi-step aim script driven by the index `+0x714`.
///
/// For each entry of the table at `0x80C6143C`/`0x80C61450` it samples the
/// actor position, combines the facing table at `0x8042C1A0` with the
/// per-entry angle step, and sends the result through
/// [`spawn_actor_105_80c228a0`]/`0x806BAEB0`. The index advances once per matching frame
/// `0x80C61438`; a finished clip returns to [`choose_koopa_next_state_80c23fd0`].
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c27860`, address `0x80C27860`, size 272 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c27860_FUN_80c27860.c`.
///
/// # Arguments
/// * `actor` - castle boss with step index `+0x714` and frame counter `+0x710`.
///
/// # Side effects
/// Position sampling, heading emission and index advancement.
///
/// # Safety
/// The actor and the aim helpers must be valid.
///
/// # Confidence
/// medium - branches and stores are exact; [`spawn_actor_105_80c228a0`] was recovered from
/// the raw REL and its arguments are taken from the call site.
pub unsafe fn da_en_boss_koopa_execute_state_burst(actor: usize) {
    vcall1(actor + DaEnBossKoopa::OFFSET_MODEL, 0x1C, (actor + DaEnBossKoopa::OFFSET_MODEL) as u32);

    let index = DaEnBossKoopa::at(actor).shot_index() as usize;
    if (index as i32) < platform::read_i32(crate::platform::rel(0x80C6_1438))
        && DaEnBossKoopa::at(actor).frame_timer() == platform::read_i32(crate::platform::rel(0x80C6_143C) + index * 4)
    {
        // `addi r3,r1,8` (filled by 0x800E7880), then `addi r4,r1,8`: 0x80C228A0
        // hands it to 0x80064610, which keeps this slot's address in `0x80429D98`.
        let mut position = crate::platform::GuestLocal::at_frame_unwritten(8, [0f32; 4]);
        platform::call4(
            0x800E_7880,
            position.as_mut_ptr() as u32,
            (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
            platform::read_u32(crate::platform::rel(0x80C6_1428)),
            crate::platform::rel(0x80C6_142C),
        );

        let facing = DActor::at(actor).facing();
        let side = platform::read_u8(0x8042_C1A0 + facing as usize) as i8 as i32;
        let step = read_i16(crate::platform::rel(0x80C6_1450) + index * 2) as i32;
        let zeros = (facing as u32).leading_zeros();
        let mirror = ((!(-(((zeros >> 5) & 1) as i32))) as u16) & 0x8000;

        // observed: FUN_80c228a0(param_1, &local_1c) - same shape as
        // da_en_boss_koopa_execute_state_fire, with the table-driven heading computed below.
        let handle = spawn_actor_105_80c228a0(actor, position.as_mut_ptr() as usize);
        let heading = mirror.wrapping_add((side * step) as u16);
        platform::call2(crate::platform::rel(0x806B_AEB0), handle, heading as i16 as i32 as u32);

        DaEnBossKoopa::at(actor).set_shot_index(((DaEnBossKoopa::at(actor).shot_index() as u32) + 1) as i32);
    }

    if platform::call1(0x8016_9020, (actor + DaEnBossKoopa::OFFSET_ANIM) as u32) != 0 {
        platform::in_frame(crate::platform::rel(0x80C2_3FD0u32), || choose_koopa_next_state_80c23fd0(actor));
    }
}

/// Selects one of two heading bounds for a sample inside either window.
///
/// Returns the sample when it lies between `low` and `high` in either order;
/// otherwise returns `low`. This is the clamp used by the castle aim scripts
/// before `0x806BAEB0`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c27400`, address `0x80C27400`, size 80 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c27400_FUN_80c27400.c`.
///
/// # Arguments
/// * `value` - pointer to the sample heading.
/// * `low` - pointer to the first window bound.
/// * `high` - pointer to the second window bound.
///
/// # Returns
/// The sample when in range, otherwise `low`.
///
/// # Side effects
/// Reads only.
///
/// # Safety
/// The three pointers must be readable `i16` values.
///
/// # Confidence
/// high - the compound condition is copied literally.
pub unsafe fn select_heading_bound_80c27400(value: usize, low: usize, high: usize) -> i32 {
    let sample = read_i16(value) as i32;
    let first = read_i16(low) as i32;
    let second = read_i16(high) as i32;

    if (((second <= first) || (sample < first)) || (second < sample))
        && (((first <= second) || (first < sample)) || (sample < second))
    {
        sample
    } else {
        first
    }
}

/// Initializes one `0x128`-byte controller element and installs its vtable.
///
/// Clears the history words at `+0x114`/`+0x118`, the two bytes at
/// `+0x11C`/`+0x11D`, the words at `+0x120`/`+0x124`, and writes the common
/// element vtable `0x80310ED8` at `+0x00`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c21770`, address `0x80C21770`, size 88 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c21770_FUN_80c21770.c`.
///
/// # Arguments
/// * `this` - the `0x128`-byte element to initialize; also the return value.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls the common sub-object initializer `0x802D7AA0` and performs seven
/// stores.
///
/// # Safety
/// `this` must be a writable element object.
///
/// # Confidence
/// medium - the stores are exact; the export omits the argument to
/// `0x802D7AA0`, and `this` is passed by inference from [`construct_controller_element_80c217d0`], which
/// calls the same helper with its embedded sub-object.
pub unsafe fn init_controller_element_80c21770(this: usize) -> usize {
    platform::call1(0x802D_7AA0, this as u32);
    DBaseActor::at(this as usize).set_gravity(f32::from_bits(0));
    DBaseActor::at(this as usize).set_fall_speed_limit(f32::from_bits(0));
    platform::write_u8(this + DBaseActor::OFFSET_ACCEL, 0);
    DBaseActor::at(this).set_unk_11d_u8(0);
    DBaseActor::at(this as usize).set_flags_120(0);
    platform::write_u32(this + DBaseActor::OFFSET_DRAW_ENABLED, 0);
    FBase::at(this).set_id(0x8031_0ED8);
    this
}

/// Constructs one `0x140`-byte controller element.
///
/// Initializes the embedded sub-object at `+0x18`, clears `+0x12C`, `+0x130`,
/// the two bytes at `+0x134`/`+0x135`, and the words at `+0x138`/`+0x13C`,
/// then installs the element vtable `0x80310ED8` at `+0x18`.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c217d0`, address `0x80C217D0`, size 104 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c217d0_FUN_80c217d0.c`.
///
/// # Arguments
/// * `this` - the `0x140`-byte element to construct; also the return value.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802D7AA0` on `this + 0x18` and performs six stores.
///
/// # Safety
/// `this` must be a writable element object.
///
/// # Confidence
/// high - the helper argument and every store are literal.
pub unsafe fn construct_controller_element_80c217d0(this: usize) -> usize {
    platform::call1(0x802D_7AA0, (this + FBase::OFFSET_MANAGER + 0x8) as u32);
    DActor::at(this as usize).set_unk_12c(0);
    platform::write_u32(this + DActor::OFFSET_UNK_130, 0);
    platform::write_u8(this + DActor::OFFSET_UNK_134, 0);
    DActor::at(this).set_unk_135_u8(0);
    DActor::at(this as usize).set_unk_138(0);
    DActor::at(this as usize).set_unk_13c(0);
    DActor::at(this).set_unk_18_u32(0x8031_0ED8);
    this
}

/// Destroys one `0x140`-byte controller element.
///
/// The body installs the base vtable `0x80329958` at `+0x18`, calls the
/// animation destructor `0x8016D4B0`, releases the embedded object through
/// `0x802D7B20(this + 0x18, 0)`, and frees `this` through `0x802B9280` only
/// when `free_it` is positive.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c21840`, address `0x80C21840`, size 140 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c21840_FUN_80c21840.c`.
///
/// # Arguments
/// * `this` - element to destroy; `0` is accepted and returns `0`.
/// * `free_it` - positive means free the outer allocation.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// The two release calls and, when `free_it > 0`, the module free `0x802B9280`.
///
/// # Safety
/// `this` must be null or a live element created by [`construct_controller_element_80c217d0`].
///
/// # Confidence
/// medium - the branch and both helper calls are literal; the export drops the
/// argument to `0x8016D4B0`, which is passed `this + 0x18` by the same
/// convention as the constructor.
pub unsafe fn destroy_controller_element_80c21840(this: usize, free_it: i32) -> usize {
    if this != 0 {
        let sub = this + 0x18;
        platform::write_u32(sub, 0x8032_9958);
        platform::call1(0x8016_D4B0, sub as u32);
        platform::call2(0x802D_7B20, sub as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Clamps a signed halfword sample to the interval between two signed
/// halfword bounds and returns a `0..1` ratio.
///
/// The three values are `sample`, `low` and `high`. Equal bounds return `0`;
/// a sample outside the closed interval returns `0` or `1` depending on which
/// side it fell; inside the interval the ratio is
/// `(sample - low) / (high - low)`. The branch structure is asymmetric and is
/// preserved exactly, including the inclusive-bound cases.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c22580`, address `0x80C22580`, size 260 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c22580_FUN_80c22580.c`.
///
/// # Arguments
/// * `sample_ptr` - pointer to the signed halfword sample.
/// * `low_ptr` - pointer to the first bound.
/// * `high_ptr` - pointer to the second bound.
///
/// # Returns
/// The clamped ratio as `f64`.
///
/// # Side effects
/// None.
///
/// # Safety
/// All three pointers must be readable.
///
/// # Confidence
/// high - the comparison tree and the `0x43300000` bias at `0x80C57CF8` are
/// literal.
pub unsafe fn clamp_halfword_ratio_80c22580(sample_ptr: usize, low_ptr: usize, high_ptr: usize) -> f64 {
    let sample = read_i16(sample_ptr) as i32;
    let low = read_i16(low_ptr) as i32;
    let high = read_i16(high_ptr) as i32;
    let bias = read_f64(crate::platform::rel(0x80C5_7CF8));

    if low == high {
        return platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64;
    }

    if low < high {
        if low < sample {
            if sample < high {
                let numerator = int_to_double((sample - low) as u32, bias) as f32;
                let denominator = int_to_double((high - low) as u32, bias) as f32;
                return (numerator / denominator) as f64;
            }
            return platform::read_f32(crate::platform::rel(0x80C5_7D00)) as f64;
        }
        return platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64;
    }

    if sample < low {
        if high < sample {
            let numerator = int_to_double((sample - low) as u32, bias) as f32;
            let denominator = int_to_double((high - low) as u32, bias) as f32;
            return (numerator / denominator) as f64;
        }
        return platform::read_f32(crate::platform::rel(0x80C5_7D00)) as f64;
    }
    platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64
}

/// Clamps a signed 32-bit sample to the interval between two signed 32-bit
/// bounds and returns a `0..1` ratio.
///
/// This is the word-wide twin of [`clamp_halfword_ratio_80c22580`]; the comparison tree is
/// identical and only the load width differs.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c25cb0`, address `0x80C25CB0`, size 260 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c25cb0_FUN_80c25cb0.c`.
///
/// # Arguments
/// * `sample_ptr` - pointer to the signed word sample.
/// * `low_ptr` - pointer to the first bound.
/// * `high_ptr` - pointer to the second bound.
///
/// # Returns
/// The clamped ratio as `f64`.
///
/// # Side effects
/// None.
///
/// # Safety
/// All three pointers must be readable.
///
/// # Confidence
/// high - identical tree to [`clamp_halfword_ratio_80c22580`] with word loads.
pub unsafe fn clamp_word_ratio_80c25cb0(sample_ptr: usize, low_ptr: usize, high_ptr: usize) -> f64 {
    let sample = platform::read_i32(sample_ptr);
    let low = platform::read_i32(low_ptr);
    let high = platform::read_i32(high_ptr);
    let bias = read_f64(crate::platform::rel(0x80C5_7CF8));

    if low == high {
        return platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64;
    }

    if low < high {
        if low < sample {
            if sample < high {
                let numerator = int_to_double((sample - low) as u32, bias) as f32;
                let denominator = int_to_double((high - low) as u32, bias) as f32;
                return (numerator / denominator) as f64;
            }
            return platform::read_f32(crate::platform::rel(0x80C5_7D00)) as f64;
        }
        return platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64;
    }

    if sample < low {
        if high < sample {
            let numerator = int_to_double((sample - low) as u32, bias) as f32;
            let denominator = int_to_double((high - low) as u32, bias) as f32;
            return (numerator / denominator) as f64;
        }
        return platform::read_f32(crate::platform::rel(0x80C5_7D00)) as f64;
    }
    platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64
}

/// Selects the active player with the greatest `+X` offset from the actor.
///
/// The player mask at `0x80429CA8` gates the four slots. For every enabled
/// slot, the function compares `player.x - actor.x` against the `0.0`
/// threshold and keeps the maximum; the winner is returned.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c23cd0`, address `0x80C23CD0`, size 196 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c23cd0_FUN_80c23cd0.c`.
/// - Removed: the `_restgpr_27` epilogue call (`0x802DCDC0`); the matching
///   `_savegpr_27` prologue (`0x802DCD74`) was never modelled. `actor` is
///   already the incoming `r3` (`lwz ...(r3)`) and `best` is the `mr r3,r29`
///   return value.
///
/// # Arguments
/// * `actor` - actor whose `+0xAC` X is the reference.
///
/// # Returns
/// The selected player pointer, or `0` when no slot passes the threshold.
///
/// # Side effects
/// Reads the four player slots and returns the winner.
///
/// # Safety
/// Every selected player must be readable.
///
/// # Confidence
/// medium - the mask, the comparison tree and the published value are literal;
/// the caller `dispatch_boss_phase_80c21fe0` supplies the actor.
pub unsafe fn select_player_max_x_offset_80c23cd0(actor: usize) -> u32 {
    let threshold = platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64;

    let mut best = 0usize;
    let mut best_offset = threshold;
    let mut index = 0u32;
    loop {
        if platform::read_u8(0x8042_9CA8) as u32 & ((1u64 << ((index & 0xFF) & 63)) as u32) != 0 {
            let player = platform::call1(0x8005_F900, index) as usize;
            let offset =
                (DBaseActor::at(player).pos().x() - DBaseActor::at(actor as usize).pos().x()) as f64;
            if threshold <= offset && (best == 0 || best_offset <= offset) {
                best = player;
                best_offset = offset;
            }
        }
        index += 1;
        if index >= 4 {
            break;
        }
    }
    best as u32
}

/// Releases an object without the base teardown used by its siblings.
///
/// The body only tests `this` and `free_it` and then calls `0x802B9280(this)`.
/// It has no `0x8015F800` call, exactly like [`free_when_flagged_80c06c50`]. The export prints
/// `0x802B9280` without an argument; the register still holds `this`, so the
/// translated call passes it explicitly (same convention as [`free_when_flagged_80c06c50`]).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c21730`, address `0x80C21730`, size 64 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c21730_FUN_80c21730.c`.
///
/// # Arguments
/// * `this` - object to release, or null.
/// * `free_it` - positive to release the block.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280(this)` when both guards pass.
///
/// # Safety
/// `this` must be null or a block the allocator accepts.
///
/// # Confidence
/// high - the export drops the argument to `0x802B9280`, and [`free_when_flagged_80c06c50`]
/// is the byte-identical already-translated twin.
pub unsafe fn da_en_boss_koopa_c_node_callback_node_callback_c(this: usize, free_it: i32) -> usize {
    if this != 0 && free_it > 0 {
        platform::call1(0x802B_9280, this as u32);
    }
    this
}

/// Constructs a boss actor and publishes its five sub-objects and hit box.
///
/// The actor is the incoming `r3`. The body writes the motion/scale triple
/// (`+0xDC/+0xE0/+0xE4`), the heading pair, four motion words, and calls class
/// slot `+0x390`. It then walks the five-entry table at `0x80C61480` (three
/// words per entry, the first word is an animation handle) and initializes one
/// `0xA4`-byte sub-object per entry at the `+0xF94` array: `0x800E7880` samples
/// the model transform, `0x8008C3E0`/`0x8008C330` bind and finalize the
/// object, and the scale pair `+0x1C..+0x28` is written. Finally it fills the
/// `+0xF98` index table, builds the six-entry hit box at `+0x728..+0x740` from
/// the 16.16 constants at `0x80C6111C..0x80C61130`, hands the box to
/// `0x8006D090`, copies the render scales, clears the state block, queries
/// `0x800E77C0`, seeds the four `0x140`-byte counters, and unlocks.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c21bc0`, address `0x80C21BC0`, size 1056 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c21bc0_FUN_80c21bc0.c`.
/// - Removed: the modelled `_savegpr_23` prologue call (`0x802DCD64`) and the
///   `_restgpr_23` epilogue call (`0x802DCDB0`); the image reads the actor from
///   the incoming `r3` (`stw r5,0x76C(r3)`) and the tail `li r3,1` is the
///   return value.
///
/// # Arguments
/// * `this` - the actor; the incoming `r3`.
///
/// # Returns
/// `1`.
///
/// # Side effects
/// Several dozen field writes, one virtual call, five sub-object setups,
/// `0x8006D090`, `0x800E77C0`, and the tail returns `1`.
///
/// # Safety
/// `this` must be a live actor with a writable `+0xF94` array and the
/// `+0x1490` tail of fields.
///
/// # Confidence
/// medium - every store and loop bound is literal; the export's first ~86
/// lines are paired-single/GQR spill noise on dead stack slots, and the roles
/// of the sub-object fields are inferred from the repeating setup order.
pub unsafe fn construct_boss_actor_80c21bc0(this: usize) -> u32 {
    // unknown: the export opens with `unaff_GQR0`/`ldexpf` blocks that build
    // `local_8`/`local_18` from the paired-single registers `f30`/`f31` and
    // `ps30`/`ps31`. Those stack slots are never read, so this is register
    // save/restore noise, not game state; it is not translated.
    DaEnBossKoopa::at(this).set_phase(0);
    DaEnBossKoopa::at(this).set_slot_index(1);

    // observed: 1.75 at 0x80C613D8 and 0.0 at 0x80C57CE8.
    let scale = platform::read_f32(crate::platform::rel(0x80C6_13D8));
    DBaseActor::at(this as usize).scale().set_x(scale);
    let side = platform::read_u8(0x8042_C1A1) as i8 as i32;
    let base = platform::read_f32(crate::platform::rel(0x80C5_7CE8));
    DBaseActor::at(this as usize).scale().set_y(scale);
    // observed: 1500.0 at 0x80C57CEC and 32.0 at 0x80C613E4.
    let motion_word = platform::read_u32(crate::platform::rel(0x80C5_7CEC));
    let lift = platform::read_f32(crate::platform::rel(0x80C6_13E4));
    DBaseActor::at(this as usize).scale().set_z(scale);
    DBaseActor::at(this as usize).center_offset().set_x(base);
    DBaseActor::at(this as usize).center_offset().set_y((lift as f64 * scale as f64) as f32);
    DBaseActor::at(this as usize).center_offset().set_z(base);
    DActor::at(this as usize).set_facing(1);

    // observed: the signed halfword 0x3000 at 0x80C613E0 scaled by the
    // direction byte at 0x8042C1A1; the same expression is translated in
    // da_en_boss_koopa_initialize_state_defeat.
    let heading = (read_i16(crate::platform::rel(0x80C6_13E0)) as i32 * side) as i16;
    DBaseActor::at(this as usize).angle().set_x((0) as i16);
    DBaseActor::at(this as usize).angle().set_z((0) as i16);
    DBaseActor::at(this as usize).angle().set_y((heading as u16) as i16);
    DBaseActor::at(this as usize).pos().set_z(f32::from_bits(motion_word));
    DaEnBossKoopa::at(this).set_slot_limits(base);
    DaEnBossKoopa::at(this).set_unk_764(base);
    DaEnBossKoopa::at(this).set_unk_75c(base);
    DaEnBossKoopa::at(this).set_unk_768(base);

    // virtual call on the object stored at +0x60.
    vcall1(this + DaEnBossKoopa::OFFSET_VPTR, 0x390, this as u32);

    // observed: five entries, three words each, at 0x80C61480.
    let count = platform::read_i32(crate::platform::rel(0x80C6_147C));
    let mut entry = crate::platform::rel(0x80C6_1480usize);
    let mut offset = 0usize;
    let mut index = 0i32;
    while index < count {
        let mut scratch = crate::platform::GuestLocal::new( [0u32; 4]);
        platform::call4(
            0x800E_7880,
            scratch.as_mut_ptr() as u32,
            (this + DaEnBossKoopa::OFFSET_MODEL) as u32,
            platform::read_u32(entry),
            0x8037_7DC8,
        );

        let array = DaEnBossKoopa::at(this).sub_object_array() as usize;
        let child = array + offset;
        platform::call3(0x8008_C3E0, child as u32, this as u32, crate::platform::rel(0x80C6_10F4));
        Rec80c21bc0Child::at(child).set_unk_9e(1);
        Rec80c21bc0Child::at(child).set_unk_a0(DActor::at(this as usize).layer());
        Rec80c21bc0Child::at(child).set_unk_1c(base);
        Rec80c21bc0Child::at(child).set_unk_20(base);

        let child_scale = platform::read_f32(entry + 4);
        let scaled = (child_scale as f64 * scale as f64) as f32;
        Rec80c21bc0Child::at(child).set_unk_24(scaled);
        Rec80c21bc0Child::at(child).set_unk_28(scaled);
        platform::call1(0x8008_C330, child as u32);

        entry += 0x0C;
        offset += 0xA4;
        index += 1;
    }

    // observed: the export unrolls this index fill by eight and then runs the
    // remainder; the ascending writes are identical.
    let mut index = 0i32;
    while index < count {
        platform::write_i32(this + DaEnBossKoopa::OFFSET_SLOT_COUNTERS + index as usize * 4, index);
        index += 1;
    }

    DaEnBossKoopa::at(this).set_unk_728(platform::read_u32(crate::platform::rel(0x80C6_1118)));
    // observed: the 16.16 box constants are divided and re-multiplied by 4096
    // (0x80C57CF0) and then scaled by +0xDC or +0xE0.
    let bias = read_f64(crate::platform::rel(0x80C5_7CF8));
    let unit = platform::read_f32(crate::platform::rel(0x80C5_7CF0));
    let scale_x = DBaseActor::at(this as usize).scale().x();
    let scale_y = DBaseActor::at(this as usize).scale().y();

    let left = (unit * ((int_to_double(platform::read_u32(crate::platform::rel(0x80C6_111C)), bias) as f32) / unit)
        * scale_x) as i32;
    DaEnBossKoopa::at(this).set_unk_72c(left);
    // observed 0x80C21E78 `fmuls f0,f0,f2` where f2 = `lfs r2,0xDC(r23)` (scale.x);
    // the +0x734 word below uses f1 = `lfs r1,0xE0(r23)` (scale.y).
    let right = (unit * ((int_to_double(platform::read_u32(crate::platform::rel(0x80C6_1120)), bias) as f32) / unit)
        * scale_x) as i32;
    DaEnBossKoopa::at(this).set_unk_730(right);
    let front = (unit * ((int_to_double(platform::read_u32(crate::platform::rel(0x80C6_1124)), bias) as f32) / unit)
        * scale_y) as i32;
    DaEnBossKoopa::at(this).set_unk_734(front);
    DaEnBossKoopa::at(this).set_unk_738(platform::read_u32(crate::platform::rel(0x80C6_1128)));
    let back = (unit * ((int_to_double(platform::read_u32(crate::platform::rel(0x80C6_112C)), bias) as f32) / unit)
        * scale_y) as i32;
    DaEnBossKoopa::at(this).set_unk_73c(back);
    let top = (unit * ((int_to_double(platform::read_u32(crate::platform::rel(0x80C6_1130)), bias) as f32) / unit)
        * scale_x) as i32;
    DaEnBossKoopa::at(this).set_unk_740(top);

    platform::call5(
        0x8006_D090,
        (this + DActor::OFFSET_BC) as u32,
        this as u32,
        (this + DaEnBossKoopa::OFFSET_UNK_728) as u32,
        0,
        (this + DaEnBossKoopa::OFFSET_UNK_738) as u32,
    );

    // observed: 0.0 at 0x80C57CE8 and 0.0 at 0x80C613E8/0x80C613EC.
    DActor::at(this as usize).visible_offset().set_x(platform::read_f32(crate::platform::rel(0x80C5_7CE8)));
    DActor::at(this as usize).visible_offset().set_y(platform::read_f32(crate::platform::rel(0x80C5_7CE8)));
    DActor::at(this as usize).visible_size().set_x(platform::read_f32(crate::platform::rel(0x80C6_13E8)) * scale_x);
    DActor::at(this as usize).visible_size().set_y(platform::read_f32(crate::platform::rel(0x80C6_13EC)) * scale_y);

    DaEnBossKoopa::at(this).set_unk_700(1);
    DActor::at(this as usize).set_unk_36d(0);
    DaEnBossKoopa::at(this).set_target_actor(0);
    DaEnBossKoopa::at(this).set_heading(0);
    DaEnBossKoopa::at(this).set_has_cached_target(0);
    DaEnBossKoopa::at(this).set_tracked_target(0);
    DaEnBossKoopa::at(this).set_tracking_heading(0);
    DaEnBossKoopa::at(this).set_wait_timer(0);
    DaEnBossKoopa::at(this).set_approach_active(0);
    DaEnBossKoopa::at(this).set_cooldown_timer(1);

    let queried = platform::call2(0x800E_77C0, crate::platform::rel(0x80C6_1D24), crate::platform::rel(0x80C6_1D28));
    DaEnBossKoopa::at(this).set_interval_timer(queried as i32);

    // observed: the same counter word 0x14 (20) seeds four independent slots.
    let counter = platform::read_u32(crate::platform::rel(0x80C6_1D9C));
    DaEnBossKoopa::at(this).set_unk_10c0(counter);
    DaEnBossKoopa::at(this).set_unk_1200(counter);
    DaEnBossKoopa::at(this).set_unk_1340(counter);
    DaEnBossKoopa::at(this).set_unk_1480(counter);

    1
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` first entry of the sixteen-body run at
/// `0x80C218D0..0x80C219C0`. Every entry returns the same word, so the value
/// cannot identify the owner; no decompiled caller or module relocation names
/// the slot. See [`return_data_80358804_80c211e0`] for the sibling run's common shape.
///
/// # Original
/// - Ghidra: `FUN_80c218d0` at `0x80C218D0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c218d0_FUN_80c218d0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word the export never
/// dereferences.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return and the 12-byte size matches
/// `functions.tsv`.
pub unsafe fn return_data_80377a04_80c218d0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` second entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c218e0` at `0x80C218E0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c218e0_FUN_80c218e0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c218e0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` third entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c218f0` at `0x80C218F0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c218f0_FUN_80c218f0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c218f0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` fourth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21900` at `0x80C21900` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21900_FUN_80c21900.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21900() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` fifth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21910` at `0x80C21910` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21910_FUN_80c21910.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21910() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` sixth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21920` at `0x80C21920` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21920_FUN_80c21920.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21920() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` seventh entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21930` at `0x80C21930` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21930_FUN_80c21930.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21930() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` eighth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21940` at `0x80C21940` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21940_FUN_80c21940.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21940() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` ninth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21950` at `0x80C21950` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21950_FUN_80c21950.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21950() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` tenth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21960` at `0x80C21960` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21960_FUN_80c21960.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21960() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` eleventh entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21970` at `0x80C21970` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21970_FUN_80c21970.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21970() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` twelfth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21980` at `0x80C21980` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21980_FUN_80c21980.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21980() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` thirteenth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c21990` at `0x80C21990` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c21990_FUN_80c21990.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c21990() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` fourteenth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c219a0` at `0x80C219A0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c219a0_FUN_80c219a0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c219a0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` fifteenth entry of the sixteen-body `0x80C218D0` run (see
/// [`return_data_80377a04_80c218d0`]).
///
/// # Original
/// - Ghidra: `FUN_80c219b0` at `0x80C219B0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c219b0_FUN_80c219b0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c219b0() -> u32 {
    0x8037_7A04
}

/// Returns the opaque state word `0x80377A04`.
///
/// `// inferred:` sixteenth and last entry of the run at
/// `0x80C218D0..0x80C219C0`. The next function is [`construct_boss_actor_80c21bc0`], `0x200`
/// bytes later, which fixes the run's upper boundary.
///
/// # Original
/// - Ghidra: `FUN_80c219c0` at `0x80C219C0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c219c0_FUN_80c219c0.c`
///
/// # Returns
/// `0x80377A04`, an opaque `main.dol`-range word.
///
/// # Side effects
/// None.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return.
pub unsafe fn return_data_80377a04_80c219c0() -> u32 {
    0x8037_7A04
}

// ---------------------------------------------------------------------------
// Position-effect spawner (0x80C20000 bucket, wave 118)
// ---------------------------------------------------------------------------
//
// The last untranslated entry of the `0x80C20000` bucket sits between the
// clamped-ratio helper `0x80C22580` (`clamp_halfword_ratio_80c22580`) and the wide castle runner
// `0x80C22CA0` (`run_spawn_trail_manager_80c22ca0`). Its Ghidra C export stops at `halt_baddata()`,
// so the body below was decoded from the raw REL text
// (`work/rels/d_en_bossNP.rel`, text section 1, file offset
// `address - 0x80C00000`) and the tail branch was resolved from the module-0
// `R_PPC_REL24` entry in the REL relocation stream (`0x7EA60`).

/// Spawns effect type `0x105` at a caller-supplied position.
///
/// `// observed:` the raw text is ten instructions:
/// `lwz r0,0x76C(r3)` / `mr r5,r4` / `li r3,0x105` / `li r6,0` /
/// `cntlzw r0,r0` / `li r7,0` / `rlwinm r0,r0,27,31,31` / `neg r4,r0` /
/// `addi r4,r4,0x11` / `b 0x80064610`.
/// The `cntlzw`/`rlwinm`/`neg`/`addi` chain is the compiler's
/// `word == 0 ? 0x10 : 0x11`: `cntlzw` yields `32` for zero and `0..31`
/// otherwise, the rotate keeps one bit of that count, and the negated value
/// added to `0x11` gives `0x10` only when `+0x76C` is zero. The branch leaves
/// `r3 = 0x105`, `r4 = 0x10` or `0x11`, `r5 = param_2`, `r6 = 0`, `r7 = 0`.
///
/// The branch field at `0x80C228C4` carries a module-0 `R_PPC_REL24`
/// relocation with addend `0x80064610`, so the tail target is the `main.dol`
/// effect factory `0x80064610`. That export forwards its first four arguments
/// to `0x8006CA80`, which stores `param_3`/`param_4` through `0x8006CA70` and
/// spawns `param_1`; the same five-argument shape is already used by
/// [`spawn_actor_12f_80c32660`], [`spawn_mirrored_pair_80c30760`] and [`spawn_seven_actor_row_80c30820`]. The `main.dol`
/// export is typed `void`, but the chain ends in `0x80162B00`, which returns
/// its `0x80162A70` result in `r3`; both call sites consume that word as a
/// handle, so this body returns it.
///
/// # Original
/// - Ghidra: `FUN_80c228a0` at `0x80C228A0` (40 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c228a0_FUN_80c228a0.c`
///
/// # Arguments
/// * `this` - castle boss whose `+0x76C` phase word selects the variant.
/// * `position` - position record passed through as the spawner's third
///   argument; the two aim scripts hand it the vector sampled by `0x800E7880`.
///
/// # Returns
/// The spawn handle left in `r3` by `0x80064610` (through `0x80162B00`), or
/// whatever the factory returns when the effect cannot be created.
///
/// # Side effects
/// Spawns effect `0x105` through `0x80064610`, which also writes the global
/// record used by `0x8006CA70`. Nothing in this body writes actor memory.
///
/// # Safety
/// `this + 0x76C` must be readable and `position` must be a record accepted by
/// `0x8006CA80`; the `main.dol` effect factory must be present.
///
/// # Confidence
/// high - all ten instructions decode from the raw text, the tail target is
/// relocation-backed and resolves to `0x80064610`, and both callers in this
/// REL prove the `(actor, position) -> handle` signature. Only the meaning of
/// the `+0x76C` phase word and the `0x10`/`0x11` variants is inferred from
/// neighbouring code.
pub unsafe fn spawn_actor_105_80c228a0(this: usize, position: usize) -> u32 {
    // observed: lwz r0,0x76C(r3) ; cntlzw / rlwinm / neg / addi r4,r4,0x11
    let phase = DaEnBossKoopa::at(this).phase() as u32;
    let variant = if phase == 0 { 0x10 } else { 0x11 };
    // observed: li r3,0x105 ; mr r5,r4 ; li r6,0 ; li r7,0 ; b 0x80064610
    platform::call5(0x8006_4610, 0x105, variant, position as u32, 0, 0)
}


/// Resets a Koopa-family actor into its damage state.
///
/// Looks up `kp_damage` (`0x80C6137C`) and binds it to both the primary
/// animation `+0x644` and the damage animation `+0x6AC`. It clears the target
/// and hit fields, sends every 0xA4-byte sub-object at `+0xF94` through
/// `0x8008C380`, copies the identity byte `+0x430` to the facing byte
/// `+0x348`, writes the heading/motion triple, sets the global byte at
/// `0x8042A070+0xC`, and returns to state 0.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c27980`, address `0x80C27980`, size 328 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c27980_FUN_80c27980.c`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the
///   `_restgpr_27` epilogue call (`0x802DCDC0`); the image reads the actor from
///   the incoming `r3` (`mr r31,r3`) and has no return value.
///
/// # Arguments
/// * `actor` - the actor; the incoming `r3`.
///
/// # Side effects
/// Animation binds, an array walk of `0x80C6147C` sub-objects, motion and
/// facing writes, and a global flag write.
///
/// # Safety
/// `actor` must have a writable `+0xF94` array.
///
/// # Confidence
/// high - the clip names, loop bound/stride and every store are literal.
pub unsafe fn da_en_boss_koopa_initialize_state_defeat(actor: usize) {

    let mut clip = crate::platform::GuestLocal::new( [platform::call2(0x8023_A0B0, (actor + DaEnBossKoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_137C))]);
    call_ff_uuuu(
        0x800E_7970,
        platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64,
        platform::read_f32(crate::platform::rel(0x80C6_13F0)) as f64,
        (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
        (actor + DaEnBossKoopa::OFFSET_ANIM) as u32,
        clip.as_mut_ptr() as u32,
        1,
    );

    let mut damage_anim = crate::platform::GuestLocal::new( [platform::call2(0x8023_A200, (actor + DaEnBossKoopa::OFFSET_RES_FILE) as u32, crate::platform::rel(0x80C6_137C))]);
    call_ff_uuuuu(
        0x800E_79F0,
        platform::read_f32(crate::platform::rel(0x80C5_7CE8)) as f64,
        platform::read_f32(crate::platform::rel(0x80C6_13F0)) as f64,
        (actor + DaEnBossKoopa::OFFSET_MODEL) as u32,
        (actor + DaEnBossKoopa::OFFSET_UNK_6A8) as u32,
        damage_anim.as_mut_ptr() as u32,
        1,
        0,
    );

    DaEnBossKoopa::at(actor).set_target_actor(0);
    DaEnBossKoopa::at(actor).set_tracked_target(0);
    DaEnBossKoopa::at(actor).set_has_cached_target(0);
    DEn::at(actor).set_death_pending(0);

    let count = platform::read_i32(crate::platform::rel(0x80C6_147C));
    let base = DaEnBossKoopa::at(actor).sub_object_array() as usize;
    let mut index = 0i32;
    let mut offset = 0usize;
    while index < count {
        platform::call1(0x8008_C380, (base + offset) as u32);
        index += 1;
        offset += 0xA4;
    }

    let identity = DEn::at(actor).death_variant();
    let side = platform::read_u8(0x8042_C1A0 + identity as usize) as i8 as i32;
    DActor::at(actor).set_facing(identity);
    DBaseActor::at(actor).angle().set_y(((read_i16(crate::platform::rel(0x80C6_13E0)) as i32 * side) as u16) as i16);

    DBaseActor::at(actor).speed().set_y(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_1D70))));
    DBaseActor::at(actor).speed().set_x(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7CE8))));
    DBaseActor::at(actor).speed().set_z(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C5_7CE8))));
    DBaseActor::at(actor).set_gravity(f32::from_bits(platform::read_u32(crate::platform::rel(0x80C6_1C08))));

    let global = platform::read_u32(0x8042_A070) as usize;
    RecGlobal8042a070::at(global).set_unk_c(1);

    DaEnBossKoopa::at(actor).set_frame_timer(0xFFFF_FFFFu32 as i32);
    DaEnBossKoopa::at(actor).set_death_state_778(0);
}

/// Three-state Koopa knockdown/death phase.
///
/// State 0 runs the model/animation/physics ritual and advances when
/// `0x80064F50` reports state 2 or the actor drops below
/// `0x80C57D64 + y` versus the scene floor; it also clears bit 3 of the flags
/// at `+0x120`. State 1 waits `0x80C61D7C`, plays clip `0x5D3`, emits sound
/// `0x15` and advances. State 2 spawns `Wm_ko_downsmoke` at `0x80C61D80` and
/// advances at `0x80C61D84`.
///
/// # Original
/// Synthetic base `0x80C00000`; this address is not a runtime address.
/// `FUN_80c27ad0`, address `0x80C27AD0`, size 468 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c27ad0_FUN_80c27ad0.c`.
///
/// # Arguments
/// * `actor` - Koopa boss with state word `+0x778` and timer `+0x710`.
///
/// # Side effects
/// Physics updates, animation changes, a sound call, an effect spawn and the
/// `+0x120` flag clear.
///
/// # Safety
/// The actor, its model/animation objects and the scene pointer read from
/// `0x80429E00` must be valid.
///
/// # Confidence
/// medium - branches and stores are exact; the GQR preamble is compiler noise
/// and the scene field roles are inferred.
pub unsafe fn da_en_boss_koopa_execute_state_defeat(actor: usize) {
    // unknown: the export's `unaff_GQR0`/`ldexpf` blocks are paired-single
    // register-save noise, not game state.

    let state = DaEnBossKoopa::at(actor).death_state_778();
    if state == 0 {
        vcall0(actor + DaEnBossKoopa::OFFSET_MODEL, 0x1C);
        vcall1(actor + DaEnBossKoopa::OFFSET_UNK_6A8, 0x14, (actor + DaEnBossKoopa::OFFSET_UNK_6A8) as u32);
        platform::call1(0x8006_CDE0, actor as u32);
        platform::call1(0x8009_55F0, actor as u32);

        let scene = platform::read_u32(0x8042_9E00) as usize;
        let floor = RecGlobal80429e00::at(scene).unk_3c() as f64;
        let margin = RecGlobal80429e00::at(scene).unk_44() as f64;

        if platform::call2(0x8006_4F50, actor as u32, 2) != 0
            || platform::read_f32(crate::platform::rel(0x80C5_7D64)) + DBaseActor::at(actor).pos().y()
                < (floor - margin) as f32
        {
            DaEnBossKoopa::at(actor).set_death_state_778(1);
            DBaseActor::at(actor).set_flags_120(DBaseActor::at(actor).flags_120() & 0xFFFF_FFF7);
        }
    } else if state == 1 {
        if platform::read_i32(crate::platform::rel(0x80C6_1D7C)) <= DaEnBossKoopa::at(actor).frame_timer() {
            platform::call5(
                0x800D_8C60,
                platform::read_u32(0x8042_A008),
                0x15,
                3,
                0,
                0,
            );
            vcall3(actor + DEnBoss::OFFSET_SOUND, 0x24, (actor + DEnBoss::OFFSET_SOUND) as u32, 0x5D3, 0);
            DaEnBossKoopa::at(actor).set_frame_timer(0xFFFF_FFFFu32 as i32);
            DaEnBossKoopa::at(actor).set_death_state_778(2);
        }
    } else if state == 2 {
        if DaEnBossKoopa::at(actor).frame_timer() == platform::read_i32(crate::platform::rel(0x80C6_1D80)) {
            let scene = platform::read_u32(0x8042_9E00) as usize;
            let position = crate::platform::GuestLocal::new( [
                DBaseActor::at(actor).pos().x(),
                RecGlobal80429e00::at(scene).unk_3c() - RecGlobal80429e00::at(scene).unk_40(),
                platform::read_f32(crate::platform::rel(0x80C5_7D54)),
            ]);
            platform::call5(
                0x8016_C890,
                crate::platform::rel(0x80C6_11D8), // s_Wm_ko_downsmoke
                0,
                position.as_ptr() as u32,
                0,
                0,
            );
        }
        if platform::read_i32(crate::platform::rel(0x80C6_1D84)) <= DaEnBossKoopa::at(actor).frame_timer() {
            DaEnBossKoopa::at(actor).set_death_state_778(3);
        }
    }
}

/// Allocates `0x15C8` bytes and constructs a large actor/phase object.
///
/// The body initializes one embedded animation object at `+0x644`, three
/// consecutive animation objects at `+0x67C`, `+0x6A8` and `+0x6D4`, stores the
/// class vtable `0x80C61DF0`, and registers three controllers: `+0x790`
/// (`0x128` elements, six slots), `+0xE80` (`0x114` elements, one slot) and
/// `+0x10C0` (`0x140` elements, four slots).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c215c0`, address `0x80C215C0`, size 368 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c215c0_FUN_80c215c0.c`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The new actor, or `0` when the runtime allocator fails.
///
/// # Side effects
/// Allocates `0x15C8` bytes and initializes eight embedded sub-objects. Every
/// vtable word (`0x803295D8`, `0x80329518`, `0x80329548`, `0x80329578`) is an
/// `undefined4` vtable store in the export and is written unchanged.
///
/// # Safety
/// The allocator, animation initializers and controller registrations must be
/// valid. The returned object must only be used after relocation.
///
/// # Confidence
/// high - the stores are a flat sequence; the one dropped argument, to
/// `0x800983C0`, is recovered from the callee and from `r3` at the call site.
pub unsafe fn da_en_boss_koopa_c_class_init() -> usize {
    let this = platform::call1(0x8016_28C0, 0x15C8) as usize;
    if this != 0 {
        // The export prints no argument, but the callee `0x800983C0` takes the
        // actor in r3 and `r3` still holds it here.
        platform::call1(0x8009_83C0, this as u32);
        platform::write_u32(this + DaEnBossKoopa::OFFSET_VPTR, crate::platform::rel(0x80C6_1DF0));
        platform::write_u32(this + DaEnBossKoopa::OFFSET_RES_FILE, 0);
        platform::call1(0x8016_9CD0, (this + DaEnBossKoopa::OFFSET_MODEL) as u32);
        platform::call1(0x8016_8D10, (this + DaEnBossKoopa::OFFSET_ANIM) as u32);
        platform::write_u32(this + DaEnBossKoopa::OFFSET_ANIM, crate::platform::rel(0x80C6_0960));
        platform::write_u32(this + DaEnBossKoopa::OFFSET_UNK_67C, 0x8032_95D8);
        DaEnBossKoopa::at(this).set_unk_680(0);
        DaEnBossKoopa::at(this).set_unk_684(0);
        platform::call1(0x8016_A5E0, (this + DaEnBossKoopa::OFFSET_ALLOCATOR_688) as u32);
        platform::write_u32(this + DaEnBossKoopa::OFFSET_UNK_67C, 0x8032_9518);
        DaEnBossKoopa::at(this).set_unk_6a4(0);
        platform::write_u32(this + DaEnBossKoopa::OFFSET_UNK_6A8, 0x8032_95D8);
        DaEnBossKoopa::at(this).set_unk_6ac(0);
        DaEnBossKoopa::at(this).set_unk_6b0(0);
        platform::call1(0x8016_A5E0, (this + DaEnBossKoopa::OFFSET_ALLOCATOR_6B4) as u32);
        platform::write_u32(this + DaEnBossKoopa::OFFSET_UNK_6A8, 0x8032_9548);
        DaEnBossKoopa::at(this).set_unk_6d0(0);
        platform::write_u32(this + DaEnBossKoopa::OFFSET_UNK_6D4, 0x8032_95D8);
        DaEnBossKoopa::at(this).set_unk_6d8(0);
        DaEnBossKoopa::at(this).set_unk_6dc(0);
        platform::call1(0x8016_A5E0, (this + DaEnBossKoopa::OFFSET_ALLOCATOR_6E0) as u32);
        platform::write_u32(this + DaEnBossKoopa::OFFSET_UNK_6D4, 0x8032_9578);
        DaEnBossKoopa::at(this).set_unk_6fc(0);
        DaEnBossKoopa::at(this).set_unk_704(crate::platform::rel(0x80C6_2248));
        DaEnBossKoopa::at(this).set_self_ptr(this as u32);
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossKoopa::OFFSET_UNK_790) as u32,
            crate::platform::rel(0x80C2_1770usize) as u32,
            crate::platform::rel(0x80C0_0630), // untranslated element destructor
            0x128,
            6,
        );
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossKoopa::OFFSET_EFFECT) as u32,
            crate::platform::rel(0x80C0_4C80usize) as u32,
            crate::platform::rel(0x80C0_4CC0usize) as u32,
            0x114,
            1,
        );
        platform::call5(
            0x802D_C9A0,
            (this + DaEnBossKoopa::OFFSET_UNK_10C0) as u32,
            crate::platform::rel(0x80C2_17D0usize) as u32,
            crate::platform::rel(0x80C2_1840usize) as u32,
            0x140,
            4,
        );
    }
    this
}

/// Resolves five `+0x30` links and recurses on the sixth.
///
/// See [`find_pending_chain_node_80c18390`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c293c0`, address `0x80C293C0`, size 224 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c293c0_FUN_80c293c0.c`.
///
/// # Arguments
/// * `node` - first object of the chain.
///
/// # Returns
/// The first object whose probe returned nonzero, or the recursive result.
///
/// # Side effects
/// Five virtual calls per body; one recursive body when all probes fail.
///
/// # Safety
/// Every `+0x30` link must be readable and hold a valid vtable pointer.
///
/// # Confidence
/// high - the body matches the translated [`find_pending_chain_node_80c18390`] after relocation.
pub unsafe fn resolve_chain_probe_80c293c0(node: usize) -> usize {
    let mut current = node;
    let mut probes = 0;
    while probes < 4 {
        if chain_probe(current) != 0 {
            return current;
        }
        current = Rec80c293c0Current::at(current).unk_30() as usize;
        probes += 1;
    }
    if chain_probe(current) != 0 {
        current
    } else {
        platform::in_frame(crate::platform::rel(0x80C2_93C0u32), || resolve_chain_probe_80c293c0(Rec80c293c0Current::at(current).unk_30() as usize))
    }
}

/// Compares the `:` suffix of an object name with a candidate suffix.
///
/// See [`compare_name_suffix_80c18470`] for the shared shape.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c294a0`, address `0x80C294A0`, size 136 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c294a0_FUN_80c294a0.c`.
///
/// # Arguments
/// * `object` - object whose vtable slot `+0x20` returns its name string.
/// * `name` - candidate `C` string.
///
/// # Returns
/// `true` when the two suffixes compare equal.
///
/// # Side effects
/// One virtual call and two string scans.
///
/// # Safety
/// `object` must hold a valid vtable and `name` must be a readable C string.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are named from their calling shape only.
pub unsafe fn compare_name_suffix_80c294a0(object: usize, name: usize) -> bool {
    let mut rhs = name;
    let colon = platform::call2(0x802E_1C40, name as u32, 0x3A) as usize;
    if colon != 0 {
        rhs = colon + 1;
    }

    let lhs_text = vcall1(object, 0x20, object as u32) as usize;
    let lhs_colon = platform::call2(0x802E_1C40, lhs_text as u32, 0x3A) as usize;
    platform::call2(0x802E_1AB4, (lhs_colon + 1) as u32, rhs as u32) == 0
}

/// Clears an object through the base teardown, then releases it if asked.
///
/// Same shape as [`destroy_object_80c09cc0`].
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c29270`, address `0x80C29270`, size 92 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c29270_FUN_80c29270.c`.
///
/// # Confidence
/// high - byte-identical to [`destroy_object_80c0df20`] after relocation.
pub unsafe fn clear_object_80c29270(this: usize, free_it: i32) -> usize {
    if this != 0 {
        platform::call2(0x8015_F800, this as u32, 0);
        if free_it > 0 {
            platform::call1(0x802B_9280, this as u32);
        }
    }
    this
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` first half of a destructor-adapter pair that sits immediately
/// before the actor constructor [`da_en_boss_koopa_demo_cage_c_class_init`] (allocation size `0x6B0`). The sibling
/// [`call_interface_slot_24_80c29590`] differs only in the hidden `r12` adjustment (`+0x24` there,
/// `+0x18` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c29560`, address `0x80C29560`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c29560_FUN_80c29560.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x18`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x18` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x18` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_18_80c29560(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Forwards a state-object destructor through the unresolved stub `0x802DCBFC`.
///
/// `// inferred:` second half of a destructor-adapter pair that sits immediately
/// before the actor constructor [`da_en_boss_koopa_demo_cage_c_class_init`] (allocation size `0x6B0`). The sibling
/// [`call_interface_slot_18_80c29560`] differs only in the hidden `r12` adjustment (`+0x18` there,
/// `+0x24` here).
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c29590`, address `0x80C29590`, size 48 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c29590_FUN_80c29590.c`.
///
/// # Arguments
/// * `param_1` - state object base; `r12` receives `param_1 + 0x24`.
/// * `param_2` - forwarded destructor argument; the C passes it twice.
///
/// # Side effects
/// Reads the descriptor at `param_1 + 0x24` and dispatches it with `param_2`
/// as the receiver.
///
/// # Safety
/// `param_1 + 0x24` must hold a live `{self_adjust, index, table}`
/// descriptor and `param_2`'s vtable chain must be live.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and
/// `bl 0x802DCBFC` are the entire body.
pub unsafe fn call_interface_slot_24_80c29590(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Returns the opaque state word `0x803576B4`.
///
/// A solitary factory: [`clear_object_80c29270`] ends immediately before it and
/// [`resolve_chain_probe_80c293c0`] starts `0xF0` bytes after it. No caller or module
/// relocation names the slot, so the owning registrar stays unknown.
///
/// # Original
/// - Ghidra: `FUN_80c292d0` at `0x80C292D0` (12 bytes)
/// - Synthetic base: `0x80C00000`; this is not a runtime address.
/// - Evidence: `work/ghidra/rel-d_en_bossNP/export/80c292d0_FUN_80c292d0.c`
///
/// # Returns
/// `0x803576B4`, an opaque `main.dol`-range word the export never
/// dereferences.
///
/// # Side effects
/// None. No memory is read or written.
///
/// # Safety
/// Trivially safe; kept `unsafe` to match the module's call convention.
///
/// # Confidence
/// high - the export body is one constant return and the 12-byte size matches
/// `functions.tsv`.
pub unsafe fn return_data_803576b4_80c292d0() -> u32 {
    0x8035_76B4
}
