//! Verify native L2CAP fields against the generated E1 mirrors.
extern crate std;

use super::*;
use crate::runtime::bt::{
    l2_ca_register, l2cu_allocate_rcb, l2cu_build_header, HEAP_ALLOC, L2CAP_CCB_STRIDE,
    L2CAP_CCB_TABLE, L2CAP_CHANNEL_STRIDE, L2CAP_CHANNEL_TABLE, L2CAP_PSM_FIND, L2CAP_PSM_SLOT,
    L2CAP_PSM_TABLE,
};
use guest_cpu::{direct::Session, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, NullMmio};
use std::{boxed::Box, string::String};

const ALIAS: usize = 0x4000_0000;
const GAP: usize = 0x803d_43c4;

fn session() -> Session {
    Session::start_with_native(&[], false, true, hle_os::direct_sdk::select).unwrap()
}

macro_rules! compare {
    ($host:ident, $raw:ident; $($get:ident,$set:ident $(,$i:expr)?;)+) => {
        $(
            let old=$raw.$get($($i)?);
            assert_eq!($host.$get($($i)?),old);
            $host.$set($($i,)?!old);
            assert_eq!($host.$get($($i)?),!old);
            assert_eq!($raw.$get($($i)?),!old);
            $raw.$set($($i,)?old);
            assert_eq!($host.$get($($i)?),old);
        )+
    }
}

#[test]
fn every_slot_and_byte_overlay_matches_its_uncached_alias() {
    let _session = session();
    let mut m = Mem::new(Box::new(NullMmio));
    let size = L2CAP_PSM_TABLE + 9 * L2CAP_PSM_SLOT - GAP;
    for (i, b) in m.ram_mut(GAP as u32, size).unwrap().iter_mut().enumerate() {
        *b = (i * 47 + i / 179) as u8;
    }
    let saved = m.ram(GAP as u32, size).unwrap().to_vec();
    m.track_writes();
    m.clear_dirty();
    platform::with_guest_memory(&mut m, || unsafe {
        for i in 0..10 {
            let p = L2CAP_CCB_TABLE + i * L2CAP_CCB_STRIDE;
            let host = BteL2cCcb::at(p);
            let raw = layouts::BteL2cCcb::at(p | ALIAS);
            compare! {host,raw;
                unk_8, set_unk_8;
                unk_c_u8, set_unk_c_u8;
                unk_10, set_unk_10;
                unk_0, set_unk_0;
                unk_4, set_unk_4;
                ccb_next, set_ccb_next;
                unk_9, set_unk_9;
                unk_a, set_unk_a;
                unk_b, set_unk_b;
                unk_c, set_unk_c;
                unk_d, set_unk_d;
                unk_e, set_unk_e;
                unk_f, set_unk_f;
                ccb_owner, set_ccb_owner;
                unk_11, set_unk_11;
                unk_12, set_unk_12;
                unk_13, set_unk_13;
                local_cid, set_local_cid;
                remote_cid, set_remote_cid;
                unk_28, set_unk_28;
                unk_30, set_unk_30;
                unk_34, set_unk_34;
                unk_35, set_unk_35;
                ident2, set_ident2;
                unk_37, set_unk_37;
                config_mtu, set_config_mtu;
                remote_mtu, set_remote_mtu;
                config_flush, set_config_flush;
                unk_41, set_unk_41;
                unk_44, set_unk_44;
                unk_48, set_unk_48;
                unk_4c, set_unk_4c;
                unk_50, set_unk_50;
                unk_54, set_unk_54;
                unk_59, set_unk_59;
                unk_5c, set_unk_5c;
                unk_60, set_unk_60;
                unk_64, set_unk_64;
                unk_68, set_unk_68;
                unk_6c, set_unk_6c;
                pending, set_pending;
                pending_count, set_pending_count;
            }
            for j in (0..=6).chain([usize::MAX]) {
                compare! {host,raw;
                    config_a, set_config_a,j;
                    config_b, set_config_b,j;
                }
            }
        }
        for i in 0..4 {
            let p = L2CAP_CHANNEL_TABLE + i * L2CAP_CHANNEL_STRIDE;
            let host = BteL2cLcb::at(p);
            let raw = layouts::BteL2cLcb::at(p | ALIAS);
            compare! {host,raw;
                unk_0_u8, set_unk_0_u8;
                unk_4, set_unk_4;
                unk_0, set_unk_0;
                state, set_state;
                unk_5, set_unk_5;
                unk_6, set_unk_6;
                unk_7, set_unk_7;
                head, set_head;
                tail, set_tail;
                conn_self, set_conn_self;
                handle, set_handle;
                conn_mode, set_conn_mode;
                conn_ident, set_conn_ident;
                conn_min_mtu, set_conn_min_mtu;
                window_ceiling, set_window_ceiling;
                window, set_window;
                load, set_load;
                window_scaled, set_window_scaled;
                window_low, set_window_low;
                window_high, set_window_high;
                window_flag, set_window_flag;
                unk_41, set_unk_41;
                queue, set_queue;
                recv_pending, set_recv_pending;
                buffer, set_buffer;
                config_cb, set_config_cb;
                conn_timeout, set_conn_timeout;
                priority, set_priority;
            }
        }
        for i in 0..8 {
            let p = L2CAP_PSM_TABLE + i * L2CAP_PSM_SLOT;
            let host = BteL2cRcb::at(p);
            let raw = layouts::BteL2cRcb::at(p | ALIAS);
            compare! {host,raw;
                unk_0, set_unk_0;
                unk_2, set_unk_2;
                cb_connect_ind, set_cb_connect_ind;
                cb_connect_cfm, set_cb_connect_cfm;
                cb_connect_pnd, set_cb_connect_pnd;
                cb_config_ind, set_cb_config_ind;
                cb_config_cfm, set_cb_config_cfm;
                cb_disconnect_ind, set_cb_disconnect_ind;
                cb_disconnect_cfm, set_cb_disconnect_cfm;
                cb_connect_timeout, set_cb_connect_timeout;
                cb_data_ind, set_cb_data_ind;
            }
        }
        for i in 0..=8 {
            let p = if i == 8 {
                GAP
            } else {
                L2CAP_PSM_TABLE + i * L2CAP_PSM_SLOT + 4
            };
            let host = BteL2capApplInfo::at(p);
            let raw = layouts::BteL2capApplInfo::at(p | ALIAS);
            compare! {host,raw;
                unk_0, set_unk_0;
                unk_4, set_unk_4;
                unk_8, set_unk_8;
                unk_c, set_unk_c;
                unk_10, set_unk_10;
                unk_14, set_unk_14;
                unk_18, set_unk_18;
                unk_1c, set_unk_1c;
                unk_20, set_unk_20;
                unk_24, set_unk_24;
            }
            for j in (0..=10).chain([usize::MAX]) {
                compare! {host,raw;
                    unk_0_u32, set_unk_0_u32,j;
                }
            }
        }
    });
    assert!(m.is_dirty(L2CAP_CHANNEL_TABLE as u32));
    assert!(m.is_dirty(L2CAP_PSM_TABLE as u32));
    assert_eq!(m.ram(GAP as u32, size).unwrap(), saved);
}

