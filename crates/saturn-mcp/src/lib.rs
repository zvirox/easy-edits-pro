// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Library surface for the Easy Edits Pro MCP server.
//!
//! The `saturn-mcp` binary (`main.rs`) remains the standalone stdio MCP
//! host; this library additionally lets the desktop binary dispatch
//! `--mcp` in-process (Starship Control contract, task 17.36) instead of
//! shelling out to a sibling binary that packaging may not install.

pub mod server;
pub mod starship_stdio;

#[cfg(unix)]
pub mod starship_bridge;

pub use server::EditorMcp;
