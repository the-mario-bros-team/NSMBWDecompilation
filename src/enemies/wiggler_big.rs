//! `daEnBigHanachan_c`: 24 functions.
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

    platform::in_frame(crate::platform::rel(0x80A1_0730u32), || fn_80a10730(this));

    let angles = [
        read_f32(crate::platform::rel(EN85_FLOAT_80B2ADA0)),
        read_f32(crate::platform::rel(EN85_FLOAT_80B2ADA4)),
        read_f32(crate::platform::rel(EN85_FLOAT_80B2ADA8)),
        read_f32(crate::platform::rel(EN85_FLOAT_80B2ADAC)),
        read_f32(crate::platform::rel(EN85_WORD_80B2ADB0)),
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


/// Normalises a state/name descriptor: builds its name object and, for a
/// positive mode, hands it to the engine's second callback.
///
/// # Original
/// - Ghidra: `FUN_80a111b0` at `0x80A111B0` (88 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a111b0_FUN_80a111b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is accepted and returned unchanged.
/// * `mode` - only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the guard, both calls and the argument order are literal.
pub unsafe fn fn_80a111b0(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Second, byte-identical copy of [`fn_80a111b0`]; the export contains the
/// same five instructions at both addresses.
///
/// # Original
/// - Ghidra: `FUN_80a11210` at `0x80A11210` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11210_FUN_80a11210.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `descriptor` - state/name object; zero is accepted and returned unchanged.
/// * `mode` - only a positive value triggers the second callback.
///
/// # Returns
/// The same `descriptor` pointer.
///
/// # Side effects
/// Writes the name vtable, string and id through `0x8015F800` and may call
/// `0x802B9280` on the object.
///
/// # Safety
/// `descriptor` must point at a writable state object.
///
/// # Confidence
/// high - the instruction sequence is identical to [`fn_80a111b0`].
pub unsafe fn fn_80a11210(descriptor: usize, mode: i32) -> u32 {
    if descriptor != 0 {
        call2(FN_8015F800, descriptor as u32, 0);
        if mode > 0 {
            call1(FN_802B9280, descriptor as u32);
        }
    }
    descriptor as u32
}

/// Returns the fixed descriptor pointer `0x80357BF4` in the `main.dol` data
/// section. The constant producer of this actor block.
///
/// # Original
/// - Ghidra: `FUN_80a11270` at `0x80A11270` (12 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11270_FUN_80a11270.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Returns
/// `0x80357BF4`, the same word on every call.
///
/// # Side effects
/// None.
///
/// # Safety
/// Safe to call; no target memory is touched.
///
/// # Confidence
/// high - the single constant return is literal.
pub unsafe fn fn_80a11270() -> u32 {
    0x8035_7BF4
}

/// Walks the `+0x30` child chain while the child's vtable slot `+0xC` reports
/// "not ready" and returns the parent of the first ready child.
///
/// The export shows five unrolled checks followed by a self-recursion; that is
/// the compiler's form of the plain loop below. The last node with a ready
/// child is returned, so the caller gets the owner of the live sub-object.
///
/// # Original
/// - Ghidra: `FUN_80a11360` at `0x80A11360` (224 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11360_FUN_80a11360.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `node` - object whose `+0x30` field links to the next object in the chain.
///
/// # Returns
/// The node whose child reports ready through vtable slot `+0xC`.
///
/// # Side effects
/// Calls one virtual method per link; no memory is written here.
///
/// # Safety
/// Every `+0x30` link must point at an object with a readable vtable whose
/// slot `+0xC` is a `fn(this)` returning a word.
///
/// # Confidence
/// medium - the loop and the two dereferences are explicit; the meaning of the
/// `+0xC` result is inferred from the `== 0` test.
pub unsafe fn fn_80a11360(node: usize) -> usize {
    let mut current = node;
    loop {
        let child = platform::read_u32(current + 0x30) as usize;
        let child_vtable = platform::read_u32(child) as usize;
        let probe = platform::read_u32(child_vtable + 0xC) as usize;
        if call1(probe, child as u32) != 0 {
            return current;
        }
        current = child;
    }
}

/// Tests whether this actor's type name equals `other` after both have been
/// reduced to the part after their last `:`.
///
/// The engine stores names as `Class::StateID_<Name>`; comparing the tail
/// after the final colon makes the predicate independent of the class prefix.
///
/// # Original
/// - Ghidra: `FUN_80a11440` at `0x80A11440` (136 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11440_FUN_80a11440.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `name_object` - object whose vtable slot `+0x20` returns its `char*` name.
/// * `other` - candidate name string.
///
/// # Returns
/// `true` when the two suffixes are equal.
///
/// # Side effects
/// None; both library calls are pure.
///
/// # Safety
/// Both strings must be NUL-terminated and contain a `:`; the export does not
/// check the `strrchr` result before adding one.
///
/// # Confidence
/// medium - `0x802E1C40`/`0x802E1AB4` are the module's established `strrchr`/
/// `strcmp`, but the `+0x20` name accessor is inferred from the call shape.
pub unsafe fn fn_80a11440(name_object: usize, other: usize) -> bool {
    let mut tail = other as u32;
    let colon = call2(FN_802E1C40, other as u32, 0x3A);
    if colon != 0 {
        tail = colon + 1;
    }

    let vtable = platform::read_u32(name_object) as usize;
    let get_name = platform::read_u32(vtable + 0x20) as usize;
    let own_name = call1(get_name, name_object as u32);
    let own_colon = call2(FN_802E1C40, own_name, 0x3A);
    call2(FN_802E1AB4, own_colon + 1, tail) == 0
}

/// Deleting-destructor forwarder; one of the block's two 48-byte thunks.
///
/// # Original
/// - Ghidra: `FUN_80a11500` at `0x80A11500` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11500_FUN_80a11500.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x18` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a11500(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x18`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x18);
}

/// Second copy of the deleting-destructor forwarder [`fn_80a11500`].
///
/// # Original
/// - Ghidra: `FUN_80a11530` at `0x80A11530` (48 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a11530_FUN_80a11530.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// * `param_1` - state object base.
/// * `param_2` - forwarded destructor argument.
///
/// # Side effects
/// Calls `0x802DCBFC(param_2, param_2, param_1)`.
///
/// # Safety
/// The hidden `r12` operand must be valid; `interface_call` models it.
///
/// # Confidence
/// high - `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24` and `bl 0x802DCBFC`
/// are the entire body; `interface_call` builds the `+0x24` descriptor
/// from `param_1` and forwards `param_2` as the receiver.
pub unsafe fn fn_80a11530(param_1: u32, param_2: u32) {
    // observed: `mr r5,r3`, `mr r3,r4`, `addi r12,r5,0x24`, `bl 0x802DCBFC`.
    crate::game::bases::interface_call_thunk::<u32>(param_1 as usize, param_2, 0x24);
}

/// Allocates and initialises the `0x938`-byte actor whose class vtable is
/// `0x80B35238`.
///
/// The constructor is bracketed by the `_savegpr_27`/`_restgpr_27` pair, which
/// the export prints as calls to `0x802DCD74`/`0x802DCDC0`; the exit appears
/// *outside* the allocation guard, so a failed allocation still reaches it with
/// a null `r3`.
///
/// Inside the guard the object is built in five layers:
///
/// 1. `+0x524` transform object (`0x80069020`) and the model handle at
///    `+0x540`;
/// 2. the `+0x544` holder: vtable `0x803158D8`, zero `+0x548`, matrix at
///    `+0x54C` and animation holder at `+0x58C` with vtable `0x80B330E0`;
/// 3. a copy of the current spawn position `+0xAC..+0xB4` into
///    `+0x5C4..+0x5CC`, three zero halfwords at `+0x5D0..+0x5D4`, and the two
///    `0x8008C200` sub-objects at `+0x608` and `+0x6AC`;
/// 4. the self-link `+0x768`, the word `1` at `+0x76C`, a zero halfword at
///    `+0x774`, the data word from `0x80B2AD90` at `+0x778`, then the rig call
///    `0x800B6830(<float at 0x8042C5C8>, &holder, &+0x5C4, &+0x5D0)`;
/// 5. the final vtable `0x8031588C`, the `+0x7BC` holder (`0x80168D10`,
///    vtable `0x80B354B8`), the `+0x7F4` transform object (`0x802D7AA0`,
///    vtable `0x80329958`), the zero block `+0x908..+0x918`, and the last
///    vtable `0x803157D8` with `+0x91C`, `+0x920` (self) and the zero block
///    `+0x924..+0x935`.
///
/// The float argument reaches `0x800B6830` as an `f64` because the callee
/// takes a promoted single-precision value; the body re-reads it as `f32`.
///
/// # Original
/// - Ghidra: `FUN_80a0f220` at `0x80A0F220` (460 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f220_FUN_80a0f220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74` entry call and the `0x802DCDC0` exit
///   call; they are the `_savegpr_27`/`_restgpr_27` pair and neither reads a
///   parameter.
///
/// # Returns
/// The new actor, or `0` when the allocation failed. `mr r3,r29` before
/// `_restgpr_27` publishes the allocation; the export prints that value as the
/// exit call's argument.
///
/// # Side effects
/// Allocates `0x938` bytes, initialises three holder sub-objects, copies the
/// spawn position, and performs the rig attachment call.
///
/// # Safety
/// The allocator, the base constructor, all holder initialisers and the rig
/// call must be callable, and the data words at `0x80B2AD90` and `0x8042C5C8`
/// must be readable.
///
/// # Confidence
/// medium - every store and call is literal, but the float argument is
/// reconstructed from its promoted form.
pub unsafe fn fn_80a0f220() -> usize {
    let object = call1(EN83_FN_801628C0, 0x938) as usize;
    if object != 0 {
        call1(EN83_FN_80094E80, object as u32);
        platform::write_u32(object + 0x60, crate::platform::rel(EN83_VT_80B35238));
        call1(EN83_FN_80069020, (object + 0x524) as u32);

        // observed: the spawn position is read before the holder overwrites it.
        let x = platform::read_u32(object + 0xAC);
        let y = platform::read_u32(object + 0xB0);
        let z = platform::read_u32(object + 0xB4);
        let holder = object + 0x544;

        platform::write_u32(holder, EN83_VT_803158D8);
        platform::write_u32(object + 0x548, 0);
        call1(EN83_FN_80169CD0, (object + 0x54C) as u32);
        call1(EN83_FN_80168D10, (object + 0x58C) as u32);
        platform::write_u32(object + 0x58C, crate::platform::rel(EN83_VT_80B330E0));
        platform::write_u32(object + 0x5C4, x);
        platform::write_u32(object + 0x5C8, y);
        platform::write_u32(object + 0x5CC, z);
        platform::write_u16(object + 0x5D0, 0);
        platform::write_u16(object + 0x5D2, 0);
        platform::write_u16(object + 0x5D4, 0);

        call1(EN83_FN_8008C200, (object + 0x608) as u32);
        call1(EN83_FN_8008C200, (object + 0x6AC) as u32);
        platform::write_u32(object + 0x768, object as u32);
        platform::write_u32(object + 0x76C, 1);

        platform::write_u16(object + 0x774, 0);
        let word = platform::read_u32(crate::platform::rel(EN83_DAT_80B2AD90));
        platform::write_u32(object + 0x778, word);
        platform::write_u32(object + 0x77C, 0);
        // observed: Ghidra prints the first argument as a double because the
        // callee takes a promoted float; the value itself is a 32-bit float.
        let scale = platform::read_f32(EN83_FLOAT_8042C5C8) as f64;
        call4_f64(
            EN83_FN_800B6830,
            scale,
            holder as u32,
            (object + 0x5C4) as u32,
            (object + 0x5D0) as u32,
        );

        platform::write_u32(holder, EN83_VT_8031588C);
        call1(EN83_FN_80168D10, (object + 0x7BC) as u32);
        platform::write_u32(object + 0x7BC, crate::platform::rel(EN83_VT_80B354B8));
        call1(EN83_FN_802D7AA0, (object + 0x7F4) as u32);
        platform::write_u32(object + 0x7F4, EN83_VT_80329958);

        platform::write_u32(object + 0x908, 0);
        platform::write_u32(object + 0x90C, 0);
        platform::write_u8(object + 0x910, 0);
        platform::write_u8(object + 0x911, 0);
        platform::write_u32(object + 0x914, 0);
        platform::write_u32(object + 0x918, 0);

        platform::write_u32(holder, EN83_VT_803157D8);
        platform::write_u32(object + 0x91C, EN83_VT_80315828);
        platform::write_u32(object + 0x920, holder as u32);
        platform::write_u32(object + 0x924, 0);
        platform::write_u32(object + 0x92C, 0);
        platform::write_u32(object + 0x930, 0);
        platform::write_u8(object + 0x934, 0);
        platform::write_u8(object + 0x935, 0);
    }
    object
}

/// Registers the segmented actor's 400-entry trail history.
///
/// The record count `400` goes to `+0x928`; `0x802B9250` allocates `0x2BD0`
/// bytes (`400 * 0x1C`) and `0x802DC7E0` registers them as a record array with
/// element size `0x1C`, element callback [`fn_80a101e0`] and the element table
/// at `0x80A101D0`. The registered block is stored at `+0x92C`.
///
/// # Original
/// - Ghidra: `FUN_80a10170` at `0x80A10170` (92 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10170_FUN_80a10170.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Writes `+0x928` and `+0x92C`, allocates `0x2BD0` bytes and registers the
/// record array. Leaks the block when `0x802DC7E0` fails.
///
/// # Safety
/// `this` must be a live actor and the allocator pair must be usable.
///
/// # Confidence
/// medium - the count, element size, allocator pair and both stores are
/// literal; the record layout itself is only known from its consumers
/// (`fn_80a10410`, `fn_80a10220`).
pub unsafe fn fn_80a10170(this: usize) {
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_928((400) as i32);
    let block = call1(EN85_FN_802B9250, 0x2BD0);
    let registered = call5(
        EN85_FN_802DC7E0,
        block,
        crate::platform::rel(EN85_DAT_80A101D0) as u32,
        crate::platform::rel(EN85_FN_80A101E0) as u32,
        0x1C,
        400,
    );
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_92c(registered);
}

/// Releases the trail block created by [`fn_80a10170`].
///
/// # Original
/// - Ghidra: `FUN_80a101e0` at `0x80A101E0` (64 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a101e0_FUN_80a101e0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `block`: the trail block; zero is accepted.
/// - `count`: only a positive count releases the block.
///
/// # Returns
/// The same `block` pointer, so the caller can chain the release.
///
/// # Side effects
/// Calls the heap release `0x802B9280` when both guards pass.
///
/// # Safety
/// `block` must be a live allocation of the module's heap.
///
/// # Confidence
/// high - the two guards, the release call and the returned argument are
/// literal in the export.
pub unsafe fn fn_80a101e0(block: usize, count: i32) -> u32 {
    if block != 0 && count > 0 {
        // observed: the export drops the argument; `r3` still holds `block`.
        call1(EN85_FN_802B9280, block as u32);
    }
    block as u32
}

/// Shifts the trail ring one record toward the tail and seeds the head record
/// from the actor's `+0x5C4`/`+0x5C8` position.
///
/// The two pointer walks start at records `count-1` and `count-2` and move
/// backwards one record per step, so record `i` receives record `i-1`. The
/// head record then gets the current X/Y, the three angle halfwords
/// `+0x5D0..+0x5D4`, the segment length from `0x802BE470` and the per-segment
/// angle pair from `0x800708C0`/`0x80070820`. When the side byte `+0x348` is
/// zero the stored halfword angle is negated.
///
/// # Original
/// - Ghidra: `FUN_80a10410` at `0x80A10410` (380 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10410_FUN_80a10410.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor (`+0x928` count, `+0x92C` block).
///
/// # Side effects
/// Writes the whole record ring and refreshes the head record's angle fields.
///
/// # Safety
/// `+0x92C` must point at a block of at least `count * 0x1C` bytes and the
/// animation holder at `+0x1EC` must be live.
///
/// # Confidence
/// medium - every field copy, the `sqrt`, the two angle queries and the
/// negation are literal; the record field roles are inferred from the two
/// functions that consume them (`fn_80a10220`, `fn_80a10880`).
pub unsafe fn fn_80a10410(this: usize) {
    let count = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_928();
    let ring = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_92c() as usize;
    let stride = 0x1Cisize;

    // observed: the two pointers are seeded from `count - 1` and `count - 2`
    // even when the loop body never runs, so the signed arithmetic is kept.
    let mut dst = (ring as isize + (count as isize - 1) * stride) as usize;
    let mut src = (ring as isize + (count as isize - 2) * stride) as usize;
    let mut index = 0i32;
    while index < count - 1 {
        platform::write_u32(dst, platform::read_u32(src));
        platform::write_u32(dst + 4, platform::read_u32(src + 4));
        platform::write_u16(dst + 8, platform::read_u16(src + 8));
        platform::write_u16(dst + 10, platform::read_u16(src + 10));
        platform::write_u16(dst + 12, platform::read_u16(src + 12));
        platform::write_u32(dst + 16, platform::read_u32(src + 16));
        platform::write_u32(dst + 20, platform::read_u32(src + 20));
        platform::write_u16(dst + 24, platform::read_u16(src + 24));
        dst = (dst as isize - stride) as usize;
        src = (src as isize - stride) as usize;
        index += 1;
    }

    let record = ring;
    let y = read_f32(this + 0x5C8);
    // observed: the export subtracts `+0x5CC` from itself, so this term is
    // always zero and is kept only to mirror the distance expression.
    let cancelled = read_f32(this + 0x5CC) - read_f32(this + 0x5CC);
    let previous_x = read_f32(record + 0x1C);
    let previous_y = read_f32(record + 0x20);
    let dx = read_f32(this + 0x5C4) - previous_x;
    let dy = y - previous_y;

    write_f32(record, read_f32(this + 0x5C4));
    write_f32(record + 4, y);
    platform::write_u16(record + 8, crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_5d0());
    platform::write_u16(record + 10, crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_5d2());
    platform::write_u16(record + 12, crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_5d4());

    let length = call1_f64_ret_f32(
        EN85_FN_802BE470,
        (cancelled * cancelled + dx * dx + dy * dy) as f64,
    );
    write_f32(record + 16, length);

    let angle = call2(
        EN85_FN_800708C0,
        (this + 0x1EC) as u32,
        0,
    ) as u16;
    platform::write_u16(record + 24, angle);
    // observed 0x80A10550: `getSakaUpDown` returns in r3, stored with `stw`.
    let rate = call2(
        EN85_FN_80070820,
        (this + 0x1EC) as u32,
        crate::game::layouts::DActor::at(this as usize).facing() as u32,
    );
    platform::write_u32(record + 20, rate);

    // observed: the head record's halfword angle is stored negated on side 0.
    if crate::game::layouts::DActor::at(this as usize).facing() == 0 {
        let stored = platform::read_u16(record + 24);
        platform::write_u16(record + 24, 0u16.wrapping_sub(stored));
    }
}

/// Binds both collision descriptors and both walk clips on every segment of
/// the trail actor.
///
/// # Original
/// - Ghidra: `FUN_80a10590` at `0x80A10590` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10590_FUN_80a10590.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Calls the descriptor binder `0x8006D090` once on `+0x1EC`, then
/// `0x800B66F0`/`0x800B6790` on every segment.
///
/// # Safety
/// Every `+0x238` link must point at a live segment.
///
/// # Confidence
/// medium - the loop, the two descriptors and both binder calls are literal;
/// what the two descriptors select is not printed in the export.
pub unsafe fn fn_80a10590(this: usize) {
    call5(
        FN_8006D090,
        (this + 0x1EC) as u32,
        this as u32,
        crate::platform::rel(EN85_DAT_80B2ADBC) as u32,
        0,
        crate::platform::rel(EN85_DAT_80B2ADC8) as u32,
    );

    let count = (crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_540() as i32) + 1;
    let mut segment = this + 0x544;
    let mut index = 0i32;
    while index < count {
        call2(FN_800B66F0, segment as u32, crate::platform::rel(EN85_DAT_80B2ADD4) as u32);
        call2(FN_800B6790, segment as u32, crate::platform::rel(EN85_DAT_80B2ADF8) as u32);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Recomputes the two offset pairs of every segment from its target object.
///
/// Segment `+0xE0`/`+0xE4` and `+0x184`/`+0x188` become
/// `(base + offset) - target`, where the base pair is `+0x80`/`+0x84`, the
/// offsets are `+0x214..+0x220` and the target is the object at `+0x224`.
///
/// # Original
/// - Ghidra: `FUN_80a10630` at `0x80A10630` (144 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10630_FUN_80a10630.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Writes four `f32` pairs across the segment chain.
///
/// # Safety
/// Every `+0x238` link and every `+0x224` target must be live.
///
/// # Confidence
/// medium - both pairs and all eight offsets are literal; the pair roles
/// (segment-local versus world offsets) are inferred from the two consumers.
pub unsafe fn fn_80a10630(this: usize) {
    let count = (crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_540() as i32) + 1;
    let mut segment = this + 0x544;
    let mut index = 0i32;
    while index < count {
        let target = platform::read_u32(segment + 0x224) as usize;
        write_f32(
            segment + 0xE0,
            (read_f32(segment + 0x80) + read_f32(segment + 0x214)) - read_f32(target + 0xAC),
        );
        write_f32(
            segment + 0xE4,
            (read_f32(segment + 0x84) + read_f32(segment + 0x218)) - read_f32(target + 0xB0),
        );
        // observed: the export reloads the target height here; it cannot
        // change between the two pairs because nothing in between writes it.
        write_f32(
            segment + 0x184,
            (read_f32(segment + 0x80) + read_f32(segment + 0x21C)) - read_f32(target + 0xAC),
        );
        write_f32(
            segment + 0x188,
            (read_f32(segment + 0x84) + read_f32(segment + 0x220)) - read_f32(target + 0xB0),
        );
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Resets the two matrix blocks of every segment.
///
/// # Original
/// - Ghidra: `FUN_80a106c0` at `0x80A106C0` (108 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a106c0_FUN_80a106c0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the segmented trail actor.
///
/// # Side effects
/// Calls `0x8008C380` twice per segment (`+0xC4` and `+0x168`).
///
/// # Safety
/// Every `+0x238` link must point at a live segment.
///
/// # Confidence
/// high - the loop bound, both offsets and the callee are literal.
pub unsafe fn fn_80a106c0(this: usize) {
    let count = (crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_540() as i32) + 1;
    let mut segment = this + 0x544;
    let mut index = 0i32;
    while index < count {
        call1(FN_8008C380, (segment + 0xC4) as u32);
        call1(FN_8008C380, (segment + 0x168) as u32);
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Starts the `walk_normal` clip and the `+0x48` animation on every segment.
///
/// The actor pointer is the incoming `r3` (`mr r27,r3` right after the
/// `0x802DCD74` `_savegpr_27` prologue); the matching `0x802DCDC0` exit is
/// `_restgpr_27`.
///
/// # Original
/// - Ghidra: `FUN_80a10730` at `0x80A10730` (120 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10730_FUN_80a10730.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls; they are the
///   `_savegpr_27`/`_restgpr_27` pair.
///
/// # Arguments
/// * `this` - the live trail actor.
///
/// # Side effects
/// Binds one clip per segment through `0x800B69F0` and one animation through
/// `0x80168FE0`, then closes the frame.
///
/// # Safety
/// `this` must be the live trail actor.
///
/// # Confidence
/// medium - the frame pair, the loop and both callees are literal; the
/// `walk_normal` string is named by the export.
pub unsafe fn fn_80a10730(this: usize) {
    let count = (crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_540() as i32) + 1;
    let mut segment = this as usize + 0x544;
    let mut index = 0i32;
    while index < count {
        call3_f64(
            EN85_FN_800B69F0,
            read_f32(crate::platform::rel(EN85_FLOAT_80B2AD90)) as f64,
            segment as u32,
            crate::platform::rel(EN85_STR_80B35600) as u32,
        );
        call2_f64(
            FN_80168FE0,
            read_f32(crate::platform::rel(EN85_FLOAT_80B2AD90)) as f64,
            (segment + 0x48) as u32,
        );
        segment = platform::read_u32(segment + 0x238) as usize;
        index += 1;
    }
}

/// Runs the `+0x24` vtable step over the `+0x544` holder chain.
///
/// # Original
/// - Ghidra: `FUN_80a0ffd0` at `0x80A0FFD0` (112 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0ffd0_FUN_80a0ffd0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x540` is the last holder index and `+0x544`
///   the first holder. Each holder links the next at `+0x238`.
///
/// # Side effects
/// Calls slot `+0x24` once per holder; nothing local is written.
///
/// # Safety
/// Every linked holder and its vtable must be live.
///
/// # Confidence
/// medium - the loop bound `+0x540 + 1`, the link word and the slot are
/// literal; the slot's role is inferred.
pub unsafe fn fn_80a0ffd0(this: usize) {
    let count = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_540() as i32 + 1;
    let mut holder = this + 0x544;
    for _ in 0..count {
        let vtable = platform::read_u32(holder) as usize;
        call1(platform::read_u32(vtable + 0x24) as usize, holder as u32);
        holder = platform::read_u32(holder + 0x238) as usize;
    }
}

/// Applies the five per-holder scales to the `+0x544` holder chain.
///
/// # Original
/// - Ghidra: `FUN_80a0f8b0` at `0x80A0F8B0` (192 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f8b0_FUN_80a0f8b0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x540` is the last holder index, `+0x544` the
///   first holder and `+0x524` the shared model owner.
///
/// # Side effects
/// Calls slot `+0x0C` and the scale setter `0x800B6A70` once per holder.
///
/// # Safety
/// Every linked holder and its vtable must be live.
///
/// # Confidence
/// medium - the five constant scales, the slot call, the `f1` scale store and
/// the `+0x238` link are literal; the chain slot roles are inferred.
pub unsafe fn fn_80a0f8b0(this: usize) {
    // observed: five stack floats; the loop indexes past them when the chain is
    // longer, exactly as the original does.
    let scales = [
        read_f32(crate::platform::rel(W132_DAT_80B2ADA0)),
        read_f32(crate::platform::rel(W132_DAT_80B2ADA4)),
        read_f32(crate::platform::rel(W132_DAT_80B2ADA8)),
        read_f32(crate::platform::rel(W132_DAT_80B2ADAC)),
        read_f32(crate::platform::rel(W132_DAT_80B2ADB0)),
    ];
    // observed 0x80A0F8F0..0x80A0F938: the five seeds live at `r1+8` and `r31`
    // walks that slot by four bytes per holder, so a longer chain reads the
    // guest stack. Model the slot with `at_frame` and index guest memory rather
    // than a Rust slice, which would panic past five.
    let mut scales = crate::platform::GuestLocal::at_frame(8, scales);
    let scales_base = scales.as_mut_ptr() as usize;
    let count = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_540() as i32 + 1;
    let mut holder = this + 0x544;
    for index in 0..count {
        let vtable = platform::read_u32(holder) as usize;
        call2(
            platform::read_u32(vtable + 0x0C) as usize,
            holder as u32,
            (this + 0x524) as u32,
        );
        let scale = read_f32(scales_base + index as usize * 4);
        w132_call_fu(W132_FN_800B6A70, scale, holder as u32);
        holder = platform::read_u32(holder + 0x238) as usize;
    }
}

/// Selects the low or high speed from bit 0 of `+4` and publishes it to the two
/// in-REL globals before the spawn step.
///
/// # Original
/// - Ghidra: `FUN_80a0f970` at `0x80A0F970` (156 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f970_FUN_80a0f970.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; bit 0 of the word at `+4` selects `1.5` over `1.0`, and
///   `+0x394` is the owner object dispatched through slot `+0x10`.
///
/// # Side effects
/// Writes `0x80B35230` and its negation to `0x80B35234`, dispatches the owner's
/// slot `+0x10`, calls `0x80A10630` and `0x80064F50(this, 0)`.
///
/// # Safety
/// The `+0x394` object and its vtable must be live.
///
/// # Confidence
/// medium - the selector, both constants, both global stores and all three
/// calls are literal; the globals' consumers are outside this body.
pub unsafe fn fn_80a0f970(this: usize) -> u32 {
    let selected = if platform::read_u32(this + 4) & 1 != 0 {
        read_f32(crate::platform::rel(W132_DAT_80B2AD98))
    } else {
        read_f32(crate::platform::rel(W132_DAT_80B2AD94))
    };
    write_f32(crate::platform::rel(W132_DAT_80B35230), selected);
    write_f32(crate::platform::rel(W132_DAT_80B35234), -selected);

    w131_vt(this + 0x394, 0x10);
    call1(crate::platform::rel(W132_FN_80A10630), this as u32);
    call2(W132_FN_80064F50, this as u32, 0);
    1
}

/// Resets the `0x8016A960` holder, runs the three binders and finishes the
/// holder.
///
/// # Original
/// - Ghidra: `FUN_80a0f5a0` at `0x80A0F5A0` (104 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f5a0_FUN_80a0f5a0.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x524` is the holder reset and finished here.
///
/// # Side effects
/// Calls `0x8016A960(this+0x524, -1, *(0x80377C48), 0, 0x20, 0)`, then
/// `0x80A0F610`, `0x80A0F8B0`, `0x80A10170` and `0x8016A9B0`.
///
/// # Safety
/// The holder and all four callees must be live.
///
/// # Confidence
/// high - the six push registers, the three binder calls and the holder finish
/// are literal.
pub unsafe fn fn_80a0f5a0(this: usize) {
    call6(
        W132_FN_8016A960,
        (this + 0x524) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W132_WORD_80377C48),
        0,
        0x20,
        0,
    );
    call1(crate::platform::rel(W132_FN_80A0F610), this as u32);
    call1(crate::platform::rel(W132_FN_80A0F8B0), this as u32);
    call1(crate::platform::rel(W132_FN_80A10170), this as u32);
    call1(W132_FN_8016A9B0, (this + 0x524) as u32);
}

/// Spawn-time store block of the `0x80A0F490` actor: extents, scale pairs and
/// the state token dispatch.
///
/// # Original
/// - Ghidra: `FUN_80a0f490` at `0x80A0F490` (264 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f490_FUN_80a0f490.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the actor; `+0x4FC` the flag word, `+0x114`/`+0xF8` the two scalar
///   fields, `+0x318..+0x324` and `+0x338..+0x344` the two four-float blocks,
///   `+0xD0..+0xD8` the extent triple and `+0x348`/`+0x540` the two state words.
///
/// # Side effects
/// Writes the whole block, ORs `0x01000000` into `+0x4FC`, runs `0x80A0F5A0`,
/// `0x80A10590` and `0x80A10220`, and dispatches the `+0xD4` class slot with
/// `0x80B6EF18`.
///
/// # Safety
/// The actor and its `+0x60` vtable must be live.
///
/// # Confidence
/// high - every constant, addend and store order is literal; the two `main.dol`
/// float addends are read at run time.
pub unsafe fn fn_80a0f490(this: usize) -> u32 {
    let page = crate::platform::rel(W132_DAT_80B2AD90);
    let first_z = read_f32(page + 0x94) + read_f32(W132_DAT_8042BB0C);
    let second_z = read_f32(page + 0x98) + read_f32(W132_DAT_8042BB08);

    crate::game::layouts::DActor::at(this as usize).set_facing(1);
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_540(4);
    crate::game::layouts::DBaseActor::at(this as usize).set_gravity(read_f32(crate::platform::rel(W132_DAT_80B2AE1C)));
    crate::game::layouts::DBaseActor::at(this as usize).speed_target().set_y(read_f32(crate::platform::rel(W132_DAT_80B2AE20)));
    // 0x80A0F4EC `oris r0,r0,0x100` -> bit 24.
    platform::write_u32(this + 0x4FC, platform::read_u32(this + 0x4FC) | 0x0100_0000);
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_x(read_f32(page));
    crate::game::layouts::DActor::at(this as usize).visible_offset().set_y(read_f32(crate::platform::rel(W132_DAT_80B2AE2C)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_x(read_f32(crate::platform::rel(W132_DAT_80B2AE30)));
    crate::game::layouts::DActor::at(this as usize).visible_size().set_y(read_f32(crate::platform::rel(W132_DAT_80B2AE30)));
    crate::game::layouts::DActor::at(this as usize).set_unk_338(first_z);
    crate::game::layouts::DActor::at(this as usize).set_unk_33c(first_z);
    crate::game::layouts::DActor::at(this as usize).set_unk_340(second_z);
    crate::game::layouts::DActor::at(this as usize).set_unk_344(second_z);

    call1(crate::platform::rel(W132_FN_80A0F5A0), this as u32);
    call1(crate::platform::rel(W132_FN_80A10590), this as u32);
    call1(crate::platform::rel(W132_FN_80A10220), this as u32);

    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_x(read_f32(page));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_y(read_f32(crate::platform::rel(W132_DAT_80B2AE2C)));
    crate::game::layouts::DBaseActor::at(this as usize).center_offset().set_z(read_f32(page));
    w130_state_call(this, crate::platform::rel(W132_TOKEN_80B6EF18));
    1
}

// --- 133b.3 `0x80A10220` trail-record step -----------------------------------

/// Samples the actor's position into the trail record ring.
///
/// The body seeds both speed words from the shared zero constant, probes the
/// ground under `+0xAC` through `0x800757B0(x, &out, kind, 1, -1)` and adopts
/// the reported height into `+0xB0` when the probe hits. The speed selector
/// then takes `+0xE8` from the `1.5`/`-1.5` pair at `0x80B35230`, indexed by
/// `+0x348 ^ 1`, with a literal `0.0` `+0xEC`.
///
/// The record ring at `+0x92C` holds `+0x928` records of `0x1C` bytes. Each
/// iteration writes the current `(x, y)`, the three `s16` angles from
/// `+0x5D0..0x5D4`, the planar distance from the previous record, the value of
/// `0x80070820(this+0x1EC, side)` and the `u16` of
/// `0x800708C0(this+0x1EC, side)`. When the animation query `0x80072BC0`
/// reports a finished clip, `+0xEC` is reset to `0.0`. The actor's position is
/// restored from the snapshot taken before the loop.
///
/// # Original
/// - Ghidra: `FUN_80a10220` at `0x80A10220` (484 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a10220_FUN_80a10220.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the trail owner; `+0x92C` the record base, `+0x928` the record
///   count, `+0x1EC` the animation interface, `+0x348` the side byte and
///   `+0x38F` the ground kind byte.
///
/// # Side effects
/// Overwrites up to `+0x928` records of `0x1C` bytes, writes `+0xE8`/`+0xEC`,
/// and temporarily writes `+0xB0`; the three position words are restored before
/// the return.
///
/// # Safety
/// `+0x92C` must point at `+0x928` writable `0x1C`-byte records and the caller
/// must provide the 8-byte stack scratch for the ground probe.
///
/// # Confidence
/// medium - the loop, the `xori 1` lane select, the field offsets and both
/// animation calls are literal in the export; the record layout is `//
/// inferred:` from the stride and the three writes.
pub unsafe fn fn_80a10220(this: usize) {
    let zero = read_f32(crate::platform::rel(0x80B2_AD90));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(zero);
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);

    // observed: `lha` of `+0x5D0/+0x5D2/+0x5D4` into `sp+0x20..0x24` before
    // `0x800757B0`; the loop stores those copies (`lha r29..r31,0x20(r1)`).
    let angles = [
        crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_5d0(),
        crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_5d2(),
        crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_5d4(),
    ];

    let mut ground = crate::platform::GuestLocal::new( [zero.to_bits(), 0u32]);
    let hit = call5(
        FN_800757B0,
        (this + 0xAC) as u32,
        ground.as_mut_ptr() as u32,
        crate::game::layouts::DActor::at(this as usize).layer() as u32,
        1,
        0xFFFF_FFFF,
    );
    if hit != 0 {
        crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(f32::from_bits(ground[0]));
    }

    // observed: the snapshot restores the position after the loop.
    let saved_x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
    let saved_y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
    let saved_z = crate::game::layouts::DBaseActor::at(this as usize).pos().z();

    let side = crate::game::layouts::DActor::at(this as usize).facing();
    // observed: `xori 1` selects the opposite lane of the 1.5 / -1.5 pair.
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_x(read_f32(crate::platform::rel(0x80B3_5230) + ((side ^ 1) as usize) * 4));
    crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);

    let mut record = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_92c() as usize;
    let mut previous_x = saved_x;
    let mut previous_y = saved_y;
    let mut index = 0u32;
    while index < (crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_928() as u32) {
        let x = crate::game::layouts::DBaseActor::at(this as usize).pos().x();
        let y = crate::game::layouts::DBaseActor::at(this as usize).pos().y();
        write_f32(record, x);
        write_f32(record + 4, y);
        platform::write_u16(record + 8, angles[0]);
        platform::write_u16(record + 10, angles[1]);
        platform::write_u16(record + 12, angles[2]);

        let dx = previous_x - x;
        let dy = previous_y - y;
        write_f32(record + 16, w141_sqrtf(dx * dx + dy * dy));
        previous_x = read_f32(record);
        previous_y = read_f32(record + 4);

        call1(FN_8006CDE0, this as u32);
        call1(FN_800955F0, this as u32);
        if call1(FN_80072BC0, (this + 0x1EC) as u32) != 0 {
            crate::game::layouts::DBaseActor::at(this as usize).speed().set_y(zero);
        }
        platform::write_u16(
            record + 24,
            call2(EN85_FN_800708C0, (this + 0x1EC) as u32, side as u32) as u16,
        );
        // observed 0x80A103B0: `getSakaUpDown` returns in r3, stored with `stw`.
        platform::write_u32(
            record + 20,
            call2(EN85_FN_80070820, (this + 0x1EC) as u32, side as u32),
        );

        record += 0x1C;
        index += 1;
    }

    crate::game::layouts::DBaseActor::at(this as usize).pos().set_x(saved_x);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_y(saved_y);
    crate::game::layouts::DBaseActor::at(this as usize).pos().set_z(saved_z);
}

// --- 137h.1 `0x80A0F610` `0x288`-byte chain-segment builder -------------------

/// Appends one `0x288`-byte chain segment per `+0x540` slot and links them
/// through `+0x238`.
///
/// This is the wider sibling of [`fn_80a707e0`] (652 bytes, `0x278`-byte
/// segments) and is called by [`fn_80a0f5a0`] after the `0x8016A960` holder
/// reset. It reads the per-side halfword table at `0x80B6EF08` (BSS), doubles
/// it into the segment y angle, stages `(0, angle, 0)` on the actor's
/// `+0x5D0..+0x5D4` triple and then consumes `+0x540` slots: `z` starts at
/// `+0x5CC` and drops by `10.0` per segment, `x`/`y` stay at `+0x5C4`/`+0x5C8`.
///
/// Each segment gets the temporary vtable `0x803158D8`, the holder pair
/// `+8`/`+0x48` (vtable `0x80B330E0`), position `+0x80`, angles `+0x8C`, the
/// parent at `+0x224`, the `0x800B6830` attach with the `lfs` angle at
/// `0x8042C5C8`, the `+0x24C` sub-object, weight `-1.0` at `+0x26C`, its slot
/// index at `+0x270` and the final vtables `0x80315770` / `0x803157C0`.
///
/// # Original
/// - Ghidra: `FUN_80a0f610` at `0x80A0F610` (660 bytes)
/// - Evidence: `work/ghidra/rel-d_enemiesNP/export/80a0f610_FUN_80a0f610.c`
/// - Synthetic base: `0x80A00000`; this is not a runtime address.
///
/// # Arguments
/// - `this`: the chain owner; `+0x348` side byte, `+0x540` slot count,
///   `+0x544` first link slot and `+0x5C4..+0x5CC` the segment cursor.
///
/// # Side effects
/// Allocates up to `+0x540` segment objects, writes the actor's `+0x5D0..+0x5D4`
/// triple and rewrites each link's `+0x238`.
///
/// # Safety
/// `+0x540` must bound the allocation; `this + 0x544` must be a live link slot.
///
/// # Confidence
/// medium - every instruction is decoded; the `0x80B6EF08` side table is BSS
/// state filled elsewhere, the `0x8042C5C8` angle is a runtime word, and the
/// `0x8008C200`/`0x8016A5E0` sub-object layouts are only shaped by this stream.
pub unsafe fn fn_80a0f610(this: usize) {
    // observed: `lbz r0,0x348(r3)` / `rlwinm r0,r0,1,0,30` /
    // `lhax r5,r4,r0` with r4 = 0x80B6EF08.
    let side = crate::game::layouts::DActor::at(this as usize).facing() as usize;
    let angle = platform::read_u16(crate::platform::rel(W155_TABLE_80B6EF08) + side * 2) as i16;
    // observed: `rlwinm r0,r5,1,0,30` and `sth r5,0x5D2(r3)`.
    let doubled = angle.wrapping_mul(2);
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_5d0(0);
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_5d2(angle as u16);
    crate::game::layouts::DaEnBigHanachan::at(this as usize).set_unk_5d4(0);

    let x = read_f32(this + 0x5C4);
    let y = read_f32(this + 0x5C8);
    let mut z = read_f32(this + 0x5CC);
    let step = read_f32(crate::platform::rel(W155_F32_80B2AE34));
    let count = crate::game::layouts::DaEnBigHanachan::at(this as usize).unk_540() as i32;
    let mut link = this + 0x544;

    for index in 0..count {
        // observed: `lfs f0,84(r1)` / `fsubs f0,f0,f29` / `stfs f0,84(r1)`.
        z -= step;
        let object = call1(W155_FN_802B9210, 0x288) as usize;
        if object != 0 {
            platform::write_u32(object, W155_VT_803158D8);
            platform::write_u32(object + 4, 0);
            call1(FN_80169CD0, (object + 8) as u32);
            call1(FN_80168D10, (object + 0x48) as u32);
            platform::write_u32(object + 0x48, crate::platform::rel(W155_VT_80B330E0));
            write_f32(object + 0x80, x);
            write_f32(object + 0x84, y);
            write_f32(object + 0x88, z);
            // observed: `sth r0,0x8C` (zero), `sth r5,0x8E` (doubled) and
            // `sth r0,0x90` (zero) from the three staged halfwords.
            platform::write_u16(object + 0x8C, 0);
            platform::write_u16(object + 0x8E, doubled as u16);
            platform::write_u16(object + 0x90, 0);
            call1(FN_8008C200, (object + 0xC4) as u32);
            call1(FN_8008C200, (object + 0x168) as u32);
            platform::write_u32(object + 0x224, this as u32);
            platform::write_u32(object + 0x228, 1);
            platform::write_u16(object + 0x230, 0);
            write_f32(object + 0x234, read_f32(crate::platform::rel(W155_F32_80B2AD90)));
            platform::write_u32(object + 0x238, 0);
            // observed: `lfs f1,-14904(r19)` is a **single**; the sibling
            // fn_80a707e0 loads a double at the same call.
            let _ = w155_call_fuuu(
                W155_FN_800B6830,
                read_f32(W155_PTR_8042C5C8),
                object as u32,
                (object + 0x80) as u32,
                (object + 0x8C) as u32,
            );
            platform::write_u32(object, W155_VT_80315840);
            platform::write_u32(object + 0x23C, 0);
            platform::write_u32(object + 0x240, W155_VT_803295D8);
            platform::write_u32(object + 0x244, 0);
            platform::write_u32(object + 0x248, 0);
            call1(FN_8016A5E0, (object + 0x24C) as u32);
            platform::write_u32(object + 0x240, W155_VT_80329548);
            platform::write_u32(object + 0x268, 0);
            write_f32(object + 0x26C, read_f32(crate::platform::rel(W155_F32_80B2AE38)));
            platform::write_u32(object + 0x270, index as u32);
            platform::write_u8(object + 0x274, 0);
            platform::write_u8(object + 0x275, 0);
            platform::write_u16(object + 0x276, 0);
            platform::write_u32(object, W155_VT_80315770);
            platform::write_u32(object + 0x278, W155_VT_803157C0);
            platform::write_u32(object + 0x27C, object as u32);
            platform::write_u32(object + 0x280, 0);
            platform::write_u32(object + 0x284, 0);
        }
        // observed: `stfs f28,0x234(r28)` sits *outside* the null guard, so the
        // shipped code writes address 0x234 when the allocator fails. Preserved.
        write_f32(object + 0x234, read_f32(crate::platform::rel(W155_F32_80B2ADB4)));
        platform::write_u32(link + 0x238, object as u32);
        link = object;
    }
}
