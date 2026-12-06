use super::*;

const CSR: u32 = AX_TEST_DSP + 0x0a;
const DSP_IRQ: u32 = 0x80;
const STUDIO: u32 = 0x8000_7200;
const FEEDBACK: u32 = 0x8000_7400;
const NEXT: u64 = AX_TEST_START + AX_TEST_PERIOD;
const MIX: [(i32, i16); 4] = [(5000, -3), (-8000, 7), (123456, -23), (-654321, 41)];

fn write_output_list(system: &mut System, setup: bool) -> u16 {
    let studio = [0, (STUDIO >> 16) as u16, STUDIO as u16];
    let output = [
        0x0c,
        0x8000,
        (FEEDBACK >> 16) as u16,
        FEEDBACK as u16,
        (AX_TEST_OUT >> 16) as u16,
        AX_TEST_OUT as u16,
        0x0e,
    ];
    let start = if setup { &studio[..] } else { &[] };
    for (i, &word) in start.iter().chain(&output).enumerate() {
        ax_test_ppc_access(
            system,
            AX_TEST_STH,
            AX_TEST_LIST + 2 * i as u32,
            word.into(),
        );
    }
    (2 * (start.len() + output.len())) as u16
}

fn publish_studio(system: &mut System, mix: [(i32, i16); 4]) {
    // Main L, R, surround, then aux C left (studio record 9).
    for (index, (start, step)) in [0, 1, 2, 9].into_iter().zip(mix) {
        let record = STUDIO + 6 * index;
        ax_test_ppc_access(system, AX_TEST_STW, record, start as u32);
        ax_test_ppc_access(system, AX_TEST_STH, record + 4, step as u16 as u32);
    }
}

type Output = (Vec<i16>, Vec<i32>);

fn complete_pending_output(system: &mut System) -> Output {
    let csr = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LHZ, CSR, 0);
    let mail = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, AX_TEST_DSP + 4, 0);
    let ack = |system: &mut System, irq| {
        ax_test_ppc_access(system, AX_TEST_STH, CSR, AX_TEST_MASKS | irq);
    };
    assert_eq!(csr(system), AX_TEST_MASKS);
    advance_ax_test_clock(system, NEXT + 1);
    assert_eq!(csr(system), AX_TEST_MASKS | DSP_IRQ);
    ack(system, DSP_IRQ);
    assert_eq!(mail(system), 0xdcd1_0004);
    advance_ax_test_clock(system, NEXT + 1999);
    assert_eq!(csr(system), AX_TEST_MASKS);
    advance_ax_test_clock(system, NEXT + 2000);
    assert_eq!(csr(system), AX_TEST_MASKS | DSP_IRQ);
    assert_eq!(mail(system), 0xdcd1_0002);
    ack(system, DSP_IRQ);
    advance_ax_test_clock(system, NEXT + AX_TEST_PERIOD - 1);
    assert_eq!(csr(system), AX_TEST_MASKS);
    assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
    advance_ax_test_clock(system, NEXT + AX_TEST_PERIOD);
    assert_eq!(csr(system), AX_TEST_MASKS | AX_TEST_AI_IRQ);
    ack(system, AX_TEST_AI_IRQ);
    let audio = {
        let mut hw = system.hw.borrow_mut();
        let mut batches = hw.dsp.drain_audio();
        let batch = batches.next().unwrap();
        assert_eq!(batch.rate, 32_000);
        assert!(batches.next().is_none());
        batch.samples
    };
    let feedback = (0..2 * hw::ax::FRAME)
        .map(|i| ax_test_ppc_access(system, AX_TEST_LWZ, FEEDBACK + 4 * i as u32, 0) as i32)
        .collect();
    (audio, feedback)
}

fn first_samples((pcm, feedback): &Output) -> (i16, i16, i32, i32) {
    (pcm[0], pcm[1], feedback[0], feedback[hw::ax::FRAME])
}

#[test]
fn guest_ax_output_list_keeps_previous_mix_across_checkpoint() {
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-persistent-mix");
    start_ax_ppc_dma(&mut system);
    publish_studio(&mut system, MIX);
    let bytes = write_output_list(&mut system, true);
    let previous = play_ax_ppc_dma_commands(&mut system, AX_TEST_START, bytes);
    let bytes = write_output_list(&mut system, false);
    ax_test_ppc_access(
        &mut system,
        AX_TEST_STW,
        AX_TEST_DSP,
        0xbabe_0000 | u32::from(bytes),
    );
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP, AX_TEST_LIST);
    // Clear prior output RAM so the restored frame must write both destinations.
    assert!(system.mem.fill_ram(AX_TEST_OUT, 0x3a, hw::ax::FRAME * 4));
    assert!(system.mem.fill_ram(FEEDBACK, 0x3a, hw::ax::FRAME * 8));
    let checkpoint = system.save_state();

    let uninterrupted = complete_pending_output(&mut system);
    let state_future = [(-2000, 0), (3000, 0), (-7000, 0), (9000, 0)];
    publish_studio(&mut system, state_future);
    let bytes = write_output_list(&mut system, true);
    assert_eq!(
        play_ax_ppc_dma_commands(&mut system, NEXT + AX_TEST_PERIOD, bytes),
        [-2000, 3000].repeat(hw::ax::FRAME)
    );
    system.load_state(checkpoint.clone()).unwrap();
    let reused = complete_pending_output(&mut system);
    drop(system);

    let mut fresh = fixture.boot("ax-persistent-mix-restored");
    fresh.load_state(checkpoint).unwrap();
    let restored = complete_pending_output(&mut fresh);

    let pcm: Vec<i16> = (0..hw::ax::FRAME as i16)
        .flat_map(|i| [5000 - 3 * i, -8000 + 7 * i])
        .collect();
    let feedback: Vec<i32> = (0..hw::ax::FRAME as i32)
        .map(|i| 123456 - 23 * i)
        .chain((0..hw::ax::FRAME as i32).map(|i| -654321 + 41 * i))
        .collect();
    assert_eq!(previous, pcm);
    let expected = (pcm, feedback);
    assert_eq!(uninterrupted, expected);
    assert_eq!(
        [first_samples(&restored), first_samples(&reused)],
        [first_samples(&expected); 2]
    );
    assert_eq!(restored, expected);
    assert_eq!(reused, expected);
}
