// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Local IPC endpoint naming. Transport implementations stay with their
//! owners (`saturn-control`, desktop bridge) until the XP3 port; this module
//! only decides *where* an endpoint lives on each OS.

use std::path::PathBuf;

use crate::dirs::platform_dirs;

/// A local inter-process endpoint address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IpcEndpoint {
    /// Unix domain socket filesystem path (Linux/macOS).
    UnixSocket(PathBuf),
    /// Windows named pipe (`\\.\pipe\...`).
    NamedPipe(String),
}

impl IpcEndpoint {
    pub fn display(&self) -> String {
        match self {
            IpcEndpoint::UnixSocket(path) => path.display().to_string(),
            IpcEndpoint::NamedPipe(name) => name.clone(),
        }
    }
}

/// Endpoint for a named local service (for example `easy-edits-pro-mcp`).
pub fn ipc_endpoint(name: &str) -> IpcEndpoint {
    #[cfg(windows)]
    {
        let _ = name;
        IpcEndpoint::NamedPipe(format!(r"\\.\pipe\easy-edits-pro-{name}"))
    }
    #[cfg(not(windows))]
    {
        let runtime = platform_dirs()
            .and_then(|dirs| dirs.runtime)
            .unwrap_or_else(std::env::temp_dir);
        IpcEndpoint::UnixSocket(runtime.join("easy-edits-pro").join(format!("{name}.sock")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_display_is_nonempty_and_named() {
        let endpoint = ipc_endpoint("easy-edits-pro-mcp");
        assert!(endpoint.display().contains("easy-edits-pro-mcp"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_endpoints_are_named_pipes() {
        assert!(matches!(ipc_endpoint("x"), IpcEndpoint::NamedPipe(_)));
    }

    #[cfg(not(windows))]
    #[test]
    fn unix_endpoints_are_socket_paths() {
        assert!(matches!(ipc_endpoint("x"), IpcEndpoint::UnixSocket(_)));
    }
}
