//! Check E1 layouts against the same records used for runtime lookups.
extern crate std;

use super::super::{
    bta_hh_clean_up_kdev, btm_get_num_acl_links, btm_handle_to_acl_index, HID_DEV_POOL_803D4838,
    MEMSET_WRAPPER, RELEASE_BLOCK, SLOT_TABLE,
};
use super::*;
use crate::runtime::input::bta_hh_find_cb;
use guest_cpu::{direct::Session, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, NullMmio};
use std::{boxed::Box, string::String};

const APP: usize = 0x803d_1958;
const ALIAS: usize = 0x4000_0000;

fn session() -> Session {
    Session::start_with_native(&[], false, true, hle_os::direct_sdk::select).unwrap()
}

macro_rules! compare {
    ($host:ident, $raw:ident; $($get:ident, $set:ident;)+) => {
        $(
            let old = $raw.$get();
            assert_eq!($host.$get(), old);
            $host.$set(!old);
            assert_eq!($host.$get(), !old);
            assert_eq!($raw.$get(), !old);
            $raw.$set(old);
            assert_eq!($host.$get(), old);
        )+
    };
}

#[test]
fn both_hid_pools_and_every_acl_slot_agree_with_their_uncached_aliases() {
    let _session = session();
    let mut m = Mem::new(Box::new(NullMmio));
    let span = HID_DEV_POOL_803D4838 + 16 * 52 - APP;
    for (i, b) in m.ram_mut(APP as u32, span).unwrap().iter_mut().enumerate() {
        *b = (i * 53 + i / 241) as u8;
    }
    let original = m.ram(APP as u32, span).unwrap().to_vec();
    platform::with_guest_memory(&mut m, || unsafe {
        for i in 0..16 {
            let p = APP + 32 * i;
            let host = BTAHHDeviceCB::at(p);
            let raw = layouts::BTAHHDeviceCB::at(p | ALIAS);
            compare! {host, raw;
                unk_e, set_unk_e;
                unk_10, set_unk_10;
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
            }
            let desc = layouts::BteHhDevCb::at(p | ALIAS);
            let (length, data) = (desc.unk_0(), desc.unk_4());
            assert_eq!((host.length(), host.descriptor()), (length, data));
            host.set_length(!length);
            host.set_descriptor(!data);
            assert_eq!((desc.unk_0(), desc.unk_4()), (!length, !data));
            desc.set_unk_4(data);
            desc.set_unk_0(length);

            let host = BteHhDevCb::slot(i);
            let raw = layouts::BteHhDevCb::at((HID_DEV_POOL_803D4838 + i * 52) | ALIAS);
            compare! {host, raw;
                in_use, set_in_use;
                unk_8, set_unk_8;
                peer_state, set_peer_state;
                flag, set_flag;
                state, set_state;
                substate, set_substate;
                setup_byte, set_setup_byte;
                ctrl_cid, set_ctrl_cid;
                intr_cid, set_intr_cid;
                unk_18, set_unk_18;
                mtu, set_mtu;
            }
            let channel = layouts::HidLinkTableRecord::at(0x803d_484e);
            assert_eq!(host.intr_cid(), channel.entry(i));
            let word = raw.mtu();
            host.set_unk_1a(1);
            assert_eq!(host.mtu(), 0x100 | (word & 0xff));
            host.set_unk_1b(0);
            assert_eq!(host.mtu(), 0x100);
            raw.set_mtu(word);
        }
        for i in 0..4 {
            let host = BteBtmAclConn::slot(i);
            let raw = layouts::BteBtmAclConn::at((SLOT_TABLE + 0x11c * i) | ALIAS);
            compare! {host, raw;
                id, set_id;
                link_policy, set_link_policy;
                zero_04, set_zero_04;
                unk_10a, set_unk_10a;
                unk_10c, set_unk_10c;
                remote_timeout, set_remote_timeout;
                unk_118, set_unk_118;
                in_use, set_in_use;
                callback_byte, set_callback_byte;
                role_state, set_role_state;
            }
            let clock = host.clock();
            host.set_clock(!clock);
            assert_eq!(platform::read_u16(SLOT_TABLE + 0x11c * i + 6), !clock);
            host.set_clock(clock);
        }
    });
    assert_eq!(m.ram(APP as u32, span).unwrap(), original);
}

