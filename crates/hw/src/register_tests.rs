//! Exercise the guest-facing MMIO port with a synthetic disc and no host devices.
use super::*;
use guest_mem::{Mmio, NullMmio};
use std::{cell::RefCell, fs, path::PathBuf, rc::Rc, time::SystemTime};

const CP: u32 = 0xcc00_0000;
const PE: u32 = CP + 0x1000;
const VI: u32 = CP + 0x2000;
const PI: u32 = CP + 0x3000;
const MI: u32 = CP + 0x4000;
const DSP: u32 = CP + 0x5000;
const FIFO: u32 = CP + 0x8000;
const DI: u32 = 0xcd00_6000;
const SI: u32 = DI + 0x400;
const EXI: u32 = DI + 0x800;
const AI: u32 = DI + 0xc00;

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn machine() -> (Fixture, HwPort, Mem) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let id = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("hw-reg-{}-{id}-{serial}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let f = Fixture(root);
    let disc = f.0.join("disc");
    let sys = disc.join("sys");
    fs::create_dir_all(&sys).unwrap();
    let mut boot = [0; 0x440];
    boot[0x420..0x424].copy_from_slice(&0xc00u32.to_be_bytes());
    boot[0x424..0x428].copy_from_slice(&0xd00u32.to_be_bytes());
    fs::write(sys.join("boot.bin"), boot).unwrap();
    let mut fst = [0; 12];
    fst[0] = 1;
    fst[11] = 1;
    fs::write(sys.join("fst.bin"), fst).unwrap();
    for name in ["bi2.bin", "apploader.img", "main.dol"] {
        fs::write(sys.join(name), []).unwrap();
    }
    fs::write(disc.join("tmd.bin"), []).unwrap();
    let ios = Ios::new(&disc, f.0.join("nand"), 0).unwrap();
    (
        f,
        HwPort(Rc::new(RefCell::new(Hw::new(ios)))),
        Mem::new(Box::new(NullMmio)),
    )
}

#[test]
fn mi_word_writes_split_into_big_endian_halfwords() {
    let (_f, mut p, _m) = machine();
    p.write(MI + 8, 4, 0x1234_abcd);
    assert_eq!(p.read(MI + 8, 2), 0x1234);
    assert_eq!(p.read(MI + 10, 2), 0xabcd);
    assert_eq!(p.read(MI + 8, 4), 0x1234_abcd);
}

#[test]
fn mi_byte_stores_preserve_neighboring_lanes() {
    let (_f, mut p, _m) = machine();
    p.write(MI, 4, u32::MAX);
    p.write(MI + 1, 1, 0x11);
    p.write(MI + 2, 1, 0x22);
    assert_eq!(p.read(MI, 4), 0xff11_22ff);
}

#[test]
fn cp_idle_status_and_distance_override_shadow_writes() {
    let (_f, mut p, _m) = machine();
    p.write(CP, 4, u32::MAX);
    p.write(CP + 0x30, 4, u32::MAX);
    assert_eq!(p.read(CP, 4), 0x000e_ffff);
    assert_eq!(p.read(CP + 0x30, 4), 0);
}

#[test]
fn cp_read_pointer_follows_gather_wrap() {
    let (_f, mut p, _m) = machine();
    ring(&mut p, 0x2020);
    assert_eq!(p.read(CP + 0x38, 2), 0x2020);
    for _ in 0..8 {
        p.write(FIFO, 4, 0);
    }
    assert_eq!(p.read(CP + 0x38, 2), 0x2000);
    assert_eq!(p.read(CP + 0x38, 4), p.read(CP + 0x34, 4));
}

#[test]
fn pe_token_value_is_not_a_writable_shadow_register() {
    let (_f, mut p, _m) = machine();
    p.0.borrow_mut().pe_token = 0x1234;
    p.write(PE + 0xe, 2, 0x5678);
    assert_eq!(p.read(PE + 0xe, 2), 0x1234);
    assert_eq!(p.read(PE + 0xf, 1), 0x34);
}

#[test]
fn pi_mask_gates_pending_pe_without_acknowledging_it() {
    let (_f, mut p, _m) = machine();
    p.0.borrow_mut().pe[5] = 5;
    p.write(PI + 4, 4, INT_PE_TOKEN);
    assert!(p.0.borrow().interrupt_pending());
    p.write(PI, 4, u32::MAX);
    assert!(p.0.borrow().interrupt_pending());
    p.write(PI + 4, 4, 0);
    assert!(!p.0.borrow().interrupt_pending());
    assert_ne!(p.read(PI, 4) & INT_PE_TOKEN, 0);
}

