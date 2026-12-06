use super::{BrstmAudio, BrstmCodec, Error};
use crate::audio::{PcmMixer, PcmVoice};

const HEAD: usize = 0x40;
const REFERENCES: usize = HEAD + 8;
const DATA: usize = REFERENCES + 0xD0;
const PAYLOAD: usize = DATA + 0x20;

fn stream(codec: u8, samples: [usize; 2], full: [&[u8]; 2], tail: [&[u8]; 2]) -> Vec<u8> {
    let tail_stride = 8;
    let len = PAYLOAD + 2 * (full[0].len() + tail_stride);
    let mut file = vec![0; len];
    file[..8].copy_from_slice(b"RSTM\xFE\xFF\x01\x00");
    file[HEAD..HEAD + 4].copy_from_slice(b"HEAD");
    file[DATA..DATA + 4].copy_from_slice(b"DATA");
    let info = REFERENCES + 0x18;
    file[info..info + 6].copy_from_slice(&[codec, 1, 2, 0, 0x7D, 0]);
    for (at, value) in [
        (0x08, len),
        (0x0C, 0x0040_0002),
        (0x10, HEAD),
        (0x14, DATA - HEAD),
        (0x20, DATA),
        (0x24, len - DATA),
        (HEAD + 4, DATA - HEAD),
        (DATA + 4, len - DATA),
        (DATA + 8, PAYLOAD - DATA - 8),
        (REFERENCES, 0x0100_0000),
        (REFERENCES + 4, info - REFERENCES),
        (info + 8, 3),
        (info + 0x0C, samples[0] + samples[1]),
        (info + 0x10, PAYLOAD),
        (info + 0x14, 2),
        (info + 0x18, full[0].len()),
        (info + 0x1C, samples[0]),
        (info + 0x20, tail[0].len()),
        (info + 0x24, samples[1]),
        (info + 0x28, tail_stride),
    ] {
        file[at..at + 4].copy_from_slice(&(value as u32).to_be_bytes());
    }
    if codec == 2 {
        let channel_table = REFERENCES + 0x50;
        let mut reference = |at: usize, target: usize| {
            file[at] = 1;
            file[at + 4..at + 8].copy_from_slice(&(target as u32).to_be_bytes());
        };
        reference(REFERENCES + 0x10, 0x50);
        reference(channel_table + 4, 0x64);
        reference(channel_table + 12, 0x6C);
        reference(REFERENCES + 0x64, 0x74);
        reference(REFERENCES + 0x6C, 0xA2);
        file[channel_table] = 2;
        let left = REFERENCES + 0x74;
        let right = REFERENCES + 0xA2;
        for (at, value) in [
            (left + 4, 2048i16),
            (left + 0x22, 0x10),
            (left + 0x24, 10),
            (left + 0x26, 3),
            (right + 6, 2048),
            (right + 8, 2048),
            (right + 0x22, 0x10),
            (right + 0x24, -5),
            (right + 0x26, 7),
        ] {
            file[at..at + 2].copy_from_slice(&value.to_be_bytes());
        }
    }
    let tail_at = PAYLOAD + 2 * full[0].len();
    file[tail_at..].fill(0xA5);
    for channel in 0..2 {
        let start = PAYLOAD + channel * full[0].len();
        file[start..start + full[channel].len()].copy_from_slice(full[channel]);
        let start = tail_at + channel * tail_stride;
        file[start..start + tail[channel].len()].copy_from_slice(tail[channel]);
    }
    file
}

