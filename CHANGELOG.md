# Changelog

All notable changes to **Easy Edits Pro** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

## [0.1.3-beta.7] - 2026-12-13

### Added
- **Live Starship Control Plugin Bridge (`starship-plugin`)**: Added live GUI Unix domain socket server (`eep.sock` + `$XDG_DATA_HOME/starship/plugins/eep.json`) with same-UID `peer_cred()` verification in `apps/saturn-tauri/src/starship_bridge.rs`, backed by the active `EditorEngine`, GStreamer `Discoverer`, and `saturn_render` (`eep.timeline.import_media`, `eep.timeline.cut_interval`, PCM-decoded `eep.timeline.auto_trim_silence`, `eep.export.render_video`, and real `ProjectDocument` checkpoints), alongside the headless `--mcp` stdio adapter.

### Fixed
- Replaced fabricated stub handlers in `crates/saturn-mcp/src/starship_bridge.rs` with real `EditorEngine` and `saturn_render` implementations.

## [0.1.3-beta.6] - 2026-11-26

### Fixed
- **Release Asset Bundling (`custom-protocol`)**: Added `--features tauri/custom-protocol` to `.github/workflows/release.yml` (and declared the `custom-protocol` feature in `apps/saturn-tauri/Cargo.toml` plus updated source-build docs in `README.md`) so packaged `.deb`/`.rpm`/`.pkg.tar.zst` binaries embed `ui/dist` instead of attempting to connect to `http://localhost:1420/`.

## [0.1.3-beta.5] - 2026-11-26

### Added
- **Shared Linear Palette & Orange Accent System**: Adopted byte-for-byte `linear-theme.css` base neutrals/semantics across Light (`#F8F9FA` / `#FFFFFF`) and Dark (`#1C1C1C` / `#242424`) themes paired with EEP Orange primary tokens in `app-accent.css` (`#C2410C` light / `#F97316` dark) and Tailwind v4 mapping in `linear-layout.css`.
- **Root Architecture & Spec Suite**: Added [DESIGN.md](DESIGN.md), [PRD.md](PRD.md), [ARCHITECTURE.md](ARCHITECTURE.md), [API.md](API.md), and baseline [color-audit.md](docs/color-audit.md); refreshed [AGENTS.md](AGENTS.md), [README.md](README.md), [design-qa.md](docs/design-qa.md), and [glass-tokens.md](docs/glass-tokens.md).

### Changed
- **Role Color & Canvas Scopes Migration**: Migrated all 378 UI color literals and legacy green/teal tokens to shared semantic variables (`--sky` / `--sky-text` / `--chip-sky` for healthy/synced states, `--primary` for Orange interactive emphasis, `--shadow-card` for elevation), and updated `VideoScopes.tsx` Canvas waveform/vectorscope/parade/histogram rendering to resolve tokens at runtime via `readThemeToken()`.
- **Hardened UI Linear Gate (`check:linear`)**: Enforced shared `linear-theme.css` SHA-256 parity, exact `app-accent.css` Orange tokens, zero green hues (`75°–170°`), zero foreign primaries, zero `echarts` imports, zero non-token colors/shadows, 37 frozen color tokens, and 304 WCAG AA (`>= 4.5:1`) contrast pairs.

### Removed
- **Dashboard Charting Dependencies**: Removed `echarts` from `apps/saturn-tauri` along with `echarts-linear-theme.ts` and `DonutLegend.tsx`.

### Fixed
- **Clip Context Menu Positioning**: Scoped `.surface-1`/`.surface-2`/`.glass` selector exclusions with `:where(...)` in `120-glass.css` so `position: fixed` overlays like `.clip-context-menu` stay within the viewport.

## [0.1.3-beta.4] - 2026-11-25

### Changed
- **Parity Report Sync**: Regenerated `docs/PARITY.md` against the 498-command catalogue (`pnpm check:parity`).
- **Locked Release Packaging**: Enforced `nfpm` `.deb`/`.rpm`/`.pkg.tar.zst` distribution manifest and enabled GPG `SHA256SUMS.sig` release signing.

## [0.1.3-beta.3] - 2026-11-24

### Added
- **Unified Linear-Style Design System**: Full migration of timeline, inspector, monitor, and modals to solid elevated surfaces (`#121215`, `#17171c`, `#202026`), hairline precision borders (`#23232a`), and zero blur.
- **Packaging & CI Matrix**: Standardized reusable release pipeline producing .deb, .rpm, .apk, and .tar.gz distributions.
- **Automated Verification**: Enforced `check:linear` gates preventing off-palette colors and glass artifacts in CI.

## [0.1.3-beta.2] - 2026-11-23

### Added
- **Agent harness & verification (AF7/AF8, Packets 7.1/7.2):** five CLI command groups, five companion recipes, a 16-task `EEP-Bench (scripted conformance suite)`, real-agent `--agent` evaluation mode with honest telemetry, and the live-bridge acceptance suite with seeded failure controls.
- **Authenticated daemon (AF9):** long-lived `saturn-control` on UDS and TCP with bearer tokens, sliding-window rate limits, session budgets, bounded JSONL audit logging, AF2 Stop fencing and AF5 provenance checks.
- **Task Sheet web stack (TS7–TS10):** REST + WebSocket daemon API, Web Desk MVP for self-hosting, runner with concurrent worker leases and budget enforcement, and enterprise OIDC/SAML SSO with RBAC and secret redaction.
- **Starship Control:** integration contract documented in `AGENTS.md` and `ROADMAP.md` (documentation only; no SDK or bridge code shipped in this release).

### Changed
- **Whole-app UI unslop pass:** sentence-case labels, line icons replacing emoji across 46 source files, removal of gradient text, chrome glows and non-live looping motion, and product-specific copy on the welcome and Web Desk screens. The locked plum/magenta glass palette and ambient stage are unchanged.
- **Daemon health contract:** `GET /health` deliberately exposes no command inventory; the Python harness assertion was aligned with the security regression tests.

### Fixed
- CI regression in `agent-harness/tests/test_services.py` that expected the removed inventory field from the unauthenticated health endpoint.

## [0.1.3-beta.1] - 2026-11-14

### Added
- **First Beta Milestone:**
  - Transitioned release cycle from Alpha to Beta (`v0.1.3-beta.1`).
  - Added CI support for Beta release packaging across `.deb`, `.rpm`, and Flatpak in `.github/workflows/linux-packages.yml`.
- **UI-P5 — Workspace Identity & Suite Cues:**
  - Added active Tier 1 suite badge, Tier 2 glowing indicator with suite icons, and Program Monitor suite headers across all 8 suites (`Media`, `Edit`, `Fusion`, `Color`, `Fairlight`, `Effects`, `Curves`, `Deliver`).
- **UI-P6 — Responsive Dock Degradation & Overlay Drawer:**
  - Replaced abrupt `<=1280px` dock hiding (`display: none`) with an accessible overlay dock drawer (`WorkspaceShell.tsx`, `DockCard.tsx`, `dockDrawerContext.ts`) supporting `.dock-drawer-toggle` trigger (`aria-label`, `aria-expanded`), auto-opening on `eep:panel-open`/`toggle` events, close button and `Escape` key dismiss down to `900x620`.
- **UI-P7 — Full Matrix Regression Hardening:**
  - Locked automated Playwright assertions across all 6 viewports (`1920x1080`, `1600x900`, `1366x700`, `1280x800`, `1024x768`, `900x620`) × 9 workspaces with zero root document overflow assertions (`assertZeroDocumentOverflow`). All 12 Definition of Done criteria verified and satisfied.

### Fixed
- **UI-P4 — Preview Stage Scaling, Timeline Containment & Deliver Split:**
  - Implemented fluid 16:9 (`1.778`) and portrait 9:16 (`0.562`) preview monitor scaling with zero `.glass` blur over video.
  - Constrained outer `.timeline` card with zero horizontal overflow (`clientW === scrollW`) and unclipped transport controls.
  - Rebuilt Deliver workspace into a responsive 2-column layout with real sequence summary strings replacing `undefined`.
- **UI-P5 — Welcome Screen Clarity:**
  - Decluttered single-line project recovery banner with clear `Recover` action and nested path ellipsis without document scrollbar leakage at `900x620`.
- **UI-P6 — Density Harmonization:**
  - Shortened `Graphics` tab title in `EditDocks.tsx` removing third-party Premiere trademark.
  - Harmonized dock tab styling (compact 11px font, `4px 6px` padding) and normalized token dock body padding.

## [0.1.2-alpha.8] - 2026-11-14

### Added
- **TS5 — Delivery Packaging & Export Verification:**
  - Standardized multi-target delivery bundle packaging (`web-1080p`, `vertical-9x16`, `broadcast-r128`), checksum generation, and export verification against task sheet delivery criteria.