#[test]
fn pi_mask_halfword_stores_preserve_opposite_half() {
    let (_f, mut p, _m) = machine();
    p.write(PI + 6, 2, 0x89ab);
    p.write(PI + 4, 2, 0xcdef);
    assert_eq!(p.read(PI + 4, 4), 0xcdef_89ab);
    assert_eq!(p.read(PI + 5, 1), 0xef);
}

#[test]
fn vi_beam_counters_wrap_together() {
    let (_f, mut p, mut m) = machine();
    let frame = LINES_PER_FRAME * CYCLES_PER_LINE;
    p.0.borrow_mut().advance(frame - 1, &mut m);
    assert_eq!(p.read(VI + 0x2c, 2), LINES_PER_FRAME as u32);
    assert_eq!(p.read(VI + 0x2e, 2), 858);
    p.0.borrow_mut().advance(frame, &mut m);
    assert_eq!(p.read(VI + 0x2c, 4), 0x0001_0001);
}

#[test]
fn vi_invalid_compare_does_not_generate_retraces() {
    let (_f, mut p, mut m) = machine();
    p.write(VI + 0x30, 2, 0x1000);
    p.write(VI + 0x34, 2, 0x1000 | (LINES_PER_FRAME as u32 + 1));
    p.0.borrow_mut()
        .advance(LINES_PER_FRAME * CYCLES_PER_LINE, &mut m);
    assert_eq!(p.read(PI, 4) & INT_VI, 0);
    assert_eq!(p.0.borrow().retraces, 0);
}

#[test]
fn exi_dma_register_masks_apply_to_each_channel() {
    let (_f, mut p, _m) = machine();
    for channel in 0..3 {
        let base = EXI + 20 * channel;
        p.write(base + 4, 4, u32::MAX);
        p.write(base + 8, 4, u32::MAX);
        assert_eq!(p.read(base + 4, 4), 0x13ff_ffe0);
        assert_eq!(p.read(base + 8, 4), 0x03ff_ffe0);
    }
}

#[test]
fn si_last_packet_bytes_follow_big_endian_lanes() {
    let (_f, mut p, _m) = machine();
    p.write(SI + 0xfc, 4, 0x1234_5678);
    p.write(SI + 0xff, 1, 0xaa);
    p.write(SI + 0xfc, 2, 0xabcd);
    assert_eq!(p.read(SI + 0xfc, 4), 0xabcd_56aa);
}

#[test]
fn dsp_dma_ignores_source_low_bits_after_halfword_write() {
    let (_f, mut p, _m) = machine();
    p.write(DSP + 0x30, 2, 0x9234);
    p.write(DSP + 0x32, 2, 0x401f);
    assert_eq!(p.read(DSP + 0x30, 4), 0x1234_4000);
}

#[test]
fn audio_timer_reset_keeps_the_stream_rate_and_threshold() {
    let (_f, mut p, mut m) = machine();
    p.write(AI + 12, 4, 100);
    p.write(AI, 4, 3);
    p.0.borrow_mut().advance(CPU_HZ / 1000, &mut m);
    assert_eq!(p.read(AI + 8, 4), 48);
    p.write(AI, 4, 0x23);
    assert_eq!(p.read(AI + 8, 4), 0);
    assert_eq!(p.read(AI + 12, 4), 100);
    assert_eq!(p.read(AI, 4), 3);
}

#[test]
fn pi_reset_level_tracks_press_and_release() {
    let (_f, mut p, mut m) = machine();
    assert_eq!(p.read(PI + 0x2c, 4), 0x2465_00b1);
    for down in [false, true, true, false] {
        p.0.borrow_mut().set_reset_button(&mut m, down);
        assert_eq!(p.read(PI, 4) & INT_RESET_BUTTON == 0, down);
    }
}

#[test]
fn cp_exposes_write_pointer_as_low_then_high() {
    let (_f, mut p, _m) = machine();
    p.write(PI + 0x14, 4, 0x1234_5600);
    assert_eq!(p.read(CP, 2), 0xe);
    assert_eq!(p.read(CP + 0x30, 4), 0);
    assert_eq!(p.read(CP + 0x34, 2), 0x5600);
    assert_eq!(p.read(CP + 0x36, 2), 0x1234);
}

