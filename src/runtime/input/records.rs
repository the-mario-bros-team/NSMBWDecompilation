//! E1 WPAD and KPAD controller state. The generated layouts define the
//! wire offsets. Native SDK sessions keep typed records between calls,
//! while each load or store still crosses the platform at its original
//! width and position relative to callbacks and interrupt changes.
use crate::game::layouts;
#[cfg(feature = "guest-memory")]
use crate::platform;
#[cfg(feature = "guest-memory")]
use hle_os::direct_sdk::{self, WpadInput, WpadPending};
#[cfg(feature = "guest-memory")]
use native::Scalar;

#[cfg(feature = "guest-memory")]
mod native;
#[cfg(all(test, feature = "guest-memory"))]
#[macro_use]
mod tests;

#[cfg(feature = "guest-memory")]
macro_rules! field_type {
    ($ty:ty) => {
        $ty
    };
    ($ty:ty, $count:literal) => {
        [$ty; $count]
    };
}

#[cfg(feature = "guest-memory")]
macro_rules! decode {
    ($ty:ty, $bytes:ident, $at:expr) => {{
        let start = $at;
        let end = start + core::mem::size_of::<$ty>();
        <$ty>::from_be_bytes($bytes[start..end].try_into().unwrap())
    }};
    ($ty:ty, $bytes:ident, $at:expr, $stride:expr) => {
        core::array::from_fn(|i| decode!($ty, $bytes, $at + i * $stride))
    };
}

// Keep one declaration per field. The same mapping controls decoding,
// projection, scalar fallback and the exhaustive layout tests.
macro_rules! record {
    ($view:ident, $host:ident, $size:literal, $overlaps:literal;
     $($get:ident, $set:ident: $ty:ty = $off:ident $([$i:ident, $count:literal, $stride:ident])?;)+) => {
        #[derive(Clone, Copy)]
        pub(in crate::runtime) struct $view(u32);

        #[cfg(feature = "guest-memory")]
        struct $host {
            $( $get: field_type!($ty $(, $count)?), )+
        }

        #[cfg(feature = "guest-memory")]
        impl native::Record for $host {
            const SIZE: usize = $size;
            const OVERLAPS: bool = $overlaps;
            fn decode(bytes: &[u8]) -> Self {
                Self {
                    $( $get: decode!($ty, bytes, layouts::$view::$off $(, layouts::$view::$stride)?), )+
                }
            }
        }

        impl $view {
            pub(in crate::runtime) fn at(addr: usize) -> Self {
                Self(addr as u32)
            }
            $(
                #[inline]
                pub(in crate::runtime) unsafe fn $get(self $(, $i: usize)?) -> $ty {
                    #[cfg(feature = "guest-memory")]
                    {
                        $(if $i >= $count {
                            return layouts::$view::at(self.0 as usize).$get($i);
                        })?
                        native::field(self.0, layouts::$view::$off $(+ $i * layouts::$view::$stride)?,
                            None, |r: &mut $host| &mut r.$get $([$i])?)
                    }
                    #[cfg(not(feature = "guest-memory"))]
                    layouts::$view::at(self.0 as usize).$get($($i)?)
                }
                #[inline]
                pub(in crate::runtime) unsafe fn $set(self, $($i: usize,)? value: $ty) {
                    #[cfg(feature = "guest-memory")]
                    {
                        $(if $i >= $count {
                            return layouts::$view::at(self.0 as usize).$set($i, value);
                        })?
                        native::field(self.0, layouts::$view::$off $(+ $i * layouts::$view::$stride)?,
                            Some(value), |r: &mut $host| &mut r.$get $([$i])?);
                    }
                    #[cfg(not(feature = "guest-memory"))]
                    layouts::$view::at(self.0 as usize).$set($($i,)? value);
                }
            )+
            #[cfg(all(test, feature = "guest-memory"))]
            unsafe fn check(self) {
                let raw = layouts::$view::at(self.0 as usize);
                $(check_field!(self, raw, $get, $set, $ty $(, $count)?);)+
            }
        }
    }
}

macro_rules! offsets {
    ($view:ident; $($off:ident),+ $(,)?) => {
        impl $view {
            $(pub(in crate::runtime) const $off: usize = layouts::$view::$off;)+
        }
    }
}

