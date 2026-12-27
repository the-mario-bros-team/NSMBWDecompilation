use super::wire::{self, Phase};
use super::*;

fn player(buttons: u16) -> Input {
    Input {
        connected: true,
        buttons,
        shake: false,
        tilt: -0.25,
    }
}
fn session(host: bool, count: usize) -> Session {
    let mut s = Session::new(if host { 0 } else { 1 }, host, true, PathBuf::new());
    for slot in 0..count {
        s.active_from[slot] = Some(0);
    }
    s
}
fn sample(mut f: u64, mut slot: u64, mut i: Input) -> Vec<u8> {
    encode(|d| guest_mem::snap!(d;f,slot,i))
}
fn pair(a: u64, b: u64) -> Vec<u8> {
    [a.to_le_bytes(), b.to_le_bytes()].concat()
}
fn join(slot: u64, save: u64, from: u64) -> Vec<u8> {
    let mut b = pair(slot, save);
    b.extend(from.to_le_bytes());
    b.push(1);
    b
}
fn welcome() -> Welcome {
    Welcome {
        slot: 1,
        field: 40,
        active_from: [Some(0), Some(42), None, None],
        delay: 2,
        inputs: vec![(40, 0, player(1)), (41, 0, player(2))],
        state: b"NSMBWst7testEND ".to_vec(),
        nand: vec![("title/data/save".into(), vec![9])],
        ..Welcome::default()
    }
}
fn raw(mut w: Welcome) -> Vec<u8> {
    encode(|s| w.snap(s))
}
fn msg(s: &mut Session, slot: usize, kind: u8, b: Vec<u8>) -> Result<(), String> {
    s.handle(slot, Instant::now(), kind, b)
}

#[test]
fn hello_checks_identity_settings_and_boolean() {
    let identity = hello_body(Path::new("missing-netplay-fixture"), false);
    let mut h = identity.clone();
    h.push(0);
    assert_eq!(wire::hello(&h, &identity), Some(false));
    *h.last_mut().unwrap() = 1;
    assert_eq!(wire::hello(&h, &identity), Some(true));
    h[0] ^= 1;
    assert_eq!(wire::hello(&h, &identity), None);
    h[0] ^= 1;
    *h.last_mut().unwrap() = 2;
    assert_eq!(wire::hello(&h, &identity), None);
    assert_eq!(wire::hello(&[], &identity), None);
}

#[test]
fn welcome_round_trips_through_compression_and_framing() {
    let compressed = miniz_oxide::deflate::compress_to_vec(&raw(welcome()), 1);
    let bytes = frame(WELCOME, &compressed);
    let (_, body) = wire::receive(&mut bytes.as_slice(), Phase::Welcome).unwrap();
    let w = wire::welcome(&body).unwrap();
    assert_eq!((w.field, w.slot, w.inputs.len(), w.delay), (40, 1, 2, 2));
    assert_eq!(w.state, welcome().state);
    assert_eq!(w.nand, welcome().nand);
    assert!(wire::welcome(&[1, 2, 3]).is_err());
}

#[test]
fn every_truncated_welcome_and_trailing_byte_fails() {
    let mut b = raw(welcome());
    for n in 0..b.len() {
        assert!(wire::parse(&b[..n]).is_err(), "cut {n}");
    }
    b.push(0);
    assert!(wire::parse(&b).is_err());
}

#[test]
fn invalid_welcome_rosters_are_rejected() {
    for slot in [0, 2, 4, usize::MAX] {
        let mut w = welcome();
        w.slot = slot;
        assert!(wire::parse(&raw(w)).is_err());
    }
    let mut w = welcome();
    w.active_from[0] = None;
    assert!(wire::parse(&raw(w)).is_err());
    let mut w = welcome();
    w.active_until[1] = Some(42);
    assert!(wire::parse(&raw(w)).is_err());
}

#[test]
fn invalid_snapshot_counts_and_envelopes_fail_before_allocation() {
    let mut b = raw(welcome());
    // Two u64s, two populated and six empty optional fields.
    b[40..48].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(wire::parse(&b).is_err());
    let mut w = welcome();
    w.state.clear();
    assert!(wire::parse(&raw(w)).is_err());
}

#[test]
fn welcome_rejects_duplicate_inactive_and_out_of_range_inputs() {
    for (f, slot) in [
        (40, 0),
        (40, 1),
        (43, 2),
        (39, 0),
        (105, 0),
        (41, usize::MAX),
    ] {
        let mut w = welcome();
        w.inputs.push((f, slot, player(0)));
        assert!(wire::parse(&raw(w)).is_err());
    }
}