- **TS6 — Flagship Recipes, CET Generator & EEP-Bench:**
  - Implemented flagship recipes (`recipe.talking_head`, `recipe.cinematic_teaser`, `recipe.podcast_highlight`), Capture Event Track (CET) synthetic generators, and EEP-Bench evaluation suite.
- **AF6.1 — GUI Supervision IPC & Real Queue/Merge:**
  - Wired real-time agent GUI supervision IPC events, live supervision stream rendering, and safe merge/rejection queues.

### Fixed
- **UI-P1 — Window Chrome & Global Frame Authority:**
  - Removed duplicate `.window-controls` in `AppHeader.tsx` to rely on native window decorations.
  - Locked root `.app-shell` to `100dvh` with `overflow: clip` across all viewports (`900x620`–`1920x1080`).
  - Added `190-layout-contracts.css` to prevent header, menu bar, and system utilities horizontal overflow.
- **UI-P2 — Panel Shell & Scroll Containment:**
  - Enforced flexible scroll containment across `StudioPanel` bodies.
  - Rebalanced right column vertical allocation between Inspector and Audio Monitor Mixer, making the mixer collapsible and preventing crushed Inspector body heights.
  - Made `.timeline-tool-rail` vertically scrollable on short viewports, keeping all 17 tool icons accessible.
  - Enabled smooth horizontal scroll on `.dock-card-tabs` to prevent off-edge clipping of `Nodes`/`Color`/`Telemetry`.
  - Added responsive wrapping and containment for Media workspace left-dock action buttons and drop panels.
- **UI-P3 — Color Wheels, Scopes Header & Fairlight Mixer Unclipping:**
  - Replaced rigid 4-column color wheel layout with responsive 2×2 grid with internal vertical scroll containment, eliminating clipping on `GAIN` and `OFFSET`.
  - Replaced inline hardcoded hex color strings in `ColorDocks.tsx` and `VideoScopesPanel.tsx` with semantic design tokens.
  - Moved scopes ceiling/bounds readout into a dedicated wrapping `.scopes-ai-bounds-bar` row to eliminate overlap with scope tabs.
  - Removed `min-height: 480px` constraint on Fairlight strips grid and widened channel strips to 132px, ensuring all 5 automation pills (`OFF REA TOU LAT WRI`) and fader/routing controls are fully visible.

## [0.1.2-alpha.7] - 2026-11-12

### Added
- **TS0 — Task Sheet Design Freeze & Schemas:**
  - Added versioned JSON schemas for task sheet work orders (`docs/schemas/tasksheet-1.schema.json`) and Capture Event Track (`docs/schemas/cet-0.1.schema.json`).
  - Added flagship task sheet and CET reference templates (`docs/templates/tasksheets/`, `docs/templates/cet/`).
  - Formalized task sheet lifecycle state machine (`draft → ready → planning → awaiting_plan_approval → running ⇄ needs_input → in_review → revision_requested → running … → approved → delivered`).
- **TS1 — Core Sheet Engine & ProjectBrief Migration:**
  - Implemented `saturn_core::tasksheet` module (`types`, `state_machine`, `validation`, `brief_migration`, `cet`, `review`) isolated from core timeline/media modules.
  - Bumped project schema to v19 with lossless migration from v14–v18 preserving `ProjectBrief` fields and `project.brief_set`/`project.brief_get` shorthand commands.
  - Registered the `tasksheet` tool profile (13 profiles total) and `tasksheet.*` commands (`create`, `update`, `validate`, `submit`, `get`, `plan_submit`, `plan_approve`, `plan_reject`, `run_report`, `question_ask`, `question_answer`), bringing the catalogue to 489 shipped commands.
  - Added change-journal recording for sheet transitions and AF5 untrusted media text mutation guards.
- **TS2 — Desktop Sheet Tab & Agent Inbox:**
  - Added the right-dock **Sheet** panel (`TaskSheetPanel`) with recipe template picker, deliverables editor, validation, submission flow, and collapsible summary bar.
  - Added **Agent Inbox** (`AgentInbox`) on `AgentCard` surfacing pending agent questions with safe defaults and keyboard/click resolution.
  - Extended `StatusBar` with active task sheet ID, status chip, and budget meters across 900–1280 px responsive viewports.
- **TS3 — Questions & Plan Approval Flow:**
  - Implemented `tasksheet.question_ask` and human-only `tasksheet.question_answer` pause/resume orchestration with unanswered deadline expiration pausing safely without assuming destructive actions.
  - Enforced default-required human plan approval blocking agent edit/render commands until approved.
- **TS4 — Pro Review Notes & Revision Rounds:**
  - Implemented `review.note_add`, `review.note_list`, `review.note_resolve`, `review.round_open`, and `review.round_close` with non-empty resolution explanations (preventing silent drops), approval blocking while open notes exist, and `RoundDiffReport` changed-tick-range isolation between rounds (`v1`, `v2`, …).
  - Extended `ReviewCard` with `ReviewNotesSection` (round selector, `Diff v1 → v2` jump-to-tick chips, `Add Note at Playhead` + scoped `N` shortcut, mandatory explanation prompts, and `Approve Cut` gating).
  - Added timeline ruler note pins (`ReviewNoteRulerPins`, `.timeline-review-pin`) and low-confidence clip indicator dots (`.clip-low-confidence-dot`), backed by shared reactive `agentSessionStore.ts`.

### Changed
- Synchronized command catalogue (`docs/reference/command-catalogue.json`, `docs/COMMANDS.md`) and parity report (`docs/PARITY.md`) to 489 shipped commands across 13 tool profiles.
- Synchronized `useAgentSession.jumpToTick` to pass engine rational ticks (`254_016_000_000` ticks/s) directly to timeline seek.

### Fixed
- Fixed `useProjectOperations` omitting `setNotice` from its return object and added function guards in `ExportWorkspace.tsx` and `useAgentSession.ts`, preventing `setNotice is not a function` runtime errors after visiting the Deliver workspace.
- Preserved existing `rounds` metadata across `tasksheet.update` and UI recipe template loads so review history is not dropped.

## [0.1.2-alpha.6] - 2026-11-11

### Added
- **AF3 — Measured Self-Check (`verify.run`):**
  - Added read-only `verify.run` engine command and MCP tool returning empirical verification metrics across a sequence or named range.
  - Bounded checks: Audio integrated LUFS, dBTP true peak, dead air/silence duration; Video highlight clipping, crushed blacks, frozen frames; Captions safe area and reading speed; Project brief duration tolerance; Provenance unreviewed edits and offline media.
  - Presets for delivery platforms: `web-1080p`, `vertical-9x16`, `broadcast-r128`.
  - Negative controls verifying failed thresholds and enforcing zero invented aggregate quality scores.
- **AF5 — Untrusted Media Provenance & Origin Tracking:**
  - Standardized structured payload wrapping (`{ text, untrusted: true, source }`) for media-derived text across search, preview, inspect, transcripts, captions, OCR, filenames, and imported metadata.
  - Server-owned origin tracking and brief-boundary fences preventing prompt injections in media text from executing destructive filesystem or admin actions without explicit human approval.
- **AF6 — Agent & Review UI (Lane 1):**
  - Always-visible top-bar `AgentStatusChip` with live state dot (`idle`, `thinking`, `editing`, `waiting`, `stopped`), step progress, and an immediate **Stop** button (≤ 1s halt with no late apply).
  - Globally mounted Stop control in the Deliver workspace (`ExportWorkspace.tsx`).
  - `AgentCard` with editable human brief, numbered plan steps with timeline seek navigation, inline permission request cards (`Allow once`, `Allow session`, `Deny`), and telemetry status.
  - `ReviewCard` prioritizing low-confidence edits first, before/after previews, rationale display, `verify.run` report viewer, whole-branch Accept all / Reject all (`project.branch_merge`), and scoped keyboard shortcuts (<kbd>J</kbd>/<kbd>K</kbd>, <kbd>A</kbd>, <kbd>R</kbd>, <kbd>F</kbd>, <kbd>Space</kbd>).
  - `AgentSettingsModal` configuring daemon endpoint, default security grants, auto-merge policies, audit log path, and onboarding demo tasks.
  - `StatusBar` extended with active branch (`🌿 agent/rough-cut`), active profile mode, and last actor attribution.
- **Packet 5.2 — Co-Editing React 19 Panels (Lane 1):**
  - `AiBranchDiffRibbon.tsx`: Timeline ribbon displaying active branch badge, ghost playhead indicator (`accent-text-violet`), change markers along timeline zoom, and whole-branch Accept all / Reject all buttons.
  - `VideoScopesPanel.tsx`: 60 FPS studio scopes (Waveform 0-100 IRE, Vectorscope, RGB Parade, Histogram) with raw canvas rendering (strictly no glass or blur on scope surface) and AI Target Bounds overlay.
  - `ScriptSyncPanel.tsx`: Word-level Whisper transcript viewer with click-to-seek, multi-take carousel (`T1`, `T2`, `T3`), word-level ripple cutting, and explicit `untrusted: true` provenance tags.
  - `AgentTelemetryDrawer.tsx`: Dock section displaying live MCP tool feed, before/after telemetry deltas (LUFS, dBTP, dead air), JSONL export, and "Save as skill" recipe persistence.

