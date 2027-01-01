//! Field-by-field checks against the generated E1 layouts.
extern crate std;

use super::*;
use guest_cpu::direct::Session;
use guest_mem::{Mem, Mmio, NullMmio};
use std::{boxed::Box, cell::RefCell, rc::Rc, vec::Vec};

const BASE: usize = 0x9001_1001;
const MIRROR: usize = BASE | 0x4000_0000;

fn session() -> Session {
    Session::start_with_native(&[], false, true, hle_os::direct_sdk::select).unwrap()
}

macro_rules! check_field {
    ($this:ident, $raw:ident, $get:ident, $set:ident, $ty:ty, $count:literal) => {{
        for i in 0..$count {
            check_field!(@one $this, $raw, $get, $set, $ty, i);
        }
    }};
    ($this:ident, $raw:ident, $get:ident, $set:ident, $ty:ty) => {
        check_field!(@one $this, $raw, $get, $set, $ty);
    };
    (@one $this:ident, $raw:ident, $get:ident, $set:ident, $ty:ty $(, $i:ident)?) => {{
        let old = $raw.$get($($i)?).to_be_bytes();
        assert_eq!($this.$get($($i)?).to_be_bytes(), old, stringify!($get));
        let new = old.map(|byte| !byte);
        $this.$set($($i,)? <$ty>::from_be_bytes(new));
        assert_eq!($raw.$get($($i)?).to_be_bytes(), new, stringify!($set));
        assert_eq!($this.$get($($i)?).to_be_bytes(), new, stringify!($set));
        $raw.$set($($i,)? <$ty>::from_be_bytes(old));
        assert_eq!($this.$get($($i)?).to_be_bytes(), old, stringify!($get));
    }};
}

#[test]
fn every_projection_in_both_banks_and_mirrors() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    for base in [0x8001_0000, 0xc001_0003, BASE, MIRROR] {
        for (i, byte) in mem
            .ram_mut(base as u32, 0x9c0)
            .unwrap()
            .iter_mut()
            .enumerate()
        {
            *byte = (i.wrapping_mul(91) ^ (i >> 8)) as u8;
        }
        let original = mem.ram(base as u32, 0x9c0).unwrap().to_vec();
        platform::with_guest_memory(&mut mem, || unsafe {
            let control = WPADControlBlock::at(base);
            control.check();
            control.check_input();
            control.check_pending();
            KPADChannel::at(base).check();
            KpadStatus801e6d10::at(base).check();
        });
        assert_eq!(mem.ram(base as u32, 0x9c0).unwrap(), original);
    }
}

#[test]
fn overlapping_calibration_motion_and_request_words() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        let status = KpadStatus801e6d10::at(BASE);
        let wpad = WPADControlBlock::at(BASE);
        status.set_unk_30_u16(0x8123);
        assert_eq!(status.unk_30_u8(), 0x81);
        status.set_unk_31_u8(0x34);
        assert_eq!(status.unk_30_u16(), 0x8134);
        assert_eq!(status.unk_30(), 0x81_u8 as i8);
        wpad.set_arr_874(2, 0xfedc);
        assert_eq!(wpad.unk_878(), 0xfedc_u16 as i16);
        wpad.set_unk_874(-2);
        assert_eq!(wpad.arr_874(0), 0xfffe);
        wpad.set_unk_908(0x1234_abcd);
        WPADControlBlock::at(MIRROR).set_unk_90c(0x4321_dcba);
        assert_eq!(wpad.unk_908(), 0x1234_abcd);
        assert_eq!(wpad.unk_90c(), 0x4321_dcba);
        let channel = KPADChannel::at(BASE);
        for bits in [0x8000_0000, 0x7f80_0080, 0xffc0_0001] {
            channel.set_unk_50(f32::from_bits(bits));
            assert_eq!(channel.unk_50().to_bits(), bits);
        }
    });
    let pending = WpadPending::observe(&mem, BASE as u32).unwrap();
    assert_eq!(pending.deadline, 0x1234_abcd_4321_dcba);
}

#[test]
fn external_stores_and_nested_loans_cannot_reuse_stale_channels() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    let mut nested = Mem::new(Box::new(NullMmio));
    let channel = KPADChannel::at(BASE);
    platform::with_guest_memory(&mut mem, || unsafe {
        channel.set_unk_4(17);
        assert_eq!(KPADChannel::at(MIRROR).unk_4(), 17);
        platform::write_u32(MIRROR + 4, 29);
        assert_eq!(channel.unk_4(), 29);
        platform::with_guest_memory(&mut nested, || {
            assert_eq!(channel.unk_4(), 0);
            channel.set_unk_4(31);
        });
        assert_eq!(channel.unk_4(), 29);
        for i in 1..=5 {
            KPADChannel::at(BASE + 0x1000 * i).set_unk_4(i as u32);
        }
        assert_eq!(channel.unk_4(), 29);
    });
    platform::with_guest_memory(&mut nested, || unsafe { assert_eq!(channel.unk_4(), 31) });
}

