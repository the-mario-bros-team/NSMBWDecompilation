//! Compare the queue and command projections with E1 field accesses.
extern crate std;

use super::*;
use guest_cpu::{direct::Session, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, NullMmio};
use std::{boxed::Box, string::String, vec::Vec};

const RING: u32 = 0x8001_1001;
const BASE: u32 = 0x9002_0001;
const REPLACEMENT: u32 = 0x9003_0001;
const MIRROR: u32 = 0x4000_0000;

fn memory() -> Mem {
    Mem::new(Box::new(NullMmio))
}

fn session() -> Session {
    Session::start_with_native(&[], false, true, hle_os::direct_sdk::select).unwrap()
}

#[test]
fn all_cursor_pairs_and_motor_flags() {
    for a in 0..=255_u8 {
        for enabled in [true, false] {
            assert_eq!(rumble(a, enabled), (a & !1) | u8::from(enabled));
        }
        for capacity in [0, 1, 12, 24, 128, 255, u32::MAX] {
            for back in [false, true] {
                let expected = if a as i8 as u32 == capacity.wrapping_sub(1) {
                    0
                } else {
                    a.wrapping_add(1)
                };
                assert_eq!(next(a, capacity, back), expected);
            }
            for b in 0..=255_u8 {
                let delta = b.wrapping_sub(a);
                let expected = if delta >= 128 {
                    delta.wrapping_add(capacity as u8)
                } else {
                    delta
                };
                assert_eq!(
                    pending(a, b, || {
                        assert!(delta >= 128);
                        capacity
                    }),
                    u32::from(expected)
                );
            }
        }
    }
}

#[test]
fn command_aliases_short_records_and_stale_loans() {
    let _session = session();
    let mut m = memory();
    let mut other = memory();
    let bytes: [u8; 48] = core::array::from_fn(|i| (i * 73 + 41) as u8);
    m.ram_mut(BASE, 48).unwrap().copy_from_slice(&bytes);
    let cmd = Command(BASE | MIRROR);
    let end = 0x8180_0000;
    m.write_u32(end - 4, 0x8000_ffff).unwrap();
    platform::with_guest_memory(&mut m, || unsafe {
        let raw = Slot::at(BASE as usize);
        assert_eq!(cmd.id(), copied_id(&bytes));
        assert_eq!(cmd.length(), raw.unk_1a());
        assert_eq!(cmd.destination(), raw.unk_1c());
        assert_eq!(cmd.read_length(), raw.unk_20());
        assert_eq!(cmd.address(), raw.unk_24());
        assert_eq!(cmd.info(), raw.unk_28());
        assert_eq!(cmd.callback(), raw.unk_2c());
        assert_eq!(cmd.callback(), copied_callback(&bytes));
        platform::write_u32(BASE as usize + 44, 71);
        platform::with_guest_memory(&mut other, || {
            assert_eq!(cmd.callback(), 0);
            platform::write_u32(BASE as usize + 44, 99);
            assert_eq!(cmd.callback(), 99);
        });
        assert_eq!(cmd.callback(), 71);
        assert_eq!(Command(end - 4).id(), 0x8000_ffff);
        assert_eq!(Command(end - 28).length(), 0xffff);
        assert_eq!(Ring(end - 4).front(), 0x80);
        assert_eq!(Ring(end - 8).base(), 0x8000_ffff);
    });
}

struct Runtime {
    mem: Mem,
    calls: Vec<(u32, u32)>,
    replace: bool,
    loans: usize,
    locks: Vec<u32>,
}

impl Runtime {
    fn new() -> Self {
        let mut mem = memory();
        mem.write_u32(RING, 0x0001_aa55).unwrap();
        mem.write_u32(RING + 4, BASE).unwrap();
        mem.write_u32(RING + 8, 24).unwrap();
        Self {
            mem,
            calls: Vec::new(),
            replace: true,
            loans: 0,
            locks: Vec::new(),
        }
    }
}