### Fixed
- Fixed parity report drift in `docs/PARITY.md` and synchronized command catalogue to 473 commands.
- Fixed late-apply cancellation race condition ensuring stopped agent preparation never mutates project state.
- Maintained strict geometry invariance across 1920/1600/1280 viewports across all 7 shell modes and full-page deliver workspace.

### Added
- **AI-Native & Agent-First Foundation (Packets AF1 & AF2):**
  - Canonical tool profiles (`admin`, `colour`, `audio`, `review`, `rough-cut`, `fine-cut`, etc.) and three-tier permission model (`Read`, `Edit`, `Filesystem`).
  - Actor identity (`ActorId`), session viewport isolation (`playhead`, `selected_clips`, `active_branch`), and session generation fencing (`session.stop` / `session.resume`).
  - Durable clip and timeline region locking (`project.lock_clip`, `project.lock_region`, `project.lock_release`, `project.lock_reclaim`, `project.locks_list`).
  - Change journal tracking durable revisions, inverse state snapshots, and rollback-safe atomic transactions (`command_batch` with `atomic: true`).

- **Edit Rationale, Confidence & Human-Owned Brief (Packet AF4):**
  - Per-edit rationale (≤200 characters) and declared confidence (`high | medium | low`) carried through generic command envelopes, atomic transactions, MCP, and desktop bridge.
  - Attached clip agent notes with active markers and provenance tracking.
  - Human modification to agent-edited clips clears active status and records `HumanCorrection` without erasing agent provenance.
  - Rust-owned `project.brief_set` and `project.brief_get` with human authority check (agents refused with `PermissionDenied`).
  - Project schema version 18 with lossless migration from previous versions.

- **Offline audio processing (Packet 4.2):** shared `audio_process` MCP/desktop
  tool for fractional phase alignment, spectral room-tone gap filling,
  energy-keyed ducking automation and measured loudness normalization. Four
  atomic Rust commands bring the catalogue to 462; stale snapshots are rejected,
  failed edits clean up derived audio, and successful WAVs survive undo/redo and
  save/reopen. Normalization uses an undoable master bounce and actual 4× FIR
  inter-sample peak measurement. Room tone currently fades inside gaps rather
  than crossfading dialogue edges. Cinema stem separation remains pending a
  suitable verified model. See [audio processing](docs/audio-processing.md) for
  limits and evidence. The desktop lockfile now includes the plugin-host
  dependencies introduced in Packet 4.1.

- **Native CLAP plugin hosting + render parity (Packet 4.1):** the
  `saturn-audio-dsp` crate hosts CLAP plugin chains through `clack-host`
  (in-process and out-of-process), with track chains persisted as
  `Track.dsp_plugin_chain` slots. `dsp.load_plugin` / `dsp.set_plugin_param`
  engine commands (458 commands now, both `since` 0.4.0, transaction-undo)
  validate plugin format (CLAP only — other format tags stay schema-valid
  but are refused at the command layer), trusted plugin paths
  (`$HOME/.clap`, XDG `clap`, `/usr/{,local/}lib/clap`, operator-opt-in
  `SATURN_PLUGIN_ROOT`), 0..=1 parameter values, and the 64-slot chain cap.
  Plugins run in a dedicated `saturn-plugin-worker` child process over a
  UDS control channel + `/dev/shm` SPSC rings (one command in flight; one
  typed auto-respawn and replay after a crash, then a typed
  `DspError::Sandbox`; an explicitly set `SATURN_PLUGIN_WORKER_BIN` override
  is honoured exactly or fails). The render engine stages chain payloads to
  the new `saturnaudioplug` GStreamer element and attaches it per audio clip
  with a non-empty chain — the identical sandboxed host the parity test
  exercises: engine preview render vs full export render match within
  −90 dBFS (the Packet 4.1 gate), and the element-level run measures the
  fixture gain plugin's exact ×2. Web preview stays the documented JS
  approximation (plan §4.4).

- **Automated shot matcher (Packet 3.3):** `color.match_shot_to_reference` fits a primary-wheels payload (exposure, per-channel gain, gamma, offset + skin-tone lock) from a target clip's measured quantile alignment against a reference hero shot's source frame and applies it as a provenance-tagged (`origin: "shot-match"`) color node through the validated engine command channel — driven identically by the desktop bridge (`color_match_shot_to_reference`) and the headless MCP tool, with the frame decode + fit on the blocking pool and only the checkpointed command under the engine lock. Verification gate (`tests/shot_match.rs`): mismatched-camera synthetic pair (−0.45 stops, cool WB, gamma crush) graded through the same persisted wheels payload the engine command applies lands at mean per-pixel CIEDE2000 ΔE ≈ 0.57 against the gate's < 1.5 threshold, with a worst 3×3-patch gate over the same domain (single pixels are 8-bit quantisation-limited near ΔE ≈ 1.8 per code step, so the patch mean is the honest fit-residual metric — documented in `docs/AI_NATIVE_PLAN_CHECKLIST.md` Packet 3.3 notes). Skin lock aligns the band's magnitude-weighted chroma hue-direction vector, not the vectorscope angle, and its statistics normalise by Σ chroma magnitude on decoded continuously re-encoded signal.

## [0.1.2-alpha.2] - 2026-11-07

**First-run fix:** the security batch's write-grant lifecycle broke the
welcome screen's very first "Create project" on a fresh install
(reported on the v0.1.2-alpha.1 flatpak install): `createProjectFromWelcome`
minted its dialog grant **before** `project.new`, which clears session write
grants on project switch, so `file.save` ran with no grant, no active
project directory and — outside dev-layout defaults such as the app data
dir — was rejected with "Write target … is outside the allowed roots"
(the user picking `~/Documents` in the native dialog is exactly this
case). The grant is now minted after `project.new`, immediately before the
`file.save` it authorizes, matching every other dialog-driven write flow;
a lifecycle-ordering regression guard was added to
`ui/src/app/writeGrants.test.ts` (`project.new` clears grants → grant after
→ `file.save`). Flatpak sandbox permissions were checked (`--filesystem=home`
was already granted; only the grant lifecycle was broken). No engine,
security-surface, or policy changes.

## [0.1.2-alpha.1] - 2026-11-07

**Security batch (beta tags wait for explicit
authorization):** the last open security-audit finding (MEDIUM-LOW, engine
write commands outside the path validator — a silent write-any-file-as-the-user
primitive for a bridge agent or compromised renderer following injected text)
is closed with a strict write-root policy plus session dialog grants
(`docs/planning.md` §6f, `docs/security-audit-report.md` Resolution 2).
Engine-dispatched writes (`file.save`, `interop.export_*`, `shortcuts.export`,
`export.presets.export`) and the raw-path shell wrappers
(`start_export`, `queue_export`/`retry_export`, `export_frame`,
bridge `render_start`) only accept destinations under the app data dir, app
cache, active project directory, or a session grant minted through the UI's
native Save/Export dialogs (`register_write_grant`); the bridge cannot create
grants and headless harnesses opt in via `SATURN_ALLOW_ANY_WRITE_TARGETS=1`.
The subtitle/marker/interop exporters now honor dialog-picked destinations
(their previous roots-only validation could never accept user paths). The
batch also closed the audit's earlier write-surface enumeration gap:
`render_start`'s bridge output path is the same primitive and is now
gated identically. New acceptance
evidence: `tests/native/write_policy_workflow.py` (bridge rejections named
and physical, in-roots writes land, grants unreachable from the bridge, the
documented bypass works).

**AI-native architecture, Phases 0–2:** the first three plan
phases landed as engine-render core, not UI demos. Phase 0 — engine-owned
unified viewport state (Packet 0.1) and schema v15 with BLAKE3 content
fingerprints plus copy-on-write timeline branches (Packet 0.2). Phase 1 —
the perception crate (`saturn-perception`): frame & contact-sheet
extraction for the AI vision loop (`vision_extract_frame_sheet`), real
video-scope telemetry (`color_read_scopes`) and audio telemetry
(`audio_read_telemetry`; octave FFT, phase correlation, dialogue SNR)
with a `render_frame` fix (1.2/1.3). Phase 2 — real offline
Whisper transcription with script sync (`speech.*`, 2.1);
shot detection with SigLIP semantic search (`media.semantic_query`)
and cut-continuity measurement (`edit_evaluate_cut_continuity`) (2.2);
MODNet matting, Depth-Anything-V2-Small depth and measured motion
tracking (2.3). The
compliance dossier (provenance rules, dual-licensing plan) applies to all
of it.

