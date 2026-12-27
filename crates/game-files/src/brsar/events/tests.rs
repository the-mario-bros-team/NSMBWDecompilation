use super::*;
use crate::audio::{Resolver, Source};
use Operand::Literal;

fn seq(commands: &[u8]) -> Sequence<'_> {
    Sequence {
        commands,
        labels: vec![],
    }
}

#[test]
fn note_reads_velocity_before_variable_duration() {
    let event = seq(&[17, 52, 0x81, 0x01]).event(0).unwrap();
    assert_eq!(event.next, 4);
    assert_eq!(
        event.command,
        Command::Note {
            key: 17,
            velocity: 52,
            length: Literal(129)
        }
    );
}

#[test]
fn program_uses_all_seven_bit_groups() {
    assert_eq!(
        seq(&[0x81, 0x81, 0x80, 1]).event(0).unwrap().command,
        Command::Program(Literal(16385))
    );
}

#[test]
fn overlong_and_overflowing_durations_are_rejected() {
    for bytes in [
        [0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0],
        [0x80, 0xff, 0xff, 0xff, 0xff, 0x7f, 0],
    ] {
        assert!(seq(&bytes).event(0).is_err());
    }
}

#[test]
fn conditional_random_preserves_signed_bounds() {
    let e = seq(&[0xa2, 0xa0, 0x80, 255, 254, 0, 19]).event(0).unwrap();
    assert!(e.conditional);
    assert_eq!(
        e.command,
        Command::Wait(Operand::Random { min: -2, max: 19 })
    );
}

#[test]
fn indirect_note_substitutes_only_the_duration() {
    let e = seq(&[0xa1, 23, 99, 7]).event(0).unwrap();
    assert_eq!(
        e.command,
        Command::Note {
            key: 23,
            velocity: 99,
            length: Operand::Variable(7)
        }
    );
}

#[test]
fn pitch_and_transpose_sign_extend_but_pan_does_not() {
    for (op, n) in [(0xc3, -1), (0xc4, -1), (0xc0, 255)] {
        assert_eq!(
            seq(&[op, 255]).event(0).unwrap().command,
            Command::Control {
                opcode: op,
                value: Literal(n)
            }
        );
    }
}

#[test]
fn tempo_uses_big_endian_word() {
    assert_eq!(
        seq(&[0xe1, 1, 2]).event(0).unwrap().command,
        Command::Tempo(Literal(258))
    );
}

#[test]
fn variable_comparison_reads_register_and_signed_operand() {
    assert_eq!(
        seq(&[0xf0, 0x90, 9, 0x80, 0]).event(0).unwrap().command,
        Command::Variable {
            opcode: 0x90,
            register: 9,
            value: Literal(-32768)
        }
    );
}

#[test]
fn user_procedure_has_no_register_byte() {
    let e = seq(&[0xf0, 0xe0, 0, 1]).event(0).unwrap();
    assert_eq!(e.command, Command::UserProc(Literal(1)));
    assert_eq!(e.next, 4);
}

#[test]
fn backward_jump_stops_without_decoding_padding() {
    let e = seq(&[0x89, 0, 0, 0, 0x82]).events(0).unwrap();
    assert_eq!(e.len(), 1);
    assert_eq!(e[&0].command, Command::Jump(0));
}

#[test]
fn conditional_jump_keeps_both_successors() {
    let e = seq(&[0xa2, 0x89, 0, 0, 6, 0xfd, 0xff]).events(0).unwrap();
    assert_eq!(e[&5].command, Command::Return);
    assert_eq!(e[&6].command, Command::End);
}

#[test]
fn recursive_call_keeps_the_return_site() {
    let e = seq(&[0x8a, 0, 0, 0, 0xfd]).events(0).unwrap();
    assert_eq!(e.len(), 2);
    assert_eq!(e[&4].command, Command::Return);
}

#[test]
fn child_track_and_main_track_have_separate_ends() {
    let e = seq(&[0xfe, 0, 3, 0x88, 1, 0, 0, 9, 0xff, 0xd4, 2, 0xfc, 0xff])
        .events(0)
        .unwrap();
    assert_eq!(e[&0].command, Command::Allocate(3));
    assert_eq!(
        e[&3].command,
        Command::OpenTrack {
            track: 1,
            target: 9
        }
    );
    assert_eq!(e[&9].command, Command::LoopStart(Literal(2)));
    assert_eq!(e[&11].command, Command::LoopEnd);
    assert_eq!(e.len(), 6);
}