#[test]
fn welcome_timing_is_bounded_and_ordered() {
    for delay in [0, MAX_DELAY + 1, u64::MAX] {
        let mut w = welcome();
        w.delay = delay;
        assert!(wire::parse(&raw(w)).is_err());
    }
    let mut w = welcome();
    w.saves = vec![(45, true), (44, false)];
    assert!(wire::parse(&raw(w)).is_err());
    let mut w = welcome();
    w.field = u64::MAX;
    assert!(wire::parse(&raw(w)).is_err());
}

#[test]
fn nand_requires_unique_portable_relative_paths() {
    for name in [
        "",
        "/x",
        "a/../x",
        "./x",
        "a\\x",
        "C:x",
        "a//x",
        "NUL.txt",
        "x/COM1",
        "file.",
        "x\0y",
        "x/data:other",
    ] {
        assert!(wire::paths(&[(name.into(), vec![])]).is_err(), "{name:?}");
    }
    for other in ["A", "a/file"] {
        assert!(wire::paths(&[("a".into(), vec![]), (other.into(), vec![])]).is_err());
    }
}

#[test]
fn invalid_nand_never_removes_previous_tree() {
    let p = std::env::temp_dir().join(format!("netplay-validate-{}", std::process::id()));
    std::fs::create_dir(&p).unwrap();
    std::fs::write(p.join("old"), b"ok").unwrap();
    assert!(write_tree(&p, &[("new".into(), vec![]), ("../x".into(), vec![])]).is_err());
    assert_eq!(std::fs::read(p.join("old")).unwrap(), b"ok");
    assert!(!p.join("new").exists());
    std::fs::remove_dir_all(p).unwrap();
}

#[test]
fn frame_boundaries_survive_fragmentation_and_coalescing() {
    struct Bytewise<'a>(&'a [u8]);
    impl Read for Bytewise<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = buf.len().min(1);
            self.0.read(&mut buf[..n])
        }
    }
    let b = [
        frame(INPUT, &sample(2, 1, player(5))),
        frame(HASH, &pair(120, 1)),
    ]
    .concat();
    let mut stream = Bytewise(&b);
    for k in [INPUT, HASH] {
        assert_eq!(wire::receive(&mut stream, Phase::FromPlayer).unwrap().0, k);
    }
    assert!(wire::receive(&mut stream, Phase::FromPlayer).is_err());
}

#[test]
fn truncated_input_frames_fail_at_every_byte() {
    let b = frame(INPUT, &sample(0, 1, player(0)));
    for n in 0..b.len() {
        assert!(wire::receive(&mut &b[..n], Phase::FromPlayer).is_err());
    }
}

#[test]
fn invalid_lengths_are_rejected_at_header() {
    for phase in [
        Phase::FromPlayer,
        Phase::FromHost,
        Phase::Hello,
        Phase::Welcome,
    ] {
        for kind in 0..=255 {
            let header = [kind, 255, 255, 255, 255];
            assert_eq!(
                wire::receive(&mut header.as_slice(), phase)
                    .unwrap_err()
                    .kind(),
                std::io::ErrorKind::InvalidData
            );
        }
    }
}

#[test]
fn player_cannot_send_host_controls() {
    for (kind, data) in [
        (JOINED, join(2, 4, 5)),
        (LEAVE, pair(2, 3)),
        (SET_DELAY, vec![0; 8]),
        (PING, vec![0; 8]),
    ] {
        let b = frame(kind, &data);
        assert!(wire::receive(&mut b.as_slice(), Phase::FromPlayer).is_err());
        assert!(wire::receive(&mut b.as_slice(), Phase::FromHost).is_ok());
    }
}

fn lockstep(n: usize) {
    let mut host = session(true, n);
    let mut client = session(false, n);
    for f in 0..12 {
        let row: [Input; REMOTES] = std::array::from_fn(|s| {
            if s < n {
                player((f * 4 + s as u64) as u16)
            } else {
                Input::default()
            }
        });
        host.record_own(f, row[0], &[]);
        client.record_own(f, row[1], &[]);
        for s in (0..n).rev() {
            let bytes = sample(f, s as u64, row[s]);
            if s != 0 {
                msg(&mut host, s, INPUT, bytes.clone()).unwrap();
            }
            if s != 1 {
                msg(&mut client, 0, INPUT, bytes).unwrap();
            }
        }
        assert_eq!(host.missing(f), None);
        assert_eq!(client.missing(f), None);
        assert_eq!(host.consume(f), row);
        assert_eq!(client.consume(f), row);
    }
}
#[test]
fn two_player_lockstep() {
    lockstep(2);
}
#[test]
fn three_player_lockstep() {
    lockstep(3);
}
#[test]
fn four_player_lockstep() {
    lockstep(4);
}