**AI-native Packet 3.1 (scene-referred GPU colour):** a real wgpu 30
compute pipeline replaces simulated colour preview — `Rgba32Float` textures,
WGSL transforms generated from a single Rust source of truth
(`crates/saturn-core/src/color/`), per-camera IDTs (ARRI LogC4, RED Log3G10,
Sony S-Log3, BMD Gen 5, Apple Log, Rec.709 video), ACEScg/ACEScct working
spaces, Rec.709/P3/PQ outputs, and Linux DMA-BUF import. Project state gains
`Project.color_management` and `MediaAsset.idt`; the engine gains
`ocio.set_pipeline` / `ocio.set_media_idt` (a new top-level **Color** menu).
Simplification is documented, not hidden: display transforms use primaries
matrices + transfers without the ACES RRT tone scale, and PQ maps SDR white
to 100 nits. GPU-vs-CPU agreement is tested over 6 transforms × working
spaces × ODTs at 2e-4 on real hardware.

**AI-native Packet 3.2 (WGSL color node graph, power windows & film
emulation):** the node graph is real — persistent
`Clip.color_nodes` (scene-linear ACEScg, insertion-order chain between
legacy adjustments and the display transform) with seven evaluated node
kinds: primary wheels, HDR zones, RGB curves (monotone cubic), 3D LUTs
(tetrahedral lattice interpolation), HSL qualifier, color-warper grid and
film print emulation (grain/halation/gate weave). Power windows (rect /
ellipse / polygon, pivot-scale-rotate transforms, softness, invert,
opacity) gate each node; one typed-error blob-packing plan is shared by a
f64 CPU reference and the f32 WGSL chain, asserted equal per node kind on
real hardware. Four engine commands ship (`color.node_add`, `color.node_update`,
`color.add_power_window`, `color.emulate_film_print`; catalogue now 455
commands): wire payloads validate strictly, the persisted schema is
forward-compatible, and unimplemented states (auto-tracked windows,
unshipped film stocks) return typed errors rather than silently passing.
Shader hardening per §10.2.3: naga pre-validation of every WGSL program,
`wgpu` error scopes around pipeline creation and dispatch, no panics from
faulty input. Memory limits (16 nodes / 4 windows / 8192 blob words) are
checked with typed errors before any GPU work. Documented design
constants (not measurements, §4.4): deterministic gate-weave model
(amplitude `weave_mm / 36`, incommensurate 24/17-frame periods), halation
bright-pass at 1.0 with σ=2 9×9 Gaussian (normaliser 23.990704) and
red-dominant spill tint, grain amplitude scale 0.10. Curves window gating
mixes toward the curved value by gate. Also fixed a Packet 3.1 readback
bug: per-row GPU readback copies used the default `(0,0)` texture origin,
so every row of any multi-row readback returned texture row 0.

**Build fix (same release, packages apply):** `ort` downgraded
2.0.0-rc.15 → 2.0.0-rc.10 (ONNX Runtime 1.31 → 1.22 series). pyke's
prebuilt ONNX Runtime binaries from ort-sys rc.11 onward are built against
glibc ≥ 2.38 and GCC-13 libstdc++; linking `libort_sys` failed on the
release packages job (ubuntu-22.04, glibc 2.35) with undefined
`__isoc23_strtol/strtoll/strtoull` and `_M_replace_cold`, and any binary
so linked would also have failed the Debian 12 install proof at runtime
(rc.15 ships no older-glibc build target and ort-sys rc.15 has no
from-source strategy; verified by symbol bisect of pyke archives rc.9–
rc.14). rc.10 keeps the Debian 12 / Ubuntu 22.04 package support floor
unchanged; all perception model e2e tests (MODNet matting, Depth-Anything
depth, SigLIP embeddings) re-run green on the 1.22 runtime. Perception
API follow-through: `ort` rc.10 completions use `commit()`, env-free
`Session::builder()`, and direct `inputs`/`outputs` fields.

**Build fix 2 (same release, rpm proof):** the same release's packages
run then caught a second packaging issue: Packet 2.2's `ort` pulls
`ureq`/`native-tls`, which on Linux links the **system** OpenSSL
dynamically — and fedora:latest (45) ships OpenSSL 4 with `.so.4`
sonames, so the rpm install proof failed with `libssl.so.3 => not found`
(ldd). The packaged app binary now statically links a vendored OpenSSL
(app linux-target only; dev/test builds and the CLI keep the dynamic
dep), removing the system-libssl requirement from the shipped binary.
The ort pin is now exact (`ort = "=2.0.0-rc.10"`) — a caret req on a
pre-release admits later rcs, and `cargo update` re-resolved to rc.15
once in the app workspace lock.

## [0.1.1-alpha.1] - 2026-10-27

Beta-readiness evidence release: every Linux package route now carries a
**recorded real-install proof**, and the flatpak route ships its first
build artifact. The .deb installs via real dpkg in a debian:12 CI
container and renders H.264 MP4 (1920x1080, 6.02s verified in-container);
the .rpm installs via real dnf in fedora:latest and renders WebM/VP8
(1920x1080, 6.03s verified via gst-discoverer) — and the proof caught the
.rpm listing rpmfusion-only/SUSE-style Requires, making it uninstallable
on stock Fedora; the dependency set is fixed to the verified free-repo
packages. The flatpak is built and acceptance-driven in CI (GNOME 49
runtime, GES 1.26.11 in-sandbox) and attached as a single-file bundle.
Also since 0.1.0-alpha.26: competitor product names are scrubbed from
identifiers, UI copy, and live docs in favor of generic wording (the
interchange formats keep their factual names; the xmeml import retains
back-compat input aliases), planning.md is condensed to live state, the
known-limits review (E.6) is recorded in the README, and the acceptance
runbook gained gst-discoverer probing, format-aware render verification,
and hardened container tracing. Known limitations and per-route evidence
gaps (one non-dev-machine report per package) are stated in the README
and docs/distribution.md.

## [0.1.0-alpha.26] - 2026-10-27

Tier-1 closure release: the final six Tier-1 gaps resolve and Tier 1
reaches **388/443 covered with 55 honest na — 100% effective** for Beta 1
scope (Tier 2 holds 123/207, 100% effective; 511 covered overall).
clip.enable arrives as a real engine command: Clip.enabled (serde
default-true, so pre-existing projects load enabled), the render
pipeline skips disabled clips, the preview scheduler filters them
before every audio/title/visual gather, and the command toggles when
`enabled` is omitted. The Sequence menu gains Linked Selection
(clicking a linked clip selects its whole Clip.group_id group) and
Selection Follows Playhead (the clip under the playhead is selected as
it moves, topmost video track first, disabled clips never) — both
editor-held, the engine never sees selection. Captions gains Show
Active Track Only (hide all tracks, show activeTrackId). Media gains
Create Proxies (prepare_video_preview job per video asset without a
proxy, result attached; sources that already decode natively are left
alone). Proxy Presets records honest na: one fixed 1280x720 VP9 webm
preview profile, no preset system. Catalogue: 440 commands, 112
ui_only.

## [0.1.0-alpha.25] - 2026-10-27

Tier-1 milestone release crossing **400 covered**: 383/443 Tier 1 (98%)
plus the first Tier-2 audit - 123/207, for **506 covered overall**. The
file family goes 6/57 -> 36/57: engine-side interchange exports (EDL /
FCPXML / Final Cut Pro 7 XML / OpenTimelineIO, round-trip tested
through the import arms), Save As / Save a Copy (file.save copy
semantics keep the editor on the original path), Revert, Close
Project, Reveal in File Manager, Export Frame, autosave + recovery
flows on the existing Tauri snapshot infra, and the File > New
synthetic media generators - black video, colour matte and
transparent video written as hand-encoded RGBA PNGs (own crc32/
adler32, no new dependencies) and SMPTE bars + 1 kHz tone rendered to
MP4 via GStreamer. The Tier-2 audit opens with honest mappings:
graphics 59/82, multicam 23/35 (keys 1-9 cut through
multicam.switch_angle), mixer 11/20, effects 11/16; documented na
where the model diverges (no submixes/sends, no mogrt export, no
capture pipeline). 21 file-family divergences recorded (no AAF/ALE/
OMF, no templates, one project per window).

## [0.1.0-alpha.24] - 2026-10-27

