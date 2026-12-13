// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Starship Control plugin bridge for the Easy Edits Pro desktop shell (`eep`).
//!
//! - When launched with `--mcp`, serves newline-delimited JSON-RPC over stdio
//!   against a real `EditorEngine` + GStreamer Discoverer + `saturn_render`.
//! - During GUI startup, publishes `$XDG_DATA_HOME/starship/plugins/eep.json`
//!   and listens on the Starship user-runtime bridge socket `eep.sock` with same-UID
//!   kernel `SO_PEERCRED` verification backed by the live Tauri `AppState`.

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use gstreamer_pbutils::Discoverer;
use saturn_core::{
    CommandRequest, EditorEngine, MediaKind, ProjectDocument, RippleDeleteReport,
    SilenceDetectOptions, TICKS_PER_SECOND, Tick,
};
use saturn_render::RenderSettings;
use serde_json::{Value, json};
use starship_plugin::{AppManifest, BridgeServer, PluginBridge, PluginTool, bridge_dir};
use tauri::{AppHandle, Emitter, Manager};

use crate::commands::media::{import_problem_reason, probe_media_file};
use crate::{AppState, autosave_once, register_allowed_media_path};

static CHECKPOINT_SEQ: AtomicU64 = AtomicU64::new(1);

/// Managed guard keeping the EEP Starship UDS server alive until app exit.
pub struct StarshipBridgeGuard {
    _bridge: Arc<PluginBridge>,
    _server: BridgeServer,
}

fn manifest() -> AppManifest {
    let socket_path = bridge_dir().join("eep.sock");
    AppManifest {
        schema_version: "1.0".to_string(),
        app_id: "eep".to_string(),
        name: "Easy Edits Pro".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        binary_path: "/usr/bin/easy-edits-pro".to_string(),
        launch_args: vec![],
        mcp_cli_args: vec!["--mcp".to_string()],
        socket_path: Some(socket_path.to_string_lossy().to_string()),
        capabilities: json!({
            "videoEditing": true,
            "audioMastering": true,
            "timelineControl": true,
            "silenceTrim": true,
            "tools": true
        }),
    }
}

fn timeline_audio_peaks(document: &ProjectDocument) -> Result<Vec<u8>, String> {
    let total_ticks = document.project.sequence.duration().0;
    if total_ticks <= 0 {
        return Err("Timeline is empty; import media onto the timeline first".to_string());
    }

    let num_bins = ((total_ticks as f64 / TICKS_PER_SECOND as f64) * 20.0)
        .ceil()
        .clamp(20.0, 24_000.0) as usize;
    let ticks_per_bin = (total_ticks / num_bins as i64).max(1);
    let mut bins = vec![0.0_f32; num_bins];
    let mut decoded_any = false;

    for track in &document.project.sequence.tracks {
        for clip in &track.clips {
            let Some(asset) = document
                .project
                .media
                .iter()
                .find(|m| m.id == clip.media_id)
            else {
                continue;
            };
            if asset.audio_channels.unwrap_or(0) == 0
                && !matches!(asset.kind, MediaKind::Audio | MediaKind::Video)
            {
                continue;
            }
            let src_start = clip.source_in;
            let src_end = Tick(clip.source_in.0 + clip.duration.0);
            let Ok(samples) = saturn_render::decode_audio_pcm_mono_16k(
                Path::new(&asset.path),
                src_start,
                Some(src_end),
            ) else {
                continue;
            };
            if samples.is_empty() {
                continue;
            }
            decoded_any = true;
            let clip_start_tick = clip.timeline_start.0;
            let clip_ticks = clip.duration.0.max(1);
            let total_samples = samples.len();
            for (idx, &sample) in samples.iter().enumerate() {
                let rel_tick = (idx as i128 * clip_ticks as i128) / total_samples as i128;
                let abs_tick = clip_start_tick + rel_tick as i64;
                let bin = (abs_tick / ticks_per_bin).clamp(0, (num_bins - 1) as i64) as usize;
                let amp = sample.abs();
                if amp > bins[bin] {
                    bins[bin] = amp;
                }
            }
        }
    }

    if !decoded_any {
        return Err("No decodable audio clips found on timeline for silence analysis".to_string());
    }

    Ok(bins
        .into_iter()
        .map(|peak| (peak.clamp(0.0, 1.0) * 255.0).round() as u8)
        .collect())
}