// HID and the runtime share the same input and pending request slots.
// Reconcile on every access since direct SDK callers can change these
// records independently of a runtime memory loan.
macro_rules! shared {
    ($host:ident, $check:ident;
     $($get:ident, $set:ident: $ty:ty = $off:ident, $project:expr;)+) => {
        impl WPADControlBlock {
            $(
                pub(in crate::runtime) unsafe fn $get(self) -> $ty {
                    #[cfg(feature = "guest-memory")]
                    {
                        let a = self.0.wrapping_add(layouts::WPADControlBlock::$off as u32);
                        platform::access_guest_memory(a as usize, false, |m, addr| {
                            match $host::observe(m, self.0) {
                                Some(state) => Ok(($project)(state) as $ty),
                                None => <$ty>::read(m, addr),
                            }
                        })
                    }
                    #[cfg(not(feature = "guest-memory"))]
                    layouts::WPADControlBlock::at(self.0 as usize).$get()
                }
                pub(in crate::runtime) unsafe fn $set(self, value: $ty) {
                    #[cfg(feature = "guest-memory")]
                    {
                        let a = self.0.wrapping_add(layouts::WPADControlBlock::$off as u32);
                        platform::access_guest_memory(a as usize, true, |m, addr| {
                            value.write(m, addr)?;
                            $host::observe(m, self.0);
                            Ok(())
                        });
                    }
                    #[cfg(not(feature = "guest-memory"))]
                    layouts::WPADControlBlock::at(self.0 as usize).$set(value);
                }
            )+
            #[cfg(all(test, feature = "guest-memory"))]
            unsafe fn $check(self) {
                let raw = layouts::WPADControlBlock::at(self.0 as usize);
                $(check_field!(self, raw, $get, $set, $ty);)+
            }
        }
    }
}

