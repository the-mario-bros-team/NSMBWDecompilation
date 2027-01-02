//! Native integer implementations of `AXFXDelayExpCallback` (`0x801A5C10`,
//! 3-channel stereo/surround) and `AXFXDelayExpCallbackDpl2` (`0x801A6580`,
//! 4-channel Dolby Pro Logic II).
//!
//! Both callbacks are 100% 32-bit integer arithmetic (`mullw` + `srawi 7`), so
//! the native path is bit-for-bit identical to the PowerPC code when all
//! buffers are valid, non-overlapping RAM. Anything out of range or aliased
//! declines cleanly before writing so the guest code runs instead.

use guest_mem::Mem;
use std::ops::Range;

const SAMPLES: usize = 96;
const SAMPLE_BYTES: usize = SAMPLES * 4;
/// Upper bound on delay ring length in samples (keeps byte size within MEM2).
const MAX_LENGTH: u32 = 0x0100_0000;

struct Layout {
    state_bytes: usize,
    index: u32,
    length: u32,
    feedback: u32,
    history: u32,
    blend: u32,
    out_gain: u32,
    aux_gain: u32,
    active: u32,
    extra_in: u32,
    extra_out: u32,
}

const LAYOUT_3CH: Layout = Layout {
    state_bytes: 0x50,
    index: 0x0C,
    length: 0x10,
    feedback: 0x18,
    history: 0x1C,
    blend: 0x28,
    out_gain: 0x2C,
    aux_gain: 0x30,
    active: 0x34,
    extra_in: 0x48,
    extra_out: 0x4C,
};

const LAYOUT_4CH: Layout = Layout {
    state_bytes: 0x58,
    index: 0x10,
    length: 0x14,
    feedback: 0x1C,
    history: 0x20,
    blend: 0x30,
    out_gain: 0x34,
    aux_gain: 0x38,
    active: 0x3C,
    extra_in: 0x50,
    extra_out: 0x54,
};

#[inline]
fn r32(mem: &Mem, addr: u32) -> Option<u32> {
    Some(u32::from_be_bytes(mem.ram(addr, 4)?.try_into().ok()?))
}

#[inline]
fn scale(value: u32) -> u32 {
    ((value as i32) >> 7) as u32
}

fn span(mem: &Mem, addr: u32, len: usize) -> Option<Range<usize>> {
    let bytes = mem.ram(addr, len)?;
    let start = bytes.as_ptr().addr();
    Some(start..start + len)
}

fn overlaps(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

fn read_ptrs<const CH: usize>(mem: &Mem, base: u32) -> Option<[u32; CH]> {
    let bytes = mem.ram(base, CH * 4)?;
    let mut out = [0u32; CH];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u32::from_be_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap());
    }
    Some(out)
}