Tier-1 milestone release: **353/410 (86%)** — the 350 milestone closes
with the clip + sequence families (69 FC commands newly mapped). The
clip family reaches 37/57 covered (1 deferral: clip.enable). Real
per-clip audio lands: Clip.volume_db (render applies track gain +
clip volume), inspector volume nudges (-3/-1/+1/+3/0 dB), frame-fit
presets (fill/fit/100% computed from media vs project aspect), Make
Subclip (source marks cloned into a new asset), Replace Clip
(timeline.replace_media keeps timing and effects), and multicam
flatten. The sequence family reaches 32/45 covered (2 deferrals:
linkedSelection, selectionFollowsPlayhead): Add Edit to All Tracks
(razor everywhere), Sequence Settings (validated width/height/frame
rate), Inspect Sequence, Close Sequence, nested-sequence reveal
(compound clip -> embedded Sequence -> open), and FC gap navigation
(next/previous in sequence/in track). media.reveal gives Match Frame
and Reveal in Project a shared gesture. Honest na recorded where the
model diverges (no A/V split for extract audio, no remix/ducking, no
freeze frames, no preview render cache, no through-edits).

## [0.1.0-alpha.23] - 2026-10-26

Tier-1 milestone release: **302/440 (69%)** — the 300 milestone is
crossed with two whole families. The timeline family closes its book
(+34, including equivalents): FC track targeting lands as editor-held
state — targeted video/audio track sets (V1/A1 defaults, 1-based
ordinals) driven by timeline.setTargeting, sixteen toggleTargetV1-V8/
A1-A8 switches, move-all up/down per kind, toggle-all including the
source-patching aliases (one shared state), and undoable
targeted-flag mutations (mute/solo for targeted audio tracks, track
output for targeted video). Razor maps to the existing split-at-
playhead command; the Track Settings dialog maps to the per-property
track gain/pan/mute/solo/lock commands. Edit > Select adds clip
selection helpers: select matching clips by media name or label,
mark the bounded gap at the playhead in/out, and step Select Next/
Previous Clip in timeline order. The project-panel remainder (+17,
2 na): freeform layout for the media pool — engine-persisted card
positions, clip-size scaling, align-to-grid, reset, stack/unstack,
and named arrangements under File > Project Panel; Clear removes
selected media (refusing in-use items); saved search bins run
case-insensitive name queries; ingest settings and matte colour are
recorded na (no ingest pipeline, no colour-matte generator yet).
Catalogue: 402/402 shipped, 89 UI-only.

## [0.1.0-alpha.22] - 2026-10-26

Tier-1 milestone release: **251/442 (57%)** — the 250 milestone is
crossed with two whole families. The edit family closes its menu
(+29): FC labels land as a schema-backed clip attribute — a
serde-default `label` colour on every clip, 16 engine-validated
colours under Edit > Label, and an inset accent on timeline clips —
alongside an engine-held attribute clipboard (copy/paste/remove of
grading, effects, speed and ramp, motion blur), duplicate,
duplicate-consolidation, head-frame ripple delete, unused-media
removal, and the ui_only paste-insert, paste-media, cycling
find/find-next, select-all-matching, select-label-group, and
edit-original (path-copy fallback). The project-panel family adds 18:
File > Project Panel gains engine-persisted media-pool view state
(mode, sort, columns) with named view presets (save/save as/list/
restore/rename/delete), panel row listing, undoable project notes,
per-media source-monitor marks, and media-pool multi-select
(select all/deselect). Catalogue: 353/353 shipped, 84 UI-only.

## [0.1.0-alpha.21] - 2026-10-26

Tier-1 milestone release (P18) under the new milestone cadence:
**204/442 (46%)** — the 200 milestone is crossed. The trim family
closes completely at 24/24: an engine-held edit-point selection plus a
ripple trim-type flag drive 19 structured trim commands (frame and
ten-frame trims, signed nudges, extend-to-playhead, extend/ripple the
next or previous edit onto the playhead, edit-point select/nearest/
clear, monitor, trim-edit context, toggle type, and default
transitions), all sharing the extracted `timeline.trim_clip`
validation core; the five ui_only dynamic-trim transports ride the
keyboard trim session from new `trimTransports` wiring, and entering
trim mode mirrors the edit point into the engine. The markers family
gains 18: chapter and flash-cue markers, range markers from the In/Out
pair, per-side In/Out clears, Mark Clip and Mark Selection, a
settings-backed marker colour filter, the copy-paste-includes-markers
preference, and split-marker audio/video domains with dedicated mark
and navigation commands. Catalogue: 305/305 shipped, 75 UI-only.

## [0.1.0-alpha.20] - 2026-10-26

Tier-1 coverage Batch 4 (P17): the export family closes completely
at 19/19 — coverage 162/442 (37%). Nine engine-backed commands: the
real capability table (MP4/H.264/AAC hardware-optional, WebM/VP8/
Vorbis), a persisted export preset store with factory presets and
favorites, and export settings resolution against the current
project. Ten ui_only commands drive the shell's JobManager queue —
quick export, add/list/cancel/remove/reorder/retry/clear, and the
runner's start/stop gates — backed by a retry registry and new
move/remove queue APIs. The Deliver workspace gains the engine
preset bank, a live resolve summary, and Quick Export; the batch
queue drawer now renders the real queue. Catalogue: 263/263 shipped.

## [0.1.0-alpha.19] - 2026-10-26

Tier-1 coverage Batch 3 (P16): the shortcuts family closes completely
at 16/16 — coverage 143/442 (32%). Thirteen new settings-scoped
commands: per-command and per-key shortcut queries, conflict and
audit reports, single-override clear, conflict resolve, JSON export,
a persisted preset store (save/load/delete over named override sets
with a factory `default`), and a settings-scoped undo/redo stack
beside the settings file. The Keyboard Shortcuts dialog surfaces all
of it — audit counts, undo/redo, presets, per-row inspect, resolve,
clear, and file export. Catalogue: 244/244 shipped.

## [0.1.0-alpha.18] - 2026-10-26

Tier-1 coverage Batch 2 (P15): the media family lands at 15/17,
coverage 130/442 (29%). Nine new shipped commands: auto-relink of
moved media from picked folders, deliberate offline marking (single
and all), changed-file refresh with size/mtime baselines, colour info
with real colourspace/gamma metadata on assets, proxy state
(attach/detach per asset, project-wide proxy playback toggle), and a
Media pool search focus gesture. Five FilmCraft media commands are
documented as equivalences of the existing relink/check machinery.
Proxy transcode creation stays a genuine gap for a future proxy
phase. Catalogue: 231/231 shipped.

## [0.1.0-alpha.17] - 2026-10-26

Tier-1 coverage Batch 1 (P14): playhead, prefs, and history families
closed id-verified, captions at 21/22. Tier-1 coverage 116/442 (26%)
from the per-id audit — 12 new shipped commands (caption list/delete/
split/merge/next/previous/track-visibility/cue-select/go-to,
history.list, prefs.schema), 6 audit equivalences documented, and the
Captions panel upgraded with multi-cue selection, navigation,
split/merge/delete, track visibility, and reveal. The undo/redo stacks
now carry command labels, surfaced in a new Edit > Undo History
dialog. Catalogue: 222/222 shipped.

## [0.1.0-alpha.16] - 2026-10-25

Twelfth and final parity fulfilment task: the planned-command list
reaches **zero**. The last three entries — `workspace.library`,
`workspace.ai`, `workspace.export` — were placeholder switchers for
workspaces that do not exist (`DavinciWorkspace` has no such values,
and the generic `workspace.*` menu interception would have bricked the
router on first use). They are purged under the G2 precedent, with the
phase2 purge test extended so the ids resolve to the standard
unknown-command error. The real surfaces are served by shipped
switchers: the Media pool is the library, Export is the Deliver
workspace, and AI lives in the transcription and media-pool flows.

### Campaign summary (Tasks 5–12, alphas 5–16)
The three-way audit (engine dispatch + UI affordance + test) has now
verified or dispositioned every command in the catalogue:

| Metric | alpha.4 (start) | alpha.16 (now) |
|---|---|---|
| Shipped commands | 115 | **210 of 210 in catalogue (0 planned)** |
| Tier-1 coverage | 15% | **31% (138/443)** |
| Tier-2 coverage | 8% | **9% (19/207)** |
| Tier-3 coverage | 0% | **18% (3/17)** |

Three dynamic-dispatch finds (InteropModal, the dead speech flows, the
already-wired `shortcuts.set`), two dead-flow repairs, and one purge
with regression test. **Beta 1 planning is now unblocked** — the
original gate was closing the Tier-1 command gaps.

---

## [0.1.0-alpha.15] - 2026-10-25

