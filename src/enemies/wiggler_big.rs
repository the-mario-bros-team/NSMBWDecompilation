//! `daEnBigHanachan_c`: 2 functions.
//!
//! Moved from `src/game/enemies.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::enemies::*;


/// Clears the actor's three speed words, restarts the walk clips and seeds the
/// five per-segment angles from the table at `0x80B2ADA0`.
///
/// # Original
/// - Ghidra: `FUN_80a107b0` at `0x80A107B0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a107b0_FUN_80a107b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Writes `+0xE8..+0xF0`, rebinds every segment's clip (through
/// [`fn_80a10730`]) and calls the per-segment angle setter `0x800B6A70`.
///
/// # Safety
/// Every `+0x238` link must be live; the segment count must not exceed the
/// five seeded angles (the export reads past its own local otherwise).
///
/// # Confidence
/// medium - the clears, the table reads and the loop are literal; the angle
/// table's per-segment meaning is inferred from its use.
pub unsafe fn fn_80a107b0(this: usize) {
    let zero = platform::read_u32(crate::platform::rel(EN85_FLOAT_80B2AD90));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(f32::from_bits(zero));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_z(f32::from_bits(zero));

    fn_80a10730(this);

    let angles = [
        read_f32(crate::platform::rel(EN85_FLOAT_80B2ADA0)),
        read_f32(crate::platform::rel(EN85_FLOAT_80B2ADA4)),
        read_f32(crate::platform::rel(EN85_FLOAT_80B2ADA8)),
        read_f32(crate::platform::rel(EN85_FLOAT_80B2ADAC)),
        platform::read_u32(crate::platform::rel(EN85_WORD_80B2ADB0)) as f32,
    ];
    let count = (crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_540() as i32) + 1;
    let mut segment = this + 0x544;
    let mut index = 0i32;
    while index < count {
        // unknown: the export indexes a five-word local; a sixth segment
        // would read past it, so the model substitutes `0.0` there.
        let angle = angles.get(index as usize).copied().unwrap_or(0.0);
        call2_f64(EN85_FN_800B6A70, angle as f64, segment as u32);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Advances one frame of a multi-segment trail actor: side speed, ground probe,
/// angle, landing effect and the per-segment point emitters.
///
/// The step is the module's standard trail shape. The `+0x544` sub-object is
/// asked for a slot-`+0x2C` result; zero halves the lateral speed. The facing
/// byte `+0x348` selects `+/-1.5` from `0x80B35230` for `+0xE8`, gates the
/// `-0x8000 - ang` mirror and is toggled when `0x8006FA40(this + 0x1EC, 0)`
/// reports a wall. The angle itself is `0x801611C0(dy, dx)` of the trail ring's
/// first and last records and reaches the `+0x544` object through
/// `0x800B7510`.
///
/// The landing block compares the previous frame's ground flag `+0x934` with
/// the new `+0x935`, fires only when the probe result is negative, and emits
/// one motion block, one `0x283` sound and one `0x80078410` puff.
///
/// The tail walks `+0x540` chain nodes (`+0x238` link) and, for each, emits the
/// point at `29.0 * (i + 1)` along the `+0x928`-entry ring of `0x1C`-byte
/// records. The interpolation reads the record *before* the block when `k == 0`
/// (`prev = ring - 0x1C`); the shipped code does that unconditionally, so the
/// port keeps the pointer arithmetic and documents it.
///
/// # Original
/// - Ghidra: `FUN_80a10880` at `0x80A10880` (940 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10880_FUN_80a10880.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the trail actor; `+0xAC/B0/B4` position, `+0xE8/EC` velocity pair,
///   `+0x348` facing byte, `+0x38F` ground layer, `+0x540` chain-node count,
///   `+0x544` animation/trail sub-object, `+0x77C` first chain node, `+0x928`
///   ring count, `+0x92C` ring base, `+0x934/935` previous/current ground flags.
///
/// # Side effects
/// Writes the position triple's history (`+0x5C4..+0x5CC`), both ground flags,
/// the ring through [`fn_80a10410`], `+0xE8`/`+0xEC`, and up to `+0x540`
/// per-node records through each node's vtable slot `+0x2C`. Also emits one
/// motion block, one sound and one effect on a landing transition.
///
/// # Safety
/// `this` must be a live actor with the referenced sub-objects; `+0x928` must
/// bound the ring allocation and `+0x540` the `+0x238` chain.
///
/// # Confidence
/// medium - all 235 instructions decode; every offset, constant and callee is
/// literal, but the `+0x544` object and the chain-node classes behind `+0x77C`
/// are unnamed, so the two `+0x2C` vtable slots and the effect arguments are
/// described from their use only.
pub unsafe fn fn_80a10880(this: usize) {
    // observed: `lwz r12,0x544(r3)` / `lwz r12,0x2C(r12)` / `mtspr CTR` /
    // `bctrl` with r3 = this+0x544 and r4 = 0.
    let trail = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_544() as usize;
    let slot = platform::read_u32(trail + 0x2C) as usize;
    let slot_result = call2(slot, (this + 0x544) as u32, 0);

    // observed: `lbz r0,0x348` / `lfsx f1,r4,r0` on 0x80B35230 / `stfs f1,0xE8`
    // then, on a zero slot result, `lfs f0,0xC8(r31)` (0.5) / `fmuls` / `stfs`.
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let speed = read_f32(crate::platform::rel(W156_F32_80B35230) + side * 4);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed);
    if slot_result == 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(speed * read_f32(crate::platform::rel(W156_F32_80B2AE58)));
    }

    let _ = call1(FN_8006CDE0, this as u32);
    let _ = call1(FN_800955F0, this as u32);
    // observed: `bl 0x80072BC0` / `cmpwi r3,0` / `beq` skip.
    if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(read_f32(crate::platform::rel(W156_F32_80B2AD90)));
    }
    // observed: `bl 0x8006FA40` / `cmpwi r3,0` / `beq` skip; then
    // `xori r0,r0,1` / `stb`.
    if call2(FN_8006FA40, (this + 0x1EC) as u32, 0) != 0 {
        let flipped = crate::game::layouts::DActor::at(this as usize).facing() ^ 1;
        crate::game::layouts::DActor::at(this as usize).set_facing(flipped);
    }

    // observed: three `lfs`/`stfs` pairs copying +0xAC/B0/B4 to +0x5C4/5C8/5CC.
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_5c4(crate::game::layouts::DBaseActor::at(this as usize).pos().x().to_bits());
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_5c8(crate::game::layouts::DBaseActor::at(this as usize).pos().y().to_bits());
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_5cc(crate::game::layouts::DBaseActor::at(this as usize).pos().z().to_bits());
    let _ = call1(crate::platform::rel(W156_FN_80A10410), this as u32);

    // observed: `lwz r3,0x92C` then `lfs f3,0(r3)` / `lfs f2,0x1C(r3)` /
    // `lfs f1,4(r3)` / `lfs f0,0x20(r3)` / two `fsubs` / `bl 0x801611C0`.
    let ring = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_92c() as usize;
    let dy = read_f32(ring + 4) - read_f32(ring + 0x20);
    let dx = read_f32(ring) - read_f32(ring + 0x1C);
    let mut angle = w156_call_ff(FN_801611C0, dy, dx) as u16 as i16;
    // observed: `lbz r0,0x348` / `cmpli r0,1` / `bne` skip / `subfic r0,r4,-0x8000`
    // / `extsh r4,r0`.
    if crate::game::layouts::DActor::at(this as usize).facing() == 1 {
        angle = (angle as i32).wrapping_neg().wrapping_sub(0x8000) as i16;
    }
    let _ = call2(W156_FN_800B7510, (this + 0x544) as u32, angle as i32 as u32);

    // observed: `lbz r0,0x935` / `stb r0,0x934`; `lfs f1,0(r31)` = 0.0f stored
    // as the probe output seed.
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_934(crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_935());
    let mut probe = crate::platform::GuestLocal::new( read_f32(crate::platform::rel(W156_F32_80B2AD90)));
    let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y() + read_f32(crate::platform::rel(W156_F32_80B2AE5C));
    let layer = crate::game::layouts::DActor::at(this as usize).layer() as u32;
    // observed: `bl 0x80075270` / `cmpwi r3,0` / `beq`.
    if w156_call_ffuu(FN_80075270, x, y, layer, ((probe.as_mut_ptr() as *mut f32)) as u32) == 0 {
        crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_935(0);
        let _ = w156_call_ffuu(
            W156_FN_80075560,
            x,
            y,
            layer,
            ((probe.as_mut_ptr() as *mut f32)) as u32,
        );
    } else {
        crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_935(1);
    }

    // observed: `lbz r3,0x935` / `lbz r0,0x934` / `cmp` / `beq` skip, then
    // `lfs f2,8(r1)` / `fcmpo cr0,f2,f0` against 0.0f / `bge` skip.
    if crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_935() != crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_934()
        && *probe < read_f32(crate::platform::rel(W156_F32_80B2AD90))
    {
        let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
        position[0] = x.to_bits();
        position[1] = probe.to_bits();
        position[2] = read_f32(crate::platform::rel(W156_F32_80B2AE60)).to_bits();
        let one = read_f32(crate::platform::rel(W156_F32_80B2AE64)).to_bits();
        let mut scale = crate::platform::GuestLocal::new( [one; 3]);
        // observed: `lwz r3,-0x6118(r3=0x80430000)` / `addi r4,r1,0x3C` /
        // `rlwinm r0,r0,16,0,15` / `ori r5,r0,6` / `li r6,-1` / `addi r7,r1,0x30`.
        let scene = platform::read_u32(W156_PTR_80429EE8);
        let packed = ((crate::game::layouts::DActor::at(this as usize).layer() as u32) << 16) | 6;
        let _ = call5(
            W156_FN_800929F0,
            scene,
            position.as_mut_ptr() as u32,
            packed,
            0xFFFF_FFFF,
            scale.as_mut_ptr() as u32,
        );
        // observed: `lwz r27,-0x62A0(r4=0x80430000)` / `addi r3,r1,0x10` /
        // `addi r4,r28,0xAC` / `bl 0x8006A4B0`.
        let sound = platform::read_u32(W156_PTR_80429D60);
        let mut vector = crate::platform::GuestLocal::new( [0u32; 3]);
        let _ = call2(FN_8006A4B0, vector.as_mut_ptr() as u32, (this + 0xAC) as u32);
        let _ = call4(
            FN_80198C30,
            sound,
            0x283,
            vector.as_mut_ptr() as u32,
            0,
        );
        let _ = w156_call_ffuu(
            W156_FN_80078410,
            x,
            *probe,
            platform::read_u32(W155_PTR_80429DD0),
            6,
        );
    }

    let _ = call1(W156_FN_801C14C0, (this + 0xE8) as u32);

    // observed: `lwz r30,0x77C(r28)` / `li r29,0` / loop test
    // `cmp r29,*(0x540)` / `blt`.
    let per_node = read_f32(crate::platform::rel(W156_F32_80B2AD9C));
    let mut node = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_77c() as usize;
    let node_count = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_540() as i32;
    let mut index = 0i32;
    while index < node_count {
        // observed: `lwz r3,0x928` / `addi r0,r29,1` / `xoris r0,r0,0x8000` /
        // `lfd f0,0x68` / `fsubs f0,f0,f30` / `fmuls f0,f31,f0`.
        let ring_count = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_928();
        let ring = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_92c() as usize;
        let target = per_node * ((index + 1) as f32);
        let mut accumulated = 0.0f32;
        let mut record = ring;
        let mut k = 0i32;
        while k < ring_count {
            // observed: `lfs f0,0x10(r4)` / `fadds f1,f1,f0`.
            let segment = accumulated + read_f32(record + 0x10);
            // observed: `fcmpo cr0,f0,f1` / `bge` skip.
            if target < segment {
                // observed: `addi r0,r7,-1` / `mulli r0,r0,0x1C` for `prev`.
                let previous = (record as isize - 0x1C) as usize;
                let t = (target - accumulated) / (segment - accumulated);
                let px = read_f32(previous);
                let py = read_f32(previous + 4);
                let cx = read_f32(record);
                let cy = read_f32(record + 4);
                let point_x = px + (cx - px) * t;
                let point_y = py + (cy - py) * t;
                let mut rec = crate::platform::GuestLocal::new( [0u32; 8]);
                let rec_addr = rec.as_mut_ptr() as usize;
                write_f32(rec_addr, point_x);
                write_f32(rec_addr + 4, point_y);
                platform::write_u16(rec_addr + 8, platform::read_u16(previous + 8));
                platform::write_u16(rec_addr + 0xA, platform::read_u16(previous + 0xA));
                platform::write_u16(rec_addr + 0xC, platform::read_u16(previous + 0xC));
                // observed: `lwz r0,-8(r5)` / `stw r0,0x5C(r1)` and
                // `lha r0,-4(r5)` / `sth r0,0x60(r1)`.
                platform::write_u32(rec_addr + 0x14, platform::read_u32(record - 8));
                platform::write_u16(rec_addr + 0x18, platform::read_u16(record - 4));
                // observed: `lwz r12,0(r30)` / `lwz r12,0x2C(r12)` / `bctrl`
                // with r3 = node, r4 = &rec.
                let vtable = platform::read_u32(node) as usize;
                let emit = platform::read_u32(vtable + 0x2C) as usize;
                let _ = call2(emit, node as u32, rec_addr as u32);
                break;
            }
            accumulated = segment;
            record += 0x1C;
            k += 1;
        }
        // observed: `lwz r30,0x238(r30)` / `addi r29,r29,1`.
        node = platform::read_u32(node + 0x238) as usize;
        index += 1;
    }
}