fn notify_live_mutation(app: Option<&AppHandle>, state: Option<&AppState>) {
    if let (Some(handle), Some(app_state)) = (app, state) {
        let _ = handle.emit("mcp_project_changed", ());
        let _ = autosave_once(handle, app_state);
    }
}

fn build_bridge(
    engine: Arc<Mutex<EditorEngine>>,
    app: Option<AppHandle>,
    app_state: Option<AppState>,
) -> PluginBridge {
    let mut bridge = PluginBridge::new(manifest());

    // 1. eep.timeline.import_media
    let eng_import = Arc::clone(&engine);
    let app_import = app.clone();
    let state_import = app_state.clone();
    bridge.register_tool(
        PluginTool {
            name: "eep.timeline.import_media".to_string(),
            description: "Imports a local video or audio file into the active Easy Edits Pro project and appends it to the timeline."
                .to_string(),
            risk_tier: 2,
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Absolute path to video or audio file" },
                    "addToTimeline": { "type": "boolean", "default": true }
                },
                "required": ["path"]
            }),
            resource_profile: None,
        },
        move |params, _reporter| {
            let raw_path = params
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing required parameter 'path'".to_string())?;
            let add_to_timeline = params
                .get("addToTimeline")
                .and_then(Value::as_bool)
                .unwrap_or(true);

            let canonical = PathBuf::from(raw_path)
                .canonicalize()
                .map_err(|e| format!("Cannot read media file '{raw_path}': {e}"))?;
            if !canonical.is_file() {
                return Err(format!("Media file not found: {}", canonical.display()));
            }
            saturn_render::init_media_runtime()?;
            let discoverer = Discoverer::new(gstreamer::ClockTime::from_seconds(30))
                .map_err(|e| format!("Could not initialize media scanner: {e}"))?;
            let (kind, duration, width, height, fps, audio_channels, codec, discovered_ok) =
                probe_media_file(&discoverer, &canonical);
            if let Some(reason) = import_problem_reason(discovered_ok, &kind) {
                return Err(format!("{reason}: {}", canonical.display()));
            }
            let name = canonical
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| raw_path.to_string());

            let (media_id, clip_res) = {
                let mut guard = eng_import
                    .lock()
                    .map_err(|_| "Editor state unavailable".to_string())?;
                let add_res = guard
                    .execute(CommandRequest::new(
                        "project.add_media",
                        json!({
                            "name": name,
                            "path": canonical,
                            "kind": kind,
                            "duration": duration,
                            "width": width,
                            "height": height,
                            "fps": fps,
                            "audio_channels": audio_channels,
                            "codec": codec,
                        }),
                    ))
                    .map_err(|e| format!("Failed importing media: {e}"))?;
                let media_id = add_res
                    .get("media_id")
                    .and_then(Value::as_u64)
                    .ok_or_else(|| "Missing media_id from project.add_media".to_string())?;

                let clip_res = if add_to_timeline {
                    Some(
                        guard
                            .execute(CommandRequest::new(
                                "timeline.add_clip",
                                json!({ "media_id": media_id }),
                            ))
                            .map_err(|e| {
                                format!("Imported media {media_id}, but failed adding clip: {e}")
                            })?,
                    )
                } else {
                    None
                };
                (media_id, clip_res)
            };

            if let Some(handle) = app_import.as_ref() {
                register_allowed_media_path(&canonical);
                let _ = handle.asset_protocol_scope().allow_file(&canonical);
            }
            notify_live_mutation(app_import.as_ref(), state_import.as_ref());

            Ok(json!({
                "status": "imported",
                "mediaId": media_id,
                "path": canonical,
                "durationTicks": duration.map(|d| d.0),
                "clip": clip_res
            }))
        },
    );

    // 2. eep.timeline.cut_interval
    let eng_cut = Arc::clone(&engine);
    let app_cut = app.clone();
    let state_cut = app_state.clone();
    bridge.register_tool(
        PluginTool {
            name: "eep.timeline.cut_interval".to_string(),
            description: "Performs a precision ripple cut between two timestamps on the active timeline."
                .to_string(),
            risk_tier: 2,
            parameters: json!({
                "type": "object",
                "properties": {
                    "startMs": { "type": "integer", "description": "Cut start timestamp in milliseconds" },
                    "endMs": { "type": "integer", "description": "Cut end timestamp in milliseconds" },
                    "ripple": { "type": "boolean", "default": true }
                },
                "required": ["startMs", "endMs"]
            }),
            resource_profile: None,
        },
        move |params, _reporter| {
            let start_ms = params
                .get("startMs")
                .and_then(Value::as_u64)
                .ok_or_else(|| "Missing required integer 'startMs'".to_string())?;
            let end_ms = params
                .get("endMs")
                .and_then(Value::as_u64)
                .ok_or_else(|| "Missing required integer 'endMs'".to_string())?;
            if end_ms <= start_ms {
                return Err("endMs must be strictly greater than startMs".to_string());
            }

            let ticks_per_ms = TICKS_PER_SECOND / 1000;
            let start_tick = Tick(start_ms as i64 * ticks_per_ms);
            let end_tick = Tick(end_ms as i64 * ticks_per_ms);

            let res = {
                let mut guard = eng_cut
                    .lock()
                    .map_err(|_| "Editor state unavailable".to_string())?;
                if guard.document().project.sequence.duration().0 <= 0 {
                    return Err("Timeline is empty; import media before cutting intervals".to_string());
                }
                guard
                    .execute(CommandRequest::new(
                        "timeline.ripple_delete_ranges",
                        json!({ "ranges": [[start_tick.0, end_tick.0]] }),
                    ))
                    .map_err(|e| format!("Timeline cut failed: {e}"))?
            };

            notify_live_mutation(app_cut.as_ref(), state_cut.as_ref());

            Ok(json!({
                "status": "cut",
                "startMs": start_ms,
                "endMs": end_ms,
                "report": res
            }))
        },
    );

    // 3. eep.timeline.auto_trim_silence
    let eng_silence = Arc::clone(&engine);
    let app_silence = app.clone();
    let state_silence = app_state.clone();
    bridge.register_tool(
        PluginTool {
            name: "eep.timeline.auto_trim_silence".to_string(),
            description: "Decodes timeline audio PCM, detects dead-air pauses exceeding threshold, and ripple-cuts them."
                .to_string(),
            risk_tier: 2,
            parameters: json!({
                "type": "object",
                "properties": {
                    "thresholdDb": { "type": "number", "default": -35.0, "description": "Silence threshold in decibels" },
                    "minDurationMs": { "type": "integer", "default": 800, "description": "Minimum pause length to trim in milliseconds" }
                }
            }),
            resource_profile: None,
        },
        move |params, _reporter| {
            let threshold_db = params
                .get("thresholdDb")
                .and_then(Value::as_f64)
                .unwrap_or(-35.0);
            let min_duration_ms = params
                .get("minDurationMs")
                .and_then(Value::as_u64)
                .unwrap_or(800);

            let document = {
                let guard = eng_silence
                    .lock()
                    .map_err(|_| "Editor state unavailable".to_string())?;
                guard.document().clone()
            };
            let peaks = timeline_audio_peaks(&document)?;
            let options = SilenceDetectOptions {
                threshold_db,
                min_duration_ms,
                padding_ms: 50,
            };

            let raw_res = {
                let mut guard = eng_silence
                    .lock()
                    .map_err(|_| "Editor state unavailable".to_string())?;
                guard
                    .execute(CommandRequest::new(
                        "speech.ripple_delete_silence",
                        json!({ "peaks": peaks, "options": options }),
                    ))
                    .map_err(|e| format!("Auto-trim silence failed: {e}"))?
            };
            notify_live_mutation(app_silence.as_ref(), state_silence.as_ref());

            let report: RippleDeleteReport = serde_json::from_value(raw_res)
                .map_err(|e| format!("Invalid ripple delete report: {e}"))?;
            let total_removed_ms =
                (report.total_duration_removed_ticks.0 * 1000) / TICKS_PER_SECOND;

            Ok(json!({
                "status": "silence_trimmed",
                "thresholdDb": threshold_db,
                "minDurationMs": min_duration_ms,
                "cutsApplied": report.deleted_ranges_count,
                "totalRemovedMs": total_removed_ms,
                "clipsModified": report.clips_modified
            }))
        },
    );

    // 4. eep.export.render_video
    let eng_render = Arc::clone(&engine);
    let app_render = app.clone();
    let state_render = app_state.clone();
    bridge.register_tool(
        PluginTool {
            name: "eep.export.render_video".to_string(),
            description: "Renders the current project timeline to an output MP4 or MKV container."
                .to_string(),
            risk_tier: 2,
            parameters: json!({
                "type": "object",
                "properties": {
                    "outputPath": { "type": "string", "description": "Absolute target file path" },
                    "preset": { "type": "string", "enum": ["youtube_4k", "prores_master", "web_1080p"], "default": "web_1080p" }
                },
                "required": ["outputPath"]
            }),
            resource_profile: None,
        },
        move |params, _reporter| {
            let out_path = params
                .get("outputPath")
                .and_then(Value::as_str)
                .ok_or_else(|| "Missing required parameter 'outputPath'".to_string())?;
            let preset = params
                .get("preset")
                .and_then(Value::as_str)
                .unwrap_or("web_1080p");

            let target = match (app_render.as_ref(), state_render.as_ref()) {
                (Some(handle), Some(app_state)) => {
                    let project_dir = crate::commands::current_project_dir(app_state);
                    crate::enforce_write_target(handle, out_path, project_dir.as_deref())?
                }
                _ => PathBuf::from(out_path),
            };

            let document = {
                let guard = eng_render
                    .lock()
                    .map_err(|_| "Editor state unavailable".to_string())?;
                guard.document().clone()
            };
            let seq_ticks = document.project.sequence.duration().0;
            if seq_ticks <= 0 {
                return Err("Cannot export an empty timeline; import and place media first".to_string());
            }

            let mut settings = RenderSettings::from_project(&document);
            match preset {
                "youtube_4k" => {
                    settings.width = 3840;
                    settings.height = 2160;
                }
                "web_1080p" => {
                    settings.width = 1920;
                    settings.height = 1080;
                }
                _ => {}
            }

            let width = settings.width;
            let height = settings.height;
            let fps = settings
                .frame_rate_numerator
                .checked_div(settings.frame_rate_denominator)
                .unwrap_or(30);
            saturn_render::render_project_range_with_control(
                &document,
                &target,
                None,
                settings,
                |_progress| {},
                || false,
            )
            .map_err(|e| format!("Video render failed: {e}"))?;

            let metadata = fs::metadata(&target)
                .map_err(|e| format!("Rendered file missing at {}: {e}", target.display()))?;
            if metadata.len() == 0 {
                return Err(format!("Rendered file is empty at {}", target.display()));
            }
            let duration_ms = (seq_ticks * 1000) / TICKS_PER_SECOND;

            Ok(json!({
                "status": "rendered",
                "outputPath": target,
                "preset": preset,
                "durationMs": duration_ms,
                "resolution": format!("{width}x{height}"),
                "fps": fps,
                "bytesWritten": metadata.len()
            }))
        },
    );

    // Checkpoints backed by real ProjectDocument snapshots
    let checkpoints = Arc::new(Mutex::new(HashMap::<String, ProjectDocument>::new()));
    let c_create = Arc::clone(&checkpoints);
    let c_restore = Arc::clone(&checkpoints);
    let c_drop = Arc::clone(&checkpoints);
    let eng_ckpt_create = Arc::clone(&engine);
    let eng_ckpt_restore = Arc::clone(&engine);
    let app_ckpt = app;
    let state_ckpt = app_state;

    bridge.enable_checkpoints(
        move |step_id| {
            let doc = eng_ckpt_create
                .lock()
                .map_err(|_| "Editor state unavailable".to_string())?
                .document()
                .clone();
            let seq = CHECKPOINT_SEQ.fetch_add(1, Ordering::SeqCst);
            let ckpt_id = format!("eep_ckpt_{step_id}_{seq}");
            let mut store = c_create
                .lock()
                .map_err(|_| "Checkpoint store lock poisoned".to_string())?;
            store.insert(ckpt_id.clone(), doc);
            Ok(ckpt_id)
        },
        move |ckpt_id| {
            let doc = {
                let store = c_restore
                    .lock()
                    .map_err(|_| "Checkpoint store lock poisoned".to_string())?;
                store.get(ckpt_id).cloned().ok_or_else(|| {
                    format!("Checkpoint '{ckpt_id}' not found in EEP timeline session")
                })?
            };
            {
                let mut guard = eng_ckpt_restore
                    .lock()
                    .map_err(|_| "Editor state unavailable".to_string())?;
                let current_path = guard.current_path().map(Path::to_path_buf);
                guard
                    .restore_recovery(doc, current_path)
                    .map_err(|e| format!("Failed restoring checkpoint '{ckpt_id}': {e}"))?;
            }
            notify_live_mutation(app_ckpt.as_ref(), state_ckpt.as_ref());
            Ok(())
        },
        move |ckpt_id| {
            let mut store = c_drop
                .lock()
                .map_err(|_| "Checkpoint store lock poisoned".to_string())?;
            store.remove(ckpt_id);
            Ok(())
        },
    );

    bridge
}