record! { WPADControlBlock, Control, 0x9ac, true;
    unk_38, set_unk_38: u32 = OFFSET_UNK_38;
    unk_3c, set_unk_3c: u32 = OFFSET_UNK_3C;
    unk_69, set_unk_69: u8 = OFFSET_UNK_69;
    unk_c9, set_unk_c9: u8 = OFFSET_UNK_C9;
    unk_129, set_unk_129: u8 = OFFSET_UNK_129;
    unk_838, set_unk_838: u32 = OFFSET_UNK_838;
    unk_83c, set_unk_83c: u32 = OFFSET_UNK_83C;
    unk_840, set_unk_840: u32 = OFFSET_UNK_840;
    unk_844, set_unk_844: u32 = OFFSET_UNK_844;
    unk_848, set_unk_848: u32 = OFFSET_UNK_848;
    unk_84c, set_unk_84c: u8 = OFFSET_UNK_84C;
    unk_84d, set_unk_84d: u8 = OFFSET_UNK_84D;
    unk_84e, set_unk_84e: u8 = OFFSET_UNK_84E;
    arr_854, set_arr_854: u16 = OFFSET_ARR_854[i, 4, STRIDE_ARR_854];
    arr_856, set_arr_856: u16 = OFFSET_ARR_856[i, 4, STRIDE_ARR_856];
    arr_858, set_arr_858: u16 = OFFSET_ARR_858[i, 4, STRIDE_ARR_858];
    arr_85a, set_arr_85a: u8 = OFFSET_ARR_85A[i, 4, STRIDE_ARR_85A];
    unk_874, set_unk_874: i16 = OFFSET_UNK_874;
    arr_874, set_arr_874: u16 = OFFSET_ARR_874[i, 3, STRIDE_ARR_874];
    unk_876, set_unk_876: i16 = OFFSET_UNK_876;
    unk_878, set_unk_878: i16 = OFFSET_UNK_878;
    unk_87a, set_unk_87a: i16 = OFFSET_UNK_87A;
    arr_87a, set_arr_87a: u16 = OFFSET_ARR_87A[i, 3, STRIDE_ARR_87A];
    unk_87c, set_unk_87c: i16 = OFFSET_UNK_87C;
    unk_87e, set_unk_87e: i16 = OFFSET_UNK_87E;
    unk_880, set_unk_880: u8 = OFFSET_UNK_880;
    unk_881, set_unk_881: u8 = OFFSET_UNK_881;
    unk_882, set_unk_882: i16 = OFFSET_UNK_882;
    unk_884, set_unk_884: i16 = OFFSET_UNK_884;
    unk_886, set_unk_886: i16 = OFFSET_UNK_886;
    unk_888, set_unk_888: i16 = OFFSET_UNK_888;
    unk_88a, set_unk_88a: i16 = OFFSET_UNK_88A;
    unk_88c, set_unk_88c: i16 = OFFSET_UNK_88C;
    unk_88e, set_unk_88e: i16 = OFFSET_UNK_88E;
    unk_890, set_unk_890: i16 = OFFSET_UNK_890;
    unk_892, set_unk_892: i16 = OFFSET_UNK_892;
    unk_894, set_unk_894: i16 = OFFSET_UNK_894;
    unk_896, set_unk_896: i16 = OFFSET_UNK_896;
    unk_898, set_unk_898: i16 = OFFSET_UNK_898;
    unk_89a, set_unk_89a: u8 = OFFSET_UNK_89A;
    unk_89b, set_unk_89b: u8 = OFFSET_UNK_89B;
    extension_callback, set_extension_callback: u32 = OFFSET_EXTENSION_CALLBACK;
    connect_callback, set_connect_callback: u32 = OFFSET_CONNECT_CALLBACK;
    sampling_callback, set_sampling_callback: u32 = OFFSET_SAMPLING_CALLBACK;
    unk_8ac, set_unk_8ac: u32 = OFFSET_UNK_8AC;
    unk_8b0, set_unk_8b0: u32 = OFFSET_UNK_8B0;
    unk_8b4, set_unk_8b4: u32 = OFFSET_UNK_8B4;
    data_format, set_data_format: u32 = OFFSET_DATA_FORMAT;
    unk_8bc, set_unk_8bc: i32 = OFFSET_UNK_8BC;
    unk_8c1, set_unk_8c1: u8 = OFFSET_UNK_8C1;
    unk_8c2, set_unk_8c2: u8 = OFFSET_UNK_8C2;
    unk_8c3, set_unk_8c3: i8 = OFFSET_UNK_8C3;
    unk_8c4, set_unk_8c4: u32 = OFFSET_UNK_8C4;
    unk_8c9, set_unk_8c9: u8 = OFFSET_UNK_8C9;
    unk_8ca, set_unk_8ca: u8 = OFFSET_UNK_8CA;
    unk_8cb, set_unk_8cb: u8 = OFFSET_UNK_8CB;
    unk_8cc, set_unk_8cc: u8 = OFFSET_UNK_8CC;
    unk_8cf, set_unk_8cf: u8 = OFFSET_UNK_8CF;
    unk_8d0, set_unk_8d0: u32 = OFFSET_UNK_8D0;
    unk_8d4, set_unk_8d4: u32 = OFFSET_UNK_8D4;
    unk_8d8, set_unk_8d8: u32 = OFFSET_UNK_8D8;
    unk_8dc, set_unk_8dc: u32 = OFFSET_UNK_8DC;
    unk_8e0, set_unk_8e0: u32 = OFFSET_UNK_8E0;
    unk_8f0, set_unk_8f0: u32 = OFFSET_UNK_8F0;
    unk_8f4, set_unk_8f4: u32 = OFFSET_UNK_8F4;
    unk_8f8, set_unk_8f8: u16 = OFFSET_UNK_8F8;
    unk_8fa, set_unk_8fa: u16 = OFFSET_UNK_8FA;
    unk_8fc, set_unk_8fc: u16 = OFFSET_UNK_8FC;
    unk_902, set_unk_902: u16 = OFFSET_UNK_902;
    unk_911, set_unk_911: u8 = OFFSET_UNK_911;
    unk_982, set_unk_982: u8 = OFFSET_UNK_982;
    unk_986, set_unk_986: u8 = OFFSET_UNK_986;
    unk_988, set_unk_988: u32 = OFFSET_UNK_988;
    unk_98c, set_unk_98c: u8 = OFFSET_UNK_98C;
    unk_98d, set_unk_98d: u8 = OFFSET_UNK_98D;
    unk_98e, set_unk_98e: u8 = OFFSET_UNK_98E;
    unk_98f, set_unk_98f: u8 = OFFSET_UNK_98F;
    unk_990, set_unk_990: u8 = OFFSET_UNK_990;
    unk_991, set_unk_991: u8 = OFFSET_UNK_991;
    unk_992, set_unk_992: u16 = OFFSET_UNK_992;
    unk_994, set_unk_994: u8 = OFFSET_UNK_994;
    unk_998, set_unk_998: u32 = OFFSET_UNK_998;
    unk_99c, set_unk_99c: u32 = OFFSET_UNK_99C;
    unk_9a0, set_unk_9a0: u16 = OFFSET_UNK_9A0;
    unk_9a4, set_unk_9a4: u32 = OFFSET_UNK_9A4;
    unk_9a8, set_unk_9a8: u32 = OFFSET_UNK_9A8;
}

