//! The camera and the rail callbacks must see the same 48 guest bytes.
extern crate std;

use crate::{platform, stage::rail_scn_group::d_rail_scn_group_g3d_proc};
use guest_cpu::{GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, NullMmio};
use std::{boxed::Box, string::String, vec::Vec};

const GROUP: u32 = 0x8002_1000;
const ENTRY: u32 = GROUP + 0x100;
const TABLE: u32 = GROUP + 0x200;
const CALL: u32 = GROUP + 0x300;
const CAMERA: u32 = GROUP + 0x400;
const FRAME: u32 = 0x8170_0000;

struct Runtime {
    mem: Mem,
    frame: u32,
    matrix: u32,
    modes: Vec<u32>,
}

impl GuestRuntime for Runtime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.mem
    }

    fn frame_base(&mut self) -> u32 {
        self.frame
    }

    fn resolve_rel_address(&self, _: RelAddress, _: usize, _: bool) -> Option<u32> {
        None
    }

    fn call_registers(
        &mut self,
        pc: u32,
        args: &[u32],
        _: &[f64],
    ) -> Result<GuestCallResult, String> {
        let mut r3 = 0;
        match pc {
            0x8024_d5e0 => assert_eq!(args, &[0x7ff]),
            0x8016_4b30 => r3 = CAMERA,
            0x8025_40b0 => {
                self.matrix = args[1];
                assert_eq!(self.matrix, args[0] + 8);
                assert_eq!(self.mem.read_u32(args[0] + 4).unwrap(), 0);
                if self.frame != 0 {
                    assert_eq!(self.matrix, self.frame + 16);
                    assert_eq!(args[0], self.frame + 8);
                    assert_eq!(self.mem.ram(self.matrix, 48).unwrap(), &[0xa5; 48]);
                } else {
                    let (start, end) = platform::GUEST_LOCALS;
                    assert!((start..=end - 48).contains(&self.matrix));
                }
                assert_eq!(self.mem.read_u32(args[0]).unwrap(), CAMERA);
                self.mem.ram_mut(self.matrix, 48).unwrap().fill(0x37);
            }
            CALL => {
                self.modes.push(args[1]);
                match args[1] {
                    1 | 2 => assert_eq!(args[3], 0),
                    4 => {
                        assert_eq!(args[3], self.matrix);
                        assert_eq!(self.mem.ram(args[3], 48).unwrap(), &[0x37; 48]);
                    }
                    6 => {
                        assert_eq!(args[3], self.matrix - 4);
                        let flags = self.mem.read_u32(args[3]).unwrap();
                        assert_eq!(flags, if self.modes.len() == 4 { 0 } else { 0x14 });
                        self.mem.write_u32(args[3], 0x10).unwrap();
                    }
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        }
        Ok(GuestCallResult {
            r3,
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

fn check(frame: u32) {
    let mut mem = Mem::new(Box::new(NullMmio));
    mem.ram_mut(FRAME, 80).unwrap().fill(0xa5);
    for (addr, word) in [
        (GROUP + 0xe4, 2),
        (GROUP + 0xdc, GROUP + 0xf0),
        (GROUP + 0xf0, ENTRY),
        (GROUP + 0xf4, ENTRY + 4),
        (ENTRY, TABLE),
        (ENTRY + 4, TABLE),
        (TABLE + 12, CALL),
    ] {
        mem.write_u32(addr, word).unwrap();
    }
    let mut rt = Runtime {
        mem,
        frame,
        matrix: 0,
        modes: Vec::new(),
    };
    platform::with_guest_runtime(&mut rt, || unsafe {
        d_rail_scn_group_g3d_proc(GROUP as usize, 6, 0, 0)
    });
    assert_eq!(rt.modes, [2, 1, 4, 6, 1, 4, 6]);
    assert_eq!(rt.mem.read_u32(rt.matrix - 4).unwrap(), 0x14);
    assert_eq!(rt.mem.ram(FRAME, 8).unwrap(), &[0xa5; 8]);
    assert_eq!(rt.mem.ram(FRAME + 64, 16).unwrap(), &[0xa5; 16]);
}

#[test]
fn camera_and_callbacks_use_the_original_frame() {
    check(FRAME);
}

#[test]
fn camera_uses_guest_storage_without_a_known_frame() {
    check(0);
}