fn run<const CH: usize>(mem: &mut Mem, input_vec: u32, state: u32, l: &Layout) -> bool {
    let Some(state_span) = span(mem, state, l.state_bytes) else {
        return false;
    };
    let active = r32(mem, state.wrapping_add(l.active)).unwrap();
    if active != 0 {
        let _ = mem.write_u32(state.wrapping_add(l.active), active & !2);
        return true;
    }

    let length = r32(mem, state.wrapping_add(l.length)).unwrap();
    let mut index = r32(mem, state.wrapping_add(l.index)).unwrap();
    if length == 0 || length > MAX_LENGTH || index >= length {
        return false;
    }
    let plane_bytes = (length as usize) * 4;

    let Some(planes) = read_ptrs::<CH>(mem, state) else {
        return false;
    };
    let Some(inputs) = read_ptrs::<CH>(mem, input_vec) else {
        return false;
    };
    let extra_in_ptr = r32(mem, state.wrapping_add(l.extra_in)).unwrap();
    let extra_in = if extra_in_ptr != 0 {
        let Some(p) = read_ptrs::<CH>(mem, extra_in_ptr) else {
            return false;
        };
        Some(p)
    } else {
        None
    };
    let extra_out_ptr = r32(mem, state.wrapping_add(l.extra_out)).unwrap();
    let extra_out = if extra_out_ptr != 0 {
        let Some(p) = read_ptrs::<CH>(mem, extra_out_ptr) else {
            return false;
        };
        Some(p)
    } else {
        None
    };

    // Validate all memory spans and reject any overlap between writable spans
    // (or between a writable span and a read-only input span) through either
    // RAM mirror, so hoisting state fields is bit-exact.
    let mut writes: [Range<usize>; 13] = std::array::from_fn(|_| 0..0);
    let mut wlen = 0usize;
    writes[wlen] = state_span;
    wlen += 1;
    for &p in &planes {
        let Some(s) = span(mem, p, plane_bytes) else {
            return false;
        };
        writes[wlen] = s;
        wlen += 1;
    }
    for &p in &inputs {
        let Some(s) = span(mem, p, SAMPLE_BYTES) else {
            return false;
        };
        writes[wlen] = s;
        wlen += 1;
    }
    if let Some(ref aux) = extra_out {
        for &p in aux {
            let Some(s) = span(mem, p, SAMPLE_BYTES) else {
                return false;
            };
            writes[wlen] = s;
            wlen += 1;
        }
    }
    let mut reads: [Range<usize>; 4] = std::array::from_fn(|_| 0..0);
    let mut rlen = 0usize;
    if let Some(ref ein) = extra_in {
        for &p in ein {
            let Some(s) = span(mem, p, SAMPLE_BYTES) else {
                return false;
            };
            reads[rlen] = s;
            rlen += 1;
        }
    }
    for i in 0..wlen {
        for j in (i + 1)..wlen {
            if overlaps(&writes[i], &writes[j]) {
                return false;
            }
        }
        for r in &reads[..rlen] {
            if overlaps(&writes[i], r) {
                return false;
            }
        }
    }

    let blend = r32(mem, state.wrapping_add(l.blend)).unwrap();
    let other = 0x80u32.wrapping_sub(blend);
    let feedback = r32(mem, state.wrapping_add(l.feedback)).unwrap();
    let out_gain = r32(mem, state.wrapping_add(l.out_gain)).unwrap();
    let aux_gain = r32(mem, state.wrapping_add(l.aux_gain)).unwrap();
    let mut history = [0u32; CH];
    for (c, h) in history.iter_mut().enumerate() {
        *h = r32(mem, state.wrapping_add(l.history + 4 * c as u32)).unwrap();
    }

    for i in 0..SAMPLES {
        let sample_off = (i as u32) * 4;
        let ring_off = index << 2;
        for c in 0..CH {
            let ring_addr = planes[c].wrapping_add(ring_off);
            let sample = r32(mem, ring_addr).unwrap();
            let in_addr = inputs[c].wrapping_add(sample_off);
            let mut src = r32(mem, in_addr).unwrap();
            if let Some(ref ein) = extra_in {
                src = src.wrapping_add(r32(mem, ein[c].wrapping_add(sample_off)).unwrap());
            }
            let mixed = scale(
                other
                    .wrapping_mul(src)
                    .wrapping_add(blend.wrapping_mul(history[c])),
            );
            history[c] = mixed;
            let fb = scale(sample.wrapping_mul(feedback));
            mem.write_u32(ring_addr, mixed.wrapping_add(fb)).unwrap();
            mem.write_u32(in_addr, scale(sample.wrapping_mul(out_gain)))
                .unwrap();
            if let Some(ref aux) = extra_out {
                let aux_addr = aux[c].wrapping_add(sample_off);
                mem.write_u32(aux_addr, scale(sample.wrapping_mul(aux_gain)))
                    .unwrap();
            }
        }
        index = index.wrapping_add(1);
        if index >= length {
            index = 0;
        }
    }

    mem.write_u32(state.wrapping_add(l.index), index).unwrap();
    for (c, &h) in history.iter().enumerate() {
        mem.write_u32(state.wrapping_add(l.history + 4 * c as u32), h)
            .unwrap();
    }
    true
}

/// Native `AXFXDelayExpCallback` (`0x801A5C10`, 3 channels).
pub fn callback_3ch(mem: &mut Mem, input_vec: u32, state: u32) -> bool {
    run::<3>(mem, input_vec, state, &LAYOUT_3CH)
}