#[test]
fn byte_stores_update_whole_fields_and_short_records_stay_scalar() {
    let _session = session();
    let mut m = Mem::new(Box::new(NullMmio));
    platform::with_guest_memory(&mut m, || unsafe {
        let c = BteL2cCcb::at(L2CAP_CCB_TABLE);
        c.set_ccb_owner(0x803d_4c48);
        c.set_unk_11(0x2a);
        assert_eq!(c.ccb_owner(), 0x802a_4c48);
        c.set_config_a(0, 0x1122_3344);
        c.set_unk_41(0x55);
        assert_eq!(c.config_a(0), 0x1155_3344);
        let l = BteL2cLcb::at(L2CAP_CHANNEL_TABLE);
        l.set_unk_0(0xff12_3456);
        l.set_unk_0_u8(1);
        assert_eq!(l.unk_0(), 0x0112_3456);
        let short = BteL2cLcb::at(0x817f_ffd6);
        short.set_handle(0x7abc);
        assert_eq!(short.handle(), 0x7abc);
        for i in 0..8 {
            let addr = l2cu_allocate_rcb(1 + 2 * i);
            assert_eq!(addr, L2CAP_PSM_TABLE + i as usize * L2CAP_PSM_SLOT);
            assert_eq!(BteL2cRcb::at(addr | ALIAS).unk_2(), 1 + 2 * i);
        }
        assert_eq!(l2cu_allocate_rcb(0x11), 0);
    });
    assert_eq!(m.read_u16(0xc17f_fffe).unwrap(), 0x7abc);
}

struct Runtime {
    m: Mem,
    accesses: usize,
    calls: usize,
}

impl GuestRuntime for Runtime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.m
    }
    fn memory_for_access(&mut self) -> (&mut Mem, bool) {
        self.accesses += 1;
        (&mut self.m, false)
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
        let out = if addr == L2CAP_PSM_FIND as u32 {
            assert_eq!(args[0], 0x11);
            self.m.write_u32(L2CAP_PSM_TABLE as u32 + 4, 0x55).unwrap();
            L2CAP_PSM_TABLE as u32
        } else {
            assert_eq!(addr, HEAP_ALLOC as u32);
            assert_eq!(args[0], 2);
            0x9000_1001
        };
        self.calls += 1;
        Ok(GuestCallResult {
            r3: out,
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
fn registration_samples_pairs_after_lookup_even_when_source_aliases_destination() {
    let _session = session();
    let mut rt = Runtime {
        m: Mem::new(Box::new(NullMmio)),
        accesses: 0,
        calls: 0,
    };
    for i in 0..10 {
        rt.m.write_u32(L2CAP_PSM_TABLE as u32 + 4 * i, i + 1)
            .unwrap();
    }
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert_eq!(l2_ca_register(0x11, L2CAP_PSM_TABLE | ALIAS), 1);
    });
    assert_eq!((rt.calls, rt.accesses), (1, 25));
    let expected = [1, 0x55, 0x55, 4, 4, 6, 6, 8, 8, 10];
    for (i, &word) in expected.iter().enumerate() {
        assert_eq!(
            rt.m.read_u32((L2CAP_PSM_TABLE + 4 + 4 * i) as u32).unwrap(),
            word
        );
    }
}

#[test]
fn signaling_publishes_exactly_two_halfwords_and_twelve_wire_bytes() {
    let _session = session();
    let mut rt = Runtime {
        m: Mem::new(Box::new(NullMmio)),
        accesses: 0,
        calls: 0,
    };
    let p = 0x9000_1001;
    rt.m.ram_mut(p, 21).unwrap().fill(0xab);
    platform::with_guest_runtime(&mut rt, || unsafe {
        assert_eq!(l2cu_build_header(0x0256, 0xfffe, 4, 0xd1), p as usize);
    });
    assert_eq!((rt.calls, rt.accesses), (1, 14));
    assert_eq!(
        rt.m.ram(p, 21).unwrap(),
        &[
            0xab, 0xab, 0, 10, 0, 0, 0xab, 0xab, 0x56, 0x22, 6, 0, 2, 0, 1, 0, 4, 0xd1, 0xfe, 0xff,
            0xab
        ]
    );
}
