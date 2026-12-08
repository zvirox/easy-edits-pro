// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! GPU backend selection. Consumers map this enum onto `wgpu::Backends`;
//! this crate stays wgpu-free so it can be depended on everywhere.

/// Preferred native GPU backend for the render engine on this OS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuBackend {
    /// Vulkan (Linux today; zero-copy DMA-BUF import path).
    Vulkan,
    /// Metal (macOS).
    Metal,
    /// Direct3D 12 (Windows).
    Dx12,
}

impl GpuBackend {
    pub fn name(self) -> &'static str {
        match self {
            GpuBackend::Vulkan => "vulkan",
            GpuBackend::Metal => "metal",
            GpuBackend::Dx12 => "directx12",
        }
    }
}

/// The backend the render engine should request first on this OS.
pub fn preferred_backend() -> GpuBackend {
    #[cfg(target_os = "macos")]
    {
        GpuBackend::Metal
    }
    #[cfg(windows)]
    {
        GpuBackend::Dx12
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        GpuBackend::Vulkan
    }
}

/// Whether zero-copy DMA-BUF texture import is available on this OS.
/// Linux/Vulkan only today; every other platform uses the copy path.
pub fn supports_dmabuf_import() -> bool {
    cfg!(target_os = "linux")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferred_backend_matches_the_host_os() {
        let expected = if cfg!(target_os = "macos") {
            GpuBackend::Metal
        } else if cfg!(windows) {
            GpuBackend::Dx12
        } else {
            GpuBackend::Vulkan
        };
        assert_eq!(preferred_backend(), expected);
        assert!(!preferred_backend().name().is_empty());
    }

    #[test]
    fn dmabuf_import_is_linux_only() {
        assert_eq!(supports_dmabuf_import(), cfg!(target_os = "linux"));
    }
}
