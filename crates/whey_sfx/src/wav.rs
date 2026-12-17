//! 16-bit PCM RIFF/WAVE encoding.

const HEADER_LEN: usize = 44;
/// Largest sample count whose data chunk still fits the 32-bit RIFF size fields.
const MAX_SAMPLES: usize = (u32::MAX as usize - (HEADER_LEN - 8)) / 2;

/// Encode mono samples as a complete 16-bit PCM WAV file.
///
/// Samples are clamped to `[-1, 1]` (no wrap-around); NaN becomes silence.
pub fn encode_wav(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let samples = &samples[..samples.len().min(MAX_SAMPLES)];
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(HEADER_LEN + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&sample_rate.saturating_mul(2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let v = if s.is_nan() { 0.0 } else { s.clamp(-1.0, 1.0) };
        out.extend_from_slice(&((v * 32767.0).round() as i16).to_le_bytes());
    }
    out
}

/// Decode a RIFF/WAVE file to mono samples in `[-1, 1]` plus its sample rate.
///
/// Handles PCM 8/16/24/32-bit and IEEE float 32/64-bit (plain or `WAVE_FORMAT_EXTENSIBLE`),
/// any channel count (averaged to mono), and skips unknown chunks.
pub fn decode_wav(bytes: &[u8]) -> Result<(Vec<f32>, u32), String> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a RIFF/WAVE file".into());
    }
    let u16_at = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
    let u32_at = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut pos = 12;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let len = u32_at(bytes, pos + 4) as usize;
        let body = &bytes[pos + 8..(pos + 8).saturating_add(len).min(bytes.len())];
        if id == b"fmt " {
            if body.len() < 16 {
                return Err("fmt chunk too short".into());
            }
            let mut tag = u16_at(body, 0);
            if tag == 0xFFFE && body.len() >= 26 {
                tag = u16_at(body, 24);
            }
            fmt = Some((tag, u16_at(body, 2), u32_at(body, 4), u16_at(body, 14)));
        } else if id == b"data" {
            let (tag, channels, rate, bits) = fmt.ok_or("data before fmt")?;
            if channels == 0 || rate == 0 {
                return Err("no channels or sample rate".into());
            }
            let width = usize::from(bits / 8);
            let read: fn(&[u8]) -> f32 = match (tag, bits) {
                (1, 8) => |b| (f32::from(b[0]) - 128.0) / 128.0,
                (1, 16) => |b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0,
                (1, 24) => |b| (i32::from_le_bytes([0, b[0], b[1], b[2]]) >> 8) as f32 / 8_388_608.0,
                (1, 32) => |b| (f64::from(i32::from_le_bytes([b[0], b[1], b[2], b[3]])) / 2_147_483_648.0) as f32,
                (3, 32) => |b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                (3, 64) => |b| f64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]]) as f32,
                _ => return Err(format!("unsupported format {tag} with {bits}-bit samples (use PCM or float WAV)")),
            };
            let frame = width * usize::from(channels);
            let samples = body
                .chunks_exact(frame)
                .map(|f| {
                    let sum: f32 = f.chunks_exact(width).map(read).sum();
                    let s = sum / f32::from(channels);
                    if s.is_finite() { s.clamp(-1.0, 1.0) } else { 0.0 }
                })
                .collect();
            return Ok((samples, rate));
        }
        pos += 8 + len + (len & 1);
    }
    Err("no data chunk".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_what_it_encodes() {
        let s: Vec<f32> = (0..100).map(|i| (i as f32 / 50.0) - 1.0).collect();
        let (back, rate) = decode_wav(&encode_wav(&s, 22_050)).unwrap();
        assert_eq!(rate, 22_050);
        assert_eq!(back.len(), s.len());
        assert!(s.iter().zip(&back).all(|(a, b)| (a - b).abs() < 1e-4));
        assert!(decode_wav(b"RIFF\0\0\0\0WAVE").is_err());
        assert!(decode_wav(b"not a wav").is_err());
    }
}