fn current_uid() -> Option<u32> {
    fs::metadata("/proc/self").ok().map(|m| m.uid())
}

fn peer_allowed(stream: &UnixStream, rt: &tokio::runtime::Handle) -> bool {
    let Ok(cloned) = stream.try_clone() else {
        return false;
    };
    if cloned.set_nonblocking(true).is_err() {
        return false;
    }
    let _guard = rt.enter();
    let Ok(tokio_stream) = tokio::net::UnixStream::from_std(cloned) else {
        return false;
    };
    let peer_uid = tokio_stream.peer_cred().ok().map(|c| c.uid());
    let _ = tokio_stream
        .into_std()
        .and_then(|s| s.set_nonblocking(false));
    matches!((peer_uid, current_uid()), (Some(peer), Some(owner)) if peer == owner)
}

/// Starts the live desktop Starship UDS bridge (`eep.json` + runtime `eep.sock`)
/// backed by the active Tauri `AppState`.
pub fn start(app: AppHandle, state: AppState) {
    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            eprintln!("Easy Edits Pro Starship bridge runtime failed: {err}");
            return;
        }
    };

    let bridge = Arc::new(build_bridge(
        Arc::clone(&state.0),
        Some(app.clone()),
        Some(state),
    ));
    let server = match bridge.serve_socket() {
        Ok(server) => server,
        Err(err) => {
            eprintln!("Easy Edits Pro Starship socket failed: {err}");
            return;
        }
    };
    let listener = match server.listener().try_clone() {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("Easy Edits Pro Starship listener clone failed: {err}");
            return;
        }
    };

    let bridge_thread = Arc::clone(&bridge);
    let spawn = std::thread::Builder::new()
        .name("eep-starship-bridge".to_string())
        .spawn(move || {
            let rt_handle = rt.handle().clone();
            for stream in listener.incoming() {
                match stream {
                    Ok(stream) => {
                        if !peer_allowed(&stream, &rt_handle) {
                            eprintln!("Rejected EEP Starship client: peer UID mismatch");
                            continue;
                        }
                        let client_bridge = Arc::clone(&bridge_thread);
                        std::thread::spawn(move || {
                            if let Err(err) = client_bridge.handle_client(stream) {
                                eprintln!("EEP Starship client ended: {err}");
                            }
                        });
                    }
                    Err(err) => {
                        eprintln!("EEP Starship accept loop ended: {err}");
                        break;
                    }
                }
            }
            drop(rt);
        });

    if let Err(err) = spawn {
        eprintln!("Easy Edits Pro Starship thread failed: {err}");
        return;
    }

    app.manage(StarshipBridgeGuard {
        _bridge: bridge,
        _server: server,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_starship_bridge_exposes_real_tools_and_cuts_interval() {
        let engine = Arc::new(Mutex::new(EditorEngine::default()));
        let bridge = build_bridge(Arc::clone(&engine), None, None);
        let manifest = bridge.manifest();
        assert_eq!(manifest.app_id, "eep");
        assert_eq!(manifest.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(manifest.mcp_cli_args, vec!["--mcp"]);

        let hello: Value = serde_json::from_str(
            &bridge
                .handle_request(
                    &json!({ "jsonrpc": "2.0", "id": 1, "method": "starship/hello" }).to_string(),
                )
                .expect("hello"),
        )
        .expect("json");
        let tools = hello["result"]["tools"].as_array().expect("tools");
        for expected in [
            "eep.timeline.import_media",
            "eep.timeline.cut_interval",
            "eep.timeline.auto_trim_silence",
            "eep.export.render_video",
        ] {
            assert!(
                tools.iter().any(|t| t["name"].as_str() == Some(expected)),
                "missing {expected}"
            );
        }

        // Empty timeline must fail cleanly
        let err_resp: Value = serde_json::from_str(
            &bridge
                .handle_request(
                    &json!({
                        "jsonrpc": "2.0",
                        "id": 2,
                        "method": "tools/call",
                        "params": { "name": "eep.timeline.auto_trim_silence", "arguments": {} }
                    })
                    .to_string(),
                )
                .expect("err"),
        )
        .expect("json");
        assert!(err_resp.get("error").is_some());

        // Real clip cut & checkpoint restore
        {
            let mut guard = engine.lock().expect("lock");
            let added = guard
                .execute(CommandRequest::new(
                    "project.add_media",
                    json!({
                        "name": "clip.mp4",
                        "path": "/tmp/clip.mp4",
                        "kind": "video",
                        "duration": TICKS_PER_SECOND * 8
                    }),
                ))
                .expect("add_media");
            let media_id = added["media_id"].as_u64().expect("media_id");
            guard
                .execute(CommandRequest::new(
                    "timeline.add_clip",
                    json!({ "media_id": media_id }),
                ))
                .expect("add_clip");
        }

        let ckpt_resp: Value = serde_json::from_str(
            &bridge
                .handle_request(
                    &json!({
                        "jsonrpc": "2.0",
                        "id": 3,
                        "method": "tools/call",
                        "params": { "name": "checkpoint.create", "arguments": { "stepId": "cut" } }
                    })
                    .to_string(),
                )
                .expect("ckpt"),
        )
        .expect("json");
        let ckpt_id = ckpt_resp["result"]["checkpointId"].as_str().expect("id");

        let cut_resp: Value = serde_json::from_str(
            &bridge
                .handle_request(
                    &json!({
                        "jsonrpc": "2.0",
                        "id": 4,
                        "method": "tools/call",
                        "params": {
                            "name": "eep.timeline.cut_interval",
                            "arguments": { "startMs": 1000, "endMs": 3000 }
                        }
                    })
                    .to_string(),
                )
                .expect("cut"),
        )
        .expect("json");
        assert_eq!(cut_resp["result"]["status"].as_str(), Some("cut"));
        assert_eq!(
            engine
                .lock()
                .expect("lock")
                .document()
                .project
                .sequence
                .duration(),
            Tick(TICKS_PER_SECOND * 6)
        );

        let restore_resp: Value = serde_json::from_str(
            &bridge
                .handle_request(
                    &json!({
                        "jsonrpc": "2.0",
                        "id": 5,
                        "method": "tools/call",
                        "params": { "name": "checkpoint.restore", "arguments": { "checkpointId": ckpt_id } }
                    })
                    .to_string(),
                )
                .expect("restore"),
        )
        .expect("json");
        assert!(restore_resp.get("result").is_some());
        assert_eq!(
            engine
                .lock()
                .expect("lock")
                .document()
                .project
                .sequence
                .duration(),
            Tick(TICKS_PER_SECOND * 8)
        );
    }
}