offsets! { WPADControlBlock;
    OFFSET_GAME_INFO,
    OFFSET_UNK_160,
    OFFSET_UNK_5EC,
    OFFSET_UNK_838,
    OFFSET_UNK_848,
    OFFSET_UNK_84F,
    OFFSET_UNK_850,
    OFFSET_UNK_854,
    OFFSET_UNK_882,
    OFFSET_UNK_884,
    OFFSET_UNK_886,
    OFFSET_UNK_888,
    OFFSET_UNK_88A,
    OFFSET_UNK_88C,
    OFFSET_UNK_88E,
    OFFSET_UNK_890,
    OFFSET_UNK_892,
    OFFSET_UNK_894,
    OFFSET_UNK_896,
    OFFSET_UNK_898,
    OFFSET_UNK_89A,
    OFFSET_UNK_89B,
    OFFSET_UNK_89C,
    OFFSET_UNK_914,
    OFFSET_UNK_91E,
    OFFSET_UNK_924,
    OFFSET_UNK_92C,
    OFFSET_UNK_978,
    OFFSET_UNK_980,
    OFFSET_UNK_990,
}

record! { KPADChannel, Channel, 0x575, false;
    unk_4, set_unk_4: u32 = OFFSET_UNK_4;
    unk_8, set_unk_8: u32 = OFFSET_UNK_8;
    unk_c, set_unk_c: f32 = OFFSET_UNK_C;
    unk_10, set_unk_10: f32 = OFFSET_UNK_10;
    unk_14, set_unk_14: f32 = OFFSET_UNK_14;
    unk_18, set_unk_18: f32 = OFFSET_UNK_18;
    unk_1c, set_unk_1c: f32 = OFFSET_UNK_1C;
    unk_20, set_unk_20: f32 = OFFSET_UNK_20;
    unk_24, set_unk_24: f32 = OFFSET_UNK_24;
    unk_28, set_unk_28: f32 = OFFSET_UNK_28;
    unk_2c, set_unk_2c: f32 = OFFSET_UNK_2C;
    unk_30, set_unk_30: f32 = OFFSET_UNK_30;
    unk_34, set_unk_34: f32 = OFFSET_UNK_34;
    unk_38, set_unk_38: f32 = OFFSET_UNK_38;
    unk_3c, set_unk_3c: f32 = OFFSET_UNK_3C;
    unk_40, set_unk_40: f32 = OFFSET_UNK_40;
    unk_44, set_unk_44: f32 = OFFSET_UNK_44;
    unk_48, set_unk_48: f32 = OFFSET_UNK_48;
    unk_4c, set_unk_4c: f32 = OFFSET_UNK_4C;
    unk_50, set_unk_50: f32 = OFFSET_UNK_50;
    unk_54, set_unk_54: f32 = OFFSET_UNK_54;
    unk_58, set_unk_58: f32 = OFFSET_UNK_58;
    unk_5c, set_unk_5c: u8 = OFFSET_UNK_5C;
    unk_5d, set_unk_5d: u8 = OFFSET_UNK_5D;
    unk_5e, set_unk_5e: i8 = OFFSET_UNK_5E;
    unk_5f, set_unk_5f: u8 = OFFSET_UNK_5F;
    unk_60, set_unk_60: u32 = OFFSET_UNK_60;
    unk_64, set_unk_64: i32 = OFFSET_UNK_64;
    unk_68, set_unk_68: f32 = OFFSET_UNK_68;
    unk_6c, set_unk_6c: f32 = OFFSET_UNK_6C;
    unk_70, set_unk_70: f32 = OFFSET_UNK_70;
    unk_74, set_unk_74: f32 = OFFSET_UNK_74;
    unk_78, set_unk_78: f32 = OFFSET_UNK_78;
    unk_7c, set_unk_7c: f32 = OFFSET_UNK_7C;
    unk_80, set_unk_80: f32 = OFFSET_UNK_80;
    unk_a8, set_unk_a8: i32 = OFFSET_UNK_A8;
    unk_ac, set_unk_ac: u32 = OFFSET_UNK_AC;
    unk_b0, set_unk_b0: f32 = OFFSET_UNK_B0;
    unk_b4, set_unk_b4: f32 = OFFSET_UNK_B4;
    unk_b8, set_unk_b8: f32 = OFFSET_UNK_B8;
    unk_bc, set_unk_bc: f32 = OFFSET_UNK_BC;
    unk_c0, set_unk_c0: f32 = OFFSET_UNK_C0;
    unk_c4, set_unk_c4: f32 = OFFSET_UNK_C4;
    unk_c8, set_unk_c8: f32 = OFFSET_UNK_C8;
    unk_cc, set_unk_cc: f32 = OFFSET_UNK_CC;
    unk_d0, set_unk_d0: f32 = OFFSET_UNK_D0;
    unk_d4, set_unk_d4: f32 = OFFSET_UNK_D4;
    unk_d8, set_unk_d8: f32 = OFFSET_UNK_D8;
    unk_dc, set_unk_dc: f32 = OFFSET_UNK_DC;
    unk_e0, set_unk_e0: f32 = OFFSET_UNK_E0;
    unk_e4, set_unk_e4: f32 = OFFSET_UNK_E4;
    unk_e8, set_unk_e8: f32 = OFFSET_UNK_E8;
    unk_ec, set_unk_ec: f32 = OFFSET_UNK_EC;
    unk_120, set_unk_120: f32 = OFFSET_UNK_120;
    unk_124, set_unk_124: f32 = OFFSET_UNK_124;
    unk_12c, set_unk_12c: f32 = OFFSET_UNK_12C;
    unk_130, set_unk_130: f32 = OFFSET_UNK_130;
    unk_138, set_unk_138: i16 = OFFSET_UNK_138;
    unk_13a, set_unk_13a: u8 = OFFSET_UNK_13A;
    unk_13b, set_unk_13b: u8 = OFFSET_UNK_13B;
    arr_165, set_arr_165: u8 = OFFSET_ARR_165[i, 16, STRIDE_ARR_165];
    unk_4bc, set_unk_4bc: u32 = OFFSET_UNK_4BC;
    unk_4c0, set_unk_4c0: i32 = OFFSET_UNK_4C0;
    unk_4c4, set_unk_4c4: f32 = OFFSET_UNK_4C4;
    unk_4c8, set_unk_4c8: f32 = OFFSET_UNK_4C8;
    unk_4cc, set_unk_4cc: f32 = OFFSET_UNK_4CC;
    unk_4d0, set_unk_4d0: f32 = OFFSET_UNK_4D0;
    unk_4d4, set_unk_4d4: f32 = OFFSET_UNK_4D4;
    unk_4d8, set_unk_4d8: f32 = OFFSET_UNK_4D8;
    unk_4dc, set_unk_4dc: f32 = OFFSET_UNK_4DC;
    unk_4e0, set_unk_4e0: f32 = OFFSET_UNK_4E0;
    unk_4e4, set_unk_4e4: f32 = OFFSET_UNK_4E4;
    unk_4e8, set_unk_4e8: f32 = OFFSET_UNK_4E8;
    unk_4ec, set_unk_4ec: f32 = OFFSET_UNK_4EC;
    unk_4f0, set_unk_4f0: f32 = OFFSET_UNK_4F0;
    unk_4f4, set_unk_4f4: f32 = OFFSET_UNK_4F4;
    unk_4f8, set_unk_4f8: f32 = OFFSET_UNK_4F8;
    unk_4fc, set_unk_4fc: u16 = OFFSET_UNK_4FC;
    unk_4fe, set_unk_4fe: u8 = OFFSET_UNK_4FE;
    unk_4ff, set_unk_4ff: u8 = OFFSET_UNK_4FF;
    unk_500, set_unk_500: u16 = OFFSET_UNK_500;
    unk_502, set_unk_502: u16 = OFFSET_UNK_502;
    unk_504, set_unk_504: u16 = OFFSET_UNK_504;
    unk_506, set_unk_506: u16 = OFFSET_UNK_506;
    unk_508, set_unk_508: u16 = OFFSET_UNK_508;
    unk_50a, set_unk_50a: u16 = OFFSET_UNK_50A;
    unk_50c, set_unk_50c: u32 = OFFSET_UNK_50C;
    unk_510, set_unk_510: f32 = OFFSET_UNK_510;
    unk_514, set_unk_514: f32 = OFFSET_UNK_514;
    unk_518, set_unk_518: f32 = OFFSET_UNK_518;
    unk_51c, set_unk_51c: f32 = OFFSET_UNK_51C;
    unk_520, set_unk_520: f32 = OFFSET_UNK_520;
    unk_524, set_unk_524: f32 = OFFSET_UNK_524;
    unk_528, set_unk_528: f32 = OFFSET_UNK_528;
    unk_52c, set_unk_52c: f32 = OFFSET_UNK_52C;
    unk_530, set_unk_530: f32 = OFFSET_UNK_530;
    unk_534, set_unk_534: f32 = OFFSET_UNK_534;
    unk_538, set_unk_538: f32 = OFFSET_UNK_538;
    unk_53c, set_unk_53c: f32 = OFFSET_UNK_53C;
    unk_540, set_unk_540: f32 = OFFSET_UNK_540;
    unk_544, set_unk_544: f32 = OFFSET_UNK_544;
    unk_548, set_unk_548: f32 = OFFSET_UNK_548;
    unk_54c, set_unk_54c: u32 = OFFSET_UNK_54C;
    unk_550, set_unk_550: u32 = OFFSET_UNK_550;
    unk_554, set_unk_554: u8 = OFFSET_UNK_554;
    unk_555, set_unk_555: u8 = OFFSET_UNK_555;
    unk_556, set_unk_556: u8 = OFFSET_UNK_556;
    unk_557, set_unk_557: u8 = OFFSET_UNK_557;
    unk_558, set_unk_558: u8 = OFFSET_UNK_558;
    unk_55a, set_unk_55a: u8 = OFFSET_UNK_55A;
    unk_55b, set_unk_55b: u8 = OFFSET_UNK_55B;
    unk_55d, set_unk_55d: u8 = OFFSET_UNK_55D;
    unk_55e, set_unk_55e: u8 = OFFSET_UNK_55E;
    unk_55f, set_unk_55f: u8 = OFFSET_UNK_55F;
    unk_560, set_unk_560: i32 = OFFSET_UNK_560;
    unk_564, set_unk_564: i32 = OFFSET_UNK_564;
    unk_568, set_unk_568: i32 = OFFSET_UNK_568;
    unk_56c, set_unk_56c: u32 = OFFSET_UNK_56C;
    unk_574, set_unk_574: u8 = OFFSET_UNK_574;
}