#[test]
fn native_brstm_decodes_all_codecs_into_host_pcm() {
    let pcm8 = stream(
        0,
        [4, 2],
        [&[0x80, 1, 0xFF, 0x7F], &[0x70, 0x90, 0, 0x23]],
        [&[0xC0, 0x40], &[2, 0xFE]],
    );
    let pcm16 = stream(
        1,
        [4, 2],
        [
            &[0x80, 0, 0, 1, 0xFF, 0xFE, 0x7F, 0xFF],
            &[0x10, 0x34, 0xF0, 2, 0, 0, 0, 0x12],
        ],
        [&[0xC0, 0x20, 0x40, 1], &[0, 2, 0xFF, 0xFD]],
    );
    let adpcm = stream(
        2,
        [14, 3],
        [
            &[0x10, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11],
            &[0x10, 0xF2, 0xF2, 0xF2, 0xF2, 0xF2, 0xF2, 0xF2],
        ],
        [&[0x11, 0x3F, 0x87], &[0x2F, 0x78, 1]],
    );
    for (codec, file, expected) in [
        (
            BrstmCodec::Pcm8,
            &pcm8,
            [
                &[-32768, 256, -256, 32512, -16384, 16384][..],
                &[28672, -28672, 0, 8960, 512, -512],
            ],
        ),
        (
            BrstmCodec::Pcm16,
            &pcm16,
            [
                &[-32768, 1, -2, 32767, -16352, 16385],
                &[4148, -4094, 0, 18, 2, -3],
            ],
        ),
        (
            BrstmCodec::DspAdpcm,
            &adpcm,
            [
                // The left predictor adds each residual to the previous sample.
                // Its tail starts at 24 and doubles the three signed residuals.
                &[
                    11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 30, 28, 12,
                ],
                // The right full block uses the sample from two steps before.
                // Its tail uses the last clipped sample as its next prediction.
                &[
                    6, -3, 5, -1, 4, 1, 3, 3, 2, 5, 1, 7, 0, 9, 32767, -32768, -32768,
                ],
            ],
        ),
    ] {
        let stream = BrstmAudio::parse(file).unwrap();
        assert_eq!(stream.codec(), codec);
        assert_eq!(stream.channel_count(), 2);
        assert_eq!(stream.sample_rate(), 32_000);
        let samples = expected[0].len();
        assert_eq!(stream.sample_count() as usize, samples);
        assert_eq!(stream.loop_start(), Some(3));
        let mut decoded = [[123; 18]; 2];
        for (channel, output) in decoded.iter_mut().enumerate() {
            assert_eq!(stream.decode_channel_into(channel, output), Ok(samples));
            assert_eq!(&output[..samples], expected[channel]);
            assert!(output[samples..].iter().all(|&value| value == 123));
            if codec != BrstmCodec::DspAdpcm {
                let mut cycle = [123; 18];
                assert_eq!(
                    stream.decode_loop_channel_into(channel, &mut cycle),
                    Ok(samples - 3)
                );
                assert_eq!(&cycle[..samples - 3], &expected[channel][3..]);
                assert!(cycle[samples - 3..].iter().all(|&value| value == 123));
            }
        }
        let mut mixer = PcmMixer::new(2);
        mixer
            .start(PcmVoice::new(&decoded[0][..samples]), [0x8000, 0])
            .unwrap();
        mixer
            .start(PcmVoice::new(&decoded[1][..samples]), [0, 0x8000])
            .unwrap();
        let mut pcm = [[123; 2]; 18];
        mixer.render(&mut pcm);
        for (frame, (&left, &right)) in pcm.iter().zip(expected[0].iter().zip(expected[1])) {
            assert_eq!(*frame, [left, right]);
        }
        assert_eq!(pcm[samples], [0, 0]);

        let mut too_short = [123; 18];
        assert_eq!(
            stream.decode_channel_into(0, &mut too_short[..samples - 1]),
            Err(Error::ShortOutput)
        );
        assert_eq!(
            stream.decode_channel_into(2, &mut too_short),
            Err(Error::InvalidBlock)
        );
        assert_eq!(too_short, [123; 18]);
    }

    let mut bad_tail = adpcm;
    bad_tail[PAYLOAD + 16 + 8] = 0x80;
    let stream = BrstmAudio::parse(&bad_tail).unwrap();
    let mut output = [123; 18];
    assert_eq!(
        stream.decode_channel_into(1, &mut output),
        Err(Error::InvalidBlock)
    );
    assert_eq!(output, [123; 18]);
    assert_eq!(stream.decode_channel_into(0, &mut output), Ok(17));
}

