use std::path::{Path, PathBuf};

pub fn default_models_dir() -> PathBuf {
    if let Ok(override_path) = std::env::var("HANDY_CLI_MODELS") {
        let p = PathBuf::from(override_path);
        return p.canonicalize().unwrap_or(p);
    }

    #[cfg(target_os = "windows")]
    {
        let base = std::env::var("APPDATA").unwrap_or_else(|_| {
            directories::UserDirs::new()
                .map(|u| u.home_dir().join("AppData").join("Roaming"))
                .and_then(|p| p.to_str().map(String::from))
                .unwrap_or_default()
        });
        PathBuf::from(base).join("handy-cli").join("models")
    }

    #[cfg(target_os = "macos")]
    {
        directories::UserDirs::new()
            .map(|u| {
                u.home_dir()
                    .join("Library")
                    .join("Application Support")
                    .join("handy-cli")
                    .join("models")
            })
            .unwrap_or_else(|| PathBuf::from(".handy-cli/models"))
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        directories::BaseDirs::new()
            .map(|b| b.home_dir().join(".local/share/handy-cli/models"))
            .unwrap_or_else(|| PathBuf::from(".handy-cli/models"))
    }
}

/// Handy desktop models path if app data parent exists.
pub fn handy_desktop_models_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var("APPDATA").ok()?;
        let p = PathBuf::from(base).join("com.pais.handy").join("models");
        if p.parent()?.is_dir() {
            Some(p)
        } else {
            None
        }
    }
    #[cfg(target_os = "macos")]
    {
        let p = directories::UserDirs::new()?.home_dir().join("Library").join("Application Support").join("com.pais.handy").join("models");
        if p.parent()?.is_dir() {
            Some(p)
        } else {
            None
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let p = directories::BaseDirs::new()?
            .home_dir()
            .join(".config/com.pais.handy/models");
        if p.parent()?.is_dir() {
            Some(p)
        } else {
            None
        }
    }
}

pub fn resolve_models_root(explicit: Option<&Path>) -> PathBuf {
    explicit
        .map(|p| {
            let x = p.to_path_buf();
            x.canonicalize().unwrap_or(x)
        })
        .unwrap_or_else(default_models_dir)
}
