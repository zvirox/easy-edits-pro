// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Standard per-user directories and trusted CLAP plugin scan roots.
//!
//! Resolution is pure environment arithmetic so tests can inject variables.
//! Linux semantics are preserved byte-for-byte from the pre-XP2 code paths
//! (XDG base dirs, `$XDG_RUNTIME_DIR/easy-edits-pro/previews`, and the CLAP
//! trust list in `saturn-core::project::dsp_trust`).

use std::ffi::OsString;
use std::path::PathBuf;

const APP_DIR: &str = "easy-edits-pro";

/// App-scoped per-user directories. `config`/`cache`/`data` already include
/// the application directory suffix; `runtime` is the raw per-session runtime
/// base (no suffix) when the OS provides one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlatformDirs {
    pub config: PathBuf,
    pub cache: PathBuf,
    pub data: PathBuf,
    pub runtime: Option<PathBuf>,
}

impl PlatformDirs {
    /// Isolated scratch directory for extracted preview frames. Mirrors the
    /// historical Linux layout: `$XDG_RUNTIME_DIR/easy-edits-pro/previews`,
    /// falling back to `<cache>/runtime/previews`.
    pub fn previews_dir(&self) -> PathBuf {
        match &self.runtime {
            Some(runtime) => runtime.join(APP_DIR).join("previews"),
            None => self.cache.join("runtime").join("previews"),
        }
    }
}

fn env_path(env: &dyn Fn(&str) -> Option<OsString>, name: &str) -> Option<PathBuf> {
    env(name).filter(|value| !value.is_empty()).map(PathBuf::from)
}

fn home_dir(env: &dyn Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    #[cfg(windows)]
    {
        env_path(env, "USERPROFILE").or_else(|| env_path(env, "HOME"))
    }
    #[cfg(not(windows))]
    {
        env_path(env, "HOME")
    }
}

/// Resolve directories from an injected environment lookup.
pub fn resolve_dirs(env: &dyn Fn(&str) -> Option<OsString>) -> Option<PlatformDirs> {
    let home = home_dir(env)?;
    #[cfg(target_os = "macos")]
    {
        let app_support = home.join("Library").join("Application Support");
        let runtime = env_path(env, "TMPDIR");
        return Some(PlatformDirs {
            config: app_support.join(APP_DIR),
            cache: home.join("Library").join("Caches").join(APP_DIR),
            data: app_support.join(APP_DIR),
            runtime,
        });
    }
    #[cfg(windows)]
    {
        let roaming = env_path(env, "APPDATA").unwrap_or_else(|| home.join("AppData").join("Roaming"));
        let local = env_path(env, "LOCALAPPDATA")
            .unwrap_or_else(|| home.join("AppData").join("Local"));
        return Some(PlatformDirs {
            config: roaming.join(APP_DIR),
            cache: local.join(APP_DIR),
            data: local.join(APP_DIR),
            runtime: env_path(env, "TEMP"),
        });
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let config_base = env_path(env, "XDG_CONFIG_HOME")
            .unwrap_or_else(|| home.join(".config"));
        let cache_base =
            env_path(env, "XDG_CACHE_HOME").unwrap_or_else(|| home.join(".cache"));
        let data_base = env_path(env, "XDG_DATA_HOME")
            .unwrap_or_else(|| home.join(".local").join("share"));
        Some(PlatformDirs {
            config: config_base.join(APP_DIR),
            cache: cache_base.join(APP_DIR),
            data: data_base.join(APP_DIR),
            runtime: env_path(env, "XDG_RUNTIME_DIR"),
        })
    }
}

/// Resolve directories from the real process environment.
pub fn platform_dirs() -> Option<PlatformDirs> {
    resolve_dirs(&|name| std::env::var_os(name))
}

