// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Starship Control plugin bridge for Easy Edits Pro (`eep`).
//!
//! Exposes real `EditorEngine` + `saturn_render` operations (media import,
//! ripple cut intervals, PCM-backed silence trimming, GStreamer render export,
//! and project document checkpoints) over
//! `$XDG_RUNTIME_DIR/starship/bridges/eep.sock` and publishes
//! `$XDG_DATA_HOME/starship/plugins/eep.json`.

use saturn_core::{
    CommandRequest, EditorEngine, MediaKind, ProjectDocument, RippleDeleteReport,
    SilenceDetectOptions, TICKS_PER_SECOND, Tick,
};
use saturn_render::RenderSettings;
use serde_json::{Value, json};
use starship_plugin::{AppManifest, PluginBridge, PluginTool, bridge_dir};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static EEP_CHECKPOINT_SEQ: AtomicU64 = AtomicU64::new(1);

fn eep_manifest() -> AppManifest {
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

struct ProbedMedia {
    kind: MediaKind,
    duration: Option<Tick>,
    width: Option<u32>,
    height: Option<u32>,
    fps: Option<f64>,
    audio_channels: Option<u32>,
    codec: Option<String>,
}

fn probe_media_via_ffprobe(path: &Path) -> Result<ProbedMedia, String> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .output()
        .map_err(|e| format!("Failed invoking ffprobe to inspect media: {e}"))?;
    if !output.status.success() {
        return Err(format!("Could not probe media file {}", path.display()));
    }
    let meta: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Invalid ffprobe JSON output: {e}"))?;
    let streams = meta
        .get("streams")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let video = streams
        .iter()
        .find(|s| s.get("codec_type").and_then(Value::as_str) == Some("video"));
    let audio = streams
        .iter()
        .find(|s| s.get("codec_type").and_then(Value::as_str) == Some("audio"));

    let kind = if video.is_some() {
        MediaKind::Video
    } else if audio.is_some() {
        MediaKind::Audio
    } else {
        return Err(format!(
            "No playable video or audio streams found in {}",
            path.display()
        ));
    };

    let duration_secs = meta
        .pointer("/format/duration")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|d| *d > 0.0);
    let duration = duration_secs.map(|d| Tick((d * TICKS_PER_SECOND as f64).round() as i64));
    let width = video
        .and_then(|v| v.get("width").and_then(Value::as_u64))
        .map(|v| v as u32);
    let height = video
        .and_then(|v| v.get("height").and_then(Value::as_u64))
        .map(|v| v as u32);
    let audio_channels = audio
        .and_then(|a| a.get("channels").and_then(Value::as_u64))
        .map(|v| v as u32);
    let codec = video
        .or(audio)
        .and_then(|s| s.get("codec_name").and_then(Value::as_str))
        .map(str::to_string);

    Ok(ProbedMedia {
        kind,
        duration,
        width,
        height,
        fps: None,
        audio_channels,
        codec,
    })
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

