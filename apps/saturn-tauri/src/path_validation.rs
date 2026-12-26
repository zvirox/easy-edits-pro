// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager};

use crate::write_grants::normalize_target;

/// Errors that can occur during path validation
#[derive(Debug, thiserror::Error)]
pub enum PathValidationError {
    #[error("Path contains directory traversal attempts")]
    DirectoryTraversal,
    #[error("Path is not within allowed directories")]
    NotAllowed,
    #[error("Path is not a file")]
    NotAFile,
    #[error("Path is not a directory")]
    NotADirectory,
    #[error("Failed to canonicalize path: {0}")]
    CanonicalizationFailed(String),
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Session-scoped read grants: exact files the user picked in a native Open
/// dialog, mirroring [`crate::write_grants::WriteGrants`]. Cleared on project
/// switch/close; never reachable from the MCP bridge.
#[derive(Clone, Default)]
pub struct ReadGrants {
    grants: Arc<Mutex<Vec<PathBuf>>>,
}

impl ReadGrants {
    pub fn grant(&self, path: &Path) -> Result<(), String> {
        let normalized = normalize_target(path)?;
        let mut grants = self
            .grants
            .lock()
            .map_err(|_| "Read-grant store unavailable".to_string())?;
        if !grants.contains(&normalized) {
            grants.push(normalized);
        }
        Ok(())
    }

    pub fn clear(&self) {
        if let Ok(mut grants) = self.grants.lock() {
            grants.clear();
        }
    }

    fn contains(&self, canonical: &Path) -> bool {
        self.grants
            .lock()
            .map(|grants| grants.iter().any(|granted| granted == canonical))
            .unwrap_or(false)
    }
}

#[tauri::command]
pub fn register_read_grant(app: AppHandle, path: String) -> Result<(), String> {
    app.state::<ReadGrants>().grant(Path::new(&path))
}

/// Configuration for path validation
#[derive(Debug, Clone)]
pub struct PathValidationConfig {
    /// Root directories that are allowed for file operations
    pub allowed_roots: Vec<PathBuf>,
    /// Whether the path must be a file (vs directory)
    pub must_be_file: bool,
    /// Maximum allowed file size in bytes (None = no limit)
    pub max_file_size: Option<u64>,
}

impl Default for PathValidationConfig {
    fn default() -> Self {
        Self {
            allowed_roots: Vec::new(),
            must_be_file: true,
            max_file_size: None,
        }
    }
}

/// Get the default allowed roots for the application
pub fn get_default_allowed_roots(app: &AppHandle) -> Vec<PathBuf> {
    let mut roots = Vec::new();

    // App data directory (for network imports, assets, recovery)
    if let Ok(data_dir) = app.path().app_data_dir() {
        roots.push(data_dir);
    }

    // App cache directory (for video previews)
    if let Ok(cache_dir) = app.path().app_cache_dir() {
        roots.push(cache_dir);
    }

    roots
}

/// Validate a path against the configuration
pub fn validate_path(
    path: &Path,
    config: &PathValidationConfig,
) -> Result<PathBuf, PathValidationError> {
    // Canonicalize the path to resolve symlinks and .. components
    let canonical = path
        .canonicalize()
        .map_err(|e| PathValidationError::CanonicalizationFailed(e.to_string()))?;

    // Check if path is within allowed roots
    if !config.allowed_roots.is_empty() {
        let is_allowed = config
            .allowed_roots
            .iter()
            .any(|root| canonical.starts_with(root));
        if !is_allowed {
            return Err(PathValidationError::NotAllowed);
        }
    }

    // Check file/directory type
    if config.must_be_file {
        if !canonical.is_file() {
            return Err(PathValidationError::NotAFile);
        }
    } else if !canonical.is_dir() {
        return Err(PathValidationError::NotADirectory);
    }

    // Check file size
    if let Some(max_size) = config.max_file_size {
        if let Ok(metadata) = canonical.metadata() {
            if metadata.len() > max_size {
                return Err(PathValidationError::IoError(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    format!(
                        "File size {} exceeds maximum allowed {}",
                        metadata.len(),
                        max_size
                    ),
                )));
            }
        }
    }