offsets! { KPADChannel;
    OFFSET_UNK_10,
    OFFSET_UNK_120,
    OFFSET_UNK_124,
    OFFSET_UNK_128,
    OFFSET_UNK_12C,
    OFFSET_UNK_130,
    OFFSET_UNK_134,
    OFFSET_UNK_138,
    OFFSET_UNK_14,
    OFFSET_UNK_20,
    OFFSET_UNK_24,
    OFFSET_UNK_4,
    OFFSET_UNK_48,
    OFFSET_UNK_4C,
    OFFSET_UNK_4C8,
    OFFSET_UNK_4CC,
    OFFSET_UNK_4D0,
    OFFSET_UNK_4D4,
    OFFSET_UNK_4D8,
    OFFSET_UNK_4DC,
    OFFSET_UNK_4E0,
    OFFSET_UNK_4F4,
    OFFSET_UNK_4F8,
    OFFSET_UNK_50,
    OFFSET_UNK_502,
    OFFSET_UNK_50A,
    OFFSET_UNK_5F,
    OFFSET_UNK_60,
    OFFSET_UNK_68,
    OFFSET_UNK_6C,
    OFFSET_UNK_70,
    OFFSET_UNK_74,
    OFFSET_UNK_78,
    OFFSET_UNK_7C,
    OFFSET_UNK_80,
    OFFSET_UNK_C,
}