impl GuestRuntime for Runtime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.mem
    }

    fn memory_for_access(&mut self) -> (&mut Mem, bool) {
        self.loans += 1;
        (&mut self.mem, false)
    }

    fn resolve_rel_address(&self, _: RelAddress, _: usize, _: bool) -> Option<u32> {
        None
    }

    fn frame_base(&mut self) -> u32 {
        0x8006_0000
    }

    fn call_registers(
        &mut self,
        addr: u32,
        args: &[u32],
        _: &[f64],
    ) -> Result<GuestCallResult, String> {
        match addr as usize {
            MEMSET => {
                self.calls.push((addr, args[0]));
                self.mem
                    .ram_mut(args[0], args[2] as usize)
                    .unwrap()
                    .fill(args[1] as u8);
                if self.replace {
                    self.mem.write_u32(RING | MIRROR, 0x0203_aa55).unwrap();
                    self.mem
                        .write_u32((RING + 4) | MIRROR, REPLACEMENT)
                        .unwrap();
                    self.mem.write_u32((RING + 8) | MIRROR, 4).unwrap();
                }
            }
            super::super::MEMCPY => {
                self.calls.push((addr, args[0]));
                let len = args[2] as usize;
                let data = self.mem.ram(args[1], len).unwrap().to_vec();
                self.mem
                    .ram_mut(args[0], len)
                    .unwrap()
                    .copy_from_slice(&data);
            }
            0x801b_1140 | 0x801b_1180 | 0x801a_9b20 | 0x801a_9b30 => self.locks.push(addr),
            super::super::BT_STATE_801F3570
            | super::super::BT_KEY_HOOK_801F61C0
            | super::super::BT_KEY_VALUE_801F6220
            | super::super::BT_KEY_LIMIT_801F6280 => {}
            _ => panic!("unexpected guest call {addr:#x}"),
        }
        Ok(GuestCallResult {
            r3: 1,
            r4: 0,
            r5_r10: [0; 6],
            f1: 0.0,
        })
    }

    fn call_frame_with_scratch(
        &mut self,
        _: u32,
        _: &[GuestWord],
        _: &[f64],
        _: &[u8],
        _: &mut [u8],
    ) -> Result<GuestCallResult, String> {
        unreachable!()
    }
}

#[test]
fn clear_preserves_padding_and_refreshes_a_replaced_buffer() {
    let _session = session();
    let mut rt = Runtime::new();
    rt.replace = false;
    rt.mem.ram_mut(BASE, 12 * 48 + 1).unwrap().fill(0xcc);
    rt.mem.track_writes();
    rt.mem.mark_code(RING, 12).unwrap();
    let epoch = rt.mem.code_epoch();
    platform::with_guest_runtime(&mut rt, || unsafe {
        let control = RING as usize - WPADControlBlock::OFFSET_UNK_5EC;
        let ring = Ring::extension(control);
        ring.configure(BASE, 12);
        ring.clear();
    });
    assert_eq!(rt.loans, 6);
    assert_eq!(rt.mem.read_u32(RING).unwrap(), 0xaa55);
    assert_ne!(epoch, rt.mem.code_epoch());
    assert!(rt.mem.ram(BASE, 12 * 48).unwrap().iter().all(|b| *b == 0));
    assert_eq!(rt.mem.read_u8(BASE + 12 * 48).unwrap(), 0xcc);
}

#[test]
fn manager_pop_reloads_after_the_clear() {
    let _session = session();
    let mut rt = Runtime::new();
    rt.mem.write_u8(RING, 0xff).unwrap();
    platform::with_guest_runtime(&mut rt, || unsafe {
        let queue = Ring(RING);
        assert_eq!(queue.source(), BASE - 48);
        queue.pop();
        assert_eq!(queue.source(), REPLACEMENT + 3 * 48);
        assert_eq!(queue.count(), 0);
    });
    assert_eq!(rt.loans, 11);
    assert_eq!(rt.calls, [(MEMSET as u32, BASE - 48)]);
    assert_eq!(rt.mem.read_u32(RING).unwrap(), 0x0303_aa55);
}

#[test]
fn insertion_reloads_after_clear_and_uses_the_signed_cursor() {
    let _session = session();
    let bytes: [u8; 48] = core::array::from_fn(|i| (i * 29 + 13) as u8);
    for (cursors, replace, clear, dst) in [
        (0x0001, true, BASE + 48, REPLACEMENT + 3 * 48),
        (0xfeff, false, BASE - 48, BASE - 48),
        (0x1617, false, BASE + 23 * 48, BASE + 23 * 48),
    ] {
        let mut rt = Runtime::new();
        rt.replace = replace;
        rt.mem.write_u16(RING, cursors).unwrap();
        rt.mem.ram_mut(0x8006_0038, 48).unwrap().fill(0xcc);
        platform::with_guest_runtime(&mut rt, || unsafe {
            let control = RING as usize - WPADControlBlock::OFFSET_UNK_160;
            assert!(super::super::kpad_ring_push(control, &bytes));
        });
        assert_eq!(
            rt.calls,
            [(MEMSET as u32, clear), (super::super::MEMCPY as u32, dst)]
        );
        assert_eq!(rt.mem.ram(0x8006_0038, 48).unwrap(), [0xcc; 48]);
        assert_eq!(rt.mem.ram(dst, 48).unwrap(), bytes);
        assert_eq!(rt.mem.read_u8(RING + 1).unwrap(), 0);
    }
}