#[test]
fn partial_records_and_wrapped_indices_preserve_effective_addresses() {
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        let end = 0x8180_0000;
        let pad = WPADControlBlock::at(end - 0x8c9);
        pad.set_unk_8c8(0xfe);
        assert_eq!(pad.unk_8c8(), 0xfe);
        assert_eq!(platform::read_u8(end - 1), 0xfe);
        let channel = KPADChannel::at(end - 8);
        channel.set_unk_4(0x8000_0001);
        assert_eq!(channel.unk_4(), 0x8000_0001);
        let status = KpadStatus801e6d10::at(BASE);
        for i in [4, 9, usize::MAX] {
            status.set_arr_8(i, 0xabab);
            assert_eq!(layouts::KpadStatus801e6d10::at(BASE).arr_8(i), 0xabab);
            assert_eq!(status.arr_8(i), 0xabab);
        }
    });
}

#[test]
fn device_operands_are_never_speculatively_read_or_widened() {
    type Events = Rc<RefCell<Vec<(u32, u32, Option<u32>)>>>;
    struct Device(Events);
    impl Mmio for Device {
        fn read(&mut self, addr: u32, width: u32) -> u32 {
            self.0.borrow_mut().push((addr, width, None));
            0x35
        }
        fn write(&mut self, addr: u32, width: u32, value: u32) {
            self.0.borrow_mut().push((addr, width, Some(value)));
        }
    }
    let _session = session();
    let events = Events::default();
    let mut mem = Mem::new(Box::new(Device(events.clone())));
    platform::with_guest_memory(&mut mem, || unsafe {
        let pad = WPADControlBlock::at(0xcc00_0000);
        assert_eq!(pad.unk_8c8(), 0x35);
        pad.set_unk_984(0x1234);
        let channel = KPADChannel::at(0xcc00_0000);
        channel.set_unk_4(0x8000_0001);
        assert_eq!(channel.unk_4(), 0x35);
    });
    assert_eq!(
        &events.borrow()[..],
        &[
            (0xcc00_08c8, 1, None),
            (0xcc00_0984, 2, Some(0x1234)),
            (0xcc00_0004, 4, Some(0x8000_0001)),
            (0xcc00_0004, 4, None),
        ]
    );
}

#[test]
fn ogws_radio_and_input_match_e1_wrap_and_thresholds() {
    for index in 0..=255_u8 {
        assert_eq!(completed(index), u8::from(index == 0));
        for copies in [0, 1, 2, 15, 16, 17, 20, 21, 1310, 1311, 0xffff] {
            let raw = (index as u32 * 9 + copies as u32 * 50) & 0xffff;
            assert_eq!(radio_percent(index, copies), (raw / 10).min(100));
        }
    }
    for count in 0..=u16::MAX {
        assert_eq!(copied(count), count.wrapping_add(1));
        assert_eq!(accumulate(count, 0x9001), count.wrapping_add(0x9001));
        assert!(!buttons_changed(count, count));
        assert!(buttons_changed(count, !count));
    }
}

#[test]
fn acceleration_filters_use_ordered_bounds_and_two_squares() {
    use super::super::{calc_acc, SDA2_F32_4D2C, SDA2_F32_4D38};
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        let channel = KPADChannel::at(BASE);
        let axis = BASE + KPADChannel::OFFSET_UNK_C;
        platform::write_f32(SDA2_F32_4D38, 0.0);
        platform::write_f32(SDA2_F32_4D2C, 1.0);
        channel.set_unk_c(1.0);
        channel.set_unk_cc(0.5);
        channel.set_unk_c8(4.0);
        channel.set_unk_56c(0);
        calc_acc(3.0, BASE, axis);
        assert_eq!(channel.unk_c(), 1.0625);
        channel.set_unk_56c(1);
        let epoch = platform::guest_epoch();
        for sample in [f64::NAN, -2.9375, 5.0625] {
            calc_acc(sample, BASE, axis);
            assert_eq!(platform::guest_epoch(), epoch);
        }
        calc_acc(7.0625, BASE, axis);
        assert_eq!(channel.unk_c(), 2.0625);
        calc_acc(-5.9375, BASE, axis);
        assert_eq!(channel.unk_c(), 0.0625);
    });
}

#[test]
fn missing_points_need_neither_report_data_nor_trigonometry() {
    use super::super::{parse_dpd_data, KPAD_CONTROL_TABLE};
    let _session = session();
    let mut mem = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut mem, || unsafe {
        platform::write_u32(KPAD_CONTROL_TABLE, BASE as u32);
        let slot = BASE + 0x1000;
        let out = BASE + 0x2000;
        platform::write_u32(slot, out as u32);
        for len in [0, 2, u32::MAX] {
            parse_dpd_data(0, slot, 3, 0x8180_0000, len);
            let report = KpadStatus801e6d10::at(out);
            for i in 0..4 {
                assert_eq!(
                    (
                        report.arr_8(i),
                        report.arr_a(i),
                        report.arr_c(i),
                        report.arr_e(i)
                    ),
                    (0, 0x2ff, 0, i as u8)
                );
            }
        }
    });
}

struct ReportRuntime {
    mem: Mem,
    calls: Vec<u32>,
}

