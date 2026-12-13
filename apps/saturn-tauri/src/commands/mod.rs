// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
mod agent;
pub use agent::{
    agent_session_resume, agent_session_status, agent_session_stop, agent_undo_change,
};
mod assets;
mod network;

pub use assets::{download_openverse_asset, search_openverse};
pub use network::import_network_media;
mod project;
pub use project::{
    check_media_availability, command_status, current_project_dir, execute_command,
    execute_command_with_state, execute_command_with_state_and_context, get_command_catalogue,
    register_write_grant,
};
pub(crate) mod media;
pub use media::{
    import_media, media_detect_shots, media_semantic_index, prepare_video_preview,
    probe_media_for_update,
};
mod export;
pub use export::{detect_encoder_capabilities, export_frame, queue_export, start_export};
mod jobs;
pub use jobs::{
    cancel_all_jobs, cancel_job, clear_job_history, get_active_jobs, get_all_jobs,
    is_job_queue_paused, move_queued_export, pause_job_queue, remove_queued_export,
    retry_export, resume_job_queue, ExportJobRegistry,
};
mod audio;
pub use audio::{
    align_script_to_takes, detect_timeline_silence, measure_ebu_r128_loudness,
    ripple_delete_fillers, ripple_delete_silence, sync_multicam_by_waveform,
    transcribe_audio_speech,
};
mod preview;
pub use preview::{
    analyze_motion_tracking, get_gpu_preview_metrics, present_gpu_preview_frame,
    synthesize_speed_ramp_frames,
};
mod subtitles;
pub use subtitles::{export_subtitles_file, import_subtitles_file, read_text_file};
mod markers;
pub use markers::{read_markers_file, write_markers_file};
mod color;
pub use color::{get_lut_preset_cube, load_lut_cube_file};
mod interop;
pub use interop::{export_timeline_interop, import_timeline_interop, reveal_path};
mod synthetic;
pub use synthetic::generate_synthetic_media;
mod ai;
pub use ai::{ask_local_ai, run_background_matting};
mod diagnostics;
pub use diagnostics::{get_system_diagnostics, setup_crash_logging};