/// Default CLAP plugin scan roots for this OS (operator opt-ins such as
/// `SATURN_PLUGIN_ROOT` stay with the caller). Linux order and values match
/// the historical `dsp_trust` list exactly.
pub fn trusted_clap_dirs_with(env: &dyn Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(home) = home_dir(env) {
        roots.push(home.join(".clap"));
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(home) = home_dir(env) {
            match env_path(env, "XDG_DATA_HOME") {
                Some(xdg_data) => roots.push(xdg_data.join("clap")),
                None => roots.push(home.join(".local").join("share").join("clap")),
            }
        }
        roots.push(PathBuf::from("/usr/lib/clap"));
        roots.push(PathBuf::from("/usr/local/lib/clap"));
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = home_dir(env) {
            roots.push(
                home.join("Library")
                    .join("Application Support")
                    .join("clap"),
            );
        }
        roots.push(PathBuf::from("/usr/local/lib/clap"));
        roots.push(PathBuf::from("/Library/Audio/Plug-Ins/CLAP"));
    }
    #[cfg(windows)]
    {
        if let Some(local) = env_path(env, "LOCALAPPDATA") {
            roots.push(local.join("Programs").join("CLAP"));
        }
        if let Some(program_files) = env_path(env, "ProgramFiles") {
            roots.push(program_files.join("CLAP"));
        }
    }
    roots
}

/// Trusted CLAP scan roots from the real environment.
pub fn trusted_clap_dirs() -> Vec<PathBuf> {
    trusted_clap_dirs_with(&|name| std::env::var_os(name))
}

/// Directory suitable for POSIX-style shared-memory files. Platforms without
/// `/dev/shm` return the temp directory; the sandbox ring transport itself
/// remains Unix-only until the XP3 port.
pub fn shared_memory_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        return PathBuf::from("/dev/shm");
    }
    #[cfg(not(target_os = "linux"))]
    {
        std::env::temp_dir()
    }
}


/// Restrict a directory to owner-only access where the OS supports it
/// (Unix mode 0700). No-op success on platforms without POSIX modes.
pub fn restrict_to_owner(dir: &std::path::Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))
            .map_err(|error| format!("Could not restrict {} to 0700: {error}", dir.display()))
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env_from(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let map: HashMap<String, OsString> = pairs
            .iter()
            .map(|(key, value)| (key.to_string(), OsString::from(value)))
            .collect();
        move |name| map.get(name).cloned()
    }

    #[test]
    fn previews_dir_prefers_runtime_and_falls_back_to_cache() {
        let with_runtime = PlatformDirs {
            config: PathBuf::from("/cfg"),
            cache: PathBuf::from("/cache/app"),
            data: PathBuf::from("/data/app"),
            runtime: Some(PathBuf::from("/run/user/1000")),
        };
        assert_eq!(
            with_runtime.previews_dir(),
            PathBuf::from("/run/user/1000/easy-edits-pro/previews")
        );
        let without_runtime = PlatformDirs {
            runtime: None,
            ..with_runtime
        };
        assert_eq!(
            without_runtime.previews_dir(),
            PathBuf::from("/cache/app/runtime/previews")
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_dirs_follow_xdg_with_home_fallbacks() {
        let env = env_from(&[
            ("HOME", "/home/tester"),
            ("XDG_CACHE_HOME", "/xdg-cache"),
            ("XDG_RUNTIME_DIR", "/run/user/1000"),
        ]);
        let dirs = resolve_dirs(&env).expect("dirs");
        assert_eq!(dirs.config, PathBuf::from("/home/tester/.config/easy-edits-pro"));
        assert_eq!(dirs.cache, PathBuf::from("/xdg-cache/easy-edits-pro"));
        assert_eq!(dirs.runtime, Some(PathBuf::from("/run/user/1000")));
        let clap = trusted_clap_dirs_with(&env);
        assert_eq!(clap[0], PathBuf::from("/home/tester/.clap"));
        assert_eq!(clap[1], PathBuf::from("/home/tester/.local/share/clap"));
        assert_eq!(clap[2], PathBuf::from("/usr/lib/clap"));
    }

    #[test]
    fn missing_home_resolves_to_none() {
        let env = env_from(&[]);
        assert!(resolve_dirs(&env).is_none());
    }
}
