//! E1 L2CAP views use the physical slot's native fields during a loan.
//! Byte projections read the current word, including pointers and option
//! words. Synthetic descriptors keep the generated access boundaries.
use super::{layouts, platform};
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk::l2cap;

#[cfg(all(test, feature = "guest-memory"))]
mod tests;

macro_rules! view {
    ($name:ident, $access:ident; $(
        $ty:ident, $read:ident, $write:ident {
            $($get:ident, $set:ident, $offset:ident $(, $index:ident, $stride:ident, $limit:literal)? => $project:expr;)+
        }
    )+) => {
        #[derive(Clone, Copy)]
        pub(in crate::runtime::bt) struct $name(u32);

        impl $name {
            pub(in crate::runtime::bt) fn at(p:usize) -> Self {
                Self(p as u32)
            }
            $($(
                #[inline]
                pub(in crate::runtime::bt) unsafe fn $get(self $(,$index:usize)?) -> $ty {
                    let addr=self.0.wrapping_add(layouts::$name::$offset as u32);
                    $(
                        if $index >= $limit {
                            return layouts::$name::at(self.0 as usize).$get($index);
                        }
                        let addr=addr.wrapping_add(($index * layouts::$name::$stride) as u32);
                    )?
                    #[cfg(feature="guest-memory")]
                    {
                        platform::access_guest_memory(addr as usize,false,|m,a|{
                            match l2cap::$access(m,self.0,platform::guest_epoch(),false,$project) {
                                Some(v)=>Ok(v),
                                None=>m.$read(a),
                            }
                        })
                    }
                    #[cfg(not(feature="guest-memory"))]
                    platform::$read(addr as usize)
                }

                #[inline]
                pub(in crate::runtime::bt) unsafe fn $set(self,$($index:usize,)? value:$ty) {
                    let addr=self.0.wrapping_add(layouts::$name::$offset as u32);
                    $(
                        if $index >= $limit {
                            return layouts::$name::at(self.0 as usize).$set($index,value);
                        }
                        let addr=addr.wrapping_add(($index * layouts::$name::$stride) as u32);
                    )?
                    #[cfg(feature="guest-memory")]
                    platform::access_guest_memory(addr as usize,true,|m,a|{
                        m.$write(a,value)?;
                        l2cap::$access(m,self.0,platform::guest_epoch(),true,$project);
                        Ok(())
                    });
                    #[cfg(not(feature="guest-memory"))]
                    platform::$write(addr as usize,value);
                }
            )+)+
        }
    };
}

