# XP1 — Tier 2 build breakage inventory

Baseline: `main` @ `8a4e76f` (2026-11-25), after Phase 5 and Phase 6 closed.
The CI check matrix lives in `.github/workflows/cross-platform-check.yml`.
Tier 1 (Linux) keeps the full gate stack in `.github/workflows/ci.yml`.

## Method

XP1 adds `cargo check --workspace --all-targets` on `macos-latest` and
`windows-latest`. It is a discovery job: a red result is the deliverable, not a
release regression. Tier 2 support begins only when XP2–XP4 turn these jobs
green and add install proofs.

## Static inventory (from source, before CI results)

| Area | Unix-specific code / dependency | Porting packet |
|---|---|---|
| Control bridge | Unix domain sockets in `saturn-mcp/server.rs`, `saturn-control/uds.rs`, desktop `mcp_bridge.rs` | XP3 (named pipe or authenticated loopback) |
| Plugin sandbox | `/dev/shm` rings + UDS in `saturn-audio-dsp` / `saturn-plugin-worker` | XP2/XP3 |
| Plugin trust paths | `$HOME/.clap`, `/usr/lib/clap` in `saturn-core::project::dsp_trust` | XP2 |
| Preview cache | `$XDG_RUNTIME_DIR/easy-edits-pro/previews` in `saturn-render` | XP2 |
| GPU preview | Linux DMA-BUF import in `saturn-render::gpu_context` | XP2 (copy fallback) |
| Hardware encode | VA-API detection in `apps/saturn-tauri/src/gpu_detect.rs` | XP2/XP4 |
| Native deps | GStreamer + GES via pkg-config; brew/Choco setup in the XP1 jobs | XP1/XP2 |
| Rust conditional deps | `[target.'cfg(target_os = "linux")'.dependencies]` in `apps/saturn-tauri/Cargo.toml` | XP4 |

## CI results

| Runner | Run | Result | First root cause |
|---|---|---|---|
| macOS (`macos-latest`) | [48099280402](https://github.com/zvirox/easy-edits-pro/actions/runs/48099280402) | **PASS** (2026-12-08) | Previously `E0432: unresolved import wgpu::hal::vulkan` in `gpu_context.rs`; fixed by XP2 backend selection + cfg-gated DMA-BUF import. Job also builds, smoke-runs (MCP stdio initialize + control `/health`), and uploads headless binaries as artifacts |
| Windows (`windows-latest`) | [48099280402](https://github.com/zvirox/easy-edits-pro/actions/runs/48099280402) | **PASS** (2026-12-08) | Fixed via explicit ONNX Runtime 1.22 provisioning (`ORT_LIB_LOCATION`), CI-local whisper binding generation, Unix-gated sandbox/UDS/worker stubs, and cfg(unix)-gating the upstream `starship-plugin` dependency. Job also builds, smoke-runs (MCP stdio initialize + control `/health`), and uploads headless binaries as artifacts |

Earlier runs in this sequence exposed two setup issues that are now fixed in
the workflow: a missing `pkg-config` on the Windows runner, and the GStreamer
MSI installing under `C:\Program Files\gstreamer\...` rather than
`C:\gstreamer\...`. Those were runner setup, not product defects.

### Triage

- **macOS: RESOLVED (XP2, 2026-12-08).** Backend selection moved to
  `saturn-platform::gpu` (Metal on macOS) and the Vulkan DMA-BUF import is
  cfg-gated to Linux; the macOS `cargo check` job is green in run 48075328113.
  Runtime GPU behaviour on macOS remains unproven until XP4.
- **Windows: RESOLVED (XP3, 2026-12-08).** The workflow provisions ONNX
  Runtime 1.22 explicitly (`ORT_LIB_LOCATION`), generates whisper bindings
  with a CI-local config strip + libclang, and the remaining Unix-only code
  (plugin sandbox, UDS server, plugin worker, AF9 UDS tests, upstream
  `starship-plugin`) is cfg-gated with typed unsupported errors. Both Tier 2
  jobs — check plus headless binary smoke (MCP stdio initialize, daemon
  `/health`, artifact upload) — are green in run 48099280402. Runtime
  GPU/plugin behaviour and UDS-equivalent transports on Windows remain
  unproven until the XP3 runtime port and XP4.
- The static inventory above remains the roadmap for the remaining Unix paths
  (UDS bridge, `/dev/shm` sandbox, XDG dirs, CLAP trust paths, VA-API).

XP1 gate is **not green** — that is the expected discovery result. It closes
only when XP2–XP4 make both jobs green; no Tier 2 support is claimed here.
