use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{anyhow, bail, Context, Result};
use clap::ValueEnum;
use transcribe_rs::{TranscriptionResult, TranscriptionSegment};

/// Plain text, SubRip, WebVTT, or compact lines with times (Whisper.cpp SRT or ONNX segments).
#[derive(Clone, Copy, Debug, Default, ValueEnum)]
#[clap(rename_all = "lower")]
pub enum TranscriptFormat {
    /// Plain text, no timestamps (default)
    #[default]
    Text,
    /// SubRip subtitles (.srt)
    Srt,
    /// WebVTT (.vtt)
    Vtt,
    /// One line per cue: `[start → end] text`
    Captions,
}

/// Turn a [`TranscriptionResult`] (e.g. from ONNX) into the requested string shape.
pub fn format_transcription(
    result: &TranscriptionResult,
    format: TranscriptFormat,
    fallback_duration_secs: f32,
) -> String {
    if matches!(format, TranscriptFormat::Text) {
        return result.text.clone();
    }
    let segments = effective_segments(result, fallback_duration_secs);
    match format {
        TranscriptFormat::Srt => segments_to_srt(&segments),
        TranscriptFormat::Vtt => segments_to_vtt(&segments),
        TranscriptFormat::Captions => segments_to_captions_from_segments(&segments),
        TranscriptFormat::Text => unreachable!(),
    }
}

fn effective_segments(
    result: &TranscriptionResult,
    fallback_duration_secs: f32,
) -> Vec<TranscriptionSegment> {
    if let Some(segs) = &result.segments {
        if !segs.is_empty() {
            return segs.clone();
        }
    }
    if result.text.trim().is_empty() {
        return Vec::new();
    }
    vec![TranscriptionSegment {
        start: 0.0,
        end: fallback_duration_secs.max(0.01),
        text: result.text.clone(),
    }]
}

fn fmt_srt_timestamp(seconds: f32) -> String {
    let ms_total = (seconds.max(0.0) * 1000.0).round() as u64;
    let h = ms_total / 3_600_000;
    let m = (ms_total % 3_600_000) / 60_000;
    let s = (ms_total % 60_000) / 1000;
    let ms = ms_total % 1000;
    format!("{h:02}:{m:02}:{s:02},{ms:03}")
}

fn fmt_vtt_timestamp(seconds: f32) -> String {
    let ms_total = (seconds.max(0.0) * 1000.0).round() as u64;
    let h = ms_total / 3_600_000;
    let m = (ms_total % 3_600_000) / 60_000;
    let s = (ms_total % 60_000) / 1000;
    let ms = ms_total % 1000;
    format!("{h:02}:{m:02}:{s:02}.{ms:03}")
}

fn segments_to_srt(segments: &[TranscriptionSegment]) -> String {
    let mut out = String::new();
    for (i, seg) in segments.iter().enumerate() {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n",
            i + 1,
            fmt_srt_timestamp(seg.start),
            fmt_srt_timestamp(seg.end),
            seg.text.trim()
        ));
    }
    out.trim_end().to_string()
}

fn segments_to_vtt(segments: &[TranscriptionSegment]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for (i, seg) in segments.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            fmt_vtt_timestamp(seg.start),
            fmt_vtt_timestamp(seg.end),
            seg.text.trim()
        ));
    }
    out.trim_end().to_string()
}

fn segments_to_captions_from_segments(segments: &[TranscriptionSegment]) -> String {
    segments
        .iter()
        .map(|s| {
            format!(
                "[{} → {}] {}",
                fmt_vtt_timestamp(s.start),
                fmt_vtt_timestamp(s.end),
                s.text.trim()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl TranscriptFormat {
    fn whisper_outputs_txt(self) -> bool {
        matches!(self, TranscriptFormat::Text)
    }

    fn whisper_needs_srt(self) -> bool {
        matches!(self, TranscriptFormat::Srt | TranscriptFormat::Captions)
    }
}

/// Turn standard SRT into compact, terminal-friendly caption lines.
fn srt_to_captions_lines(srt: &str) -> String {
    let normalized = srt.replace("\r\n", "\n");
    let mut blocks: Vec<String> = Vec::new();
    for block in normalized.split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let lines: Vec<&str> = block.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }

        let mut lines = lines;
        if lines[0].chars().all(|c| c.is_ascii_digit()) {
            lines.remove(0);
        }
        if lines.is_empty() {
            continue;
        }

        let time_line = lines[0];
        let Some((start, end)) = parse_srt_time_range(time_line) else {
            continue;
        };

        let text: String = lines[1..].join(" ").trim().to_string();
        if text.is_empty() {
            continue;
        }
        blocks.push(format!("[{start} → {end}] {text}"));
    }
    blocks.join("\n")
}

fn parse_srt_time_range(line: &str) -> Option<(String, String)> {
    let (left, rest) = line.split_once("-->")?;
    let start_raw = left.trim();
    let end_raw = rest
        .trim()
        .split_whitespace()
        .next()?;

    Some((
        start_raw.replace(',', "."),
        end_raw.replace(',', "."),
    ))
}

fn whisper_cli_filename() -> &'static str {
    if cfg!(windows) {
        "whisper-cli.exe"
    } else {
        "whisper-cli"
    }
}

/// Prebuilt layout: unzip `whisper-bin-x64.zip` from whisper.cpp releases into `tools/whisper-cpp/`.
fn bundled_whisper_path(base: &Path) -> PathBuf {
    base.join("tools")
        .join("whisper-cpp")
        .join("Release")
        .join(whisper_cli_filename())
}

fn bundled_whisper_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();

    if let Ok(cwd) = std::env::current_dir() {
        out.push(bundled_whisper_path(&cwd));
    }

    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent().map(Path::to_path_buf);
        for _ in 0..8 {
            let Some(ref d) = dir else {
                break;
            };
            out.push(bundled_whisper_path(d));
            dir = d.parent().map(Path::to_path_buf);
        }
    }

    out
}