#[test]
fn branch_into_an_operand_is_not_an_independent_event() {
    // The call target would otherwise decode as a valid End.
    let data = [0x8a, 0, 0, 5, 0xc1, 0xff, 0xff];
    assert_eq!(seq(&data).event(5).unwrap().command, Command::End);
    assert!(seq(&data).events(0).is_err());
}

#[test]
fn control_flow_must_stay_in_data() {
    for opcode in [0x89, 0x8a] {
        assert!(seq(&[opcode, 0, 0, 4]).event(0).is_err());
        assert!(seq(&[opcode, 1, 0, 0]).event(0).is_err());
    }
    assert!(seq(&[0x80, 1]).events(0).is_err());
    assert!(seq(&[]).event(usize::MAX).is_err());
}

#[test]
fn truncated_prefixes_and_operands_fail_closed() {
    for data in [
        &[0xa2, 0xa1, 0xe1, 1][..],
        &[0xa0, 0xc0, 0, 1, 0, 2],
        &[0x88, 1, 0, 0, 0],
        &[0xf0, 0x82, 1, 0, 0],
    ] {
        for n in 0..data.len() {
            assert!(seq(&data[..n]).event(0).is_err());
        }
        assert!(seq(data).event(0).is_ok());
    }
    for op in [0x82, 0x8f, 0xfb] {
        assert!(seq(&[op]).event(0).is_err());
    }
}

#[test]
fn timed_control_consumes_the_trailing_duration() {
    let e = seq(&[0xa3, 0xc0, 64, 0, 10, 0xff]).events(0).unwrap();
    assert_eq!(e[&0].time, Some(Literal(10)));
    assert_eq!(e[&5].command, Command::End);
    assert!(seq(&[0xa3, 0xc0, 64, 0]).event(0).is_err());
}

#[test]
fn time_sources_preserve_the_control_value() {
    for (data, time) in [
        (
            &[0xa4, 0xc1, 31, 0, 5, 0, 8][..],
            Operand::Random { min: 5, max: 8 },
        ),
        (&[0xa5, 0xc1, 31, 6], Operand::Variable(6)),
    ] {
        let e = seq(data).event(0).unwrap();
        assert_eq!(e.time, Some(time));
        assert_eq!(
            e.command,
            Command::Control {
                opcode: 0xc1,
                value: Literal(31)
            }
        );
    }
}

#[test]
fn retail_sequence_entry_points_and_branches() {
    let Some(root) = crate::retail_files() else {
        return;
    };
    let data = std::fs::read(root.join("Sound/wii_mj2d_sound.brsar")).unwrap();
    let sounds = Resolver::parse(&data).unwrap();
    let mut counts = [0usize; 3];
    let null_bank = sounds.bank_by_label("BANK_BGM_NULL").unwrap().unwrap();
    assert!(null_bank.instruments.is_empty());
    let mut null_cues = vec![];
    for id in 0..sounds.sound_count() as u32 {
        let cue = sounds.by_id(id).unwrap();
        let Source::Sequence {
            sequence,
            offset,
            bank,
            ..
        } = cue.source
        else {
            continue;
        };
        let events = sequence
            .events(offset)
            .unwrap_or_else(|e| panic!("cue {id} start {offset:#x}: {e}"));
        let null = std::ptr::eq(bank, null_bank);
        if null {
            null_cues.push(id);
        }
        for e in events.values() {
            if let Command::Program(Literal(program)) = e.command {
                assert_eq!(
                    bank.instruments.get(program as usize).is_none(),
                    null,
                    "cue {id} program {program}"
                );
            }
        }
        counts[0] += 1;
        counts[1] += events.len();
        counts[2] += events
            .values()
            .filter(|e| matches!(e.command, Command::Note { .. }))
            .count();
    }
    assert_eq!(counts, [1884, 36943, 7321]);
    assert_eq!(null_cues, (1934..=1967).collect::<Vec<_>>());
}
