use crate::stream::StreamError;

/// Decode PCM16 mono/stereo, skipping RIFF metadata and its alignment bytes.
pub(crate) fn decode(bytes: &[u8]) -> Result<(u32, Vec<Vec<i16>>), StreamError> {
    let bad = StreamError::InvalidWav;
    if bytes.get(..4) != Some(b"RIFF") || bytes.get(8..12) != Some(b"WAVE") {
        return Err(bad);
    }
    let end = (word(bytes, 4).ok_or(bad)? as usize)
        .checked_add(8)
        .ok_or(bad)?;
    let mut body = bytes.get(12..end).ok_or(bad)?;
    let (mut format, mut data) = (None, None);
    while !body.is_empty() {
        let kind = body.get(..4).ok_or(bad)?;
        let size = word(body, 4).ok_or(bad)? as usize;
        let end = size.checked_add(8).ok_or(bad)?;
        let chunk = body.get(8..end).ok_or(bad)?;
        match kind {
            b"fmt " if format.is_none() => format = Some(chunk),
            b"data" if data.is_none() => data = Some(chunk),
            b"fmt " | b"data" => return Err(bad),
            _ => {}
        }
        body = body
            .get(end.checked_add(size & 1).ok_or(bad)?..)
            .ok_or(bad)?;
    }

    let format = format.ok_or(bad)?;
    let data = data.ok_or(bad)?;
    let channels = usize::from(short(format, 2).ok_or(bad)?);
    let rate = word(format, 4).ok_or(bad)?;
    let align = u32::from(short(format, 12).ok_or(bad)?);
    if short(format, 0) != Some(1)
        || !(1..=2).contains(&channels)
        || rate == 0
        || short(format, 14) != Some(16)
        || align as usize != channels * 2
        || rate.checked_mul(align) != word(format, 8)
        || data.is_empty()
        || !data.len().is_multiple_of(align as usize)
    {
        return Err(bad);
    }
    let frames = data.len() / align as usize;
    let mut pcm = (0..channels)
        .map(|_| Vec::with_capacity(frames))
        .collect::<Vec<_>>();
    for frame in data.chunks_exact(align as usize) {
        for (out, &word) in pcm.iter_mut().zip(frame.as_chunks::<2>().0) {
            out.push(i16::from_le_bytes(word));
        }
    }
    Ok((rate, pcm))
}

fn short(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