record! { KpadStatus801e6d10, Status, 0x4a, true;
    unk_2_u16, set_unk_2_u16: u16 = OFFSET_UNK_2_U16;
    unk_4_u16, set_unk_4_u16: u16 = OFFSET_UNK_4_U16;
    unk_6_u16, set_unk_6_u16: u16 = OFFSET_UNK_6_U16;
    unk_2a_u16, set_unk_2a_u16: u16 = OFFSET_UNK_2A_U16;
    unk_2c_u16, set_unk_2c_u16: u16 = OFFSET_UNK_2C_U16;
    unk_2c_u8, set_unk_2c_u8: u8 = OFFSET_UNK_2C_U8;
    unk_2d, set_unk_2d: u8 = OFFSET_UNK_2D;
    unk_2e_u16, set_unk_2e_u16: u16 = OFFSET_UNK_2E_U16;
    unk_30_u16, set_unk_30_u16: u16 = OFFSET_UNK_30_U16;
    unk_30_u8, set_unk_30_u8: u8 = OFFSET_UNK_30_U8;
    unk_31_u8, set_unk_31_u8: u8 = OFFSET_UNK_31_U8;
    unk_32_u16, set_unk_32_u16: u16 = OFFSET_UNK_32_U16;
    unk_32_u8, set_unk_32_u8: u8 = OFFSET_UNK_32_U8;
    unk_33, set_unk_33: u8 = OFFSET_UNK_33;
    unk_36_u16, set_unk_36_u16: u16 = OFFSET_UNK_36_U16;
    unk_2, set_unk_2: i16 = OFFSET_UNK_2;
    unk_4, set_unk_4: i16 = OFFSET_UNK_4;
    unk_6, set_unk_6: i16 = OFFSET_UNK_6;
    arr_8, set_arr_8: u16 = OFFSET_ARR_8[i, 4, STRIDE_ARR_8];
    arr_a, set_arr_a: u16 = OFFSET_ARR_A[i, 4, STRIDE_ARR_A];
    arr_c, set_arr_c: u16 = OFFSET_ARR_C[i, 4, STRIDE_ARR_C];
    arr_e, set_arr_e: u8 = OFFSET_ARR_E[i, 4, STRIDE_ARR_E];
    unk_28, set_unk_28: i8 = OFFSET_UNK_28;
    unk_29, set_unk_29: u8 = OFFSET_UNK_29;
    unk_2a, set_unk_2a: i16 = OFFSET_UNK_2A;
    arr_2a, set_arr_2a: u16 = OFFSET_ARR_2A[i, 4, STRIDE_ARR_2A];
    unk_2c, set_unk_2c: i16 = OFFSET_UNK_2C;
    unk_2e, set_unk_2e: i16 = OFFSET_UNK_2E;
    unk_30, set_unk_30: i8 = OFFSET_UNK_30;
    unk_31, set_unk_31: i8 = OFFSET_UNK_31;
    unk_32, set_unk_32: i16 = OFFSET_UNK_32;
    unk_34, set_unk_34: u8 = OFFSET_UNK_34;
    unk_35, set_unk_35: u8 = OFFSET_UNK_35;
    unk_36, set_unk_36: i8 = OFFSET_UNK_36;
    unk_38, set_unk_38: u16 = OFFSET_UNK_38;
    unk_3a, set_unk_3a: u16 = OFFSET_UNK_3A;
    unk_3c, set_unk_3c: u16 = OFFSET_UNK_3C;
    unk_3e, set_unk_3e: u16 = OFFSET_UNK_3E;
    unk_40, set_unk_40: u8 = OFFSET_UNK_40;
    unk_42, set_unk_42: u16 = OFFSET_UNK_42;
    unk_44, set_unk_44: u16 = OFFSET_UNK_44;
    unk_46, set_unk_46: u8 = OFFSET_UNK_46;
    unk_47, set_unk_47: u8 = OFFSET_UNK_47;
    unk_48, set_unk_48: u8 = OFFSET_UNK_48;
    unk_49, set_unk_49: u8 = OFFSET_UNK_49;
}