Eleventh parity fulfilment task: caption styling and engine-backed
shortcut sync. `caption.style_set` gains a style section in the
Captions panel (size, fill, stroke, and background with Apply — first
save creates the track's reusable style, later saves update it), and
`shortcuts.set` is flipped as a dynamic-dispatch case: the
ShortcutsDialog editor and its sync hook were already dispatching it;
only the catalogue flag was stale. The catalogue stands at 213
commands with 210 shipped and 3 planned; both commands are Tier-1, so
Tier-1 coverage moves 136 → 138/443 (31%).

### Added
- **Caption style section.** The Captions panel gains a compact style
  bar — font size, fill / stroke / background colours, stroke width,
  and Apply — saved to the selected track through `caption.style_set`.
  Graphics > Captions > Set Caption Style opens the panel.
- **New engine test** `caption_style_workflow_with_undo`: rejection of
  unknown tracks, empty names, and unknown style ids; create with
  engine defaults filling omitted fields; partial update semantics;
  undo walking back both the update and the creation.

### Fixed
- The ShortcutsDialog doc comment claimed overrides lived only in
  localStorage; they are mirrored there and synced to engine settings
  (`settings.json`) through `shortcuts.set` / `shortcuts.list`.

---

## [0.1.0-alpha.14] - 2026-10-25

Tenth parity fulfilment task: media metadata re-probe. The media seam
deferred since Task 5 is closed — the importer's GStreamer probe is
now exposed as a Tauri command and wired to `project.update_media`,
which ships with a Media pool affordance and the File menu. The
catalogue stands at 213 commands with 208 shipped and 5 planned;
because this is a Tier-1 project-family command, Tier-1 coverage
moves 135 → 136/443 (31%).

### Added
- **Update metadata.** The Media pool toolbar gains an Update button
  (next to Scan, enabled when an asset is selected): it re-probes the
  selected file through the same Discoverer pass the import flow uses
  and applies the fresh kind/duration/dimensions to the engine, whose
  None-means-keep rule preserves existing waveforms. File > Update
  Media Metadata routes to the same operation.
- **Rust seam.** New `probe_media_for_update` Tauri command — it
  returns probe results for the engine dispatch, so project state
  stays owned by the core through the normal command pipeline.

---

## [0.1.0-alpha.13] - 2026-10-25

Ninth parity fulfilment task: the compositing Nodes panel. All six
`nodegraph.*` commands are shipped behind a real graph editor —
draggable node cards with SVG connection wires, per-node
enable/remove, a connect row with socket fields, per-edge disconnect,
and a roto-spline mask list. The Effects menu now renders in the menu
bar (it ships the nodegraph commands). The catalogue stands at 213
commands with 207 shipped and 6 planned; nodegraph is an extension
family with no FilmCraft tier, so tier coverage is unchanged (Tier-1
135/443, 30%; Tier-2 19/207, 9%).

### Added
- **Nodes panel** (Edit and docked workspaces): a dotted canvas where
  nodes are placed by the engine, dragged (position commits through
  `nodegraph.update_node` on drop), toggled enabled/disabled, and
  removed (the engine cleans up attached edges). Connections are
  drawn between the affected cards and listed below with one-click
  disconnect; Add Mask creates a four-point rectangular matte.
- **Menu dispatch.** Effects > Nodes items route to the hook: add
  node/mask dispatch immediately; the node- and edge-specific
  commands open the Nodes panel.
- `nodegraph_disconnect_workflow_with_undo` engine test covering the
  previously untested disconnect command (unknown edge reports
  `false`, real edge removal, undo restores).
- The e2e shell contract now asserts the Effects menu renders with
  shipped commands (previously it asserted the opposite).

---

## [0.1.0-alpha.12] - 2026-10-25

Eighth parity fulfilment task: live multicam editing. The multicam
monitor in the preview already had an angle grid, keyboard cuts, and a
Sync Waveforms button, but its callbacks were stubbed no-ops. They now
drive the real engine commands, and `multicam.create`,
`multicam.switch_angle`, and `multicam.sync` are shipped. The catalogue
stands at 213 commands with 201 shipped and 12 planned; multicam is a
Tier-2 family, so Tier-1 coverage is unchanged at 135/443 (30%) and
Tier-2 moves to 19/207 (9%).

### Added
- **Live cuts.** Clicking an angle tile in the monitor (or pressing
  1–9) switches the selected timeline clip's multicam angle via
  `multicam.switch_angle`; the engine links an unlinked clip to the
  group containing that angle. A notice asks for a timeline selection
  when none exists.
- **Waveform sync.** The Sync Waveforms button cross-correlates the
  first multicam group's angle waveforms (via the
  `sync_multicam_by_waveform` Tauri command) and applies the resulting
  per-angle offsets through `multicam.sync`; unsyncable angles fall
  back to zero offset with an honest notice.
- **Creation flow.** Clip > Multicam > Create Multicam Clip builds a
  group from the project's video/audio media assets (up to nine
  angles) and dispatches `multicam.create`; it is guarded when fewer
  than two assets are imported.

---

## [0.1.0-alpha.11] - 2026-10-25

Seventh parity fulfilment task: multi-track caption management. The
three `caption.track_*` commands were verified (engine dispatch +
panel affordance + test) and shipped. The Captions panel now manages
multiple caption tracks — pick, add, rename, remove — and cue editing
operates on the selected track. The catalogue stands at 213 commands
with 198 shipped and 15 planned; Tier-1 coverage is 135/443 (30%).

### Added
- **Caption track bar.** The Captions panel shows every caption track
  with its language, and can add a track ("Captions N"), rename the
  selected one, or remove it — removal is disabled on the last track,
  matching the engine's guard. Cue editing, import, and export all
  apply to the selected track.
- **Menu paths.** Graphics > Captions carries the track commands;
  rename prompts for a name.
- `caption_track_management_workflow_with_undo` engine test: lazy
  first-track creation, add/rename, empty-name and unknown-id
  rejection, undo of both the rename and the add, and the last-track
  removal guard.

---

## [0.1.0-alpha.10] - 2026-10-25

Sixth parity fulfilment task, and a bug-fix release: the speech
feature set (transcription, silence removal, filler removal) has been
dead in the UI since it was built — every flow invoked Tauri command
names that were never registered. This release repairs the seams and
ships the three `speech.*` commands behind them. The catalogue stands
at 213 commands with 195 shipped and 18 planned.

### Fixed
- **Speech flows work for the first time.** The transcription modal,
  silence detection, silence ripple deletion, and filler removal now
  call the registered commands (`transcribe_audio_speech`,
  `detect_timeline_silence`, `ripple_delete_silence`,
  `ripple_delete_fillers`) with the right arguments. Previously every
  one of them failed at runtime with an unknown-command error.

### Added
- **Transcription records what it heard.** The transcribe wrapper now
  returns the word-timed speech segments alongside the subtitle cues,
  and the UI keeps them so filler removal consumes exactly what the
  transcription produced instead of a synthetic guess.
- **Silence analysis uses real media waveforms.** Detection and
  silence ripple feed the first media asset's waveform peaks into the
  engine; without an audio-bearing asset the flows explain what they
  need instead of failing.
- **Menu affordances:** Audio > Speech opens the transcription modal;
  Edit > Speech entries open the speech tools that dispatch
  `speech.ripple_delete_silence` and `speech.ripple_delete_fillers`.
- `speech_ripple_delete_silence_workflow_with_undo` engine test: a 2s
  silent stretch is padding-trimmed to 1.9s, removed by ripple, and
  restored by undo.

### Changed
- `useSpeechOperations.ts` now owns the transcribe/silence modal state
  and handlers (useProjectOperations had passed the 800-line gate).
- Tier-3 coverage rises to 3/17 (speech is a Tier-3 family); Tier-1
  stands at 132/443 (30%).

---

## [0.1.0-alpha.9] - 2026-10-25

Fifth FilmCraft Tier-1 parity fulfilment task: the three small
singulars. `project.inspect`, `marker.ripple`, and `prefs.reset` were
verified (engine dispatch + real UI affordance + test) and shipped.
The catalogue stands at 213 commands with 192 shipped and 21 planned;
Tier-1 coverage reaches 30% (132/443) and the prefs family is fully
closed.

### Added
- **Project JSON viewer.** File > Inspect Project opens a dialog that
  reads the full project document from `project.inspect` — the engine
  source of truth — with a one-click clipboard copy. Useful for
  debugging and for parity comparisons.
- **Marker ripple.** The Markers panel gains a "Shift from playhead"
  control: enter a signed frame count and every marker at or after the
  playhead moves by it (the engine clamps at zero and reports what it
  shifted). Markers > Ripple Markers prompts for the same shift in
  seconds. Frame-to-tick conversion is unit-tested, including NTSC
  fractional rates.
- **Preference reset reaches the engine.** The Preferences dialog's
  Reset flow now also clears the engine's persisted prefs store, not
  just the in-memory state.

### Changed
- Engine tests: `prefs_reset_clears_stored_preferences` (set + reset
  round-trips through the settings file and a reload stays empty) and
  `project_inspect_reflects_edited_document` (the inspect snapshot
  reflects project name, media, and timeline tracks).

### Notes
- Accurate record for alpha.8: the interop importers' Import modal
  (InteropModal via the `import_timeline_interop` Tauri command) already
  dispatched the same engine commands when alpha.8 shipped; alpha.8's
  direct File > Import flow remains a second entry point to them.