    Ok(canonical)
}

/// Pure root/grant decision, split out so tests can exercise it without a Tauri app.
fn read_allowed(canonical: &Path, roots: &[PathBuf], granted: bool) -> bool {
    granted || roots.iter().any(|root| canonical.starts_with(root))
}

/// Convenience function for validating a file path for reading
pub fn validate_read_path(
    app: &AppHandle,
    path: &str,
    max_size: Option<u64>,
) -> Result<PathBuf, PathValidationError> {
    let mut config = PathValidationConfig {
        allowed_roots: get_default_allowed_roots(app),
        must_be_file: true,
        max_file_size: max_size,
    };
    let canonical = Path::new(path)
        .canonicalize()
        .map_err(|error| PathValidationError::CanonicalizationFailed(error.to_string()))?;
    let granted = app.state::<ReadGrants>().contains(&canonical);
    if !read_allowed(&canonical, &config.allowed_roots, granted) {
        return Err(PathValidationError::NotAllowed);
    }
    config.allowed_roots.push(canonical);
    validate_path(Path::new(path), &config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_validate_path_allows_within_root() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.txt");
        fs::write(&file, b"hello").unwrap();

        let config = PathValidationConfig {
            allowed_roots: vec![dir.path().to_path_buf()],
            must_be_file: true,
            max_file_size: None,
        };

        let result = validate_path(&file, &config);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), file.canonicalize().unwrap());
    }

    #[test]
    fn test_validate_path_rejects_outside_root() {
        let dir1 = tempdir().unwrap();
        let dir2 = tempdir().unwrap();
        let file = dir2.path().join("test.txt");
        fs::write(&file, b"hello").unwrap();

        let config = PathValidationConfig {
            allowed_roots: vec![dir1.path().to_path_buf()],
            must_be_file: true,
            max_file_size: None,
        };

        let result = validate_path(&file, &config);
        assert!(matches!(result, Err(PathValidationError::NotAllowed)));
    }

    #[test]
    fn test_validate_path_rejects_traversal() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.txt");
        fs::write(&file, b"hello").unwrap();

        // Try to escape using ..
        let traversal_path = dir.path().join("subdir").join("..").join("test.txt");
        fs::create_dir_all(traversal_path.parent().unwrap()).unwrap();

        let config = PathValidationConfig {
            allowed_roots: vec![dir.path().to_path_buf()],
            must_be_file: true,
            max_file_size: None,
        };

        // This should work because canonicalization resolves it to within the root
        let result = validate_path(&traversal_path, &config);
        assert!(result.is_ok());
    }

    #[test]
    fn read_grant_allows_user_picked_file_outside_roots() {
        let roots = tempdir().unwrap();
        let picked = tempdir().unwrap();
        let file = picked.path().join("captions.srt");
        fs::write(&file, b"1\n00:00:00,000 --> 00:00:01,000\nHi\n").unwrap();
        let canonical = file.canonicalize().unwrap();
        assert!(!read_allowed(&canonical, &[roots.path().to_path_buf()], false));

        let grants = ReadGrants::default();
        grants.grant(&file).unwrap();
        assert!(read_allowed(
            &canonical,
            &[roots.path().to_path_buf()],
            grants.contains(&canonical)
        ));
        grants.clear();
        assert!(!grants.contains(&canonical));
    }

    #[test]
    fn test_validate_path_enforces_file_size() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("large.txt");
        fs::write(&file, vec![0u8; 1000]).unwrap();

        let config = PathValidationConfig {
            allowed_roots: vec![dir.path().to_path_buf()],
            must_be_file: true,
            max_file_size: Some(500),
        };

        let result = validate_path(&file, &config);
        assert!(matches!(result, Err(PathValidationError::IoError(_))));
    }
}