view! { BteL2cCcb, channel;
    u32, read_u32, write_u32 {
        config_a, set_config_a, OFFSET_CONFIG_A, index, STRIDE_CONFIG_A, 6 => |_, d| d.config_a[index];
        config_b, set_config_b, OFFSET_CONFIG_B, index, STRIDE_CONFIG_B, 6 => |_, d| d.config_b[index];
        unk_4, set_unk_4, OFFSET_UNK_4 => |c, _| c.state;
        ccb_next, set_ccb_next, OFFSET_CCB_NEXT => |c, _| c.next;
        unk_c, set_unk_c, OFFSET_UNK_C => |_, d| d.previous;
        ccb_owner, set_ccb_owner, OFFSET_CCB_OWNER => |c, _| c.owner;
        unk_28, set_unk_28, OFFSET_UNK_28 => |_, d| d.unk_28;
        unk_30, set_unk_30, OFFSET_UNK_30 => |c, _| c.service;
        unk_44, set_unk_44, OFFSET_UNK_44 => |_, d| d.config_a[1];
        unk_48, set_unk_48, OFFSET_UNK_48 => |_, d| d.config_a[2];
        unk_4c, set_unk_4c, OFFSET_UNK_4C => |_, d| d.config_a[3];
        unk_50, set_unk_50, OFFSET_UNK_50 => |_, d| d.config_a[4];
        unk_54, set_unk_54, OFFSET_UNK_54 => |_, d| d.config_a[5];
        unk_5c, set_unk_5c, OFFSET_UNK_5C => |_, d| d.config_b[1];
        unk_60, set_unk_60, OFFSET_UNK_60 => |_, d| d.config_b[2];
        unk_64, set_unk_64, OFFSET_UNK_64 => |_, d| d.config_b[3];
        unk_68, set_unk_68, OFFSET_UNK_68 => |_, d| d.config_b[4];
        unk_6c, set_unk_6c, OFFSET_UNK_6C => |_, d| d.config_b[5];
        pending, set_pending, OFFSET_PENDING => |_, d| d.pending;
    }
    u16, read_u16, write_u16 {
        local_cid, set_local_cid, OFFSET_LOCAL_CID => |c, _| c.local_cid;
        remote_cid, set_remote_cid, OFFSET_REMOTE_CID => |c, _| c.remote_cid;
        config_mtu, set_config_mtu, OFFSET_CONFIG_MTU => |c, _| c.mtu;
        remote_mtu, set_remote_mtu, OFFSET_REMOTE_MTU => |c, _| c.peer_mtu;
        config_flush, set_config_flush, OFFSET_CONFIG_FLUSH => |c, _| c.flush;
        pending_count, set_pending_count, OFFSET_PENDING_COUNT => |_, d| d.pending_count;
    }
    u8, read_u8, write_u8 {
        unk_8, set_unk_8, OFFSET_UNK_8 => |c, _| c.next.to_be_bytes()[0];
        unk_c_u8, set_unk_c_u8, OFFSET_UNK_C_U8 => |_, d| d.previous.to_be_bytes()[0];
        unk_10, set_unk_10, OFFSET_UNK_10 => |c, _| c.owner.to_be_bytes()[0];
        unk_0, set_unk_0, OFFSET_UNK_0 => |c, _| c.active;
        unk_9, set_unk_9, OFFSET_UNK_9 => |c, _| c.next.to_be_bytes()[1];
        unk_a, set_unk_a, OFFSET_UNK_A => |c, _| c.next.to_be_bytes()[2];
        unk_b, set_unk_b, OFFSET_UNK_B => |c, _| c.next.to_be_bytes()[3];
        unk_d, set_unk_d, OFFSET_UNK_D => |_, d| d.previous.to_be_bytes()[1];
        unk_e, set_unk_e, OFFSET_UNK_E => |_, d| d.previous.to_be_bytes()[2];
        unk_f, set_unk_f, OFFSET_UNK_F => |_, d| d.previous.to_be_bytes()[3];
        unk_11, set_unk_11, OFFSET_UNK_11 => |c, _| c.owner.to_be_bytes()[1];
        unk_12, set_unk_12, OFFSET_UNK_12 => |c, _| c.owner.to_be_bytes()[2];
        unk_13, set_unk_13, OFFSET_UNK_13 => |c, _| c.owner.to_be_bytes()[3];
        unk_34, set_unk_34, OFFSET_UNK_34 => |c, _| c.configured;
        unk_35, set_unk_35, OFFSET_UNK_35 => |c, _| c.local_id;
        ident2, set_ident2, OFFSET_IDENT2 => |c, _| c.remote_id;
        unk_37, set_unk_37, OFFSET_UNK_37 => |_, d| d.unk_37;
        unk_41, set_unk_41, OFFSET_UNK_41 => |_, d| d.config_a[0].to_be_bytes()[1];
        unk_59, set_unk_59, OFFSET_UNK_59 => |_, d| d.config_b[0].to_be_bytes()[1];
    }
}

