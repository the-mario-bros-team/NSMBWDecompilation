//! Check the runtime against the generated E1 layouts and real lookup paths.
extern crate std;

use super::super::{
    btm_find_dev, btm_find_dev_by_handle, btm_find_oldest_dev, BTM_DEV_BDADDR, BTM_DEV_COUNT,
    BTM_DEV_STRIDE, BTM_DEV_TABLE, BTM_SEC_SERVICE_TABLE, BTM_SEC_SVC_COUNT, BTM_SEC_SVC_STRIDE,
    COMPARE_BYTES,
};
use super::*;
use guest_cpu::{direct::Session, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, NullMmio};
use std::{boxed::Box, string::String};

fn memory() -> Mem {
    Mem::new(Box::new(NullMmio))
}

fn session() -> Session {
    Session::start_with_native(&[], false, true, hle_os::direct_sdk::select).unwrap()
}

macro_rules! compare {
    ($host:ident, $raw:ident; $($get:ident, $set:ident;)+) => {
        $(
            let original = $raw.$get();
            assert_eq!($host.$get(), original);
            $host.$set(!original);
            assert_eq!($host.$get(), !original);
            assert_eq!($raw.$get(), !original);
            $raw.$set(original);
            assert_eq!($host.$get(), original);
        )+
    };
}

#[test]
fn every_native_field_matches_the_guest_view_in_both_directions() {
    let _session = session();
    let mut m = memory();
    let size = BTM_DEV_TABLE + BTM_DEV_COUNT as usize * BTM_DEV_STRIDE - BTM_SEC_SERVICE_TABLE;
    let start = BTM_SEC_SERVICE_TABLE as u32;
    for (i, byte) in m.ram_mut(start, size).unwrap().iter_mut().enumerate() {
        *byte = (i * 31 + i / 256) as u8;
    }
    let original = m.ram(start, size).unwrap().to_vec();
    m.track_writes();
    m.clear_dirty();
    platform::with_guest_memory(&mut m, || unsafe {
        for i in 0..BTM_DEV_COUNT as usize {
            let addr = BTM_DEV_TABLE + i * BTM_DEV_STRIDE;
            let host = BteBtmDevRec::at(addr);
            let raw = layouts::BteBtmDevRec::at(addr | 0x4000_0000);
            compare! {host, raw;
                unk_0, set_unk_0;
                unk_4, set_unk_4;
                unk_8, set_unk_8;
                dev_id, set_dev_id;
                unk_10, set_unk_10;
                unk_14, set_unk_14;
                dev_handle, set_dev_handle;
                unk_1a, set_unk_1a;
                unk_23, set_unk_23;
                unk_24, set_unk_24;
                dev_flags, set_dev_flags;
                sec_state, set_sec_state;
                dev_origin, set_dev_origin;
                dev_sec_flags, set_dev_sec_flags;
                dev_pending, set_dev_pending;
                dev_key_type, set_dev_key_type;
                unk_84, set_unk_84;
                dev_auth_mark, set_dev_auth_mark;
            }
            for offset in [0, 1, 4, 8, 28] {
                assert_eq!(host.dev_link_ctx_a(offset), raw.dev_link_ctx_a(offset));
            }
        }
        for i in 0..BTM_SEC_SVC_COUNT as usize {
            let addr = BTM_SEC_SERVICE_TABLE + i * BTM_SEC_SVC_STRIDE;
            let host = BteBtmSecServRec::at(addr);
            let raw = layouts::BteBtmSecServRec::at(addr & 0x0fff_ffff);
            compare! {host, raw;
                unk_0, set_unk_0;
                unk_4, set_unk_4;
                unk_8, set_unk_8;
                sec_svc_psm, set_sec_svc_psm;
                sec_svc_flags, set_sec_svc_flags;
                sec_svc_role, set_sec_svc_role;
            }
        }
    });
    assert_eq!(m.ram(start, size).unwrap(), original.as_slice());
    assert!(m.is_dirty(start));
}