#[test]
fn native_brstm_restarts_dsp_adpcm_with_the_authored_loop_context() {
    let mut file = stream(
        2,
        [14, 3],
        [
            &[0x10, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11],
            &[0x10, 0xF2, 0xF2, 0xF2, 0xF2, 0xF2, 0xF2, 0xF2],
        ],
        [&[0x12, 0xF3, 0], &[0x12, 0xFF, 0x10]],
    );
    let left_loop = REFERENCES + 0x74 + 0x28;
    file[left_loop..left_loop + 6].copy_from_slice(&[0, 0x11, 0, 100, 0xFF, 0xF9]);
    let right_loop = REFERENCES + 0xA2 + 0x28;
    file[right_loop..right_loop + 6].copy_from_slice(&[0, 0x10, 0xFF, 0xF4, 0, 30]);
    let marker = REFERENCES + 0x18 + 8;

    for (start, expected) in [
        (
            3u32,
            [
                // +2 per remaining nibble, then the terminal frame changes scale to 4.
                &[
                    102, 104, 106, 108, 110, 112, 114, 116, 118, 120, 122, 118, 130, 130,
                ][..],
                // The right taps select the sample from two steps before.
                &[
                    32, -13, 34, -14, 36, -15, 38, -16, 40, -17, 42, -21, 38, -17,
                ],
            ],
        ),
        // Even at the first nibble of a frame, a wrap uses the HEAD
        // predictor and scale in place of the terminal frame's header.
        (14, [&[98, 104, 104], &[29, -13, 30]]),
    ] {
        file[marker..marker + 4].copy_from_slice(&start.to_be_bytes());
        let stream = BrstmAudio::parse(&file).unwrap();
        let count = expected[0].len();
        let mut output = [[123; 18]; 2];
        for (channel, (cycle, expected)) in output.iter_mut().zip(expected).enumerate() {
            assert_eq!(stream.decode_loop_channel_into(channel, cycle), Ok(count));
            assert_eq!(&cycle[..count], expected);
            assert!(cycle[count..].iter().all(|&value| value == 123));
            let mut first_pass = [123; 17];
            assert_eq!(stream.decode_channel_into(channel, &mut first_pass), Ok(17));
            assert_ne!(&first_pass[start as usize..], expected);
        }
        let mut mixer = PcmMixer::new(2);
        for (samples, gains) in output.iter().zip([[0x8000, 0], [0, 0x8000]]) {
            let loop_voice = PcmVoice::with_loop(&samples[..count], 0..count).unwrap();
            mixer.start(loop_voice, gains).unwrap();
        }
        let mut pcm = [[0; 2]; 29];
        mixer.render(&mut pcm[..13]);
        mixer.render(&mut pcm[13..]);
        for (index, frame) in pcm.iter().enumerate() {
            let sample = index % count;
            assert_eq!(*frame, [expected[0][sample], expected[1][sample]]);
        }
        let mut short = [123; 18];
        assert_eq!(
            stream.decode_loop_channel_into(0, &mut short[..count - 1]),
            Err(Error::ShortOutput)
        );
        assert_eq!(
            stream.decode_loop_channel_into(2, &mut short),
            Err(Error::InvalidBlock)
        );
        assert_eq!(short, [123; 18]);
    }

    let mut output = [123; 18];
    file[marker..marker + 4].copy_from_slice(&3u32.to_be_bytes());
    file[PAYLOAD + 16 + 8] = 0x80;
    let malformed = BrstmAudio::parse(&file).unwrap();
    assert_eq!(
        malformed.decode_loop_channel_into(1, &mut output),
        Err(Error::InvalidBlock)
    );
    assert_eq!(output, [123; 18]);

    file[REFERENCES + 0x18 + 1] = 0;
    let one_shot = BrstmAudio::parse(&file).unwrap();
    assert_eq!(
        one_shot.decode_loop_channel_into(0, &mut output),
        Err(Error::InvalidBlock)
    );
    assert_eq!(output, [123; 18]);
}