offsets! { KpadStatus801e6d10;
    OFFSET_UNK_2C,
    OFFSET_UNK_30,
    OFFSET_UNK_32,
}

shared! { WpadInput, check_input;
    unk_8c8, set_unk_8c8: u8 = OFFSET_UNK_8C8, |s: WpadInput| s.index;
    unk_8cd, set_unk_8cd: u8 = OFFSET_UNK_8CD, |s: WpadInput| s.quality;
    unk_8ce, set_unk_8ce: u8 = OFFSET_UNK_8CE, |s: WpadInput| s.duration;
    radio_sensitivity, set_radio_sensitivity: u8 = OFFSET_RADIO_SENSITIVITY, |s: WpadInput| s.sensitivity;
    unk_984, set_unk_984: u16 = OFFSET_UNK_984, |s: WpadInput| s.copies;
    unk_912, set_unk_912: u16 = OFFSET_UNK_912, |s: WpadInput| s.combo;
    unk_8fe, set_unk_8fe: u16 = OFFSET_UNK_8FE, |s: WpadInput| s.same_acc;
    unk_900, set_unk_900: u16 = OFFSET_UNK_900, |s: WpadInput| s.same_dpd;
}

shared! { WpadPending, check_pending;
    unk_850, set_unk_850: u32 = OFFSET_UNK_850, |s: WpadPending| s.info;
    unk_89c, set_unk_89c: u32 = OFFSET_UNK_89C, |s: WpadPending| s.callback;
    unk_8c0, set_unk_8c0: u8 = OFFSET_UNK_8C0, |s: WpadPending| s.busy;
    unk_987, set_unk_987: u8 = OFFSET_UNK_987, |s: WpadPending| s.id;
    unk_908, set_unk_908: u32 = OFFSET_UNK_908, |s: WpadPending| s.deadline >> 32;
    unk_90c, set_unk_90c: u32 = OFFSET_UNK_90C, |s: WpadPending| s.deadline;
    unk_910, set_unk_910: u8 = OFFSET_UNK_910, |s: WpadPending| s.delayed;
    game_info, set_game_info: u32 = OFFSET_GAME_INFO, |s: WpadPending| s.destination;
    unk_978, set_unk_978: u32 = OFFSET_UNK_978, |s: WpadPending| s.address;
    unk_97c, set_unk_97c: i32 = OFFSET_UNK_97C, |s: WpadPending| s.error;
    unk_980, set_unk_980: u16 = OFFSET_UNK_980, |s: WpadPending| s.length;
}