#[test]
fn partial_unaligned_and_non_sdk_records_keep_scalar_accesses() {
    let mut m = memory();
    for native in [false, true] {
        let _session = native.then(session);
        platform::with_guest_memory(&mut m, || unsafe {
            for addr in [BTM_DEV_TABLE, BTM_DEV_TABLE + 1, 0x8180_0000 - 26] {
                let peer = BteBtmDevRec::at(addr);
                peer.set_dev_handle(0xfedc);
                assert_eq!(peer.dev_handle(), 0xfedc);
                assert_eq!(platform::read_u16(addr + 24), 0xfedc);
            }
            let short = BteBtmSecServRec::at(0x8180_0000 - 15);
            short.set_sec_svc_flags(0x91);
            assert_eq!(short.sec_svc_flags(), 0x91);
        });
    }
}

#[test]
fn nested_scopes_and_restores_invalidate_a_reusable_loan() {
    let _session = session();
    let mut outer = memory();
    let mut inner = memory();
    let peer = BteBtmDevRec::at(BTM_DEV_TABLE);
    platform::with_guest_memory(&mut outer, || unsafe {
        peer.set_dev_handle(14);
        platform::with_guest_memory(&mut inner, || {
            assert_eq!(peer.dev_handle(), 0);
            peer.set_dev_handle(25);
        });
        assert_eq!(peer.dev_handle(), 14);
    });
    outer
        .ram_mut(BTM_DEV_TABLE as u32 + 24, 2)
        .unwrap()
        .copy_from_slice(&[0x12, 0x34]);
    platform::with_guest_memory(&mut outer, || unsafe {
        assert_eq!(peer.dev_handle(), 0x1234);
    });
}

struct Runtime {
    banks: [Mem; 2],
    bank: usize,
    reuse: bool,
    loans: usize,
    calls: usize,
}

impl GuestRuntime for Runtime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.banks[self.bank]
    }

    fn memory_for_access(&mut self) -> (&mut Mem, bool) {
        self.loans += 1;
        let reuse = self.reuse;
        if !reuse {
            self.bank ^= 1;
        }
        (self.memory(), reuse)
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
        assert_eq!(addr, COMPARE_BYTES as u32);
        assert_eq!(args[2], 6);
        self.calls += 1;
        let m = self.memory();
        let different = m.ram(args[0], 6).unwrap() != m.ram(args[1], 6).unwrap();
        m.ram_mut(BTM_DEV_TABLE as u32 + 24, 2)
            .unwrap()
            .copy_from_slice(&[0, 55]);
        Ok(GuestCallResult {
            r3: different as u32,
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
fn real_lookup_observes_callback_writes_and_charged_bank_switches() {
    let _session = session();
    let mut rt = Runtime {
        banks: [memory(), memory()],
        bank: 0,
        reuse: true,
        loans: 0,
        calls: 0,
    };
    let peer = BteBtmDevRec::at(BTM_DEV_TABLE);
    let last = BTM_DEV_TABLE + 15 * BTM_DEV_STRIDE;
    platform::with_guest_runtime(&mut rt, || unsafe {
        peer.set_dev_flags(0x80);
        peer.set_dev_id(20);
        peer.set_dev_handle(11);
        let other = BteBtmDevRec::at(last);
        other.set_dev_flags(0x80);
        other.set_dev_id(19);
        other.set_dev_handle(20);
        platform::write_u8(last + BTM_DEV_BDADDR, 3);
        assert_eq!(btm_find_oldest_dev(), last);
        assert_eq!(btm_find_dev_by_handle(11), BTM_DEV_TABLE as u32);
        assert_eq!(btm_find_dev(last + BTM_DEV_BDADDR), last);
        assert_eq!(peer.dev_handle(), 55);
        assert_eq!(btm_find_dev_by_handle(11), 0);
    });
    assert_eq!((rt.calls, rt.loans), (2, 3));
    rt.reuse = false;
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert_eq!(peer.dev_handle(), 0);
        assert_eq!(peer.dev_handle(), 55);
        assert_eq!(peer.dev_handle(), 0);
    });
    assert_eq!(rt.loans, 6);
}
