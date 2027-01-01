//! The SDP callback and the nested HID handler must share the E1 stack.
use guest_cpu::{direct::Session, GuestCallResult, GuestRuntime, GuestWord, RelAddress};
use guest_mem::{Mem, NullMmio};

const SP: u32 = 0x816f_ffe0;
const DEVICE: u32 = 0x803d_1958;
const TRANSITIONS: u32 = 0x8001_1000;
const HANDLER: u32 = 0x801f_eec0;

struct Runtime {
    mem: Mem,
    frame: u32,
    calls: Vec<(u32, Vec<u32>)>,
}

impl GuestRuntime for Runtime {
    fn memory(&mut self) -> &mut Mem {
        &mut self.mem
    }

    fn frame_base(&mut self) -> u32 {
        self.frame
    }

    fn enter_frame(&mut self, addr: u32) -> u32 {
        assert_eq!(addr, 0x801f_f970);
        std::mem::replace(&mut self.frame, SP - 0x40)
    }

    fn leave_frame(&mut self, saved: u32) {
        self.frame = saved;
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
        self.calls.push((addr, args.to_vec()));
        if addr == 0x8020_ff70 {
            self.mem.write_u8(args[2], 3).unwrap();
        }
        Ok(GuestCallResult {
            r3: u32::from(addr == 0x8020_013c),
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
fn sdp_message_uses_the_callers_slot_and_preserves_saved_registers() {
    let adapter = native_hooks::all_bodies()
        .into_iter()
        .find(|b| b.addr == 0x801f_e174)
        .unwrap();
    let mut rt = Runtime {
        mem: Mem::new(Box::new(NullMmio)),
        frame: SP,
        calls: Vec::new(),
    };
    let mut regs = [0; 32];
    regs[1] = SP + 0x20;
    regs[4] = 0x123;
    regs[5] = 0x8002_7000;
    regs[29..].copy_from_slice(&[0x7654_3210, 0x5a1e_0099, 0x1234_abcd]);
    for native in [false, true] {
        let _session = native.then(|| {
            Session::start_with_native(&[], false, true, hle_os::direct_sdk::select).unwrap()
        });
        for status in [1, 0] {
            regs[3] = status;
            rt.calls.clear();
            rt.mem.ram_mut(SP, 32).unwrap().fill(0x77);
            rt.mem.write_u32(0x803d_1b58, DEVICE).unwrap();
            rt.mem.write_u8(DEVICE + 28, 1).unwrap();
            rt.mem.write_u8(DEVICE + 22, 0xff).unwrap();
            rt.mem.write_u8(DEVICE + 18, 7).unwrap();
            rt.mem.write_u32(0x802f_7030, TRANSITIONS).unwrap();
            rt.mem.write_u8(TRANSITIONS + 15, 1).unwrap();
            rt.mem.write_u32(0x802f_6fb8, HANDLER).unwrap();

            // SAFETY: the adapter has a complete stack, device, event and action table.
            unsafe { (adapter.body)(&mut rt, &regs, &[[0.0; 2]; 32]) };
            assert_eq!(rt.frame, SP);
            let (handler, args) = rt.calls.last().unwrap();
            assert_eq!(*handler, HANDLER);
            assert_eq!(&args[..2], &[DEVICE, SP + 8]);
            // The event handler reads its notification at message + 16,
            // which is the top half of the caller's saved r30.
            assert_eq!(rt.mem.read_u16(args[1] + 16).unwrap(), 0x5a1e);
            for (i, reg) in regs[29..].iter().enumerate() {
                assert_eq!(rt.mem.read_u32(SP + 20 + i as u32 * 4).unwrap(), *reg);
            }
            assert_eq!(rt.mem.ram(SP + 10, 10).unwrap(), &[0x77; 10]);
            if status == 0 {
                assert_eq!(rt.mem.ram(SP + 8, 2).unwrap(), &[0, 3]);
                assert_eq!(rt.mem.read_u8(0x803d_1b5c + 3).unwrap(), 7);
            } else {
                assert_eq!(rt.mem.ram(SP + 8, 2).unwrap(), &[0x10, 0x77]);
            }
        }
    }
}