#[test]
fn pe_acknowledgements_are_independent() {
    let (_f, mut p, _m) = machine();
    p.0.borrow_mut().pe[5] = 0xf;
    let mask = INT_PE_TOKEN | INT_PE_FINISH;
    assert_eq!(p.read(PI, 4) & mask, mask);
    p.write(PE + 10, 2, 7);
    assert_eq!(p.read(PI, 4) & mask, INT_PE_FINISH);
    p.write(PE + 10, 2, 11);
    assert_eq!(p.read(PI, 4) & mask, 0);
}

#[test]
fn vi_compare_latches_once_until_ack() {
    let (_f, mut p, mut m) = machine();
    p.write(VI + 0x30, 2, 0x1002);
    p.0.borrow_mut().advance(CYCLES_PER_LINE - 1, &mut m);
    assert_eq!(p.read(PI, 4) & INT_VI, 0);
    p.0.borrow_mut().advance(CYCLES_PER_LINE, &mut m);
    assert_eq!(p.read(VI + 0x30, 2), 0x9002);
    assert_eq!(p.0.borrow().retraces, 1);
    assert!(!p.0.borrow().interrupt_pending());
    p.write(PI + 4, 4, INT_VI);
    assert!(p.0.borrow().interrupt_pending());
    p.write(VI + 0x30, 2, 0x1002);
    p.0.borrow_mut().advance(CYCLES_PER_LINE, &mut m);
    assert!(!p.0.borrow().interrupt_pending());
}

#[test]
fn vi_time_jump_counts_enabled_compares_across_frame_wrap() {
    let (_f, mut p, mut m) = machine();
    for (n, vct) in [1, 525, 2, 526].into_iter().enumerate() {
        p.write(VI + 0x30 + 4 * n as u32, 2, 0x1000 | vct);
    }
    let frames = 1_000_000;
    let cycle = frames * LINES_PER_FRAME * CYCLES_PER_LINE;
    p.0.borrow_mut().advance(cycle - 1, &mut m);
    assert_eq!(p.0.borrow().retraces, 2 * frames - 1);
    p.0.borrow_mut().advance(cycle, &mut m);
    assert_eq!(p.0.borrow().retraces, 2 * frames);
    assert_eq!(p.read(VI + 0x2c, 2), 1);
    assert_eq!(p.read(VI + 0x38, 2), 0x9002);
    assert_eq!(p.read(VI + 0x3c, 2), 0x1000 | 526);
}

#[test]
fn vi_framebuffer_uses_pixel_offset_flag() {
    let (_f, mut p, _m) = machine();
    p.write(VI + 0x1c, 4, 0x1000_0012);
    assert_eq!(p.0.borrow().xfb_addr(), 0x240);
    assert_eq!(p.read(VI + 0x1f, 1), 0x12);
}

fn ring(p: &mut HwPort, wp: u32) {
    p.write(PI + 12, 4, 0x2000);
    p.write(PI + 16, 4, 0x2040);
    p.write(PI + 20, 4, wp);
}

#[test]
fn fifo_wraps_and_flushes_only_complete_bursts() {
    let (_f, mut p, mut m) = machine();
    ring(&mut p, 0x2020);
    for j in 1..=7 {
        p.write(FIFO, 4, j);
    }
    p.0.borrow_mut().advance(1, &mut m);
    assert_eq!(p.read(PI + 20, 4), 0x2020);
    p.write(FIFO, 4, 8);
    assert_eq!(p.read(PI + 20, 4), 0x2000);
    assert_eq!(m.read_u32(0x2020), Ok(0));
    p.0.borrow_mut().advance(2, &mut m);
    for j in 1..=8 {
        assert_eq!(m.read_u32(0x201c + 4 * j), Ok(j));
    }
}