- Deferred: `project.update_media` stays planned — it needs a file
  re-probe command exposed to the UI before an honest affordance can
  be built (`probe_media_file` is internal to the Tauri media
  commands today).

---

## [0.1.0-alpha.8] - 2026-10-25

Fourth FilmCraft Tier-1 parity fulfilment task: the interop importers.
The four `interop.*` commands gained their real File > Import UI
affordances and are now shipped — EDL, FCPXML, Premiere XML, and OTIO
timelines can be brought in from the app for the first time. The
catalogue stands at 213 commands with 189 shipped and 24 planned.

### Added
- **File > Import now works end to end.** `interop.import_edl`
  (CMX 3600), `interop.import_fcpxml`, `interop.import_premiere_xml`,
  and `interop.import_otio` open a file dialog with format-specific
  filters, read the chosen file through the sandboxed
  `read_text_file` Tauri command, and hand the contents to the engine
  (the importers parse contents, not paths). EDL and OTIO imports pass
  the filename stem as the project name.
- A successful import resets the editing surface the same way opening
  a project does — selections cleared, playhead to zero — and lands
  the user in the editor with a "Timeline imported" notice. Parse
  failures surface through the standard notice path.

### Changed
- Tier-2 coverage rises to 16/207; the interop family is a Tier-2
  family, so Tier-1 stands at 129/443 (29%).

---

## [0.1.0-alpha.7] - 2026-10-25

Seventh engineering alpha: the third FilmCraft Tier-1 parity fulfilment
task. Twenty-eight commands across the track, bus, media, project, prefs,
shortcuts, and edit families were verified (engine dispatch + real UI
affordance + test) and flipped to shipped. Tier-1 coverage now 29%
(129/443); the catalogue stands at 213 commands with 185 shipped and only
28 planned.

### Changed
- **Mixer and Fairlight wiring is official:** `track.set_gain_db`,
  `set_pan`, `set_muted`, `set_solo`, `set_locked`,
  `set_audio_processing`, and `set_bus_route` (channel-strip faders,
  header toggles, bus routing) plus `bus.set_gain_db` (Fairlight master
  bus fader) are shipped — the UI existed on day one; the catalogue now
  says so.
- **Media pool with folder bins:** `media.list`, `create_bin`,
  `rename_bin`, `delete_bin`, `move_to_bin`, and `update_properties`
  shipped (pool refresh via `media.list` powering the F1 media server).
- **Project plumbing:** `project.status` (the ProjectProvider status
  poll) and `project.switch_sequence` (header sequence switcher).
- **Editing-session gestures:** `edit.begin_gesture` / `edit.end_gesture`
  (the trim and drag gesture brackets used by the undo system).
- **Graphics and captions:** `title.update` (graphics title editor) and
  `subtitle.add` / `update` / `remove` / `clear` (inspector subtitle
  editor).
- **Preferences and shortcuts:** `prefs.get` / `prefs.set` (settings
  sync) and the four shortcut-override commands (`list`, `set`, `reset`,
  `import`).
- **Catalogue hygiene for plumbing commands:** menu-less shipped specs
  gained their natural menus per the validator (`edit.*` gesture pair and
  shortcut overrides under Edit, `project.status` / `media.list` /
  `prefs.*` under File), and params are now documented instead of empty.

### Added
- `shortcuts_import_and_reset_workflow` engine test: import rejects
  unknown command ids before persisting, the imported map survives a
  settings-file reload, and reset round-trips through the same file.

---

## [0.1.0-alpha.6] - 2026-10-25

Sixth engineering alpha: the second FilmCraft Tier-1 parity fulfilment task.
Twelve commands gained their real UI affordances and flipped to shipped —
the **clip and timeline Tier-1 families are now fully closed**, with
Tier-1 coverage reaching 25% (110/443).

### Added
- **Track folder groups become fully manageable:** the new
  `useTrackGroupOperations` hook backs the existing create/collapse/rename
  flows and adds folder deletion (group header × button — tracks stay, they
  just leave the folder) and per-track folder assignment (a folder button on
  every track label). Menu route via prompt-based
  `timeline.assign_track_group` / `timeline.delete_track_group`.
- **Batch timeline editing surfaces:** `timeline.ripple_delete_batch` appears
  in the clip context menu and the Edit menu (selection-aware);
  `timeline.ripple_delete_ranges` works from mark in/out when set (otherwise
  prompts for a range); `timeline.move_clips_batch` moves the selection to
  the playhead preserving relative offsets, and multi-selection drags now
  move all selected clips together through the batch command. New pure
  `menuCommandParams` module builds the parameters.
- **New engine tests:** `ripple_delete_batch` (empty selection rejected;
  two clips removed, middle clip ripples left) and `ripple_delete_ranges`
  (interval cut, tail ripples left, report counters asserted) workflows in
  `command_workflow.rs`.

### Changed
- **Effects list reorder is real:** the up/down buttons in the Effects dock
  and inspector now dispatch `clip.reorder_effects` — both call sites were
  silent no-op stubs before.
- **Custom GLSL shaders round-trip:** the shader editor applies through
  `clip.update_custom_shader` (routed by payload kind); other effect
  payloads persist through `clip.update_effect`, replacing the
  non-catalogue `clip.update_effect_payload` call.
- **Color grade studio persists:** the RGB curves and HSL qualifier editors
  now save through `clip.update_rgb_curves` / `clip.update_hsl_qualifier`
  with live draft state (previously literal empty stubs), and the color
  studio `runCommand` path is wired.
- **Motion tracking panel is honest:** mode pills, stabilization
  smoothness, and pin-target now persist through `clip.set_motion_tracking`
  and `clip.pin_to_track`. Three phantom commands that had no backend
  (`clip.run_motion_tracker`, `clip.set_stabilization_smoothness`,
  `clip.pin_to_motion_track`) are gone. Note: tracking *point analysis*
  still happens at render in a later workstream — `saturn-render` already
  ports the evaluators (`evaluate_tracking_at`, `compute_stabilization_offset`);
  the setup is persisted in projects today.
- Catalogue: 213 commands, **157 shipped / 56 planned**. clip 17/17,
  timeline 35/35 shipped; `docs/COMMANDS.md`, `docs/PARITY.md`,
  `docs/reference/command-catalogue.json` regenerated.

### Known limits
- Motion-tracking point capture (the actual per-frame analysis) is not yet
  computed by the live pipeline; the inspector persists the tracking setup
  for the render stage, where the evaluators are already ported.

---

## [0.1.0-alpha.5] - 2026-10-24

Fifth engineering alpha: the first FilmCraft Tier-1 parity fulfilment task.
Thirty commands across the clip and timeline families were verified against
the verified-before-done rule (engine dispatch, UI affordance, test) and
flipped to shipped, moving Tier-1 coverage from 15% to 22%. No behaviour
change beyond a Clip-menu entry for slip — this alpha makes the catalogue
tell the truth about what the editor already does.

### Changed
- **Clip family fulfilment (0 → 10 shipped of 17 planned):** `clip.set_color`,
  `clip.set_keyframe`, `clip.remove_keyframe`, `clip.add_effect`,
  `clip.remove_effect`, `clip.update_effect`, `clip.toggle_effect`,
  `clip.set_color_wheels`, `clip.set_speed_ramp`, and
  `clip.set_motion_blur` are now shipped — each already had a working engine
  dispatch arm and a real UI affordance (Inspector operations, color docks);
  the missing `remove_keyframe` workflow test covers the nonexistent-time
  no-op (`removed: false`, no mutation) and targeted removal.
- **Timeline family fulfilment (10 → 30 shipped of 25 planned — 20 flipped):**
  `timeline.add_clip`, `timeline.move_clip`, `timeline.trim_clip`,
  `timeline.slip_clip`, `timeline.roll_edit`, `timeline.slide_clip`,
  `timeline.add_track`, `timeline.remove_track`, `timeline.link_clips`,
  `timeline.unlink_clips`, `timeline.create_compound_clip`,
  `timeline.decompose_compound_clip`, `timeline.add_transition`,
  `timeline.update_transition`, `timeline.remove_transition`,
  `timeline.add_title`, `timeline.create_track_group`,
  `timeline.toggle_track_group_collapsed`, `timeline.set_track_group_properties`,
  and `timeline.ripple_delete_gap` are now shipped with existing
  affordances (timeline context menus, trim/slip handles, header menu,
  panels).
- `timeline.slip_clip` gains its `Clip` menu entry so the catalogue validator
  accepts it as shipped (it was already reachable from the trim handles).
- Catalogue is now 213 commands (145 shipped, 68 planned) — `docs/COMMANDS.md`,
  `docs/PARITY.md`, and `docs/reference/command-catalogue.json` regenerated
  via `pnpm catalogue:sync`.