view! { BteL2cLcb, link;
    u32, read_u32, write_u32 {
        unk_0, set_unk_0, OFFSET_UNK_0 => |_, d| d.unk_0;
        state, set_state, OFFSET_STATE => |l, _| l.state;
        head, set_head, OFFSET_HEAD => |l, _| l.first;
        tail, set_tail, OFFSET_TAIL => |_, d| d.tail;
        conn_self, set_conn_self, OFFSET_CONN_SELF => |_, d| d.conn_self;
        queue, set_queue, OFFSET_QUEUE => |_, d| d.queue;
        buffer, set_buffer, OFFSET_BUFFER => |l, _| l.received;
        config_cb, set_config_cb, OFFSET_CONFIG_CB => |_, d| d.config_cb;
    }
    u16, read_u16, write_u16 {
        handle, set_handle, OFFSET_HANDLE => |l, _| l.handle;
        conn_min_mtu, set_conn_min_mtu, OFFSET_CONN_MIN_MTU => |l, _| l.flush;
        window_ceiling, set_window_ceiling, OFFSET_WINDOW_CEILING => |l, _| l.quota;
        window, set_window, OFFSET_WINDOW => |l, _| l.remaining;
        load, set_load, OFFSET_LOAD => |l, _| l.outstanding;
        window_scaled, set_window_scaled, OFFSET_WINDOW_SCALED => |l, _| l.limit;
        window_low, set_window_low, OFFSET_WINDOW_LOW => |l, _| l.low;
        window_high, set_window_high, OFFSET_WINDOW_HIGH => |l, _| l.high;
        recv_pending, set_recv_pending, OFFSET_RECV_PENDING => |_, d| d.recv_pending;
        conn_timeout, set_conn_timeout, OFFSET_CONN_TIMEOUT => |_, d| d.conn_timeout;
    }
    u8, read_u8, write_u8 {
        unk_0_u8, set_unk_0_u8, OFFSET_UNK_0_U8 => |l, _| l.active;
        unk_4, set_unk_4, OFFSET_UNK_4 => |l, _| l.state.to_be_bytes()[0];
        unk_5, set_unk_5, OFFSET_UNK_5 => |l, _| l.state.to_be_bytes()[1];
        unk_6, set_unk_6, OFFSET_UNK_6 => |l, _| l.state.to_be_bytes()[2];
        unk_7, set_unk_7, OFFSET_UNK_7 => |l, _| l.state.to_be_bytes()[3];
        conn_mode, set_conn_mode, OFFSET_CONN_MODE => |l, _| l.role;
        conn_ident, set_conn_ident, OFFSET_CONN_IDENT => |l, _| l.id;
        window_flag, set_window_flag, OFFSET_WINDOW_FLAG => |_, d| d.window_flag;
        unk_41, set_unk_41, OFFSET_UNK_41 => |l, _| l.congested;
        priority, set_priority, OFFSET_PRIORITY => |_, d| d.priority;
    }
}

view! { BteL2cRcb, service;
    u32, read_u32, write_u32 {
        cb_connect_ind, set_cb_connect_ind, OFFSET_CB_CONNECT_IND => |s| s.api[0];
        cb_connect_cfm, set_cb_connect_cfm, OFFSET_CB_CONNECT_CFM => |s| s.api[1];
        cb_connect_pnd, set_cb_connect_pnd, OFFSET_CB_CONNECT_PND => |s| s.api[2];
        cb_config_ind, set_cb_config_ind, OFFSET_CB_CONFIG_IND => |s| s.api[3];
        cb_config_cfm, set_cb_config_cfm, OFFSET_CB_CONFIG_CFM => |s| s.api[4];
        cb_disconnect_ind, set_cb_disconnect_ind, OFFSET_CB_DISCONNECT_IND => |s| s.api[5];
        cb_disconnect_cfm, set_cb_disconnect_cfm, OFFSET_CB_DISCONNECT_CFM => |s| s.api[6];
        cb_connect_timeout, set_cb_connect_timeout, OFFSET_CB_CONNECT_TIMEOUT => |s| s.api[7];
        cb_data_ind, set_cb_data_ind, OFFSET_CB_DATA_IND => |s| s.api[8];
    }
    u16, read_u16, write_u16 {
        unk_2, set_unk_2, OFFSET_UNK_2 => |s| s.psm;
    }
    u8, read_u8, write_u8 {
        unk_0, set_unk_0, OFFSET_UNK_0 => |s| s.active;
    }
}

view! { BteL2capApplInfo, application;
    u32, read_u32, write_u32 {
        unk_0_u32, set_unk_0_u32, OFFSET_UNK_0_U32, index, STRIDE_UNK_0_U32, 10 => |api| api[index];
        unk_0, set_unk_0, OFFSET_UNK_0 => |api| api[0];
        unk_4, set_unk_4, OFFSET_UNK_4 => |api| api[1];
        unk_8, set_unk_8, OFFSET_UNK_8 => |api| api[2];
        unk_c, set_unk_c, OFFSET_UNK_C => |api| api[3];
        unk_10, set_unk_10, OFFSET_UNK_10 => |api| api[4];
        unk_14, set_unk_14, OFFSET_UNK_14 => |api| api[5];
        unk_18, set_unk_18, OFFSET_UNK_18 => |api| api[6];
        unk_1c, set_unk_1c, OFFSET_UNK_1C => |api| api[7];
        unk_20, set_unk_20, OFFSET_UNK_20 => |api| api[8];
        unk_24, set_unk_24, OFFSET_UNK_24 => |api| api[9];
    }
}
