use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use anyhow::{anyhow, Context, Result};
use flate2::read::GzDecoder;
use indicatif::{ProgressBar, ProgressStyle};
use sha2::{Digest, Sha256};
use tar::Archive;

use crate::catalog::Model;

pub fn model_local_path(models_dir: &Path, m: &Model) -> std::path::PathBuf {
    models_dir.join(m.filename)
}

pub fn is_downloaded(models_dir: &Path, m: &Model) -> bool {
    let p = model_local_path(models_dir, m);
    if m.is_directory {
        p.is_dir()
    } else {
        p.is_file()
    }
}

fn sha256_hex_path(path: &Path) -> Result<String> {
    let mut file = File::open(path).with_context(|| format!("open {path:?}"))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

pub fn download_model(models_dir: &Path, m: &Model) -> Result<std::path::PathBuf> {
    fs::create_dir_all(models_dir).with_context(|| format!("mkdir {models_dir:?}"))?;
    let dest = model_local_path(models_dir, m);

    if is_downloaded(models_dir, m) {
        return Ok(dest);
    }

    let tmp = tempfile::tempdir().context("tempdir")?;
    let archive_path = if m.is_directory {
        tmp.path().join(format!("{}.tar.gz", m.filename))
    } else {
        tmp.path().join(m.filename)
    };

    let agent = ureq::Agent::new();
    let resp = agent
        .get(m.url)
        .timeout(std::time::Duration::from_secs(600))
        .call()
        .map_err(|e| anyhow!("HTTP GET {} failed: {e}", m.url))?;

    let status = resp.status();
    if !(200..300).contains(&status) {
        return Err(anyhow!("HTTP {} for {}", status, m.url));
    }

    let total: u64 = resp
        .header("Content-Length")
        .and_then(|s: &str| s.parse().ok())
        .unwrap_or(0);

    let pb = ProgressBar::new(total.max(1));
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{msg} {wide_bar} {bytes}/{total_bytes} ({eta})")
            .unwrap(),
    );
    pb.set_message(m.name.to_string());

    let mut reader = resp.into_reader();
    let mut file = File::create(&archive_path).context("create temp archive")?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        hasher.update(&buf[..n]);
        pb.inc(n as u64);
    }
    pb.finish_and_clear();

    let digest = hex::encode(hasher.finalize()).to_lowercase();
    let expected = m.sha256.to_lowercase();
    if digest != expected {
        // Fallback: hash from disk in case proxy re-encoded stream incorrectly
        let disk = sha256_hex_path(&archive_path)?.to_lowercase();
        if disk != expected {
            return Err(anyhow!(
                "SHA-256 mismatch for {}.\nExpected: {expected}\nGot:      {digest} (stream) / {disk} (file)",
                m.id
            ));
        }
    }

    if m.is_directory {
        if dest.exists() {
            fs::remove_dir_all(&dest)
                .with_context(|| format!("remove old dir {:?}", dest))?;
        }
        let f = File::open(&archive_path).context("open archive")?;
        let gz = GzDecoder::new(f);
        let mut archive = Archive::new(gz);
        archive
            .unpack(models_dir)
            .with_context(|| format!("extract to {:?}", models_dir))?;
        if !dest.is_dir() {
            return Err(anyhow!("After extract, expected directory {:?}", dest));
        }
    } else {
        fs::rename(&archive_path, &dest).or_else(|_| {
            fs::copy(&archive_path, &dest)?;
            fs::remove_file(&archive_path)?;
            Ok::<(), std::io::Error>(())
        })
        .with_context(|| format!("move model to {:?}", dest))?;
    }

    Ok(dest)
}
