//! Typed E1 packet views. The command and BT_HDR overlays refer to the
//! same SDK slot. Every scalar still goes through the platform so aliases,
//! faults, guest locals and per-access memory loans remain observable.
use super::{layouts, platform};
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk::bt_packet;

#[cfg(all(test, feature = "guest-memory"))]
mod tests;

trait Field: Sized {
    unsafe fn read(base: u32, offset: u32) -> Self;
    unsafe fn write(base: u32, offset: u32, value: Self);
}

macro_rules! scalar {
    ($ty:ident, $read:ident, $write:ident) => {
        impl Field for $ty {
            #[inline]
            unsafe fn read(base: u32, offset: u32) -> $ty {
                let addr = base.wrapping_add(offset) as usize;
                #[cfg(feature = "guest-memory")]
                {
                    platform::access_guest_memory(addr, false, |m, a| {
                        match bt_packet::field(m, base, offset, platform::guest_epoch(), None) {
                            Some(bytes) => Ok($ty::from_be_bytes(bytes)),
                            None => m.$read(a),
                        }
                    })
                }
                #[cfg(not(feature = "guest-memory"))]
                platform::$read(addr)
            }

            #[inline]
            unsafe fn write(base: u32, offset: u32, value: $ty) {
                let addr = base.wrapping_add(offset) as usize;
                #[cfg(feature = "guest-memory")]
                platform::access_guest_memory(addr, true, |m, a| {
                    m.$write(a, value)?;
                    bt_packet::field(
                        m,
                        base,
                        offset,
                        platform::guest_epoch(),
                        Some(value.to_be_bytes()),
                    );
                    Ok(())
                });
                #[cfg(not(feature = "guest-memory"))]
                platform::$write(addr, value);
            }
        }
    };
}

scalar!(u8, read_u8, write_u8);
scalar!(u16, read_u16, write_u16);
scalar!(u32, read_u32, write_u32);

macro_rules! packet_view {
    ($view:ident; $($ty:ident, $get:ident, $set:ident, $offset:ident $(, $index:ident, $stride:ident)?;)+) => {
        #[derive(Clone, Copy)]
        pub(in crate::runtime::bt) struct $view(u32);

        impl $view {
            pub(in crate::runtime::bt) fn at(base: usize) -> Self {
                Self(base as u32)
            }

            $(
                pub(in crate::runtime::bt) const $offset: usize = layouts::$view::$offset;

                #[inline]
                pub(in crate::runtime::bt) unsafe fn $get(self $(, $index: usize)?) -> $ty {
                    let offset = Self::$offset as u32;
                    $(let offset = offset.wrapping_add(($index as u32).wrapping_mul(layouts::$view::$stride as u32));)?
                    $ty::read(self.0, offset)
                }

                #[inline]
                pub(in crate::runtime::bt) unsafe fn $set(self, $($index: usize,)? value: $ty) {
                    let offset = Self::$offset as u32;
                    $(let offset = offset.wrapping_add(($index as u32).wrapping_mul(layouts::$view::$stride as u32));)?
                    $ty::write(self.0, offset, value)
                }
            )+
        }
    };
}

packet_view! { BteBtHdr;
    u16, unk_0_u16, set_unk_0_u16, OFFSET_UNK_0_U16;
    u16, unk_4_u16, set_unk_4_u16, OFFSET_UNK_4_U16;
    u8, unk_4_u8, set_unk_4_u8, OFFSET_UNK_4_U8;
    u8, unk_6_u8, set_unk_6_u8, OFFSET_UNK_6_U8;
    u8, unk_8_u8, set_unk_8_u8, OFFSET_UNK_8_U8;
    u8, unk_8_u8_u8_arr, set_unk_8_u8_u8_arr, OFFSET_UNK_8_U8_U8_ARR, index, STRIDE_UNK_8_U8_U8_ARR;
    u16, unk_a_u16, set_unk_a_u16, OFFSET_UNK_A_U16;
    u16, unk_c_u16, set_unk_c_u16, OFFSET_UNK_C_U16;
    u16, unk_12_u16, set_unk_12_u16, OFFSET_UNK_12_U16;
    u16, unk_14_u16, set_unk_14_u16, OFFSET_UNK_14_U16;
    u16, unk_16_u16, set_unk_16_u16, OFFSET_UNK_16_U16;
    u8, unk_18_u8, set_unk_18_u8, OFFSET_UNK_18_U8, index, STRIDE_UNK_18_U8;
    u16, unk_18_u16, set_unk_18_u16, OFFSET_UNK_18_U16;
    u16, unk_1a_u16, set_unk_1a_u16, OFFSET_UNK_1A_U16;
    u8, unk_1c_u8, set_unk_1c_u8, OFFSET_UNK_1C_U8;
    u8, unk_0, set_unk_0, OFFSET_UNK_0;
    u16, unk_2, set_unk_2, OFFSET_UNK_2;
    u32, unk_4, set_unk_4, OFFSET_UNK_4;
    u8, unk_5, set_unk_5, OFFSET_UNK_5;
    u16, unk_6, set_unk_6, OFFSET_UNK_6;
    u8, unk_7, set_unk_7, OFFSET_UNK_7;
    u32, unk_8, set_unk_8, OFFSET_UNK_8;
    u8, unk_9, set_unk_9, OFFSET_UNK_9;
    u8, unk_a, set_unk_a, OFFSET_UNK_A;
    u8, unk_b, set_unk_b, OFFSET_UNK_B;
    u8, unk_c, set_unk_c, OFFSET_UNK_C;
    u8, unk_d, set_unk_d, OFFSET_UNK_D;
    u8, unk_e, set_unk_e, OFFSET_UNK_E;
    u8, unk_f, set_unk_f, OFFSET_UNK_F;
    u8, unk_10, set_unk_10, OFFSET_UNK_10;
    u8, unk_11, set_unk_11, OFFSET_UNK_11;
    u8, unk_12, set_unk_12, OFFSET_UNK_12;
    u8, unk_13, set_unk_13, OFFSET_UNK_13;
    u8, unk_14, set_unk_14, OFFSET_UNK_14;
    u8, unk_15, set_unk_15, OFFSET_UNK_15;
    u8, unk_16, set_unk_16, OFFSET_UNK_16;
    u8, unk_17, set_unk_17, OFFSET_UNK_17;
    u8, unk_18, set_unk_18, OFFSET_UNK_18;
    u8, unk_19, set_unk_19, OFFSET_UNK_19;
    u8, unk_1a, set_unk_1a, OFFSET_UNK_1A;
    u8, unk_1b, set_unk_1b, OFFSET_UNK_1B;
    u16, unk_1c, set_unk_1c, OFFSET_UNK_1C;
    u8, unk_1d, set_unk_1d, OFFSET_UNK_1D;
}