#[test]
fn gap_blocks_until_retransmission_and_late_duplicate_is_ignored() {
    let mut s = session(true, 2);
    s.record_own(2, player(1), &[]);
    for i in [2, 0, 2] {
        msg(&mut s, 1, INPUT, sample(i, 1, player(2))).unwrap();
    }
    assert_eq!(s.consume(0)[1], player(2));
    assert_eq!(s.missing(1), Some(1));
    msg(&mut s, 1, INPUT, sample(0, 1, player(2))).unwrap();
    assert!(!s.inputs.contains_key(&0));
    msg(&mut s, 1, INPUT, sample(1, 1, player(3))).unwrap();
    assert_eq!(s.missing(1), None);
    assert_eq!(s.consume(1)[1], player(3));
    assert_eq!(s.consume(2)[1], player(2));
}

#[test]
fn duplicate_neither_moves_arrival_time_nor_replaces_input() {
    let mut s = session(true, 2);
    let now = Instant::now();
    s.accept_input(0, 1, player(1), now).unwrap();
    s.accept_input(0, 1, player(1), now + TIMEOUT).unwrap();
    assert!(s.accept_input(0, 1, player(2), now).is_err());
    assert_eq!(s.arrived[&0], now);
    assert_eq!(s.consume(0)[1], player(1));
}

#[test]
fn invalid_remote_and_spoofed_input_cannot_create_rows() {
    let mut s = session(true, 3);
    for slot in [0, 2, 4, u64::MAX] {
        assert!(msg(&mut s, 1, INPUT, sample(0, slot, player(1))).is_err());
    }
    assert!(msg(&mut s, 3, INPUT, sample(0, 3, player(1))).is_err());
    assert!(msg(&mut s, 1, INPUT, sample(u64::MAX, 1, player(1))).is_err());
    assert!(msg(&mut s, usize::MAX, INPUT, vec![]).is_err());
    assert!(s.inputs.is_empty());
}

#[test]
fn malformed_controller_values_are_rejected() {
    for tilt in [f32::NAN, f32::INFINITY, -1.01, 1.01] {
        let mut i = player(1);
        i.tilt = tilt;
        assert!(wire::input(&sample(0, 1, i), 1).is_err());
    }
    for at in [16, 19] {
        let mut b = sample(0, 1, player(0));
        b[at] = 2;
        assert!(wire::input(&b, 1).is_err());
    }
}

#[test]
fn disconnect_drains_only_the_contiguous_prefix() {
    let mut s = session(true, 2);
    for f in [0, 1, 3] {
        msg(&mut s, 1, INPUT, sample(f, 1, player(5))).unwrap();
    }
    s.drop_peer(1, 0);
    assert_eq!(s.active_until[1], Some(2));
    assert!(s.inputs[&3][1].is_none());
    s.consume(0);
    s.consume(1);
    assert!(s.active_from[1].is_none());
}

#[test]
fn leave_then_rejoin_keeps_the_new_seat_clean() {
    let mut s = session(false, 3);
    msg(&mut s, 0, INPUT, sample(3, 2, player(9))).unwrap();
    msg(&mut s, 0, LEAVE, pair(2, 1)).unwrap();
    s.consume(0);
    msg(&mut s, 0, JOINED, join(2, 2, 3)).unwrap();
    assert_eq!(s.joining_at(3), vec![2]);
    assert!(!s.active(2, 2));
    assert!(s.inputs[&3][2].is_none());
    msg(&mut s, 0, INPUT, sample(3, 2, player(4))).unwrap();
    assert_eq!(s.consume(3)[2], player(4));
}

#[test]
fn invalid_join_and_leave_controls_are_atomic() {
    let mut s = session(false, 2);
    for seat in [0, 1, 4, u64::MAX] {
        assert!(msg(&mut s, 0, JOINED, join(seat, 0, 1)).is_err());
        assert!(msg(&mut s, 0, LEAVE, pair(seat, 0)).is_err());
    }
    for (save, from) in [(1, 1), (2, 1), (1, 20), (100, 101)] {
        assert!(msg(&mut s, 0, JOINED, join(2, save, from)).is_err());
    }
    assert!(s.saves.is_empty());
    assert_eq!(s.active_from, [Some(0), Some(0), None, None]);
}

#[test]
fn delay_grows_without_gaps_and_shrinks_without_overwrites() {
    let mut s = session(true, 2);
    s.record_own(1, player(1), &[]);
    s.record_own(5, player(2), &[]);
    s.record_own(3, player(3), &[]);
    assert_eq!(s.sent_until, Some(5));
    for i in 0..6 {
        assert_eq!(s.consume(i)[0], player(if i < 2 { 1 } else { 2 }));
    }
}