impl guest_cpu::GuestRuntime for ReportRuntime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.mem
    }

    fn resolve_rel_address(&self, _: guest_cpu::RelAddress, _: usize, _: bool) -> Option<u32> {
        None
    }

    fn frame_base(&mut self) -> u32 {
        0x8006_0000
    }

    fn call_registers(
        &mut self,
        addr: u32,
        _: &[u32],
        _: &[f64],
    ) -> Result<guest_cpu::GuestCallResult, std::string::String> {
        self.calls.push(addr);
        let cosine = addr as usize == super::super::KPAD_COS_802E7FBC;
        Ok(guest_cpu::GuestCallResult {
            r3: 1,
            r4: 0,
            r5_r10: [0; 6],
            f1: if cosine { 1.0 } else { 0.0 },
        })
    }

    fn call_frame_with_scratch(
        &mut self,
        _: u32,
        _: &[guest_cpu::GuestWord],
        _: &[f64],
        _: &[u8],
        _: &mut [u8],
    ) -> Result<guest_cpu::GuestCallResult, std::string::String> {
        unreachable!()
    }
}

#[test]
fn one_valid_point_uses_e1_rotation_call_order() {
    use super::super::{
        parse_dpd_data, KPAD_CONTROL_TABLE, KPAD_COS_802E7FBC, KPAD_LOADCELL_WEIGHT_SCALE,
        KPAD_SIN_802E84C4, SDA2_BASE,
    };
    let _session = session();
    let mut rt = ReportRuntime {
        mem: Mem::new(Box::new(NullMmio)),
        calls: Vec::new(),
    };
    platform::with_guest_runtime(&mut rt, || unsafe {
        let slot = BASE + 0x1000;
        let out = BASE + 0x2000;
        let data = BASE + 0x3000;
        platform::write_u32(KPAD_CONTROL_TABLE, BASE as u32);
        platform::write_u32(slot, out as u32);
        platform::write_u32(SDA2_BASE - 0x4d40, 0x4330_0000);
        platform::write_u32(SDA2_BASE - 0x4d50, 0x4330_0000);
        platform::write_u32(SDA2_BASE - 0x4d4c, 0x8000_0000);
        platform::write_f32(KPAD_LOADCELL_WEIGHT_SCALE, 1.0);
        platform::write_u8(data, 0x38);
        platform::write_u8(data + 1, 0x14);
        platform::write_u8(data + 2, 3);
        parse_dpd_data(0, slot, 3, data, 3);
        let status = KpadStatus801e6d10::at(out);
        assert_eq!(
            (status.arr_8(0), status.arr_a(0), status.arr_c(0)),
            (0x38, 0x2eb, 9)
        );
    });
    let sin = KPAD_SIN_802E84C4 as u32;
    let cos = KPAD_COS_802E7FBC as u32;
    assert_eq!(rt.calls, [sin, cos, cos, sin]);
}

#[test]
fn split_report_reloads_button_bytes_when_output_aliases_input() {
    use super::super::{decode_split_dpd_second_801e9570, KPAD_CONTROL_TABLE, SDA_WPAD_4BB4_E228};
    let _session = session();
    let mut rt = ReportRuntime {
        mem: Mem::new(Box::new(NullMmio)),
        calls: Vec::new(),
    };
    platform::with_guest_runtime(&mut rt, || unsafe {
        let data = BASE + 0x1000;
        let out = data + 1;
        platform::write_u32(KPAD_CONTROL_TABLE, BASE as u32);
        platform::write_u8(SDA_WPAD_4BB4_E228, 1);
        platform::write_u8(data + 1, 0xe0);
        platform::write_u8(data + 2, 0x60);
        platform::write_u8(data + 3, 7);
        decode_split_dpd_second_801e9570(0, data, out);
        let status = KpadStatus801e6d10::at(out);
        assert_eq!(status.unk_4(), 28);
        assert_eq!(status.unk_6(), 0);
    });
    assert_eq!(
        rt.calls,
        [0x801e_7960, 0x801e_7960, 0x801b_1140, 0x801b_1180]
    );
}

#[test]
fn pointing_preserves_the_previous_nan_when_the_delta_has_the_opposite_sign() {
    use super::super::{calc_dpd_variable, SDA2_F32_4D2C};
    let _session = session();
    let mut rt = ReportRuntime {
        mem: Mem::new(Box::new(NullMmio)),
        calls: Vec::new(),
    };
    platform::with_guest_runtime(&mut rt, || unsafe {
        let channel = KPADChannel::at(BASE);
        platform::write_f32(SDA2_F32_4D2C, 1.0);
        channel.set_unk_5e(1);
        channel.set_unk_20(f32::from_bits(0xffff_ffff));
        channel.set_unk_d8(f32::from_bits(0xffff_ffff));
        channel.set_unk_b4(1.0);
        channel.set_unk_4c4(1.0);
        calc_dpd_variable(BASE, 1);
        assert_eq!(channel.unk_28().to_bits(), 0x7fff_ffff);
        assert_eq!(channel.unk_20().to_bits(), 0xffff_ffff);
    });
}
