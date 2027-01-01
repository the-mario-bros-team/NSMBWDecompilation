//! Application and transport devices have different strides and ownership.
//! The E1 logging and address pointers refer to interior application fields.
use super::super::{HID_DEV_POOL_803D4838, HID_DEV_POOL_STRIDE, SLOT_STRIDE, SLOT_TABLE};
use super::*;

#[derive(Clone, Copy)]
pub(in crate::runtime) struct BTAHHDeviceCB(u32);

impl BTAHHDeviceCB {
    pub(in crate::runtime) fn at(addr: usize) -> Self {
        Self(addr as u32)
    }
}

projected_fields! { BTAHHDeviceCB, hid_application, u32, read_u32, write_u32;
    descriptor, set_descriptor, layouts::BteHhDevCb::OFFSET_UNK_4, |_, d| &mut d.data;
}
projected_fields! { BTAHHDeviceCB, hid_application, u16, read_u16, write_u16;
    length, set_length, layouts::BteHhDevCb::OFFSET_UNK_0, |_, d| &mut d.length;
}
fields! { BTAHHDeviceCB, hid_application, u16, read_u16, write_u16;
    unk_e, set_unk_e, OFFSET_UNK_E, |d, _| &mut d.attributes;
    unk_10, set_unk_10, OFFSET_UNK_10, |_, d| &mut d.transaction;
}
fields! { BTAHHDeviceCB, hid_application, u8, read_u8, write_u8;
    unk_12, set_unk_12, OFFSET_UNK_12, |d, _| &mut d.index;
    unk_13, set_unk_13, OFFSET_UNK_13, |d, _| &mut d.subclass;
    unk_14, set_unk_14, OFFSET_UNK_14, |_, d| &mut d.unk_14;
    unk_15, set_unk_15, OFFSET_UNK_15, |d, _| &mut d.application;
    unk_16, set_unk_16, OFFSET_UNK_16, |d, _| &mut d.handle;
    unk_17, set_unk_17, OFFSET_UNK_17, |_, d| &mut d.unk_17;
    unk_18, set_unk_18, OFFSET_UNK_18, |d, _| &mut d.used;
    unk_19, set_unk_19, OFFSET_UNK_19, |d, _| &mut d.incoming;
    unk_1a, set_unk_1a, OFFSET_UNK_1A, |d, _| &mut d.opened;
    unk_1b, set_unk_1b, OFFSET_UNK_1B, |d, _| &mut d.mode;
    unk_1c, set_unk_1c, OFFSET_UNK_1C, |d, _| &mut d.state;
}

#[derive(Clone, Copy)]
pub(in crate::runtime) struct HidControl(u32);

pub(in crate::runtime) const HID: HidControl = HidControl(0x803d_1b58);

projected_fields! { HidControl, hid_control, u32, read_u32, write_u32;
    pending, set_pending, 0, |_, p| &mut p.device;
    callback, set_callback, 20, |c, _| &mut c.callback;
    buffer, set_buffer, 24, |_, p| &mut p.buffer;
}
projected_fields! { HidControl, hid_control, u8, read_u8, write_u8;
    count, set_count, 29, |c, _| &mut c.count;
    shutdown, set_shutdown, 30, |_, p| &mut p.shutdown;
}

impl HidControl {
    // E1 also accepts out-of-range handles. A write to entry 16, for
    // example, changes the high byte of the callback and invalidates it.
    pub(in crate::runtime) unsafe fn handle(self, index: usize) -> u8 {
        let addr = self.0.wrapping_add(4).wrapping_add(index as u32) as usize;
        #[cfg(feature = "guest-memory")]
        if index < 16 {
            return platform::access_guest_memory(addr, false, |m, a| {
                hid_control(m, self.0, platform::guest_epoch(), None, |c, _| {
                    &mut c.map[index]
                })
                .map_or_else(|| m.read_u8(a), Ok)
            });
        }
        platform::read_u8(addr)
    }

    pub(in crate::runtime) unsafe fn set_handle(self, index: usize, value: u8) {
        let addr = self.0.wrapping_add(4).wrapping_add(index as u32) as usize;
        #[cfg(feature = "guest-memory")]
        if index < 16 {
            return platform::access_guest_memory(addr, true, |m, a| {
                m.write_u8(a, value)?;
                hid_control(m, self.0, platform::guest_epoch(), Some(value), |c, _| {
                    &mut c.map[index]
                });
                Ok(())
            });
        }
        platform::write_u8(addr, value)
    }
}

