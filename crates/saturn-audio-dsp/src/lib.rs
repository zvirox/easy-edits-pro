// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md

//! Saturn CLAP plugin host library.
//!
//! This crate owns everything needed to run third-party CLAP plugins on a
//! track's DSP chain: trusted-root path validation, a host-side chain
//! (load → activate → process → deactivate), the `/dev/shm` SPSC ring
//! transport, and the sandbox client driving the dedicated
//! `saturn-plugin-worker` process. The renderer and UI never host plugins
//! in-process; everything runs inside the worker's address space.

pub mod chain;
pub mod clap_host;
pub mod errors;
mod fft;
pub mod phase_align;
pub mod true_peak;
pub mod ducking;
pub mod room_tone;
#[cfg(unix)]
pub mod sandbox;
#[cfg(not(unix))]
pub mod sandbox {
    //! Non-Unix stub (XP3): the sandboxed CLAP host needs UDS + shared-memory
    //! rings, which are not ported yet. Every entry point fails with a typed
    //! error instead of silently pretending plugins ran.
    use saturn_core::project::DspPluginSlot;
    use std::path::PathBuf;

    use crate::errors::{DspError, DspResult};

    const UNAVAILABLE: &str =
        "plugin sandbox is unavailable on this OS (XP3 port pending)";

    pub struct SandboxSession;

    impl SandboxSession {
        pub fn spawn(
            _slots: &[DspPluginSlot],
            _sample_rate: u32,
            _channels: usize,
        ) -> DspResult<SandboxSession> {
            Err(DspError::Sandbox(UNAVAILABLE.into()))
        }

        pub fn process(&mut self, _block: &mut [f32]) -> DspResult<()> {
            Err(DspError::Sandbox(UNAVAILABLE.into()))
        }

        pub fn worker_pid(&self) -> Option<u32> {
            None
        }

        pub fn shutdown(self) {}
    }

    pub fn locate_worker_bin() -> DspResult<PathBuf> {
        Err(DspError::Sandbox(UNAVAILABLE.into()))
    }

    pub fn worker_search_error_text(err: &DspError) -> String {
        err.to_string()
    }
}
pub mod shm_ring;
pub mod trust;

pub use chain::{ChainSlotExec, PluginChain, CHAIN_BLOCK_FRAMES, MAX_TRACK_SLOTS};
pub use clap_host::{SaturnHost, MIN_BLOCK_FRAMES, MAX_BLOCK_FRAMES};
pub use errors::{DspError, DspResult};
pub use sandbox::{SandboxSession, worker_search_error_text};
pub use shm_ring::{RingSide, ShmRings, RING_MAX_COMMAND_FRAMES};
pub use trust::validate_plugin_path;