fn find_whisper_in_path() -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        for name in ["whisper-cli", "whisper-cli.exe", "main", "main.exe"] {
            let p = dir.join(name);
            if p.is_file() {
                return p.canonicalize().ok().or(Some(p));
            }
        }
    }
    None
}

pub fn resolve_whisper_cpp(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(p) = explicit {
        if p.is_file() {
            return Ok(p.canonicalize()?);
        }
        bail!("whisper-cpp binary not found: {:?}", p);
    }
    if let Ok(env_path) = std::env::var("WHISPER_CPP") {
        let p = PathBuf::from(env_path);
        if p.is_file() {
            return Ok(p.canonicalize()?);
        }
    }
    if let Some(p) = find_whisper_in_path() {
        return Ok(p);
    }
    for p in bundled_whisper_candidates() {
        if p.is_file() {
            return Ok(p.canonicalize()?);
        }
    }
    Err(anyhow!(
        "whisper.cpp CLI not found.\n\
         \n\
         • Windows: download whisper-bin-x64.zip from \
           https://github.com/ggml-org/whisper.cpp/releases/latest \
           and extract to this repo as tools\\whisper-cpp\\\n\
         • Or add whisper-cli to PATH, or set WHISPER_CPP to the full path to whisper-cli."
    ))
}

pub fn transcribe_whisper_cpp(
    audio: &Path,
    model_bin: &Path,
    whisper_bin: &Path,
    language: Option<&str>,
    threads: u32,
    format: TranscriptFormat,
) -> Result<String> {
    if !audio.is_file() {
        bail!("Audio file not found: {:?}", audio);
    }
    if !model_bin.is_file() {
        bail!("Model file not found: {:?}", model_bin);
    }

    // whisper-cli uses a temp cwd for outputs; paths must be absolute.
    let audio_abs = audio
        .canonicalize()
        .with_context(|| format!("resolve audio path {:?}", audio))?;
    let model_abs = model_bin
        .canonicalize()
        .with_context(|| format!("resolve model path {:?}", model_bin))?;

    let work = tempfile::tempdir().context("temp work dir")?;
    let work_path = work.path();

    let mut cmd = Command::new(whisper_bin);
    cmd.current_dir(work_path)
        .arg("-m")
        .arg(model_abs.as_os_str())
        .arg("-f")
        .arg(audio_abs.as_os_str())
        .arg("-of")
        .arg("out")
        .arg("-np")
        .arg("-nt");

    if format.whisper_outputs_txt() {
        cmd.arg("-otxt");
    } else if format.whisper_needs_srt() {
        cmd.arg("-osrt");
    } else {
        cmd.arg("-ovtt");
    }

    cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if let Some(l) = language {
        cmd.arg("-l").arg(l);
    }
    if threads > 0 {
        cmd.arg("-t").arg(threads.to_string());
    }

    let out = cmd.output().with_context(|| format!("run {:?}", whisper_bin))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let err = format!("{stderr}{stdout}").trim().to_string();
        bail!("whisper.cpp failed ({}): {}", out.status, err);
    }

    let (rel_path, post_process): (&str, fn(String) -> String) = match format {
        TranscriptFormat::Text => ("out.txt", |s| s),
        TranscriptFormat::Srt => ("out.srt", |s| s),
        TranscriptFormat::Vtt => ("out.vtt", |s| s),
        TranscriptFormat::Captions => ("out.srt", |s| srt_to_captions_lines(&s)),
    };

    let out_path = work_path.join(rel_path);
    if !out_path.is_file() {
        bail!("Expected transcript at {:?}", out_path);
    }

    let mut s = String::new();
    std::fs::File::open(&out_path)?.read_to_string(&mut s)?;
    let s = s.trim().to_string();
    Ok(post_process(s))
}
