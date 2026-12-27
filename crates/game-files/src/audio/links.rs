use super::*;

fn note(wave: i32) -> brsar::Note {
    brsar::Note {
        wave,
        envelope: [0; 4],
        hold: 0,
        original_key: 60,
        volume: 127,
        pan: 64,
        pitch: 1.,
    }
}
fn wave() -> Wave<'static> {
    Wave {
        file: &[],
        format: 2,
        looped: false,
        channels: 1,
        sample_rate: 32000,
        loop_start: 0,
        loop_end: 16,
    }
}

#[test]
fn indexed_key_then_velocity_split_selects_the_boundary_note() {
    let bank = Bank {
        instruments: vec![Region::Indexed {
            first: 60,
            regions: vec![Region::Ranges(vec![
                (63, Region::Note(note(1))),
                (127, Region::Note(note(0))),
            ])],
        }],
        waves: vec![wave(), wave()],
    };
    assert_eq!(bank.voice(0, 60, 63).unwrap().note.wave, 1);
    assert_eq!(bank.voice(0, 60, 64).unwrap().note.wave, 0);
    assert!(bank.voice(0, 59, 64).is_none());
    assert!(bank.voice(0, 61, 64).is_none());
    assert!(bank.voice(0, 60, 128).is_none());
}

#[test]
fn silent_or_missing_bank_sample_never_aliases_wave_zero() {
    let bank = Bank {
        instruments: vec![Region::Note(note(-1)), Region::Note(note(1))],
        waves: vec![wave()],
    };
    for i in [0, 1, usize::MAX] {
        assert!(bank.voice(i, 0, 0).is_none())
    }
}

#[test]
fn bank_validation_distinguishes_silence_from_an_unresolved_region() {
    let mut bank = Bank {
        instruments: vec![Region::Empty, Region::Note(note(-1))],
        waves: vec![],
    };
    bank.validate().unwrap();
    bank.instruments
        .push(Region::Ranges(vec![(127, Region::Note(note(0)))]));
    assert!(bank.validate().is_err());
    bank.waves.push(wave());
    bank.validate().unwrap();
}

#[test]
fn missing_wave_event_note_is_not_playable() {
    let sound = WaveSound {
        pitch: 1.,
        pan: 0,
        surround_pan: 0,
        fx_send: [0; 3],
        main_send: 0,
        tracks: vec![vec![brsar::NoteEvent {
            note: u32::MAX,
            position: 0.,
            length: 1.,
        }]],
        notes: vec![note(0)],
    };
    let source = Source::Wave {
        sound: &sound,
        waves: &[wave()],
    };
    assert!(source.wave_event(0, 0).is_none());
    assert!(source.wave_event(usize::MAX, 0).is_none());
    assert!(source.wave_event(0, usize::MAX).is_none());
}

fn archive() -> Option<Vec<u8>> {
    Some(std::fs::read(crate::retail_files()?.join("Sound/wii_mj2d_sound.brsar")).unwrap())
}

#[test]
fn retail_wave_event_and_player_links() {
    let Some(bytes) = archive() else { return };
    let r = Resolver::parse(&bytes).unwrap();
    let mut totals = [0; 3];
    for id in 0..r.sound_count() as u32 {
        let cue = r.by_id(id).unwrap();
        assert!(r.player(cue.info.player_id).is_some());
        totals[0] += 1;
        if let Source::Wave { sound, .. } = &cue.source {
            totals[1] += 1;
            for (i, track) in sound.tracks.iter().enumerate() {
                for (j, e) in track.iter().enumerate() {
                    let (event, v) = cue.source.wave_event(i, j).unwrap();
                    assert_eq!(event, e);
                    assert!(v.note.pitch.is_finite() && v.wave.sample_rate > 0);
                    totals[2] += 1;
                }
            }
        }
    }
    assert!(r.player(u32::MAX).is_none());
    assert_eq!(totals, [1978, 6, 6]);
}

#[test]
fn retail_bank_programs_and_sample_indices() {
    let Some(bytes) = archive() else { return };
    let r = Resolver::parse(&bytes).unwrap();
    let mut totals = [0; 4];
    let mut notes = vec![];
    for id in 0..r.bank_count() as u32 {
        let bank = r.bank(id).unwrap();
        totals[0] += 1;
        for (program, region) in bank.instruments.iter().enumerate() {
            totals[1] += 1;
            notes.clear();
            region.notes(&mut notes);
            for n in &notes {
                totals[2] += 1;
                if n.wave < 0 {
                    continue;
                }
                let v = voice(n, &bank.waves).unwrap_or_else(|| {
                    panic!("bank {id} program {program} invalid wave {}", n.wave)
                });
                assert!(v.note.pitch.is_finite() && v.wave.channels > 0 && v.wave.sample_rate > 0);
                totals[3] += 1;
            }
            for key in 0..128 {
                for velocity in [0, 64, 127] {
                    let expected = region.note(key, velocity);
                    assert_eq!(bank.voice(program, key, velocity).map(|v| v.note), expected);
                }
            }
        }
    }
    assert_eq!(totals, [61, 1485, 1827, 1827]);
}

#[test]
fn retail_all_group_placements_resolve_sequence_labels_and_instruments() {
    let Some(bytes) = archive() else { return };
    let index = Index::parse(&bytes).unwrap();
    let mut counts = [0; 4];
    for group in &index.archive.groups {
        for item in &group.items {
            let Some((data, waves)) = index.group_file(group, item).unwrap() else {
                continue;
            };
            if data.starts_with(b"RSEQ") {
                let seq = brsar::sequence(data).unwrap();
                counts[0] += 1;
                for (_, offset) in &seq.labels {
                    seq.events(*offset as usize).unwrap();
                    counts[1] += 1;
                }
            } else if data.starts_with(b"RBNK") {
                counts[2] += 1;
                let samples = brsar::waves(waves).unwrap();
                let instruments = brsar::instruments(data).unwrap();
                let mut notes = vec![];
                for instrument in &instruments {
                    instrument.notes(&mut notes);
                }
                for note in notes {
                    if note.wave >= 0 {
                        assert!(voice(note, &samples).is_some());
                    }
                    counts[3] += 1;
                }
            }
        }
    }
    assert_eq!(counts, [109, 2654, 76, 2215]);
}