/// Builds a `PluginBridge` for Easy Edits Pro backed by a real `EditorEngine`.
#[must_use]
pub fn build_eep_bridge_with_engine(engine: Arc<Mutex<EditorEngine>>) -> PluginBridge {
    let mut bridge = PluginBridge::new(eep_manifest());

    // 1. eep.timeline.import_media
    let eng_import = Arc::clone(&engine);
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
            let name = canonical
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| raw_path.to_string());
            let probed = probe_media_via_ffprobe(&canonical)?;

            let mut guard = eng_import
                .lock()
                .map_err(|_| "Editor state unavailable".to_string())?;
            let add_res = guard
                .execute(CommandRequest::new(
                    "project.add_media",
                    json!({
                        "name": name,
                        "path": canonical,
                        "kind": probed.kind,
                        "duration": probed.duration,
                        "width": probed.width,
                        "height": probed.height,
                        "fps": probed.fps,
                        "audio_channels": probed.audio_channels,
                        "codec": probed.codec,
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
                        .map_err(|e| format!("Imported media {media_id}, but failed adding clip to timeline: {e}"))?,
                )
            } else {
                None
            };

            Ok(json!({
                "status": "imported",
                "mediaId": media_id,
                "path": canonical,
                "durationTicks": probed.duration.map(|d| d.0),
                "clip": clip_res
            }))
        },
    );

    // 2. eep.timeline.cut_interval
    let eng_cut = Arc::clone(&engine);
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

            let mut guard = eng_cut
                .lock()
                .map_err(|_| "Editor state unavailable".to_string())?;
            let seq_dur = guard.document().project.sequence.duration();
            if seq_dur.0 <= 0 {
                return Err("Timeline is empty; import media before cutting intervals".to_string());
            }

            let res = guard
                .execute(CommandRequest::new(
                    "timeline.ripple_delete_ranges",
                    json!({ "ranges": [[start_tick.0, end_tick.0]] }),
                ))
                .map_err(|e| format!("Timeline cut failed: {e}"))?;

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

            let mut guard = eng_silence
                .lock()
                .map_err(|_| "Editor state unavailable".to_string())?;
            let raw_res = guard
                .execute(CommandRequest::new(
                    "speech.ripple_delete_silence",
                    json!({ "peaks": peaks, "options": options }),
                ))
                .map_err(|e| format!("Auto-trim silence failed: {e}"))?;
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
    bridge.register_tool(
        PluginTool {
            name: "eep.export.render_video".to_string(),
            description: "Renders the current project timeline to an output MP4 or MKV container."
                .to_string(),
            risk_tier: 1,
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

            let target = PathBuf::from(out_path);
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

            let metadata = std::fs::metadata(&target)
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

    // Enable real document checkpoints via EditorEngine
    let checkpoints = Arc::new(Mutex::new(HashMap::<String, ProjectDocument>::new()));
    let c_create = Arc::clone(&checkpoints);
    let c_restore = Arc::clone(&checkpoints);
    let c_drop = Arc::clone(&checkpoints);
    let eng_ckpt_create = Arc::clone(&engine);
    let eng_ckpt_restore = Arc::clone(&engine);

    bridge.enable_checkpoints(
        move |step_id| {
            let doc = eng_ckpt_create
                .lock()
                .map_err(|_| "Editor state unavailable".to_string())?
                .document()
                .clone();
            let seq = EEP_CHECKPOINT_SEQ.fetch_add(1, Ordering::SeqCst);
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
            let mut guard = eng_ckpt_restore
                .lock()
                .map_err(|_| "Editor state unavailable".to_string())?;
            let current_path = guard.current_path().map(Path::to_path_buf);
            guard
                .restore_recovery(doc, current_path)
                .map_err(|e| format!("Failed restoring checkpoint '{ckpt_id}': {e}"))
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

/// Builds a standalone `PluginBridge` backed by a fresh `EditorEngine`.
#[must_use]
pub fn build_eep_bridge() -> PluginBridge {
    build_eep_bridge_with_engine(Arc::new(Mutex::new(EditorEngine::default())))
}

/// Runs the Starship bridge synchronously over stdio (`eep --mcp`).
#[allow(dead_code)]
pub fn serve_eep_starship_stdio(engine: Arc<Mutex<EditorEngine>>) -> Result<(), String> {
    let bridge = build_eep_bridge_with_engine(engine);
    let _ = bridge.publish_manifest();
    bridge
        .serve_stdio()
        .map_err(|e| format!("EEP Starship stdio server error: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eep_bridge_manifest_and_handshake() {
        let bridge = build_eep_bridge();
        let manifest = bridge.manifest();
        assert_eq!(manifest.app_id, "eep");
        assert_eq!(manifest.name, "Easy Edits Pro");
        assert_eq!(manifest.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(manifest.mcp_cli_args, vec!["--mcp"]);

        let hello_req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "starship/hello"
        })
        .to_string();

        let resp_str = bridge.handle_request(&hello_req).expect("response");
        let resp: Value = serde_json::from_str(&resp_str).expect("parse response");
        let result = resp.get("result").expect("result field");
        assert_eq!(result.get("appId").and_then(Value::as_str), Some("eep"));

        let tools = result
            .get("tools")
            .and_then(Value::as_array)
            .expect("tools array");
        for expected in [
            "eep.timeline.import_media",
            "eep.timeline.cut_interval",
            "eep.timeline.auto_trim_silence",
            "eep.export.render_video",
        ] {
            assert!(
                tools
                    .iter()
                    .any(|t| t.get("name").and_then(Value::as_str) == Some(expected)),
                "missing expected tool {expected}"
            );
        }
    }

    #[test]
    fn test_eep_bridge_real_cut_rejects_empty_and_cuts_real_timeline_with_checkpoint() {
        let engine = Arc::new(Mutex::new(EditorEngine::default()));
        let bridge = build_eep_bridge_with_engine(Arc::clone(&engine));

        // 1. Empty timeline must fail honestly instead of faking cutsApplied
        let empty_silence_req = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "eep.timeline.auto_trim_silence",
                "arguments": { "thresholdDb": -32.0, "minDurationMs": 500 }
            }
        })
        .to_string();
        let empty_resp: Value =
            serde_json::from_str(&bridge.handle_request(&empty_silence_req).expect("resp"))
                .expect("json");
        assert!(empty_resp.get("error").is_some());

        // 2. Populate a real clip on the timeline and test real cut + checkpoint rollback
        {
            let mut guard = engine.lock().expect("lock");
            let add_media = guard
                .execute(CommandRequest::new(
                    "project.add_media",
                    json!({
                        "name": "sample.mp4",
                        "path": "/tmp/nonexistent-test-sample.mp4",
                        "kind": "video",
                        "duration": TICKS_PER_SECOND * 10
                    }),
                ))
                .expect("add_media");
            let media_id = add_media["media_id"].as_u64().expect("media_id");
            guard
                .execute(CommandRequest::new(
                    "timeline.add_clip",
                    json!({ "media_id": media_id }),
                ))
                .expect("add_clip");
            assert_eq!(
                guard.document().project.sequence.duration(),
                Tick(TICKS_PER_SECOND * 10)
            );
        }

        // Checkpoint before cut
        let ckpt_req = json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": { "name": "checkpoint.create", "arguments": { "stepId": "pre_cut" } }
        })
        .to_string();
        let ckpt_resp: Value =
            serde_json::from_str(&bridge.handle_request(&ckpt_req).expect("ckpt")).expect("json");
        let ckpt_id = ckpt_resp["result"]["checkpointId"]
            .as_str()
            .expect("ckpt id")
            .to_string();

        // Cut 2000ms..5000ms (3 seconds removed from 10s -> 7s remaining)
        let cut_req = json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "tools/call",
            "params": {
                "name": "eep.timeline.cut_interval",
                "arguments": { "startMs": 2000, "endMs": 5000 }
            }
        })
        .to_string();
        let cut_resp: Value =
            serde_json::from_str(&bridge.handle_request(&cut_req).expect("cut")).expect("json");
        assert_eq!(cut_resp["result"]["status"].as_str(), Some("cut"));
        {
            let guard = engine.lock().expect("lock");
            assert_eq!(
                guard.document().project.sequence.duration(),
                Tick(TICKS_PER_SECOND * 7)
            );
        }

        // Restore checkpoint -> back to 10s!
        let restore_req = json!({
            "jsonrpc": "2.0",
            "id": 12,
            "method": "tools/call",
            "params": {
                "name": "checkpoint.restore",
                "arguments": { "checkpointId": ckpt_id }
            }
        })
        .to_string();
        let restore_resp: Value =
            serde_json::from_str(&bridge.handle_request(&restore_req).expect("restore"))
                .expect("json");
        assert!(restore_resp.get("result").is_some());
        {
            let guard = engine.lock().expect("lock");
            assert_eq!(
                guard.document().project.sequence.duration(),
                Tick(TICKS_PER_SECOND * 10)
            );
        }
    }
}