### Remaining in these families (next parity task)
- UI affordances still to build for 12 planned commands: the advanced
  inspector surfaces (`clip.reorder_effects`, motion tracking, pin-to-track,
  RGB curves, HSL qualifier, custom GLSL shaders ×2) plus ripple-delete
  ranges/batch and track-group assign/delete.

---

## [0.1.0-alpha.4] - 2026-10-24

Fourth engineering alpha: the glass-cards overhaul plan v4 is complete —
functional workstream F1–F6 (reactive selection, media relinking, transport,
keyframed exports, async encoder probe, Fairlight 4-band EQ), G-workstream
debt closed (typed per-workspace shell column presets, 1100–1280 right-dock
collapse), and the placeholder plugin-slot system removed.

### Removed
- **Fairlight placeholder plugin slots:** Removed the fake "PLUGIN SLOTS ·
  BUILT-IN EFFECT HOST PENDING" rack from the Fairlight channel strips, and
  the dead `track.add_audio_plugin` / `track.toggle_audio_plugin` commands
  plus the `Track.plugins` schema field behind them (catalogue is now 213
  commands; the real track DSP rack — 4-band parametric EQ, dynamics
  compressor, denoise — is the binding).
- **Collaborative multi-user "Lead Editor" subsystem:** Removed the header
  collab pill and identity, the dead Phase 12.1 modal state, the collab CSS,
  the `collab.acquire_lock` / `collab.release_lock` / `collab.record_change`
  commands and their engine dispatch, the `CollaborationState` project field
  (older projects simply drop the key on next save), and the Tauri
  `*_collaboration_lock` handlers. Catalogue is now 213 commands (113 shipped).

### Added
- **Per-workspace shell column presets & right-dock collapse (G7 debt):** The
  workspace switcher now applies plan §5's fixed column-ratio table
  (Edit/media/effects/fusion/animation `28/48/24`, Color `34/42/24`,
  Fairlight `40/36/24`) through a typed table that drives the shell's dock
  columns; in the 1100–1280 viewport band the right dock card collapses so
  the persistent monitor, toolbox, and timeline keep their room. The
  geometry-invariance walk verifies the preset re-ratio, the collapse band
  boundaries, and that the status-bar and no-overlap invariants hold
  throughout.
- **True 4-band track EQ (F6):** The Fairlight track EQ is a real 4-band
  parametric end-to-end — low shelf (80 Hz), mid bell (1 kHz), a new
  high-mid bell (2.5 kHz), and high shelf (8 kHz) — with the fourth band in
  the schema (backward-compatible default), the preview WebAudio chain, the
  DSP rack UI, and MP4 exports. Export now actually applies track EQ at all
  (a silent invalid-property bug previously dropped it), with failures
  surfaced instead of swallowed.
- **Async hardware encoder probe (F5):** GStreamer hardware-encoder detection
  now runs once at startup on a background job and is cached process-wide;
  the Deliver workspace reads the cached result (or the follow-up event) and
  shows the real encoder readout instead of a permanent "Probing..." placeholder.
- **Keyframes baked into exports (F4):** Clip position, scale, rotation, and
  opacity keyframes now appear in exported MP4s, matching the preview. The
  preview's cubic-bezier evaluator is ported 1:1 to Rust and a new
  `saturnkfvid` GStreamer element warps each frame around centre with
  keyframed opacity (straight alpha), attaching only to clips with visual
  keyframes; verified by live-pipeline tests.
- **Transport & frame export (F3):** The Program monitor transport now has
  Add Marker, Mark In/Out, Lift/Extract (`sequence.lift`/`sequence.extract`
  operating on the marked range — Lift keeps gaps, Extract ripples them
  closed) and Export Frame (single-frame PNG render via GES), plus monitor
  resolution telemetry and a Fit/50–200% zoom dropdown; the playhead
  timecode is accented violet.
- **MCP editing workflow:** Re-enabled `saturn-mcp` in the Cargo workspace with command discovery/execution, project and sequence inspection, media search and asset-placement preview, and asynchronous render jobs with progress and cancellation.
- **Live desktop MCP bridge:** Added a same-user Unix socket bridge so MCP edits use the open desktop project's shared editor state and undo history. Requests are size-limited and the runtime socket directory and socket use restrictive permissions.
- **Fairlight automation playback:** Added interpolated Read-mode volume and pan automation playback, plus a dedicated audio workspace hook and regression tests.
- **Render workflow coverage:** Added render range handling, cancellation/progress coverage, and expanded project command workflow tests.
- **Development plan:** Updated the main README and MCP documentation with verified capabilities, limitations, and the active delivery plan.
- **Control server:** `saturn-control` now builds and exposes `GET /health`, `GET /commands`, `POST /commands/:id/execute`, and a `GET /ws` event stream backed by the shared command registry, with route-level tests.
- **Graphics and project templates:** `saturn-graphics` and `saturn-project` are back in the Cargo workspace, with each type defined once in its owning module and library roots reduced to module declarations and re-exports.
- **CLI command journal:** `cli-anything-eep history` lists the commands the harness executed, stored as JSON lines in the XDG state directory.
- **Full CLI command surface:** Every command id in the engine registry now has a named CLI verb, including timeline split/ripple/slip/slide/roll/rate-stretch, transitions, marks and titles, clip effects/keyframes/motion blur/motion tracking/speed ramps/color wheels/curves/HSL/shader, media bins, project relink, subtitles, node graph, multicam, EDL/FCPXML/OTIO/Premiere import, collaboration locks, speech edits, and bus routing.
- **Managed control daemon:** `daemon start` launches `saturn-control`, records pid/port/log in the XDG state directory, `daemon status` probes `/health`, and `daemon stop` terminates only the recorded process.
- **Real MCP introspection:** `mcp tools`, `mcp resources`, and `mcp prompts` perform an MCP initialize handshake against `saturn-mcp` over stdin/stdout; `mcp start` runs the server in the foreground for a client.
- **Graphics template CLI:** `saturn-cli template create|list|inspect|export` reads and writes the `.sgt` format through `saturn-graphics`, and the harness exposes the same operations as `cli-anything-eep template ...`.
- **Sequence marks:** `timeline.set_mark_in` and `timeline.set_mark_out` are implemented in the engine as undoable sequence state, alongside `timeline.clear_marks`.

### Changed
- **App icon:** Replaced the old camera icon with the EEP hummingbird mark
  (`assets/icons/eep-icon.png`); the full Tauri desktop icon set (32–512 px,
  `.icns`, `.ico`) is generated from it and the header/welcome logos now use
  the same mark.
- **Title bar:** The app-name text next to the header logo is gone — the
  header leads with the brand mark alone (the window/Native title is
  unchanged).
- **CLI undo/redo:** `cli-anything-eep undo` and `redo` now delegate straight to the engine's `edit.undo`/`edit.redo` commands; the duplicate in-process undo manager and its fake inverse replay are gone.
- **Workspace membership:** `saturn-control`, `saturn-graphics`, and `saturn-project` are compiled and tested by `cargo test --workspace` again.
- **Python packaging:** The CLI harness now uses one `pyproject.toml` with a `[project]` table and the correct GPL-3.0-or-later license; `setup.py` and `requirements.txt` are removed, and unused `httpx`/`pydantic` dependencies are dropped.
- **CI workflow:** Renamed `.github/workflows/rust.yml` to `ci.yml`; its Python job now builds `saturn-cli`, `saturn-mcp`, and `saturn-control` before running the harness suite.
- **Warning cleanup:** Removed unused imports and variables across the workspace, replaced deprecated `IndexMap::remove` calls with `shift_remove`, and fixed an unreachable modifier pattern in shortcut parsing. `cargo check --workspace --all-targets` is warning-free.
- Expanded media/project IPC and path validation support, and updated editor smoke coverage for audio and export workspace interactions.
- Formatted and aligned Rust command, timeline, render, and project schema modules with current workspace conventions.

## [0.1.0-alpha.1] - 2026-10-23

First public alpha pre-release of Easy Edits Pro.

### Added

- A Linux Tauri desktop editor with project creation, persistence, recovery,
  media import, multi-track editing surfaces, and Rust-backed undo/redo.
- Media, Edit, Color, Fairlight, Keyframes, Fusion, and Deliver workspaces.
- GStreamer MP4/WebM rendering controls with software-encoder fallback.
- saturn-mcp, saturn-cli, and saturn-control integration with the shared Rust
  command engine.
- GitHub prerelease automation that published .deb, .rpm, and SHA-256 assets.
- Local media-server, path, and network-import hardening.

### Known limitations

- Software x264 output is the verified render path on the development laptop.
  Encoder detection exists, but hardware-encoded output is not verified.
- The published packages have not yet been recorded as installed and launched.
- The Unix desktop MCP bridge has no Windows implementation.
- Advanced Color, Fusion, effects, keyframe, export-queue, Fairlight DSP, and
  VST3-hosting work remains incomplete. See docs/planning.md for the active
  priorities and evidence required before a feature is called complete.
