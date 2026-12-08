// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Deterministic spectral room-tone synthesis from a caller-selected noise bed.
//! The caller must provide speech-free audio; there is no speech-removal model.
use crate::fft::{Complex, fft};
use std::f64::consts::PI;

pub fn synthesize(
    profile: &[f32],
    frames: usize,
    fade_frames: usize,
    seed: u64,
) -> Result<Vec<f32>, String> {
    synthesize_enveloped(profile, frames, fade_frames.min(frames), seed, |i, total, fade| {
        let edge = i.min(total - 1 - i);
        if fade == 0 {
            1.0
        } else {
            ((edge as f64 / fade as f64).min(1.0) * PI / 2.0).sin()
        }
    })
}

/// Synthesize room tone spanning dialogue edges. The output covers
/// `before_frames` under the preceding dialogue clip, the empty gap, then
/// `after_frames` under the following dialogue clip. The equal-power
/// (sin/cos) fade-in completes exactly at the gap start and the fade-out
/// starts exactly at the gap end, so the tone masks the noise-floor step at
/// both dialogue cuts. Dialogue audio itself is never modified by callers
/// using this helper; the tone is additive underneath it.
pub fn synthesize_span(
    profile: &[f32],
    before_frames: usize,
    gap_frames: usize,
    after_frames: usize,
    fade_frames: usize,
    seed: u64,
) -> Result<Vec<f32>, String> {
    let total = before_frames
        .checked_add(gap_frames)
        .and_then(|n| n.checked_add(after_frames))
        .ok_or("Room-tone span overflow")?;
    let fade_in = fade_frames.min(before_frames);
    let fade_out = fade_frames.min(after_frames);
    synthesize_enveloped(profile, total, fade_frames, seed, move |i, _, _| {
        if i < before_frames {
            if fade_in == 0 || i < before_frames - fade_in {
                0.0
            } else {
                let p = (i - (before_frames - fade_in)) as f64 / fade_in as f64;
                (p.min(1.0) * PI / 2.0).sin()
            }
        } else if i < before_frames + gap_frames {
            1.0
        } else {
            let into_after = i - (before_frames + gap_frames);
            if fade_out == 0 || into_after >= fade_out {
                0.0
            } else {
                let p = into_after as f64 / fade_out as f64;
                (p.min(1.0) * PI / 2.0).cos()
            }
        }
    })
}

fn synthesize_enveloped(
    profile: &[f32],
    frames: usize,
    fade_frames: usize,
    seed: u64,
    envelope: impl Fn(usize, usize, usize) -> f64,
) -> Result<Vec<f32>, String> {
    const N: usize = 1024;
    if profile.len() < N
        || profile.len() > 192_000 * 10
        || frames == 0
        || frames > 192_000 * 120
        || profile.iter().any(|v| !v.is_finite())
        || fade_frames > frames / 2
    {
        return Err("Room tone needs finite mono noise (1024 frames..10 seconds at 192 kHz) and a bounded fade".into());
    }
    let mean = profile.iter().map(|&v| v as f64).sum::<f64>() / profile.len() as f64;
    let rms = (profile
        .iter()
        .map(|v| (*v as f64 - mean).powi(2))
        .sum::<f64>()
        / profile.len() as f64)
        .sqrt();
    if rms < 1e-8 {
        return Err("Room-tone profile is silent".into());
    }
    let mut power = vec![0.0; N / 2 + 1];
    let mut count = 0;
    for chunk in profile.chunks_exact(N) {
        let mut bins: Vec<_> = chunk
            .iter()
            .enumerate()
            .map(|(i, &x)| Complex {
                re: (x as f64 - mean) * (0.5 - 0.5 * (2.0 * PI * i as f64 / N as f64).cos()),
                im: 0.0,
            })
            .collect();
        fft(&mut bins, false);
        for (sum, bin) in power.iter_mut().zip(&bins) {
            *sum += bin.norm().powi(2);
        }
        count += 1;
    }
    for p in &mut power {
        *p = (*p / count as f64).sqrt();
    }
    let mut random = seed.max(1);
    let mut output = vec![0.0_f64; frames + N];
    for start in (0..frames + N / 2).step_by(N / 2) {
        let mut bins = vec![Complex::default(); N];
        for k in 1..N / 2 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            let angle = 2.0 * PI * (random >> 11) as f64 / (1_u64 << 53) as f64;
            bins[k] = Complex {
                re: power[k] * angle.cos(),
                im: power[k] * angle.sin(),
            };
            bins[N - k] = Complex {
                re: bins[k].re,
                im: -bins[k].im,
            };
        }
        fft(&mut bins, true);
        for (i, bin) in bins.iter().enumerate() {
            if let Some(out) = output.get_mut(start + i) {
                *out += bin.re * (0.5 - 0.5 * (2.0 * PI * i as f64 / N as f64).cos());
            }
        }
    }
    let output = &output[N / 2..N / 2 + frames];
    let output_rms = (output.iter().map(|v| v * v).sum::<f64>() / frames as f64).sqrt();
    if output_rms < 1e-12 {
        return Err("Room-tone profile has no usable non-DC energy".into());
    }
    Ok(output
        .iter()
        .enumerate()
        .map(|(i, &v)| (v * rms / output_rms * envelope(i, frames, fade_frames)) as f32)
        .collect())
}