#[test]
fn direct_producers_keep_their_interrupt_call_counts() {
    let _session = session();
    let mut rt = Runtime::new();
    let control = RING as usize - WPADControlBlock::OFFSET_UNK_160;
    rt.replace = false;
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert!(super::super::kpad_ring_push(control, &[5; 48]));
    });
    assert_eq!(
        rt.locks,
        [0x801a_9b20, 0x801a_9b30, 0x801a_9b20, 0x801a_9b30]
    );
    rt.locks.clear();
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert!(super::super::kpad_ring_insert_block(
            RING as usize,
            0x40,
            &[6; 48]
        ));
    });
    assert_eq!(
        rt.locks,
        [0x801b_1140, 0x801b_1140, 0x801b_1180, 0x801b_1180]
    );
    assert_eq!(rt.mem.read_u8(RING + 1).unwrap(), 3);
    assert_eq!(rt.mem.ram(BASE + 48, 48).unwrap(), [5; 48]);
    assert_eq!(rt.mem.ram(BASE + 96, 48).unwrap(), [6; 48]);
    assert_eq!(rt.mem.ram(0x8006_0040, 48).unwrap(), [6; 48]);
}

#[test]
fn room_check_sign_extends_before_adding_and_rejects_full_queue() {
    let _session = session();
    let mut rt = Runtime::new();
    let control = RING as usize - WPADControlBlock::OFFSET_UNK_160;
    rt.mem.write_u16(RING, 0x0080).unwrap();
    rt.mem.write_u32(RING + 8, 0x100).unwrap();
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert!(!super::super::kpad_ring_has_room(control, 5));
    });
    rt.mem.write_u16(RING, 0x0017).unwrap();
    rt.mem.write_u32(RING + 8, 24).unwrap();
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert!(!super::super::kpad_ring_push(control, &[3; 48]));
    });
    assert!(rt.calls.is_empty());
    assert_eq!(rt.mem.read_u32(RING).unwrap(), 0x0017_aa55);
}

#[test]
fn stream_command_keeps_padding_and_updates_the_counter_once() {
    let _session = session();
    let mut rt = Runtime::new();
    rt.replace = false;
    let control = RING - WPADControlBlock::OFFSET_UNK_160 as u32;
    rt.mem
        .write_u32(super::super::KPAD_CONTROL_TABLE as u32, control)
        .unwrap();
    rt.mem.write_u32(control + 0x8dc, 1).unwrap();
    rt.mem.ram_mut(0x8006_0008, 48).unwrap().fill(0xcd);
    let data: [u8; 20] = core::array::from_fn(|i| (7 * i + 1) as u8);
    rt.mem
        .ram_mut(REPLACEMENT, 20)
        .unwrap()
        .copy_from_slice(&data);
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert_eq!(
            super::super::wpad_send_stream_data(0, REPLACEMENT as usize, 20),
            0
        );
        assert_eq!(
            super::super::wpad_send_stream_data(0, REPLACEMENT as usize, 20),
            -2
        );
    });
    let dst = BASE + 48;
    assert_eq!(
        rt.calls,
        [
            (super::super::MEMCPY as u32, 0x8006_000d),
            (MEMSET as u32, dst),
            (super::super::MEMCPY as u32, dst)
        ]
    );
    let mut expected = [0xcd; 48];
    expected[..5].copy_from_slice(&[0, 0, 0, 0x18, 0xa0]);
    expected[5..25].copy_from_slice(&data);
    expected[26..28].copy_from_slice(&[0, 0x15]);
    expected[44..].fill(0);
    assert_eq!(rt.mem.ram(dst, 48).unwrap(), expected);
    assert_eq!(rt.mem.read_u8(control + 0x8cf).unwrap(), 1);
    assert_eq!(rt.mem.read_u8(RING + 1).unwrap(), 2);
}

#[test]
fn manager_ticks_reset_only_on_equality() {
    use hle_os::direct_sdk::wpad_tick;
    let _session = session();
    assert_eq!(wpad_tick(9, 4, 59999), (10, 5, 60000));
    assert_eq!(wpad_tick(10, 5, 60000), (0, 0, 0));
    assert_eq!(wpad_tick(0xd460, 6, 60001), (0xd461, 7, 60002));
    assert_eq!(wpad_tick(u16::MAX, u8::MAX, u16::MAX), (0, 0, 0));
}