pub(super) fn completed(index: u8) -> u8 {
    #[cfg(feature = "guest-memory")]
    {
        WpadInput {
            index,
            ..Default::default()
        }
        .completed()
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        u8::from(index == 0)
    }
}

pub(super) fn copied(copies: u16) -> u16 {
    #[cfg(feature = "guest-memory")]
    {
        WpadInput {
            copies,
            ..Default::default()
        }
        .copied()
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        copies.wrapping_add(1)
    }
}

pub(super) fn accumulate(combo: u16, pressed: u16) -> u16 {
    #[cfg(feature = "guest-memory")]
    {
        WpadInput {
            combo,
            ..Default::default()
        }
        .accumulate(pressed)
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        combo.wrapping_add(pressed)
    }
}

pub(in crate::runtime) fn buttons_changed(lhs: u16, rhs: u16) -> bool {
    #[cfg(feature = "guest-memory")]
    {
        direct_sdk::wpad_buttons_changed(lhs, rhs) != 0
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        lhs != rhs
    }
}

pub(super) fn radio_percent(sensitivity: u8, copies: u16) -> u32 {
    #[cfg(feature = "guest-memory")]
    let average = direct_sdk::wpad_radio_average(sensitivity, copies);
    #[cfg(not(feature = "guest-memory"))]
    let average = ((sensitivity as u32 * 9 + copies as u32 * 50) & 0xffff) / 10;
    average.min(100)
}
