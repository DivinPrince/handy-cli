# Transi

Local speech-to-text aligned with [Handy](https://github.com/cjpais/Handy): shared model catalog and SHA-256 checks (`blob.handy.computer`). Thanks to the Handy project for the model ecosystem and ideas — this repository is **inspired by Handy** and does **not** require the Handy desktop app; transcription is included in the shipped binary.

[MIT License](LICENSE)

## Overview

- List, download, and verify models against the same sources Handy uses.
- Transcribe WAV audio with **whisper.cpp** (GGML models) or **ONNX** via [transcribe-rs](https://crates.io/crates/transcribe-rs) (streaming/Parakeet-class models), matching Handy’s stack where applicable.

## Platforms

The project is **Rust-only** and builds on **Windows, macOS, and Linux** (and other targets Rust/your toolchain support). Release artifacts land under `target/release/` as `handy-cli` on Unix-like systems and `handy-cli.exe` on Windows.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (edition 2021 toolchain).
- For GGML models: a **whisper.cpp** build providing `whisper-cli` — install via your OS package manager, build from source, or point **`WHISPER_CPP`** at the binary. Putting a local copy under `tools/whisper-cpp/` also works (e.g. Windows MSVC `Release/`, or a typical CMake `build/` output on macOS/Linux). That directory is optional and not tracked in git.

## Build

```bash
cargo build --release
```

On **macOS** and **Linux** run `./target/release/handy-cli`; on **Windows**, `target\release\handy-cli.exe`.

## Quick start

**macOS / Linux (bash):**

```bash
cargo build --release
./target/release/handy-cli models download small -y
./target/release/handy-cli transcribe audio.wav -m small -l en
```

**Windows (PowerShell):**

```powershell
cargo build --release
.\target\release\handy-cli.exe models download small -y
.\target\release\handy-cli.exe transcribe audio.wav -m small -l en
```

## Model backends

| Models | Engine |
|--------|--------|
| `small`, `medium`, `turbo`, `large`, `breeze-asr` (GGML `.bin`) | **whisper.cpp** — `whisper-cli` on `PATH`, **`WHISPER_CPP`**, or a local `tools/whisper-cpp/...` binary (layout depends on how you built whisper.cpp) |
| Parakeet, Moonshine, SenseVoice, GigaAM, Canary, Cohere (folder layouts from download) | **transcribe-rs** / **ONNX Runtime** — **Windows:** DirectML-enabled build in this repo’s `Cargo.toml`; **macOS:** CoreML acceleration when available; **Linux** (and elsewhere): default ONNX stack (typically CPU; GPU depends on your ONNX Runtime build) |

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
