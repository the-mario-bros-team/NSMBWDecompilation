//! Compare the native packet views with E1's generated scalar accesses.
extern crate std;

use super::*;
use crate::runtime::bt::{
    btsnd_hcic_write_dev_class, btsnd_hcic_write_page_tout, HCI_DRAIN_GATE, HCI_QUEUE_IN,
    HCI_QUEUE_PACKET, QUEUE_PUSH,
};
use guest_cpu::{direct::Session, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, NullMmio};
use std::{boxed::Box, string::String};

const BASE: usize = 0x9001_0301;
const ALIAS: usize = BASE | 0x4000_0000;

fn session() -> Session {
    Session::start_with_native(&[], false, true, hle_os::direct_sdk::select).unwrap()
}

macro_rules! compare {
    ($host:ident, $raw:ident; $($get:ident, $set:ident $(, $i:expr)?;)+) => {
        $(
            let old = $raw.$get($($i)?);
            assert_eq!($host.$get($($i)?), old);
            $host.$set($($i,)? !old);
            assert_eq!($host.$get($($i)?), !old);
            assert_eq!($raw.$get($($i)?), !old);
            $raw.$set($($i,)? old);
            assert_eq!($host.$get($($i)?), old);
        )+
    };
}

#[test]
fn all_fields_share_bytes_with_the_uncached_alias() {
    let _session = session();
    let mut m = Mem::new(Box::new(NullMmio));
    for (i, b) in m.ram_mut(BASE as u32, 280).unwrap().iter_mut().enumerate() {
        *b = (i * 79 + 13) as u8;
    }
    m.write_u16(BASE as u32 + 4, 0).unwrap();
    let original = m.ram(BASE as u32, 280).unwrap().to_vec();
    m.track_writes();
    m.clear_dirty();
    platform::with_guest_memory(&mut m, || unsafe {
        let host = BteBtHdr::at(BASE);
        let raw = layouts::BteBtHdr::at(ALIAS);
        compare! {host,raw;
            unk_0_u16, set_unk_0_u16;
            unk_4_u16, set_unk_4_u16;
            unk_4_u8, set_unk_4_u8;
            unk_6_u8, set_unk_6_u8;
            unk_8_u8, set_unk_8_u8;
            unk_8_u8_u8_arr, set_unk_8_u8_u8_arr, 47;
            unk_a_u16, set_unk_a_u16;
            unk_c_u16, set_unk_c_u16;
            unk_12_u16, set_unk_12_u16;
            unk_14_u16, set_unk_14_u16;
            unk_16_u16, set_unk_16_u16;
            unk_18_u8, set_unk_18_u8, 47;
            unk_18_u16, set_unk_18_u16;
            unk_1a_u16, set_unk_1a_u16;
            unk_1c_u8, set_unk_1c_u8;
            unk_0, set_unk_0;
            unk_2, set_unk_2;
            unk_4, set_unk_4;
            unk_5, set_unk_5;
            unk_6, set_unk_6;
            unk_7, set_unk_7;
            unk_8, set_unk_8;
            unk_9, set_unk_9;
            unk_a, set_unk_a;
            unk_b, set_unk_b;
            unk_c, set_unk_c;
            unk_d, set_unk_d;
            unk_e, set_unk_e;
            unk_f, set_unk_f;
            unk_10, set_unk_10;
            unk_11, set_unk_11;
            unk_12, set_unk_12;
            unk_13, set_unk_13;
            unk_14, set_unk_14;
            unk_15, set_unk_15;
            unk_16, set_unk_16;
            unk_17, set_unk_17;
            unk_18, set_unk_18;
            unk_19, set_unk_19;
            unk_1a, set_unk_1a;
            unk_1b, set_unk_1b;
            unk_1c, set_unk_1c;
            unk_1d, set_unk_1d;
            unk_8_u8_u8_arr, set_unk_8_u8_u8_arr, 257;
        }
        let host = BteHciCmd::at(BASE);
        let raw = layouts::BteHciCmd::at(ALIAS);
        compare! {host,raw;
            unk_b, set_unk_b, 47;
            unk_11_u8, set_unk_11_u8, 47;
            tag, set_tag;
            zero, set_zero;
            opcode, set_opcode;
            unk_9, set_unk_9;
            param_len, set_param_len;
            params, set_params;
            unk_c, set_unk_c;
            unk_d, set_unk_d;
            unk_e, set_unk_e;
            unk_f, set_unk_f;
            unk_10, set_unk_10;
            unk_11, set_unk_11;
            unk_12, set_unk_12;
            unk_13, set_unk_13;
            unk_14, set_unk_14;
            unk_15, set_unk_15;
            unk_16, set_unk_16;
            unk_17, set_unk_17;
            unk_18, set_unk_18;
            unk_19, set_unk_19;
            unk_1a, set_unk_1a;
            unk_1b, set_unk_1b;
            unk_1c, set_unk_1c;
            unk_1d, set_unk_1d;
            unk_1e, set_unk_1e;
            unk_1f, set_unk_1f;
            unk_b, set_unk_b, 254;
            unk_b, set_unk_b, 255;
            unk_b, set_unk_b, usize::MAX;
        }
    });
    assert!(m.is_dirty(ALIAS as u32));
    assert_eq!(m.dirty_pages().count(), 1);
    assert_eq!(m.ram(BASE as u32, 280).unwrap(), original);
}

