//! Prepare arbitrary PCM WAV for ONNX models (16 kHz mono f32), matching transcribe-rs expectations.

use std::path::Path;

use anyhow::{bail, Context, Result};

const TARGET_HZ: u32 = 16_000;

/// Linear resample mono f32 in [-1, 1].
fn resample_mono(input: &[f32], from_hz: u32, to_hz: u32) -> Vec<f32> {
    if from_hz == 0 || input.is_empty() {
        return input.to_vec();
    }
    if from_hz == to_hz {
        return input.to_vec();
    }
    let out_len = ((input.len() as f64) * (to_hz as f64) / (from_hz as f64)).round() as usize;
    let out_len = out_len.max(1);
    let mut out = Vec::with_capacity(out_len);
    for j in 0..out_len {
        let src_pos = (j as f64) * (from_hz as f64) / (to_hz as f64);
        let i0 = src_pos.floor() as usize;
        let i1 = (i0 + 1).min(input.len().saturating_sub(1));
        let t = src_pos - i0 as f64;
        let s = input[i0] as f64 * (1.0 - t) + input[i1] as f64 * t;
        out.push(s.clamp(-1.0, 1.0) as f32);
    }
    out
}

/// Read WAV (common PCM/float layouts), downmix to mono, resample to 16 kHz → f32 samples for `SpeechModel::transcribe`.
pub fn load_wav_for_onnx(path: &Path) -> Result<Vec<f32>> {
    let mut reader =
        hound::WavReader::open(path).with_context(|| format!("open WAV {}", path.display()))?;
    let spec = reader.spec();
    let ch = spec.channels.max(1) as usize;
    let rate = spec.sample_rate;

    let interleaved: Vec<f32> = match (spec.sample_format, spec.bits_per_sample) {
        (hound::SampleFormat::Int, 16) => reader
            .samples::<i16>()
            .map(|s| {
                s.map(|v| v as f32 / i16::MAX as f32)
                    .map_err(|e| anyhow::anyhow!("sample: {e}"))
            })
            .collect::<Result<Vec<_>, _>>()?,
        (hound::SampleFormat::Int, 8) => reader
            .samples::<i8>()
            .map(|s| {
                s.map(|v| v as f32 / i8::MAX as f32)
                    .map_err(|e| anyhow::anyhow!("sample: {e}"))
            })
            .collect::<Result<Vec<_>, _>>()?,
        (hound::SampleFormat::Int, 32) => reader
            .samples::<i32>()
            .map(|s| {
                s.map(|v| v as f32 / i32::MAX as f32)
                    .map_err(|e| anyhow::anyhow!("sample: {e}"))
            })
            .collect::<Result<Vec<_>, _>>()?,
        (hound::SampleFormat::Float, 32) => reader
            .samples::<f32>()
            .map(|s| s.map_err(|e| anyhow::anyhow!("sample: {e}")))
            .collect::<Result<Vec<_>, _>>()?,
        _ => bail!(
            "unsupported WAV (need PCM 8/16/32-bit int or 32-bit float): {:?}, {} bits, {} ch @ {} Hz",
            spec.sample_format,
            spec.bits_per_sample,
            spec.channels,
            rate
        ),
    };

    let mono: Vec<f32> = if ch == 1 {
        interleaved
    } else {
        interleaved
            .chunks(ch)
            .map(|chunk| chunk.iter().copied().sum::<f32>() / chunk.len() as f32)
            .collect()
    };

    Ok(resample_mono(&mono, rate, TARGET_HZ))
}
