//! Runtime views of the SDK's native Bluetooth records. The platform still
//! charges each scalar access. A callback, a new memory loan or any other
//! store ends reuse of the previous fields. Short records and ordinary
//! non-SDK runs keep the original scalar behavior.
use crate::{game::layouts, platform};
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk::{
    acl_link,
    btm::{peer, service},
    hid_application, hid_control, hid_transport,
};

#[cfg(all(test, feature = "guest-memory"))]
mod hid_tests;
#[cfg(all(test, feature = "guest-memory"))]
mod tests;

#[derive(Clone, Copy)]
pub(super) struct BteBtmDevRec(u32);

#[derive(Clone, Copy)]
pub(super) struct BteBtmSecServRec(u32);

// Use generated offsets for the E1 mirror. Each projection names the
// corresponding host field for both the getter and the setter.
macro_rules! fields {
    ($view:ident, $access:ident, $ty:ty, $read:ident, $write:ident;
        $($get:ident, $set:ident, $offset:ident, $project:expr;)+) => {
        projected_fields! { $view, $access, $ty, $read, $write;
            $($get, $set, layouts::$view::$offset, $project;)+
        }
    }
}

macro_rules! projected_fields {
    ($view:ident, $access:ident, $ty:ty, $read:ident, $write:ident;
        $($get:ident, $set:ident, $offset:expr, $project:expr;)+) => {
        impl $view {
            $(
                #[inline]
                pub(in crate::runtime) unsafe fn $get(self) -> $ty {
                    let addr = self.0.wrapping_add($offset as u32);
                    #[cfg(feature = "guest-memory")]
                    {
                        platform::access_guest_memory(addr as usize, false, |m, a| {
                            match $access(m, self.0, platform::guest_epoch(), None, $project) {
                                Some(value) => Ok(value),
                                None => m.$read(a),
                            }
                        })
                    }
                    #[cfg(not(feature = "guest-memory"))]
                    platform::$read(addr as usize)
                }

                #[inline]
                pub(in crate::runtime) unsafe fn $set(self, value: $ty) {
                    let addr = self.0.wrapping_add($offset as u32);
                    #[cfg(feature = "guest-memory")]
                    platform::access_guest_memory(addr as usize, true, |m, a| {
                        m.$write(a, value)?;
                        $access(m, self.0, platform::guest_epoch(), Some(value), $project);
                        Ok(())
                    });
                    #[cfg(not(feature = "guest-memory"))]
                    platform::$write(addr as usize, value);
                }
            )+
        }
    }
}

mod hid;
mod l2cap;
mod packet;
pub(in crate::runtime) use hid::{BTAHHDeviceCB, BteBtmAclConn, BteHhDevCb, HID};
pub(super) use l2cap::{BteL2cCcb, BteL2cLcb, BteL2cRcb, BteL2capApplInfo};
pub(super) use packet::{BteBtHdr, BteHciCmd};

impl BteBtmDevRec {
    pub(super) fn at(addr: usize) -> Self {
        Self(addr as u32)
    }

    pub(super) unsafe fn dev_link_ctx_a(self, index: usize) -> u32 {
        match index {
            0 => self.unk_10(),
            4 => self.unk_14(),
            // The original index is a byte displacement and can extend
            // beyond the two words. Preserve that effective address.
            _ => layouts::BteBtmDevRec::at(self.0 as usize).dev_link_ctx_a(index),
        }
    }
}

fields! { BteBtmDevRec, peer, u32, read_u32, write_u32;
    unk_0, set_unk_0, OFFSET_UNK_0, |p, _| &mut p.service;
    unk_4, set_unk_4, OFFSET_UNK_4, |p, _| &mut p.callback;
    unk_8, set_unk_8, OFFSET_UNK_8, |p, _| &mut p.context;
    dev_id, set_dev_id, OFFSET_DEV_ID, |p, _| &mut p.timestamp;
    unk_10, set_unk_10, OFFSET_UNK_10, |p, _| &mut p.trusted[0];
    unk_14, set_unk_14, OFFSET_UNK_14, |p, _| &mut p.trusted[1];
}

fields! { BteBtmDevRec, peer, u16, read_u16, write_u16;
    dev_handle, set_dev_handle, OFFSET_DEV_HANDLE, |p, _| &mut p.handle;
    unk_1a, set_unk_1a, OFFSET_UNK_1A, |p, _| &mut p.clock;
}

fields! { BteBtmDevRec, peer, u8, read_u8, write_u8;
    unk_23, set_unk_23, OFFSET_UNK_23, |_, d| &mut d.class[1];
    unk_24, set_unk_24, OFFSET_UNK_24, |_, d| &mut d.class[2];
    dev_flags, set_dev_flags, OFFSET_DEV_FLAGS, |p, _| &mut p.flags;
    sec_state, set_sec_state, OFFSET_SEC_STATE, |p, _| &mut p.state;
    dev_origin, set_dev_origin, OFFSET_DEV_ORIGIN, |p, _| &mut p.origin;
    dev_sec_flags, set_dev_sec_flags, OFFSET_DEV_SEC_FLAGS, |p, _| &mut p.required;
    dev_pending, set_dev_pending, OFFSET_DEV_PENDING, |p, _| &mut p.key_pending;
    dev_key_type, set_dev_key_type, OFFSET_DEV_KEY_TYPE, |_, d| &mut d.key_type;
    unk_84, set_unk_84, OFFSET_UNK_84, |p, _| &mut p.unk_84;
    dev_auth_mark, set_dev_auth_mark, OFFSET_DEV_AUTH_MARK, |p, _| &mut p.unk_85;
}

impl BteBtmSecServRec {
    pub(super) fn at(addr: usize) -> Self {
        Self(addr as u32)
    }
}

fields! { BteBtmSecServRec, service, u32, read_u32, write_u32;
    unk_0, set_unk_0, OFFSET_UNK_0, |s| &mut s.protocol;
    unk_4, set_unk_4, OFFSET_UNK_4, |s| &mut s.outgoing;
    unk_8, set_unk_8, OFFSET_UNK_8, |s| &mut s.incoming;
}

fields! { BteBtmSecServRec, service, u16, read_u16, write_u16;
    sec_svc_psm, set_sec_svc_psm, OFFSET_SEC_SVC_PSM, |s| &mut s.port;
}

fields! { BteBtmSecServRec, service, u8, read_u8, write_u8;
    sec_svc_flags, set_sec_svc_flags, OFFSET_SEC_SVC_FLAGS, |s| &mut s.flags;
    sec_svc_role, set_sec_svc_role, OFFSET_SEC_SVC_ROLE, |s| &mut s.id;
}