#[derive(Clone, Copy)]
pub(in crate::runtime) struct BteHhDevCb(u32);

impl BteHhDevCb {
    pub(in crate::runtime) fn at(addr: usize) -> Self {
        Self(addr as u32)
    }

    pub(in crate::runtime) fn slot(index: usize) -> Self {
        Self::at(HID_DEV_POOL_803D4838.wrapping_add(index.wrapping_mul(HID_DEV_POOL_STRIDE)))
    }

    // The two byte stores to the reason word must stay separate. A reader
    // between them observes the old low byte through the new memory epoch.
    pub(in crate::runtime) unsafe fn set_unk_1a(self, value: u8) {
        layouts::BteHhDevCb::at(self.0 as usize).set_unk_1a(value)
    }

    pub(in crate::runtime) unsafe fn set_unk_1b(self, value: u8) {
        layouts::BteHhDevCb::at(self.0 as usize).set_unk_1b(value)
    }
}

fields! { BteHhDevCb, hid_transport, u8, read_u8, write_u8;
    in_use, set_in_use, OFFSET_IN_USE, |d| &mut d.used;
    peer_state, set_peer_state, OFFSET_PEER_STATE, |d| &mut d.connected;
    flag, set_flag, OFFSET_FLAG, |d| &mut d.flag;
    state, set_state, OFFSET_STATE, |d| &mut d.link.state;
    substate, set_substate, OFFSET_SUBSTATE, |d| &mut d.link.flags;
    setup_byte, set_setup_byte, OFFSET_SETUP_BYTE, |d| &mut d.link.control_id;
}
fields! { BteHhDevCb, hid_transport, u16, read_u16, write_u16;
    unk_8, set_unk_8, OFFSET_UNK_8, |d| &mut d.attributes;
    ctrl_cid, set_ctrl_cid, OFFSET_CTRL_CID, |d| &mut d.link.control;
    intr_cid, set_intr_cid, OFFSET_INTR_CID, |d| &mut d.link.interrupt;
    unk_18, set_unk_18, OFFSET_UNK_18, |d| &mut d.link.mtu;
    mtu, set_mtu, OFFSET_MTU, |d| &mut d.link.reason;
}

#[derive(Clone, Copy)]
pub(in crate::runtime) struct BteBtmAclConn(u32);

impl BteBtmAclConn {
    pub(in crate::runtime) fn at(addr: usize) -> Self {
        Self(addr as u32)
    }

    pub(in crate::runtime) fn slot(index: usize) -> Self {
        Self::at(SLOT_TABLE.wrapping_add(index.wrapping_mul(SLOT_STRIDE)))
    }
}

projected_fields! { BteBtmAclConn, acl_link, u16, read_u16, write_u16;
    clock, set_clock, layouts::GlbSlotTableAt803d1bac::OFFSET_UNK_6, |_, r| &mut r.clock;
}
fields! { BteBtmAclConn, acl_link, u16, read_u16, write_u16;
    id, set_id, OFFSET_ID, |l, _| &mut l.handle;
    link_policy, set_link_policy, OFFSET_LINK_POLICY, |l, _| &mut l.packets;
    zero_04, set_zero_04, OFFSET_ZERO_04, |l, _| &mut l.restore;
    unk_10a, set_unk_10a, OFFSET_UNK_10A, |_, r| &mut r.manufacturer;
    unk_10c, set_unk_10c, OFFSET_UNK_10C, |_, r| &mut r.subversion;
    remote_timeout, set_remote_timeout, OFFSET_REMOTE_TIMEOUT, |l, _| &mut l.timeout;
}
fields! { BteBtmAclConn, acl_link, u8, read_u8, write_u8;
    unk_118, set_unk_118, OFFSET_UNK_118, |_, r| &mut r.version;
    in_use, set_in_use, OFFSET_IN_USE, |l, _| &mut l.active;
    callback_byte, set_callback_byte, OFFSET_CALLBACK_BYTE, |l, _| &mut l.role;
    role_state, set_role_state, OFFSET_ROLE_STATE, |l, _| &mut l.switch_role;
}