#[test]
fn jitter_raises_delay_immediately_and_lowers_only_after_stability() {
    let mut s = session(true, 2);
    s.round_trips[1].push_back(1000.0);
    s.update_delay(0);
    assert_eq!(s.delay, MAX_DELAY);
    s.round_trips[1].clear();
    s.round_trips[1].push_back(0.0);
    s.update_delay(1);
    s.update_delay(LOWER_AFTER);
    assert_eq!(s.delay, MAX_DELAY);
    s.update_delay(1 + LOWER_AFTER);
    assert_eq!(s.delay, 1);
}

#[test]
fn future_ping_and_out_of_range_delay_do_not_mutate_timing() {
    let mut host = session(true, 2);
    assert!(msg(&mut host, 1, PONG, u64::MAX.to_le_bytes().to_vec()).is_err());
    assert!(host.round_trips[1].is_empty());
    let mut c = session(false, 2);
    for d in [0, MAX_DELAY + 1] {
        assert!(msg(&mut c, 0, SET_DELAY, d.to_le_bytes().to_vec()).is_err());
    }
    assert_eq!(c.delay, START_DELAY);
}

#[test]
fn all_three_peer_digests_compare_even_if_local_digest_is_last() {
    let mut s = session(true, 4);
    for seat in [1, 2, 3, 2] {
        msg(&mut s, seat, HASH, pair(0, 10)).unwrap();
    }
    assert_eq!(s.theirs[&0].iter().flatten().count(), 3);
    s.ours.insert(0, 10);
    s.check_hashes().unwrap();
    s.ours.insert(0, 11);
    assert!(s.check_hashes().unwrap_err().contains("DESYNC"));
}

#[test]
fn conflicting_duplicate_digest_is_a_desync() {
    let mut s = session(true, 2);
    msg(&mut s, 1, HASH, pair(0, 10)).unwrap();
    assert!(msg(&mut s, 1, HASH, pair(0, 11))
        .unwrap_err()
        .contains("DESYNC"));
}

#[test]
fn digest_history_is_bounded_and_off_cadence_is_refused() {
    let mut s = session(true, 2);
    for n in 0..20 {
        s.next_field = n * HASH_EVERY;
        s.ours.insert(s.next_field, n);
        msg(&mut s, 1, HASH, pair(n * HASH_EVERY, n)).unwrap();
    }
    assert_eq!((s.ours.len(), s.theirs.len()), (8, 8));
    assert!(msg(&mut s, 1, HASH, pair(1, 11)).is_err());
    assert!(msg(&mut s, 1, HASH, pair(u64::MAX, 11)).is_err());
}

#[test]
fn losing_host_requires_new_snapshot() {
    let mut c = session(false, 2);
    assert!(c.handle_gone(vec![0], 0).unwrap_err().contains("host left"));
}

#[test]
fn early_reassignment_preserves_the_previous_players_last_input() {
    let mut s = session(false, 3);
    msg(&mut s, 0, INPUT, sample(0, 2, player(3))).unwrap();
    msg(&mut s, 0, LEAVE, pair(2, 1)).unwrap();
    msg(&mut s, 0, JOINED, join(2, 2, 4)).unwrap();
    msg(&mut s, 0, INPUT, sample(4, 2, player(9))).unwrap();
    assert_eq!(s.consume(0)[2], player(3));
    for f in 1..4 {
        assert_eq!(s.consume(f)[2], Input::default());
    }
    assert_eq!(s.consume(4)[2], player(9));
}

#[test]
fn tcp_reader_relays_only_the_assigned_seat() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (server, _) = listener.accept().unwrap();
    let (tx, rx) = mpsc::channel();
    let (inbox, received) = mpsc::sync_channel(4);
    let links = Arc::new(Mutex::new(vec![Link { slot: 2, tx }]));
    spawn_reader(server, 1, links, true, inbox).unwrap();
    let first = sample(1, 1, player(1));
    send(&mut client, INPUT, &first).unwrap();
    send(&mut client, INPUT, &sample(2, 2, player(9))).unwrap();
    let timeout = Duration::from_secs(3);
    assert_eq!(
        received.recv_timeout(timeout).unwrap().m.unwrap(),
        (INPUT, first.clone())
    );
    assert!(received.recv_timeout(timeout).unwrap().m.is_err());
    let (_, Out::Bytes(bytes)) = rx.recv_timeout(timeout).unwrap() else {
        panic!("expected input")
    };
    assert_eq!(*bytes, frame(INPUT, &first));
    assert!(rx.recv_timeout(timeout).is_err());
}
