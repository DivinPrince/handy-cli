//! ONNX engines via [transcribe-rs](https://crates.io/crates/transcribe-rs) (same stack as Handy).

use std::path::Path;

use anyhow::{bail, Context, Result};
use transcribe_rs::onnx::canary::CanaryModel;
use transcribe_rs::onnx::cohere::CohereModel;
use transcribe_rs::onnx::gigaam::GigaAMModel;
use transcribe_rs::onnx::moonshine::{MoonshineModel, MoonshineVariant, StreamingModel};
use transcribe_rs::onnx::parakeet::{ParakeetModel, ParakeetParams, TimestampGranularity};
use transcribe_rs::onnx::sense_voice::SenseVoiceModel;
use transcribe_rs::onnx::Quantization;
use transcribe_rs::{SpeechModel, TranscribeError, TranscribeOptions, TranscriptionResult};

use crate::audio_prep::load_wav_for_onnx;
use crate::catalog::Model;
use crate::transcribe::{format_transcription, TranscriptFormat};

fn opts(language: Option<&str>, translate: bool) -> TranscribeOptions {
    TranscribeOptions {
        language: language.map(|s| s.to_string()),
        translate,
        ..Default::default()
    }
}

fn map_err(e: TranscribeError) -> anyhow::Error {
    anyhow::anyhow!("{e}")
}

pub fn transcribe_onnx(
    meta: &Model,
    model_path: &Path,
    audio: &Path,
    language: Option<&str>,
    onnx_threads: usize,
    format: TranscriptFormat,
) -> Result<String> {
    let audio = audio
        .canonicalize()
        .with_context(|| format!("audio path {:?}", audio))?;
    let model_path = model_path
        .canonicalize()
        .with_context(|| format!("model path {:?}", model_path))?;

    let samples = load_wav_for_onnx(&audio)?;
    let duration_sec = samples.len() as f32 / 16_000.0;
    let o = opts(language, false);
    let q = Quantization::Int8;

    let result: TranscriptionResult = match meta.engine {
        "parakeet" => {
            let mut m = ParakeetModel::load(&model_path, &q).map_err(map_err)?;
            m.transcribe_with(
                &samples,
                &ParakeetParams {
                    language: language.map(|s| s.to_string()),
                    timestamp_granularity: Some(TimestampGranularity::Segment),
                },
            )
            .map_err(map_err)?
        }
        "moonshine" => {
            let mut m =
                MoonshineModel::load(&model_path, MoonshineVariant::Base, &q).map_err(map_err)?;
            m.transcribe(&samples, &o).map_err(map_err)?
        }
        "moonshine_streaming" => {
            let mut m = StreamingModel::load(&model_path, onnx_threads, &q).map_err(map_err)?;
            m.transcribe(&samples, &o).map_err(map_err)?
        }
        "sense_voice" => {
            let mut m = SenseVoiceModel::load(&model_path, &q).map_err(map_err)?;
            m.transcribe(&samples, &o).map_err(map_err)?
        }
        "gigaam" => {
            let mut m = GigaAMModel::load(&model_path, &q).map_err(map_err)?;
            m.transcribe(&samples, &o).map_err(map_err)?
        }
        "canary" => {
            let mut m = CanaryModel::load(&model_path, &q).map_err(map_err)?;
            m.transcribe(&samples, &o).map_err(map_err)?
        }
        "cohere" => {
            let mut m = CohereModel::load(&model_path, &q).map_err(map_err)?;
            m.transcribe(&samples, &o).map_err(map_err)?
        }
        "whisper" => bail!("internal: use whisper-cli for GGML models"),
        other => bail!("unsupported ONNX engine id: {other}"),
    };

    Ok(format_transcription(&result, format, duration_sec))
}