#[test]
fn opcode_follows_offset_and_truncated_headers_keep_valid_scalars() {
    let _session = session();
    let mut m = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut m, || unsafe {
        let cmd = BteHciCmd::at(BASE);
        let hdr = BteBtHdr::at(ALIAS);
        cmd.begin(0x0c18, 2);
        assert_eq!(cmd.wire_opcode(0), 0x0c18);
        hdr.set_unk_4_u16(5);
        hdr.set_unk_8_u8_u8_arr(5, 0xab);
        hdr.set_unk_8_u8_u8_arr(6, 0xcd);
        assert_eq!(cmd.wire_opcode(cmd.zero()), 0xcdab);
        assert_eq!(cmd.opcode(), 0x18);
        hdr.set_unk_4_u16(0);
        assert_eq!(cmd.wire_opcode(cmd.zero()), 0x0c18);
        let short = BteHciCmd::at(0x817f_fffc);
        short.set_tag(0x39da);
        assert_eq!(short.tag(), 0x39da);
    });
    assert_eq!(m.read_u16(0xc17f_fffe).unwrap(), 0x39da);
}

struct Runtime {
    memory: Mem,
    accesses: usize,
    calls: usize,
}

impl GuestRuntime for Runtime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.memory
    }

    fn memory_for_access(&mut self) -> (&mut Mem, bool) {
        self.accesses += 1;
        (&mut self.memory, false)
    }

    fn resolve_rel_address(&self, _: RelAddress, _: usize, _: bool) -> Option<u32> {
        None
    }

    fn call_registers(
        &mut self,
        addr: u32,
        args: &[u32],
        _: &[f64],
    ) -> Result<GuestCallResult, String> {
        if self.calls == 0 {
            assert_eq!(addr, HCI_QUEUE_PACKET as u32);
            assert_eq!(args[0], BASE as u32);
            assert_eq!(self.accesses, 7);
            assert_eq!(
                self.memory.ram(ALIAS as u32 + 8, 5).unwrap(),
                &[0x18, 0x0c, 2, 0x34, 0x12]
            );
            self.memory.write_u16(ALIAS as u32 + 8, 0x03_0c).unwrap();
        } else {
            assert_eq!(addr, QUEUE_PUSH as u32);
            assert_eq!(&args[..2], &[HCI_QUEUE_IN as u32, BASE as u32]);
            // The reverse copy reads byte zero after the first store to it.
            assert_eq!(
                self.memory.ram(BASE as u32 + 8, 6).unwrap(),
                &[0x24, 0x0c, 3, 0xcd, 0x12, 0xcd]
            );
        }
        self.calls += 1;
        Ok(GuestCallResult {
            r3: 0,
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
fn queue_callback_and_overlapping_parameters_observe_each_scalar_in_order() {
    let _session = session();
    let mut rt = Runtime {
        memory: Mem::new(Box::new(NullMmio)),
        accesses: 0,
        calls: 0,
    };
    rt.memory.write_u8(HCI_DRAIN_GATE as u32, 1).unwrap();
    rt.memory.write_u8(BASE as u32 + 13, 0xcd).unwrap();
    platform::with_guest_runtime(&mut rt, || unsafe {
        btsnd_hcic_write_page_tout(BASE, 0x1234);
        assert_eq!(BteHciCmd::at(BASE).wire_opcode(0), 0x0c03);
    });
    assert_eq!((rt.accesses, rt.calls), (9, 1));
    platform::with_guest_runtime(&mut rt, || unsafe {
        btsnd_hcic_write_dev_class(BASE, ALIAS + 11);
    });
    assert_eq!(rt.calls, 2);
}

struct Allocator(Mem, usize);

impl GuestRuntime for Allocator {
    fn memory(&mut self) -> &mut Mem {
        &mut self.0
    }

    fn resolve_rel_address(&self, _: RelAddress, _: usize, _: bool) -> Option<u32> {
        None
    }

    fn call_registers(
        &mut self,
        addr: u32,
        args: &[u32],
        _: &[f64],
    ) -> Result<GuestCallResult, String> {
        use crate::runtime::bt::{HEAP_ALLOC, L2CAP_SIGNAL_SEND};
        let result = if self.1 == 0 {
            assert_eq!(addr, HEAP_ALLOC as u32);
            assert_eq!(args[0], 2);
            BASE as u32
        } else {
            if addr == QUEUE_PUSH as u32 {
                assert_eq!(args[1], BASE as u32);
            } else {
                assert_eq!(addr, L2CAP_SIGNAL_SEND as u32);
                assert_eq!(args[2], BASE as u32);
            }
            0
        };
        self.1 += 1;
        Ok(GuestCallResult {
            r3: result,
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
fn periodic_inquiry_samples_lap_between_opcode_stores() {
    let _session = session();
    let mut rt = Allocator(Mem::new(Box::new(NullMmio)), 0);
    rt.0.write_u8(HCI_DRAIN_GATE as u32, 1).unwrap();
    rt.0.ram_mut(BASE as u32 + 8, 3)
        .unwrap()
        .copy_from_slice(&[0x11, 0x22, 0x33]);
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert!(crate::runtime::bt::btsnd_hcic_per_inq_mode(
            5,
            2,
            ALIAS + 8,
            1,
            2
        ));
    });
    assert_eq!(rt.1, 2);
    // Byte two precedes the length store, byte one precedes the high
    // opcode store, and byte zero already contains the low opcode.
    assert_eq!(rt.0.ram(BASE as u32 + 15, 3).unwrap(), &[0x33, 0x22, 3]);
}

#[test]
fn flush_timeout_is_reloaded_after_writing_its_low_byte() {
    let _session = session();
    let mut rt = Allocator(Mem::new(Box::new(NullMmio)), 0);
    let channel = BASE + 0x200;
    let cfg = ALIAS - 8;
    platform::with_guest_runtime(&mut rt, || unsafe {
        layouts::BteL2cCcb::at(channel).set_ccb_owner((BASE + 0x400) as u32);
        let options = layouts::BteL2cCfgInfo::at(cfg);
        options.set_unk_20(1);
        options.set_unk_22(0x12ab);
        crate::runtime::bt::l2cu_send_peer_config_req(channel, cfg);
    });
    assert_eq!(rt.1, 2);
    assert_eq!(rt.0.ram(BASE as u32 + 24, 4).unwrap(), &[2, 2, 0xab, 0xab]);
}

#[test]
fn rfcomm_reloads_the_address_after_publishing_the_command_bit() {
    let _session = session();
    let mut m = Mem::new(Box::new(NullMmio));
    m.write_u16(BASE as u32 + 2, 7).unwrap();
    m.ram_mut(BASE as u32 + 8, 3)
        .unwrap()
        .copy_from_slice(&[0x83, 0x4f, 1]);
    platform::with_guest_memory(&mut m, || unsafe {
        // A length mismatch stops parsing immediately after the header.
        assert_eq!(
            crate::runtime::bt::rfc_parse_data(BASE + 0x200, ALIAS + 6, BASE),
            0x32
        );
    });
    assert_eq!(m.read_u8(BASE as u32 + 8).unwrap(), 1);
    assert_eq!(m.read_u8(BASE as u32 + 6).unwrap(), 0);
}
