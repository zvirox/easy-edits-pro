// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! OS-specific platform abstractions (Cross-Platform Workstream XP2).
//!
//! This crate is the *only* place allowed to contain `cfg(unix)`, raw Linux
//! paths (`/dev/shm`, `$XDG_RUNTIME_DIR`, ...), or platform backend selection.
//! Everything else in the workspace consumes these small, typed helpers so the
//! Tier 2 (macOS/Windows) ports in XP3/XP4 stay mechanical. Enforced by
//! `scripts/check-platform.mjs` (baseline allowlist; new leaks fail CI).

pub mod dirs;
pub mod gpu;
pub mod ipc;
pub mod reveal;

pub use dirs::{PlatformDirs, platform_dirs, trusted_clap_dirs};
pub use gpu::{GpuBackend, preferred_backend, supports_dmabuf_import};
pub use ipc::{IpcEndpoint, ipc_endpoint};
pub use reveal::open_in_file_manager;
