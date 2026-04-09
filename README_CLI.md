# handy-cli (Rust)

Inspired by [Handy](https://github.com/cjpais/Handy) — thank you to that project for the model ecosystem and ideas. This CLI stays aligned with Handy (same model URLs and SHA-256 as `blob.handy.computer`). **No Handy desktop app required** — transcription is built into this binary.

Licensed under the [MIT License](LICENSE).

## Runtimes

| Models | Engine |
|--------|--------|
| `small`, `medium`, `turbo`, `large`, `breeze-asr` (GGML `.bin`) | **whisper.cpp** (`whisper-cli` on `PATH`, `WHISPER_CPP`, or `tools/whisper-cpp/Release/` in the repo) |
| Parakeet, Moonshine, SenseVoice, GigaAM, Canary, Cohere (downloaded folders) | **[transcribe-rs](https://crates.io/crates/transcribe-rs)** ONNX (same library Handy uses) — on Windows builds with DirectML when available |

## Build

```bash
cargo build --release
```

Binary: `target/release/handy-cli` (Windows: `handy-cli.exe`).

## Usage

```text
handy-cli models list [--dir PATH] [--also-desktop]
handy-cli models path [--dir PATH]
handy-cli models download [MODEL_ID] [--dir PATH] [-y]
handy-cli transcribe AUDIO.wav [-m MODEL_ID] [--dir PATH] [-l en] [--whisper-cpp PATH] [-t 4] [-o out.txt]
handy-cli version
```

- **`HANDY_CLI_MODELS`**: default models directory.
- **`WHISPER_CPP`**: whisper.cpp CLI path (only for GGML models).
- **`--dir`**: override models folder.
- **`--threads` / `-t`**: whisper.cpp thread count; for ONNX streaming models, ONNX thread hint.

**ONNX models:** `handy-cli` accepts common **WAV** layouts (16/32-bit PCM or 32-bit float), **any channel count** (downmixed to mono), and **any sample rate** (resampled to 16 kHz with linear interpolation). For non-WAV sources, convert with ffmpeg first.

## Examples

```powershell
handy-cli models download small -y
handy-cli transcribe audio.wav -m small -l en

handy-cli models download parakeet-tdt-0.6b-v3 -y
handy-cli transcribe audio.wav -m parakeet-tdt-0.6b-v3
```

## Notes

- `models list` shows a `runtime` column: `whisper-cli` vs `onnx`.
- Large ONNX models need enough RAM/VRAM; first load can be slow.