#[test]
fn gather_mixed_writes_keep_every_tail_and_sample_link_at_completion() {
    let (_f, mut p, _m) = machine();
    ring(&mut p, 0x2020);
    let mut stream = Vec::new();
    let mut links = Vec::new();
    // The seven bytes per round put each width at every offset modulo 32.
    for round in 0..32 {
        for (width, addr) in [(4, FIFO), (2, 0x0c00_8ffe), (1, FIFO + 0xfff)] {
            let value = 0x1234_5600u32 + round * 8 + width;
            let linked = stream.len() & 1 != 0;
            p.write(CP + 2, 2, if linked { 0x10 } else { 0 });
            let before = stream.len() / 32;
            p.write(addr, width, value);
            stream.extend_from_slice(&value.to_be_bytes()[4 - width as usize..]);
            let complete = stream.len() / 32;
            if complete != before {
                links.push(linked);
            }
            let wp = if complete % 2 == 0 { 0x2020 } else { 0x2000 };
            assert_eq!(p.read(PI + 20, 4), wp);
            let hw = p.0.borrow();
            assert_eq!(hw.gather_in, stream.len() as u64);
            assert_eq!(hw.gather_out, 0);
            assert_eq!(hw.gather, stream[complete * 32..]);
            assert_eq!(hw.bursts.len(), complete);
        }
    }
    let hw = p.0.borrow();
    assert_eq!(hw.bursts.len(), 7);
    for (i, burst) in hw.bursts.iter().enumerate() {
        let Burst::Fifo { addr, data, linked } = burst else {
            panic!("expected a FIFO burst");
        };
        assert_eq!(*addr, if i % 2 == 0 { 0x2020 } else { 0x2000 });
        assert_eq!(data, &stream[i * 32..(i + 1) * 32]);
        assert_eq!(*linked, links[i]);
    }
}

#[test]
fn invalid_mmio_widths_leave_fifo_and_mask_unchanged() {
    let (_f, mut p, _m) = machine();
    ring(&mut p, 0x2000);
    p.write(PI + 4, 4, 0x1234);
    for size in [0, 3, 5, 8, u32::MAX] {
        p.write(FIFO, size, u32::MAX);
        p.write(PI + 4, size, 0);
        assert_eq!(p.read(PI + 4, size), 0);
        assert_eq!(p.read(PI + 4, 4), 0x1234);
    }
    for _ in 0..31 {
        p.write(FIFO, 1, 1);
    }
    assert_eq!(p.read(PI + 20, 4), 0x2000);
}

#[test]
fn dsp_dma_source_is_aligned_and_masked() {
    let (_f, mut p, _m) = machine();
    p.write(DSP + 0x30, 4, u32::MAX);
    assert_eq!(p.read(DSP + 0x30, 4), 0x1fff_ffe0);
    p.write(DSP, 2, 0xffff);
    assert_eq!(p.read(DSP, 2) & 0x8000, 0);
}

#[test]
fn audio_counter_latches_on_pause_and_resets() {
    let (_f, mut p, mut m) = machine();
    p.write(AI, 4, 0x21);
    assert_eq!(p.read(AI, 4), 1);
    p.0.borrow_mut().advance(729000, &mut m);
    let samples = p.read(AI + 8, 4);
    assert!(samples > 0);
    p.write(AI, 4, 0);
    p.0.borrow_mut().advance(1458000, &mut m);
    assert_eq!(p.read(AI + 8, 4), samples);
    p.write(AI, 4, 0x20);
    assert_eq!(p.read(AI + 8, 4), 0);
}

#[test]
fn si_reports_each_missing_channel_and_acknowledges() {
    let (_f, mut p, _m) = machine();
    for channel in 0..4 {
        p.write(SI + 0x34, 4, 0x4000_0001 | (channel << 1));
        assert_ne!(p.read(SI + 0x38, 4) & (1 << (27 - 8 * channel)), 0);
        assert_ne!(p.read(PI, 4) & INT_SI, 0);
        p.write(SI + 0x34, 4, 0xc000_0000);
        assert_eq!(p.read(PI, 4) & INT_SI, 0);
    }
}

#[test]
fn shared_rtc_seed_wraps_at_the_same_emulated_cycle() {
    let (_f, mut p, mut m) = machine();
    p.0.borrow_mut().set_boot_rtc(u32::MAX);
    p.write(EXI, 4, 0x100);
    p.write(EXI + 16, 4, 0x2000_0000);
    p.write(EXI + 12, 4, 0x35);
    p.0.borrow_mut().advance(1, &mut m);
    for (cycle, value) in [(CPU_HZ - 1, u32::MAX), (CPU_HZ, 0), (2 * CPU_HZ, 1)] {
        p.write(EXI + 12, 4, 0x31);
        p.0.borrow_mut().advance(cycle, &mut m);
        assert_eq!(p.read(EXI + 16, 4), value);
    }
}