/// Native `AXFXDelayExpCallbackDpl2` (`0x801A6580`, 4 channels).
pub fn callback_4ch(mem: &mut Mem, input_vec: u32, state: u32) -> bool {
    run::<4>(mem, input_vec, state, &LAYOUT_4CH)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_mem::Mmio;

    const STATE: u32 = 0x8000_2000;
    const IN_VEC: u32 = 0x8000_2100;
    const EIN_VEC: u32 = 0x8000_2140;
    const EOUT_VEC: u32 = 0x8000_2180;
    const PLANES_BASE: u32 = 0x9000_1000;
    const INPUTS_BASE: u32 = 0x9001_0000;
    const EIN_BASE: u32 = 0x9002_0000;
    const EOUT_BASE: u32 = 0x9003_0000;

    struct NoIo;
    impl Mmio for NoIo {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected MMIO read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected MMIO write")
        }
    }

    fn setup<const CH: usize>(
        l: &Layout,
        length: u32,
        start_index: u32,
        with_ein: bool,
        with_eout: bool,
    ) -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for c in 0..CH {
            let plane = PLANES_BASE + (c as u32) * 0x1000;
            let input = INPUTS_BASE + (c as u32) * 0x400;
            mem.write_u32(STATE + 4 * c as u32, plane).unwrap();
            mem.write_u32(IN_VEC + 4 * c as u32, input).unwrap();
            mem.write_u32(
                STATE + l.history + 4 * c as u32,
                (-17i32 * (c as i32 + 1)) as u32,
            )
            .unwrap();
            for j in 0..length {
                let v = ((j as i32 * 37 - 129) * (c as i32 + 1)) as u32;
                mem.write_u32(plane + 4 * j, v).unwrap();
            }
            for j in 0..SAMPLES as u32 {
                let v = ((j as i32 * -53 + 211) * (c as i32 + 1)) as u32;
                mem.write_u32(input + 4 * j, v).unwrap();
            }
            if with_ein {
                let ein = EIN_BASE + (c as u32) * 0x400;
                mem.write_u32(EIN_VEC + 4 * c as u32, ein).unwrap();
                for j in 0..SAMPLES as u32 {
                    let v = ((j as i32 * 19 - 7) * (c as i32 + 2)) as u32;
                    mem.write_u32(ein + 4 * j, v).unwrap();
                }
            }
            if with_eout {
                let eout = EOUT_BASE + (c as u32) * 0x400;
                mem.write_u32(EOUT_VEC + 4 * c as u32, eout).unwrap();
            }
        }
        mem.write_u32(STATE + l.index, start_index).unwrap();
        mem.write_u32(STATE + l.length, length).unwrap();
        mem.write_u32(STATE + l.feedback, 65).unwrap();
        mem.write_u32(STATE + l.blend, 48).unwrap();
        mem.write_u32(STATE + l.out_gain, 96).unwrap();
        mem.write_u32(STATE + l.aux_gain, 33).unwrap();
        mem.write_u32(STATE + l.active, 0).unwrap();
        mem.write_u32(STATE + l.extra_in, if with_ein { EIN_VEC } else { 0 })
            .unwrap();
        mem.write_u32(STATE + l.extra_out, if with_eout { EOUT_VEC } else { 0 })
            .unwrap();
        mem.clear_dirty();
        mem
    }

    fn reference<const CH: usize>(mem: &mut Mem, input_vec: u32, state: u32, l: &Layout) {
        let active = r32(mem, state + l.active).unwrap();
        if active != 0 {
            mem.write_u32(state + l.active, active & !2).unwrap();
            return;
        }
        let blend = r32(mem, state + l.blend).unwrap();
        let other = 0x80u32.wrapping_sub(blend);
        let mut cursor = read_ptrs::<CH>(mem, input_vec).unwrap();
        let ein_ptr = r32(mem, state + l.extra_in).unwrap();
        let mut ein_cursor = if ein_ptr != 0 {
            read_ptrs::<CH>(mem, ein_ptr).unwrap()
        } else {
            [0; CH]
        };
        let eout_ptr = r32(mem, state + l.extra_out).unwrap();
        let mut eout_cursor = if eout_ptr != 0 {
            read_ptrs::<CH>(mem, eout_ptr).unwrap()
        } else {
            [0; CH]
        };

        for _ in 0..SAMPLES {
            let idx = r32(mem, state + l.index).unwrap();
            let off = idx << 2;
            let mut sample = [0u32; CH];
            for c in 0..CH {
                let plane = r32(mem, state + 4 * c as u32).unwrap();
                sample[c] = r32(mem, plane.wrapping_add(off)).unwrap();
            }
            let mut mixed = [0u32; CH];
            for c in 0..CH {
                let mut src = r32(mem, cursor[c]).unwrap();
                if r32(mem, state + l.extra_in).unwrap() != 0 {
                    src = src.wrapping_add(r32(mem, ein_cursor[c]).unwrap());
                    ein_cursor[c] = ein_cursor[c].wrapping_add(4);
                }
                let hist = r32(mem, state + l.history + 4 * c as u32).unwrap();
                mixed[c] = scale(other.wrapping_mul(src).wrapping_add(blend.wrapping_mul(hist)));
                mem.write_u32(state + l.history + 4 * c as u32, mixed[c])
                    .unwrap();
            }
            for c in 0..CH {
                let fb = scale(sample[c].wrapping_mul(r32(mem, state + l.feedback).unwrap()));
                let plane = r32(mem, state + 4 * c as u32).unwrap();
                let cur = r32(mem, state + l.index).unwrap();
                mem.write_u32(plane.wrapping_add(cur << 2), mixed[c].wrapping_add(fb))
                    .unwrap();
            }
            let next = r32(mem, state + l.index).unwrap().wrapping_add(1);
            let len = r32(mem, state + l.length).unwrap();
            mem.write_u32(state + l.index, if next < len { next } else { 0 })
                .unwrap();
            for c in 0..CH {
                let g = r32(mem, state + l.out_gain).unwrap();
                mem.write_u32(cursor[c], scale(sample[c].wrapping_mul(g)))
                    .unwrap();
                cursor[c] = cursor[c].wrapping_add(4);
            }
            if r32(mem, state + l.extra_out).unwrap() != 0 {
                for c in 0..CH {
                    let g = r32(mem, state + l.aux_gain).unwrap();
                    mem.write_u32(eout_cursor[c], scale(sample[c].wrapping_mul(g)))
                        .unwrap();
                    eout_cursor[c] = eout_cursor[c].wrapping_add(4);
                }
            }
        }
    }

    #[test]
    fn active_flag_clears_bit_1_without_touching_buffers() {
        for (is_4ch, l) in [(false, &LAYOUT_3CH), (true, &LAYOUT_4CH)] {
            let mut mem = Mem::new(Box::new(NoIo));
            mem.track_writes();
            mem.write_u32(STATE + l.active, 0x0000_0003).unwrap();
            mem.clear_dirty();
            let ok = if is_4ch {
                callback_4ch(&mut mem, 0xcc00_0000, STATE)
            } else {
                callback_3ch(&mut mem, 0xcc00_0000, STATE)
            };
            assert!(ok);
            assert_eq!(r32(&mem, STATE + l.active), Some(1));
        }
    }

    #[test]
    fn matches_reference_for_3ch_and_4ch_across_modes_and_wraps() {
        for (length, start) in [(1, 0), (7, 5), (96, 0), (131, 90)] {
            for with_ein in [false, true] {
                for with_eout in [false, true] {
                    let mut fast3 = setup::<3>(&LAYOUT_3CH, length, start, with_ein, with_eout);
                    let mut ref3 = setup::<3>(&LAYOUT_3CH, length, start, with_ein, with_eout);
                    assert!(callback_3ch(&mut fast3, IN_VEC, STATE));
                    reference::<3>(&mut ref3, IN_VEC, STATE, &LAYOUT_3CH);
                    assert_eq!(
                        fast3.ram(STATE, LAYOUT_3CH.state_bytes),
                        ref3.ram(STATE, LAYOUT_3CH.state_bytes)
                    );
                    for c in 0..3u32 {
                        assert_eq!(
                            fast3.ram(PLANES_BASE + c * 0x1000, length as usize * 4),
                            ref3.ram(PLANES_BASE + c * 0x1000, length as usize * 4)
                        );
                        assert_eq!(
                            fast3.ram(INPUTS_BASE + c * 0x400, SAMPLE_BYTES),
                            ref3.ram(INPUTS_BASE + c * 0x400, SAMPLE_BYTES)
                        );
                        if with_eout {
                            assert_eq!(
                                fast3.ram(EOUT_BASE + c * 0x400, SAMPLE_BYTES),
                                ref3.ram(EOUT_BASE + c * 0x400, SAMPLE_BYTES)
                            );
                        }
                    }

                    let mut fast4 = setup::<4>(&LAYOUT_4CH, length, start, with_ein, with_eout);
                    let mut ref4 = setup::<4>(&LAYOUT_4CH, length, start, with_ein, with_eout);
                    assert!(callback_4ch(&mut fast4, IN_VEC, STATE));
                    reference::<4>(&mut ref4, IN_VEC, STATE, &LAYOUT_4CH);
                    assert_eq!(
                        fast4.ram(STATE, LAYOUT_4CH.state_bytes),
                        ref4.ram(STATE, LAYOUT_4CH.state_bytes)
                    );
                    for c in 0..4u32 {
                        assert_eq!(
                            fast4.ram(PLANES_BASE + c * 0x1000, length as usize * 4),
                            ref4.ram(PLANES_BASE + c * 0x1000, length as usize * 4)
                        );
                        assert_eq!(
                            fast4.ram(INPUTS_BASE + c * 0x400, SAMPLE_BYTES),
                            ref4.ram(INPUTS_BASE + c * 0x400, SAMPLE_BYTES)
                        );
                        if with_eout {
                            assert_eq!(
                                fast4.ram(EOUT_BASE + c * 0x400, SAMPLE_BYTES),
                                ref4.ram(EOUT_BASE + c * 0x400, SAMPLE_BYTES)
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn declines_bad_ram_bounds_and_mirrored_aliases_without_writing() {
        let mut mem = setup::<3>(&LAYOUT_3CH, 8, 0, true, true);
        // Zero length
        mem.write_u32(STATE + LAYOUT_3CH.length, 0).unwrap();
        mem.clear_dirty();
        assert!(!callback_3ch(&mut mem, IN_VEC, STATE));
        assert!(mem.dirty_pages().next().is_none());

        // Index out of bounds
        mem.write_u32(STATE + LAYOUT_3CH.length, 8).unwrap();
        mem.write_u32(STATE + LAYOUT_3CH.index, 8).unwrap();
        mem.clear_dirty();
        assert!(!callback_3ch(&mut mem, IN_VEC, STATE));
        assert!(mem.dirty_pages().next().is_none());

        // Non-RAM plane
        mem.write_u32(STATE + LAYOUT_3CH.index, 0).unwrap();
        mem.write_u32(STATE, 0xcc00_0000).unwrap();
        mem.clear_dirty();
        assert!(!callback_3ch(&mut mem, IN_VEC, STATE));
        assert!(mem.dirty_pages().next().is_none());

        // Plane aliased onto state via uncached mirror (0xC000_2000 == 0x8000_2000)
        mem.write_u32(STATE, 0xc000_2000).unwrap();
        mem.clear_dirty();
        assert!(!callback_3ch(&mut mem, IN_VEC, STATE));
        assert!(mem.dirty_pages().next().is_none());

        // Extra-in aliased onto output buffer via MEM2 mirror (0xD001_0000 == 0x9001_0000)
        mem.write_u32(STATE, PLANES_BASE).unwrap();
        mem.write_u32(EIN_VEC, 0xd001_0000).unwrap();
        mem.clear_dirty();
        assert!(!callback_3ch(&mut mem, IN_VEC, STATE));
        assert!(mem.dirty_pages().next().is_none());
    }
}