#[test]
fn control_overflow_and_interior_pointers_follow_effective_addresses() {
    let _session = session();
    let mut m = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut m, || unsafe {
        HID.set_pending(APP as u32);
        HID.set_buffer(0x8123_0038);
        HID.set_shutdown(1);
        HID.set_count(9);
        HID.set_callback(0x8021_0022);
        for i in 0..16 {
            HID.set_handle(i, (15 - i) as u8);
            assert_eq!(platform::read_u8(0xc03d_1b5c + i), (15 - i) as u8);
            assert_eq!(HID.handle(i), (15 - i) as u8);
        }
        HID.set_handle(16, 0x81);
        assert_eq!(HID.callback(), 0x8121_0022);
        assert_eq!(HID.handle(19), 0x22);
        assert_eq!((HID.pending(), HID.buffer()), (APP as u32, 0x8123_0038));
        assert_eq!((HID.count(), HID.shutdown()), (9, 1));
        platform::write_u8(0xc03d_1b75, 10);
        assert_eq!(HID.count(), 10);
        let source = 0x8001_1030;
        platform::write_u8(source, 0x73);
        for i in 0..15 {
            BTAHHDeviceCB::at(APP + i * 32).set_unk_18(1);
        }
        assert_eq!(bta_hh_find_cb(source), 15);
        assert_eq!(platform::read_u8(APP + 15 * 32 + 8), 0x73);
        assert_eq!(bta_hh_find_cb(source), 15);
        for i in 0..4 {
            let link = BteBtmAclConn::slot(i);
            link.set_id(i as u16 + 10);
            assert_eq!(btm_handle_to_acl_index(i as u32 + 10), 4);
            link.set_in_use(1);
            assert_eq!(btm_handle_to_acl_index(i as u32 + 10), i as u32);
            assert_eq!(btm_get_num_acl_links(), i as i8 + 1);
        }
        BteBtmAclConn::at(SLOT_TABLE + 2).set_id(0x782);
        assert_eq!(BteBtmAclConn::slot(0).link_policy(), 0x782);
    });
}

struct Runtime(Mem, usize);

impl GuestRuntime for Runtime {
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
        if self.1 == 0 {
            assert_eq!(addr, RELEASE_BLOCK as u32);
            assert_eq!(args[0], APP as u32 + 4);
            self.0.write_u32(0xc03d_1b6c, 0x8123_4568).unwrap();
        } else {
            assert_eq!(addr, MEMSET_WRAPPER as u32);
            assert_eq!(&args[..3], &[APP as u32, 0, 32]);
            self.0.ram_mut((APP | ALIAS) as u32, 32).unwrap().fill(0);
        }
        self.1 += 1;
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
fn release_and_memset_callbacks_are_visible_before_the_next_field() {
    let _session = session();
    let mut rt = Runtime(Mem::new(Box::new(NullMmio)), 0);
    platform::with_guest_runtime(&mut rt, || unsafe {
        HID.set_callback(0x8010_0000);
        let d = BTAHHDeviceCB::at(APP);
        d.set_unk_12(5);
        d.set_unk_16(8);
        d.set_unk_18(1);
        bta_hh_clean_up_kdev(APP);
        assert_eq!(HID.handle(8), 16);
        assert_eq!(HID.callback(), 0x8123_4568);
        assert_eq!(
            (d.unk_12(), d.unk_16(), d.unk_18(), d.unk_1c()),
            (5, 255, 0, 1)
        );
    });
    assert_eq!(rt.1, 2);
}