#[test]
fn exi_completion_waits_for_advance_and_acknowledges() {
    let (_f, mut p, mut m) = machine();
    p.write(EXI, 4, 0x104);
    p.write(EXI + 12, 4, 1);
    assert_eq!(p.read(PI, 4) & INT_EXI, 0);
    p.0.borrow_mut().advance(1, &mut m);
    assert_eq!(p.read(EXI + 12, 4) & 1, 0);
    assert_ne!(p.read(PI, 4) & INT_EXI, 0);
    p.write(EXI, 4, 0x10c);
    assert_eq!(p.read(PI, 4) & INT_EXI, 0);
}

#[test]
fn exi_dma_outside_ram_does_not_consume_sram() {
    let (_f, mut p, mut m) = machine();
    for (step, addr) in [(1, 0x0180_0000), (2, 0x2000), (3, 0x3000)] {
        if step != 2 {
            p.write(EXI, 4, 0);
            p.write(EXI, 4, 0x104);
            p.write(EXI + 16, 4, 0x2000_0100);
            p.write(EXI + 12, 4, 0x35);
            p.0.borrow_mut().advance(step * 2, &mut m);
        }
        p.write(EXI + 4, 4, addr + 31);
        p.write(EXI + 8, 4, 63);
        assert_eq!(p.read(EXI + 4, 4), addr);
        assert_eq!(p.read(EXI + 8, 4), 32);
        p.write(EXI + 12, 4, 3);
        p.0.borrow_mut().advance(step * 2 + 1, &mut m);
    }
    assert_ne!(m.ram(0x3000, 32).unwrap(), &[0; 32]);
    assert_eq!(m.ram(0x2000, 32), m.ram(0x3000, 32));
}

#[test]
fn disc_cover_legacy_alias_and_word_only_ack() {
    let (_f, mut p, _m) = machine();
    p.0.borrow_mut().ios.set_disc_inserted(false);
    assert_eq!(p.read(DI + 4, 4) & 7, 5);
    p.write(DI + 6, 2, 4);
    assert_eq!(p.read(0xcc00_6004, 4) & 7, 5);
    p.write(DI + 4, 4, 2);
    assert_ne!(p.read(PI, 4) & INT_DI, 0);
    p.write(DI + 4, 4, 6);
    assert_eq!(p.read(PI, 4) & INT_DI, 0);
    assert_eq!(p.read(DI + 4, 4) & 7, 3);
}

#[test]
fn serial_buffer_preserves_first_and_last_words() {
    let (_f, mut p, _m) = machine();
    p.write(SI + 0x80, 4, 0x0123_4567);
    p.write(SI + 0xfc, 4, 0x89ab_cdef);
    p.write(SI + 0x34, 4, 7);
    assert_eq!(p.read(SI + 0x80, 4), 0x0123_4567);
    assert_eq!(p.read(SI + 0xfc, 4), 0x89ab_cdef);
}

#[test]
fn si_error_ack_only_clears_selected_channels() {
    let (_f, mut p, _m) = machine();
    for channel in 0..4 {
        p.write(SI + 0x34, 4, 1 | channel << 1);
    }
    p.write(SI + 0x38, 4, 0x0800_0800);
    assert_eq!(p.read(SI + 0x38, 4), 0x0008_0008);
    assert_ne!(p.read(SI + 0x34, 4) & 0x8000_0000, 0);
}

#[test]
fn si_completion_can_be_unmasked_after_transfer() {
    let (_f, mut p, _m) = machine();
    p.write(SI + 0x34, 4, 1);
    assert_eq!(p.read(PI, 4) & INT_SI, 0);
    p.write(SI + 0x34, 4, 0x4000_0000);
    assert_eq!(p.read(PI, 4) & INT_SI, INT_SI);
    p.write(SI + 0x34, 4, 0xc000_0000);
    assert_eq!(p.read(SI + 0x38, 4), 1 << 27);
}

#[test]
fn exi_pending_completions_are_channel_local() {
    let (_f, mut p, mut m) = machine();
    for off in [0, 20, 40] {
        p.write(EXI + off, 4, 4);
        p.write(EXI + off + 12, 4, 1);
    }
    p.0.borrow_mut().advance(1, &mut m);
    for off in [20, 0, 40] {
        assert_eq!(p.read(PI, 4) & INT_EXI, INT_EXI);
        assert_eq!(p.read(EXI + off, 4) & 8, 8);
        p.write(EXI + off, 4, 12);
    }
    assert_eq!(p.read(PI, 4) & INT_EXI, 0);
}