packet_view! { BteHciCmd;
    u8, unk_b, set_unk_b, OFFSET_UNK_B, index, STRIDE_UNK_B;
    u8, unk_11_u8, set_unk_11_u8, OFFSET_UNK_11_U8, index, STRIDE_UNK_11_U8;
    u16, tag, set_tag, OFFSET_TAG;
    u16, zero, set_zero, OFFSET_ZERO;
    u8, opcode, set_opcode, OFFSET_OPCODE;
    u8, unk_9, set_unk_9, OFFSET_UNK_9;
    u8, param_len, set_param_len, OFFSET_PARAM_LEN;
    u8, params, set_params, OFFSET_PARAMS;
    u8, unk_c, set_unk_c, OFFSET_UNK_C;
    u8, unk_d, set_unk_d, OFFSET_UNK_D;
    u8, unk_e, set_unk_e, OFFSET_UNK_E;
    u8, unk_f, set_unk_f, OFFSET_UNK_F;
    u8, unk_10, set_unk_10, OFFSET_UNK_10;
    u8, unk_11, set_unk_11, OFFSET_UNK_11;
    u8, unk_12, set_unk_12, OFFSET_UNK_12;
    u8, unk_13, set_unk_13, OFFSET_UNK_13;
    u8, unk_14, set_unk_14, OFFSET_UNK_14;
    u8, unk_15, set_unk_15, OFFSET_UNK_15;
    u8, unk_16, set_unk_16, OFFSET_UNK_16;
    u8, unk_17, set_unk_17, OFFSET_UNK_17;
    u8, unk_18, set_unk_18, OFFSET_UNK_18;
    u8, unk_19, set_unk_19, OFFSET_UNK_19;
    u8, unk_1a, set_unk_1a, OFFSET_UNK_1A;
    u8, unk_1b, set_unk_1b, OFFSET_UNK_1B;
    u8, unk_1c, set_unk_1c, OFFSET_UNK_1C;
    u8, unk_1d, set_unk_1d, OFFSET_UNK_1D;
    u8, unk_1e, set_unk_1e, OFFSET_UNK_1E;
    u8, unk_1f, set_unk_1f, OFFSET_UNK_1F;
}

impl BteHciCmd {
    // E1 writes the length as a halfword but sends only the low byte.
    pub(in crate::runtime::bt) fn preamble(op: u16, length: u16) -> (u16, u16, [u8; 3]) {
        #[cfg(feature = "guest-memory")]
        {
            bt_packet::preamble(op, length)
        }
        #[cfg(not(feature = "guest-memory"))]
        {
            let [lo, hi] = op.to_le_bytes();
            (length.wrapping_add(3), 0, [lo, hi, length as u8])
        }
    }

    pub(in crate::runtime::bt) unsafe fn begin(self, op: u16, length: u16) {
        let (total, offset, [lo, hi, count]) = Self::preamble(op, length);
        self.set_tag(total);
        self.set_zero(offset);
        self.set_opcode(lo);
        self.set_unk_9(hi);
        self.set_param_len(count);
    }

    // Keep the packet base even if E1 has advanced its wire cursor. Read
    // the offset once at the caller, then sample the opcode in two loans.
    pub(in crate::runtime::bt) unsafe fn wire_opcode(self, offset: u16) -> u32 {
        let at = u32::from(offset) + Self::OFFSET_OPCODE as u32;
        let bytes = [u8::read(self.0, at), u8::read(self.0, at + 1)];
        #[cfg(feature = "guest-memory")]
        let opcode = bt_packet::opcode(bytes);
        #[cfg(not(feature = "guest-memory"))]
        let opcode = u16::from_le_bytes(bytes);
        u32::from(opcode)
    }
}
