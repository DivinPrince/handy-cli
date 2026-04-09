mod audio_prep;
mod catalog;
mod download;
mod native_transcribe;
mod paths;
mod transcribe;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use dialoguer::{theme::ColorfulTheme, Confirm, Input};

use catalog::{by_id, transcribe_stack, uses_whisper_cpp, MODELS};
use download::{download_model, is_downloaded, model_local_path};
use native_transcribe::transcribe_onnx;
use paths::{handy_desktop_models_dir, resolve_models_root};
use transcribe::{resolve_whisper_cpp, transcribe_whisper_cpp, TranscriptFormat};

/// Handy-inspired CLI: list/download models (blob.handy.computer), transcribe with whisper.cpp.
#[derive(Parser)]
#[command(name = "handy-cli", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Model catalog and downloads
    #[command(subcommand)]
    Models(ModelsCmd),
    /// Transcribe an audio file using whisper.cpp and a GGML model
    Transcribe {
        /// Audio file (WAV recommended)
        audio: PathBuf,
        #[arg(short = 'm', long, default_value = "small")]
        model: String,
        /// Models directory (default: app data; HANDY_CLI_MODELS overrides)
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(short = 'l', long)]
        language: Option<String>,
        /// Path to whisper.cpp binary
        #[arg(long = "whisper-cpp")]
        whisper_cpp: Option<PathBuf>,
        #[arg(short = 't', long, default_value = "0")]
        threads: u32,
        /// Transcript shape: plain text, subtitles (srt/vtt), or compact captions with times
        #[arg(long, value_enum, default_value_t = TranscriptFormat::Text)]
        format: TranscriptFormat,
        /// Write transcript to file instead of stdout
        #[arg(short = 'o', long)]
        output: Option<PathBuf>,
    },
    /// Print version
    Version,
}

#[derive(Subcommand)]
enum ModelsCmd {
    /// List models and download status
    List {
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long)]
        also_desktop: bool,
    },
    /// Print resolved models directory
    Path {
        #[arg(long)]
        dir: Option<PathBuf>,
    },
    /// Download a model (omit ID for interactive pick)
    Download {
        model_id: Option<String>,
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(short, long)]
        yes: bool,
    },
}

fn print_models_table(models_dir: &std::path::Path) {
    println!(
        "{:<22} {:<28} {:<20} {:>8} {:<6} {:<12} {}",
        "id",
        "name",
        "engine",
        "size MB",
        "type",
        "runtime",
        "here"
    );
    println!("{}", "-".repeat(106));
    for m in MODELS {
        let dl = if is_downloaded(models_dir, m) { "yes" } else { "" };
        let typ = if m.is_directory { "dir" } else { ".bin" };
        println!(
            "{:<22} {:<28} {:<20} {:>8} {:<6} {:<12} {}",
            m.id,
            truncate(m.name, 28),
            m.engine,
            m.size_mb,
            typ,
            transcribe_stack(m),
            dl
        );
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max.saturating_sub(1)])
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Models(sub) => match sub {
            ModelsCmd::List {
                dir,
                also_desktop,
            } => {
                let root = resolve_models_root(dir.as_deref());
                print_models_table(&root);
                println!("\nModels directory: {}", root.display());
                if also_desktop {
                    if let Some(hd) = handy_desktop_models_dir() {
                        println!("Handy desktop models: {}", hd.display());
                    } else {
                        println!("Handy desktop app data not found.");
                    }
                }
            }
            ModelsCmd::Path { dir } => {
                let root = resolve_models_root(dir.as_deref());
                println!("{}", root.display());
            }
            ModelsCmd::Download {
                model_id,
                dir,
                yes,
            } => {
                let root = resolve_models_root(dir.as_deref());
                let mid = if let Some(id) = model_id {
                    id
                } else {
                    println!("Available models:\n");
                    for m in MODELS {
                        let tag = if is_downloaded(&root, m) {
                            " (downloaded)"
                        } else {
                            ""
                        };
                        println!(
                            "  {} — {} [{}]{tag}",
                            m.id,
                            m.name,
                            transcribe_stack(m)
                        );
                    }
                    println!();
                    let theme = ColorfulTheme::default();
                    Input::with_theme(&theme)
                        .with_prompt("Model id to download")
                        .default("small".into())
                        .interact_text()?
                };

                let m = by_id(&mid).ok_or_else(|| {
                    anyhow::anyhow!("Unknown model id: {mid}. Use: handy-cli models list")
                })?;
                let dest = model_local_path(&root, m);
                if is_downloaded(&root, m) {
                    println!("Already present: {}", dest.display());
                    return Ok(());
                }
                if !yes {
                    let theme = ColorfulTheme::default();
                    let msg = format!(
                        "Download {} (~{} MB) to {}?",
                        m.name,
                        m.size_mb,
                        root.display()
                    );
                    if !Confirm::with_theme(&theme)
                        .with_prompt(msg)
                        .default(true)
                        .interact()?
                    {
                        println!("Cancelled.");
                        return Ok(());
                    }
                }
                println!("Downloading {} …", m.id);
                download_model(&root, m)?;
                println!("Done: {}", dest.display());
            }
        },
        Commands::Transcribe {
            audio,
            model,
            dir,
            language,
            whisper_cpp,
            threads,
            format,
            output,
        } => {
            let root = resolve_models_root(dir.as_deref());
            let meta = by_id(&model).ok_or_else(|| {
                anyhow::anyhow!("Unknown model id: {model}. Use: handy-cli models list")
            })?;
            if !is_downloaded(&root, meta) {
                anyhow::bail!(
                    "Model not installed. Run: handy-cli models download {} -y",
                    meta.id
                );
            }
            let model_path = model_local_path(&root, meta);

            let text = if uses_whisper_cpp(meta) {
                let whisper = resolve_whisper_cpp(whisper_cpp.as_deref())?;
                if !model_path.is_file() {
                    anyhow::bail!("Expected GGML file at {:?}", model_path);
                }
                transcribe_whisper_cpp(
                    &audio,
                    &model_path,
                    &whisper,
                    language.as_deref(),
                    threads,
                    format,
                )?
            } else {
                let onnx_threads = threads as usize;
                transcribe_onnx(
                    meta,
                    &model_path,
                    &audio,
                    language.as_deref(),
                    onnx_threads,
                    format,
                )?
            };
            if let Some(out) = output {
                std::fs::write(&out, format!("{text}\n"))?;
                println!("Wrote {}", out.display());
            } else {
                println!("{text}");
            }
        }
        Commands::Version => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        }
    }
    Ok(())
}