#[test]
fn exi_nonexistent_channel_does_not_wrap_to_ipl() {
    let (_f, mut p, _m) = machine();
    p.write(EXI + 16, 4, 0x1234_5678);
    p.write(EXI + 60 + 16, 4, u32::MAX);
    assert_eq!(p.read(EXI + 60 + 16, 4), 0);
    assert_eq!(p.read(EXI + 16, 4), 0x1234_5678);
}

#[test]
fn disc_immediate_data_is_shared_with_ios_and_legacy_mmio() {
    let (_f, mut p, _m) = machine();
    p.write(DI + 0x20, 4, 0x1234_5678);
    assert_eq!(p.0.borrow().ios.disc_immediate_register(), 0x1234_5678);
    p.0.borrow_mut()
        .ios
        .write_disc_immediate_register(0xfeed_beef);
    assert_eq!(p.read(0xcc00_6020, 4), 0xfeed_beef);
}

#[test]
fn disc_status_only_retains_interrupt_mask_bits() {
    let (_f, mut p, _m) = machine();
    p.write(DI, 4, u32::MAX);
    assert_eq!(p.read(DI, 4), 0x2a);
    p.write(DI, 4, 0);
    assert_eq!(p.read(DI, 4), 0);
}

#[test]
fn stream_rate_change_preserves_completed_samples() {
    let (_f, mut p, mut m) = machine();
    p.write(AI, 4, 0x21);
    p.0.borrow_mut().advance(CPU_HZ / 2, &mut m);
    p.write(AI, 4, 3);
    assert_eq!(p.read(AI + 8, 4), 16000);
    p.0.borrow_mut().advance(CPU_HZ, &mut m);
    assert_eq!(p.read(AI + 8, 4), 40000);
}

#[test]
fn stream_irq_latches_while_masked_and_clears_without_reset() {
    let (_f, mut p, mut m) = machine();
    p.write(AI + 12, 4, 31);
    p.write(AI, 4, 0x21);
    p.0.borrow_mut().advance(CPU_HZ / 1000, &mut m);
    assert_eq!(p.read(AI, 4), 9);
    assert_eq!(p.read(PI, 4) & INT_AI, 0);
    p.write(AI, 4, 5);
    assert_eq!(p.read(PI, 4) & INT_AI, INT_AI);
    p.write(AI, 4, 13);
    assert_eq!(p.read(PI, 4) & INT_AI, 0);
    assert_eq!(p.read(AI + 8, 4), 32);
}

#[test]
fn stream_irq_hold_does_not_stop_the_counter() {
    let (_f, mut p, mut m) = machine();
    p.write(AI + 12, 4, 1);
    p.write(AI, 4, 0x35);
    p.0.borrow_mut().advance(CPU_HZ / 1000, &mut m);
    assert_eq!(p.read(AI + 8, 4), 32);
    assert_eq!(p.read(AI, 4) & 8, 0);
}

#[test]
fn dsp_dma_stop_holds_remainder_until_reset() {
    let (_f, mut p, _m) = machine();
    p.write(DSP + 0x36, 2, 0x8004);
    assert_eq!(p.read(DSP + 0x3a, 2), 3);
    p.write(DSP + 0x36, 2, 0);
    assert_eq!(p.read(DSP + 0x3a, 2), 3);
    p.write(DSP + 10, 2, 1);
    assert_eq!(p.read(DSP + 0x3a, 2), 0);
}

#[test]
fn checkpoint_restores_pending_gather_and_registers() {
    let (_f, mut p, mut m) = machine();
    ring(&mut p, 0x2000);
    p.write(PI + 4, 4, INT_VI);
    p.write(FIFO, 2, 0x1234);
    let mut s = Snap::saver();
    p.0.borrow_mut().snap(&mut s);
    let bytes = s.into_bytes();
    for _ in 0..2 {
        let mut s = Snap::loader(bytes.clone());
        p.0.borrow_mut().snap(&mut s);
        s.finish().unwrap();
        assert_eq!(p.read(PI + 4, 4), INT_VI);
        p.write(PI + 4, 4, 0);
        for _ in 0..15 {
            p.write(FIFO, 2, 0xabcd);
        }
        p.0.borrow_mut().advance(1, &mut m);
        assert_eq!(m.read_u32(0x2000), Ok(0x1234_abcd));
        assert!(m.fill_ram(0x2000, 0, 32));
    }
}
