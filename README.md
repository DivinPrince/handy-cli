# Transi

Local speech-to-text aligned with [Handy](https://github.com/cjpais/Handy): shared model catalog and SHA-256 checks (`blob.handy.computer`). Thanks to the Handy project for the model ecosystem and ideas — this repository is **inspired by Handy** and does **not** require the Handy desktop app; transcription is included in the shipped binary.

[MIT License](LICENSE)

## Overview

- List, download, and verify models against the same sources Handy uses.
- Transcribe WAV audio with **whisper.cpp** (GGML models) or **ONNX** via [transcribe-rs](https://crates.io/crates/transcribe-rs) (streaming/Parakeet-class models), matching Handy’s stack where applicable.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (edition 2021 toolchain).
- For GGML models: **whisper.cpp** — either `whisper-cli` on your `PATH`, the `WHISPER_CPP` executable, or a local build under `tools/whisper-cpp/Release/` (optional; not tracked in git).

## Build

```bash
cargo build --release
```

Artifact: `target/release/handy-cli` (Windows: `handy-cli.exe`).

## Quick start

```powershell
cargo build --release
.\target\release\handy-cli.exe models download small -y
.\target\release\handy-cli.exe transcribe audio.wav -m small -l en
```

## Model backends

| Models | Engine |
|--------|--------|
| `small`, `medium`, `turbo`, `large`, `breeze-asr` (GGML `.bin`) | **whisper.cpp** — `whisper-cli` / `WHISPER_CPP` / `tools/whisper-cpp/Release/` |
| Parakeet, Moonshine, SenseVoice, GigaAM, Canary, Cohere (folder layouts from download) | **transcribe-rs** ONNX — on Windows, DirectML when available |

`models list` shows a **runtime** column: `whisper-cli` vs `onnx`.

## Usage

```text
handy-cli models list [--dir PATH] [--also-desktop]
handy-cli models path [--dir PATH]
handy-cli models download [MODEL_ID] [--dir PATH] [-y]
handy-cli transcribe AUDIO.wav [-m MODEL_ID] [--dir PATH] [-l en] [--whisper-cpp PATH] [-t 4] [-o out.txt]
handy-cli version
```

### Environment

| Variable | Purpose |
|----------|---------|
| `HANDY_CLI_MODELS` | Default models directory |
| `WHISPER_CPP` | Path to whisper.cpp executable (GGML models only) |

Flags: `--dir` overrides the models folder; `-t` / `--threads` sets whisper.cpp thread count or an ONNX thread hint for streaming models.

### Audio

For ONNX models, **WAV** input supports common PCM layouts (16/32-bit integer, 32-bit float), any channel count (mixed down to mono), and any sample rate (resampled to 16 kHz). For other containers or codecs, convert with **ffmpeg** first.

## Notes

- Large ONNX models need sufficient RAM/VRAM; the first load can be slow.
